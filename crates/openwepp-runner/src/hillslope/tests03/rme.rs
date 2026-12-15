// Diagnostic RME 2024-06-30 UTC. The package hydraulic replay checks the
// fixture against the authenticated 24-hour extraction at point 1230876.
// Fields are T, q, u, v, p, precipitation rate, LW, VIS and NIR beam/diffuse.
#[allow(clippy::float_cmp)] // Exact mass and WB14 identity checks.
mod rme_june {
    use super::{
        cqr_row7_forcing, DirectProductionInfiltrationAuthority,
        DirectProductionPriestleyTaylorAuthority,
    };
    use crate::{prepare_rme_june_native_inputs, RmeJuneInputError};
    use openwepp_hillslope_orchestrator::*;
    use openwepp_unit_boundary::{
        ElapsedTimeSeconds, FiniteDimensionless, LinearRateMetersPerSecond, WaterDepthMeters,
    };
    fn depth(x: f64) -> WaterDepthMeters {
        WaterDepthMeters::try_new(x).unwrap()
    }

    // Sensitivity only. Use the sampled extrema, and equate the PT soil
    // albedo input to incident-energy-weighted prescribed surface reflectance.
    fn pt(hours: &[NativeGroundRunRequest]) -> WaterDepthMeters {
        let (mut vis, mut nir) = (0., 0.);
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for h in hours {
            let f = &h.forcing;
            let t = f.boundary_temperature.as_kelvin() - 273.15;
            low = low.min(t);
            high = high.max(t);
            vis += 3600. * (f.sw_direct_vis_w_m2 + f.sw_diffuse_vis_w_m2);
            nir += 3600. * (f.sw_direct_nir_w_m2 + f.sw_diffuse_nir_w_m2);
        }
        let boundary = &hours[0].boundary;
        let salb = (vis * boundary.vis_albedo + nir * boundary.nir_albedo) / (vis + nir);
        let forcing = cqr_row7_forcing((vis + nir) / 41840., high, low);
        let eu = DirectProductionPriestleyTaylorAuthority { salb }
            .compute_demand(&forcing, 0., 1.35)
            .unwrap();
        // Independent decimal integration in artifacts/hydraulic/reference.py.
        assert!((eu - 0.008_032_090_994_578_958).abs() < 1e-16);
        depth(eu)
    }

    fn unit_plot(
        column: DirectNativeGroundInitialColumn,
        layers: &[DirectSubsurfaceLayerState],
    ) -> (DirectRunFrame, DirectPublicationDayInput) {
        // The lane scalar includes residual liquid. theta_m alone excludes it.
        let native_liquid_m = column
            .state
            .soil
            .iter()
            .map(|layer| layer.total_water.as_kg_m2())
            .sum::<f64>()
            / 1000.;
        assert!((native_liquid_m - 0.368_961_780_276_027_16).abs() < 1e-15);
        let mut lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).unwrap();
        lane.subsurface_layers = layers.to_vec();
        lane.water.soil_water_m = native_liquid_m;
        let frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(
                DirectRunIdentity::new(20_240_630, 1, 1, 1).unwrap(),
                vec![lane],
            ),
            vec![Some(Box::new(column))],
        )
        .unwrap();
        let soil_water = super::direct_production_lane_soil_water(&frame.lanes[0], 0).unwrap();
        assert!(native_liquid_m.to_bits().abs_diff(soil_water.to_bits()) <= 8);
        let mut above_residual_only = frame.lanes[0].clone();
        above_residual_only.water.soil_water_m = layers.iter().map(|l| l.theta_m).sum();
        assert!(matches!(
            super::direct_production_lane_soil_water(&above_residual_only, 0),
            Err(super::HillslopeCliError::RuntimeSurfaceFailure{ detail, .. })
            if detail.contains("raw/scalar soil-water consistency failed")
        ));
        let mut day = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
            year: 2024,
            julian_day: 182,
            month: 6,
            day_of_month: 30,
            water_year: 2024,
        });
        day.precipitation_m = 0.000_096_768;
        day.initial_soil_water_m = Some(soil_water);
        day.percolation_inputs = Some(DirectPercolationInputs {
            water_balance_cadence: DirectWaterBalanceCadence::Hourly,
            soil_water_initial_m: soil_water,
            lane_substeps: 24,
            layers: layers.to_vec(),
            ..DirectPercolationInputs::neutral()
        });
        day.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs {
            avg_slope: 13.2_f64.to_radians().tan(),
            slope_length_m: 1.,
            lane_substeps: 24,
            soil_depth_m: 1.42,
            layers: layers.iter().cloned().map(Into::into).collect(),
            ..DirectSubsurfaceComputeInputs::neutral()
        });

        (frame, day)
    }

    fn check_receipts(native: &crate::RmeJuneNativeInputs) {
        use openwepp_meteorology::precipitation_caloric::{
            HumidityConvention, PrecipitationCaloricModelId, PrecipitationCaloricProducerProfile,
            PrecipitationCaloricResult, PrescribedPrecipitationPhase,
        };
        for (i, (result, receiver)) in native
            .caloric_results()
            .iter()
            .zip(native.rain_receipts())
            .enumerate()
        {
            let hour = i + 1;
            assert_eq!(receiver.receiver_lineage, format!("GFS-RME-H&P-{hour}"));
            let (mass, heat, phase, model, profile, provenance) = match result {
                PrecipitationCaloricResult::Receipt(r) => {
                    assert!(matches!(hour, 15 | 16));
                    assert_eq!(receiver.temperature, r.temperature());
                    let c = r.convergence();
                    assert!((1..=40).contains(&c.midpoint_evaluations));
                    assert_eq!(c.evaluations, c.midpoint_evaluations + 2);
                    assert!((0.0..=5e-9).contains(&c.half_width_k));
                    assert!((0.0..=1e-12).contains(&c.absolute_residual_kg_m3));
                    (
                        r.mass(),
                        r.enthalpy(),
                        r.phase(),
                        r.caloric_model_id(),
                        r.producer_profile(),
                        r.vapor_pressure_provenance(),
                    )
                }
                PrecipitationCaloricResult::ZeroMass(r) => {
                    assert!(!matches!(hour, 15 | 16));
                    assert_eq!(receiver.temperature.as_kelvin(), 273.15);
                    assert_eq!(r.enthalpy().as_j_m2(), 0.);
                    (
                        r.mass(),
                        r.enthalpy(),
                        r.phase(),
                        r.caloric_model_id(),
                        r.producer_profile(),
                        r.vapor_pressure_provenance(),
                    )
                }
            };
            assert_eq!(receiver.mass, mass);
            assert_eq!(receiver.enthalpy, heat);
            assert_eq!(phase, PrescribedPrecipitationPhase::Rain);
            assert_eq!(model, PrecipitationCaloricModelId::NativeGroundLiquidV1);
            assert_eq!(
                profile,
                PrecipitationCaloricProducerProfile::ExternalHpCaloricV1
            );
            assert_eq!(
                provenance.convention(),
                HumidityConvention::DirectVaporPressure
            );
            assert_eq!(provenance.units(), "Pa");
            assert_eq!(
                provenance.source_identity(),
                "GFS sflux 2024063000 point 1230876"
            );
            assert_eq!(
                provenance.support(),
                format!("UTC hour ending {hour} prescribed right endpoint")
            );
            assert_eq!(
                provenance.conversion_method(),
                "External e=PS*q/(0.622+0.378*q)"
            );
            assert_eq!(
                provenance.conversion_reference(),
                "NOAA flux handbook PSD-311v3 specific humidity"
            );
        }
    }

    fn june_bare_half_hour() -> (
        DirectNativeGroundInitialColumn,
        NativeGroundRunRequest,
        snow_cover::SnowCoverClockIdentity,
    ) {
        use openwepp_hillslope_orchestrator::snow_cover::SnowCoverClockIdentity;
        let analysis = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261212-native-inputs-snow-composition-001/inputs/summer/20240630/column.grib2"
        )).unwrap();
        let inputs =
            prepare_rme_june_native_inputs(&analysis, include_bytes!("rme_june.txt")).unwrap();
        let column = inputs.model().direct_initial_column();
        let pre = &column.state;
        assert_eq!(pre.soil.len(), 10);
        assert_eq!(pre.litter.total_water.as_kg_m2(), 0.);
        assert_eq!(inputs.rain_receipts()[0].mass.as_kg_m2(), 0.);
        let mut bare = inputs.requests()[0].clone();
        assert_eq!(bare.interval.provider_id, column.provider_id);
        assert_eq!(bare.interval.area_id, column.area_id);
        // Local numeric cover identity for this fixture only. The first dry
        // half hour uses the unchanged piecewise-constant forcing.
        bare.duration_s = 1800.;
        bare.interval.provider_id = "provider:2".into();
        bare.interval.area_id = "tile:1".into();
        bare.boundary
            .provider_id
            .clone_from(&bare.interval.provider_id);
        bare.boundary.area_id.clone_from(&bare.interval.area_id);
        let clock = SnowCoverClockIdentity {
            tile: 1,
            provider: 2,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        (column, bare, clock)
    }

    #[test]
    fn rme_june_discrete_snow_deposition_preserves_the_bare_prefix() {
        use openwepp_hillslope_orchestrator::snow_cover::*;
        use openwepp_meteorology::precipitation_caloric::*;
        use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
        let (column, bare, clock) = june_bare_half_hour();
        let source = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "prescribed-endpoint".into(),
        };
        let mut control =
            NativeGroundConsumer::new(column.parameters.clone(), column.state.clone()).unwrap();
        let expected = control.consume(&bare).unwrap();
        let PrecipitationCaloricResult::Receipt(receipt) = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.125).unwrap(),
            air_temperature: TemperatureKelvin::try_new(268.15).unwrap(),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(321.376_634_853_943_24)
                .unwrap(),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "prescribed",
                "SC-PRECIPCALORIC frozen vector",
                source.receipt_id.clone(),
                "tile:1:provider:2:clock:0:end:1800:event:25:kg_m2_tile",
                "Pa",
            )
            .unwrap(),
        })
        .unwrap() else {
            panic!("positive solid receipt")
        };
        let donor_k = receipt.temperature().as_kelvin();
        let h = receipt.enthalpy().as_j_m2();
        assert!((donor_k - 267.186_496_078_340_6).abs() <= 1e-8);
        assert!((h - 0.125 * 2106. * (donor_k - 273.15)).abs() < 1e-6);
        for density in [150., 25.] {
            let mut ground =
                NativeGroundConsumer::new(column.parameters.clone(), column.state.clone()).unwrap();
            let zero = SnowMassKgM2::new(0.).unwrap();
            let mut cover = SnowCoverState::new(
                SnowFraction::new(0.).unwrap(),
                zero,
                zero,
                SnowCoverSiteIdentity {
                    tile: 1,
                    provider: 2,
                    sigma_topo_m: 25.,
                },
                clock.clone(),
                SnowCoverSourceRegime::SelectedNonlakeNonurban,
            )
            .unwrap();
            let mut request = Some(NativeGroundSnowDepositionRequest {
                event_id: 25,
                source: source.clone(),
                receipt: receipt.clone(),
                density_kg_m3: density,
                bare: bare.clone(),
            });
            let mut snow = None;
            let actual = ground
                .consume_snow_deposition(&mut cover, &mut snow, &mut request)
                .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(ground.state(), control.state());
            assert!(request.is_none());
            let fraction = 0.0125_f64.tanh();
            assert_eq!(cover.fraction().get(), fraction);
            assert_eq!(cover.next_clock().exact_start_seconds, 1800);
            let snow = snow.unwrap();
            assert_eq!(snow.receipt(), &receipt);
            assert_eq!(snow.source(), &source);
            assert_eq!(snow.event_id(), 25);
            let layer = snow.layer();
            assert_eq!(layer.mass_swe_m * 1000., 0.125);
            assert_eq!(layer.cold_content_j_m2, -h);
            assert!((layer.temperature_c * 2100. * 0.125 - h).abs() < 1e-6);
            assert_ne!(layer.temperature_c, donor_k - 273.15);
            let upper_mass = if density == 150. {
                0.125
            } else {
                0.25 * fraction * density
            };
            assert!((snow.upper_mass().as_kg_m2() - upper_mass).abs() < 1e-9);
            assert!((snow.upper_enthalpy().as_j_m2() - h * upper_mass / 0.125).abs() < 1e-6);
            if density == 150. {
                assert_eq!((snow.lower_mass(), snow.lower_enthalpy()), (None, None));
            } else {
                assert!(
                    (snow.lower_mass().unwrap().as_kg_m2() - (0.125 - upper_mass)).abs() < 1e-9
                );
                assert!(
                    (snow.lower_enthalpy().unwrap().as_j_m2() - h * (1. - upper_mass / 0.125))
                        .abs()
                        < 1e-6
                );
            }
            check_deposited_snow_contact(ground, cover, &snow, bare.clone());
        }
    }

    #[allow(clippy::too_many_lines)] // Trace every owner before and after the second clock.
    fn check_deposited_snow_contact(
        mut ground: NativeGroundConsumer,
        mut cover: snow_cover::SnowCoverState,
        snow: &NativeGroundDrySnow,
        mut bare: NativeGroundRunRequest,
    ) {
        bare.start_time_s = 1800.;
        bare.interval.interval_id = 26;
        let before = (ground.clone(), cover.clone());
        assert!(matches!(
            ground.consume(&bare),
            Err(NativeGroundError::Unsupported("occupied snow clock"))
        ));
        assert!(matches!(
            ground.serialize_checkpoint(),
            Err(NativeGroundError::Unsupported("occupied snow clock"))
        ));
        assert_eq!((ground.clone(), cover.clone()), before);
        let mut packet = Some(NativeGroundSnowContactRequest {
            event_id: 27,
            source: snow_cover::SnowReceiptIdentity {
                clock: cover.next_clock().clone(),
                receipt_id: "no-new-snow".into(),
            },
            layers: vec![snow.layer()],
            bare: bare.clone(),
        });
        // Custody excludes even a caller that supplies a contact packet while
        // omitting the deposited material/cover owner from the transaction.
        assert!(matches!(
            ground.consume_snow_contact(&mut cover, &mut packet),
            Err(NativeGroundError::Unsupported("occupied snow clock"))
        ));
        assert_eq!((&ground, &cover), (&before.0, &before.1));
        assert_eq!(packet.unwrap().layers, vec![snow.layer()]);

        // Revision 23 is a three-owner transaction: omitting either external
        // witness must fail before any resolved solver work is admitted.
        let mut interval = bare;
        interval.duration_s = 1800.;
        let request = NativeGroundResolvedRequest {
            event_id: 27,
            source: snow_cover::SnowReceiptIdentity {
                clock: cover.next_clock().clone(),
                receipt_id: "resolved-clock-one".into(),
            },
            interval,
        };
        let ground_before = ground.clone();
        let cover_before = cover.clone();
        let mut absent_snow = None;
        let mut absent_request = Some(request);
        assert!(matches!(
            ground.consume_resolved_snow(&mut cover, &mut absent_snow, &mut absent_request),
            Err(NativeGroundError::Invalid("resolved snow custody"))
        ));
        assert_eq!((&ground, &cover), (&ground_before, &cover_before));
        assert!(absent_request.is_some());
        let mut current = Some(snow.clone());
        let make_request = || NativeGroundResolvedRequest {
            event_id: 27,
            source: snow_cover::SnowReceiptIdentity {
                clock: cover_before.next_clock().clone(),
                receipt_id: "clock-1-no-snow".into(),
            },
            interval: absent_request.as_ref().unwrap().interval.clone(),
        };
        let mut next = Some(make_request());
        if snow.lower_mass().is_some() {
            assert!(ground
                .consume_resolved_snow(&mut cover, &mut current, &mut next)
                .is_err());
            assert!(next.is_some());
            assert_eq!(current.as_ref(), Some(snow));
            assert_eq!((ground, cover), (ground_before, cover_before));
            return;
        }
        for i in 0..8 {
            let mut wrong = make_request();
            let mut changed = cover_before.clone();
            match i {
                0 => wrong.event_id = 25,
                1 => wrong.interval.interval.interval_id = 0,
                2 => wrong.interval.forcing.rain_kg_m2_s = 1e-6,
                3 => wrong.interval.boundary.wind_m_s = wrong.interval.boundary.wind_m_s.next_up(),
                4 => wrong.source.clock.ordinal = 0,
                5 => wrong.interval.forcing.lw_down_w_m2 = 0.,
                6 => wrong.interval.start_time_s = 1801.,
                _ => {
                    use openwepp_hillslope_orchestrator::snow_cover::*;
                    changed = SnowCoverState::new(
                        cover_before.fraction(),
                        SnowMassKgM2::new(1.).unwrap(),
                        cover_before.prior_drainage(),
                        cover_before.site(),
                        cover_before.next_clock().clone(),
                        SnowCoverSourceRegime::SelectedNonlakeNonurban,
                    )
                    .unwrap();
                }
            }
            let snapshot = changed.clone();
            let mut rejected = Some(wrong);
            assert!(ground
                .consume_resolved_snow(&mut changed, &mut current, &mut rejected)
                .is_err());
            assert_eq!(changed, snapshot);
            assert_eq!(ground, ground_before);
            assert_eq!(current.as_ref(), Some(snow));
            assert!(rejected.is_some());
        }
        let report = ground
            .consume_resolved_snow(&mut cover, &mut current, &mut next)
            .unwrap();
        assert!(next.is_none());
        assert_eq!(cover.next_clock().exact_start_seconds, 3600);
        assert_eq!(cover.fraction(), cover_before.fraction());
        assert_eq!(cover.prior_drainage().get(), report.drainage.as_kg_m2());
        let post = current.as_ref().unwrap();
        assert_eq!(post.receipt(), snow.receipt());
        assert_eq!(post.upper_mass(), report.final_ice);
        assert_eq!(post.upper_enthalpy().as_j_m2(), 0.);
        assert!(report.warming_s > 0. && report.warming_s < 1800.);
        // Independent time-domain integration from the first half-hour.
        assert!((report.warming_s - 163.965_759_608_344_37).abs() < 1e-6);
        assert!((report.final_ice.as_kg_m2() - 0.083_045_650_113_114_13).abs() < 1e-9);
        let frost = report.frost.as_kg_m2();
        let cond = report.condensation.as_kg_m2();
        assert!(frost > 0. && cond > 0.);
        assert!(
            (cover.history().get() - cover_before.history().get().max(0.125) - frost - cond).abs()
                < 1e-9
        );
        assert!(
            (0.125 + frost - report.melted.as_kg_m2() - post.upper_mass().as_kg_m2()).abs() < 1e-9
        );
        let dm = ground.state().litter.total_water.as_kg_m2()
            - ground_before.state().litter.total_water.as_kg_m2();
        assert!(
            (dm - report.drainage.as_kg_m2() - report.litter_condensation.as_kg_m2()
                + report.litter_evaporation.as_kg_m2())
            .abs()
                < 1e-9
        );
        let heat = report.snow_sw.as_j_m2()
            + report.snow_lw.as_j_m2()
            + report.snow_sensible.as_j_m2()
            + report.snow_vapor.as_j_m2();
        assert!(
            (heat + report.litter_to_snow.as_j_m2() + snow.upper_enthalpy().as_j_m2()
                - 333_600. * report.drainage.as_kg_m2())
            .abs()
                < 1e-6
        );
        let mut dh = ground.state().litter.enthalpy.as_j_m2()
            - ground_before.state().litter.enthalpy.as_j_m2()
            - snow.upper_enthalpy().as_j_m2();
        for (a, b) in ground.state().soil.iter().zip(&ground_before.state().soil) {
            dh += a.enthalpy.as_j_m2() - b.enthalpy.as_j_m2();
            assert_eq!(a.total_water, b.total_water);
        }
        assert!(
            (dh - heat
                - report.litter_sw.as_j_m2()
                - report.litter_lw.as_j_m2()
                - report.litter_sensible.as_j_m2()
                - report.litter_vapor.as_j_m2())
            .abs()
                < 1e-6
        );
        let mut earlier = ground_before.clone();
        let mut earlier_cover = cover_before.clone();
        let mut swapped = current.clone();
        let mut mismatch = Some(make_request());
        assert!(earlier
            .consume_resolved_snow(&mut earlier_cover, &mut swapped, &mut mismatch)
            .is_err());
        assert_eq!(earlier, ground_before);
        assert_eq!(earlier_cover, cover_before);
        assert_eq!(swapped, current);
        assert!(mismatch.is_some());
        let snapshot = (ground.clone(), cover.clone(), current.clone());
        let mut replay = Some(make_request());
        assert!(ground
            .consume_resolved_snow(&mut cover, &mut current, &mut replay)
            .is_err());
        assert!(replay.is_some());
        assert!(ground.serialize_checkpoint().is_err());
        assert_eq!((ground, cover, current), snapshot);
    }

    #[test]
    fn rme_june_resolved_snow_collapses_at_the_next_forcing_boundary() {
        check_june_collapse(150., 268.15, 321.376_634_853_943_24, 857.570_340_038_796_6);
    }

    #[test]
    fn rme_june_resolved_snow_collapses_two_volume_arrival() {
        check_june_collapse(25., 273.15, 611.15, 872.436_235_201_155_5);
    }

    #[allow(clippy::too_many_lines)] // Exercise both live trajectories and the same rollback controls.
    fn check_june_collapse(density: f64, air: f64, pressure: f64, suspension: f64) {
        use openwepp_hillslope_orchestrator::snow_cover::*;
        use openwepp_meteorology::precipitation_caloric::*;
        use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
        let analysis = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261212-native-inputs-snow-composition-001/inputs/summer/20240630/column.grib2"
        ))
        .unwrap();
        let inputs =
            prepare_rme_june_native_inputs(&analysis, include_bytes!("rme_june.txt")).unwrap();
        let column = inputs.model().direct_initial_column();
        let mut first = inputs.requests()[0].clone();
        first.duration_s = 1800.;
        first.interval.provider_id = "provider:2".into();
        first.interval.area_id = "tile:1".into();
        first
            .boundary
            .provider_id
            .clone_from(&first.interval.provider_id);
        first.boundary.area_id.clone_from(&first.interval.area_id);
        let clock = SnowCoverClockIdentity {
            tile: 1,
            provider: 2,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        let source = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "prescribed-endpoint".into(),
        };
        let PrecipitationCaloricResult::Receipt(receipt) = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.125).unwrap(),
            air_temperature: TemperatureKelvin::try_new(air).unwrap(),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(pressure).unwrap(),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "prescribed",
                "SC-PRECIPCALORIC frozen vector",
                source.receipt_id.clone(),
                "tile:1:provider:2:clock:0:end:1800:event:25:kg_m2_tile",
                "Pa",
            )
            .unwrap(),
        })
        .unwrap() else {
            panic!("positive solid receipt")
        };
        let zero = SnowMassKgM2::new(0.).unwrap();
        let mut cover = SnowCoverState::new(
            SnowFraction::new(0.).unwrap(),
            zero,
            zero,
            SnowCoverSiteIdentity {
                tile: 1,
                provider: 2,
                sigma_topo_m: 25.,
            },
            clock,
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .unwrap();
        let mut ground =
            NativeGroundConsumer::new(column.parameters.clone(), column.state.clone()).unwrap();
        let mut snow = None;
        let mut deposit = Some(NativeGroundSnowDepositionRequest {
            event_id: 25,
            source: source.clone(),
            receipt,
            density_kg_m3: density,
            bare: first.clone(),
        });
        ground
            .consume_snow_deposition(&mut cover, &mut snow, &mut deposit)
            .unwrap();
        let original_snow = snow.clone();
        let original_cover = cover.clone();
        let mut resolved = first.clone();
        resolved.start_time_s = 1800.;
        resolved.interval.interval_id = 26;
        let mut continuation = Some(NativeGroundResolvedRequest {
            event_id: 27,
            source: SnowReceiptIdentity {
                clock: cover.next_clock().clone(),
                receipt_id: "clock-1-no-snow".into(),
            },
            interval: resolved,
        });
        let first_report = ground
            .consume_resolved_snow(&mut cover, &mut snow, &mut continuation)
            .unwrap();
        if density == 25. {
            let remap = first_report.remap.as_ref().unwrap();
            assert!((remap.elapsed_s - 1_369.332_536_271_559_5).abs() < 1e-6);
            assert_eq!(remap.lower_mass.as_kg_m2(), cover.fraction().get());
            assert_eq!(remap.upper_mass.as_kg_m2(), 6.25 * cover.fraction().get());
            assert_eq!(first_report.warming_s, 0.);
            assert!((remap.heat.as_j_m2() - 333_600. * remap.drainage.as_kg_m2()).abs() <= 1e-6);
            let survivor = snow.as_ref().unwrap();
            assert_eq!(survivor.lower_mass(), None);
            assert_eq!(survivor.layer().density_kg_m3, density);
            assert_eq!(survivor.upper_mass(), first_report.final_ice);
        } else {
            assert!(first_report.remap.is_none());
        }

        let mut second = inputs.requests()[1].clone();
        second.duration_s = 1800.;
        second.interval.interval_id = 28;
        second.interval.provider_id = "provider:2".into();
        second.interval.area_id = "tile:1".into();
        second
            .boundary
            .provider_id
            .clone_from(&second.interval.provider_id);
        second.boundary.area_id.clone_from(&second.interval.area_id);
        let collapse_clock = cover.next_clock().clone();
        let make_collapse = || NativeGroundResolvedRequest {
            event_id: 29,
            source: SnowReceiptIdentity {
                clock: collapse_clock.clone(),
                receipt_id: "clock-2-no-snow".into(),
            },
            interval: second.clone(),
        };
        let snapshot = (ground.clone(), cover.clone(), snow.clone());
        for (mut wrong_cover, mut wrong_snow) in [
            (original_cover, snow.clone()),
            (cover.clone(), original_snow),
            (cover.clone(), None),
        ] {
            let old = (wrong_cover.clone(), wrong_snow.clone());
            let mut pending = Some(make_collapse());
            assert!(ground
                .consume_resolved_collapse(&mut wrong_cover, &mut wrong_snow, &mut pending)
                .is_err());
            assert_eq!(ground, snapshot.0);
            assert_eq!((wrong_cover, wrong_snow), old);
            assert!(pending.is_some());
        }
        for case in 0..6 {
            let mut rejected = make_collapse();
            match case {
                0 => rejected.interval.start_time_s = 3601.,
                1 => rejected.interval.forcing.lw_down_w_m2 = 0.,
                2 => rejected.source.clock.ordinal = 1,
                3 => rejected.event_id = 27,
                4 => rejected.interval.interval.interval_id = 26,
                _ => {
                    rejected.interval.boundary.wind_m_s =
                        rejected.interval.boundary.wind_m_s.next_up();
                }
            }
            let mut pending = Some(rejected);
            assert!(ground
                .consume_resolved_collapse(&mut cover, &mut snow, &mut pending)
                .is_err());
            assert_eq!(
                (&ground, &cover, &snow),
                (&snapshot.0, &snapshot.1, &snapshot.2)
            );
            assert!(pending.is_some());
        }
        let mut collapse = Some(make_collapse());
        let report = ground
            .consume_resolved_collapse(&mut cover, &mut snow, &mut collapse)
            .unwrap();
        assert!(collapse.is_none());
        assert!(snow.is_none());
        assert_eq!(cover.fraction().get(), 0.);
        assert_eq!(cover.next_clock().exact_start_seconds, 5400);
        assert!((report.elapsed_s - suspension).abs() < 1e-6);
        assert_eq!(
            cover.prior_drainage().get(),
            report.prefix.drainage.as_kg_m2()
        );
        assert_eq!(cover.history().get(), 0.);
        assert_eq!(report.terminal_mass, report.prefix.final_ice);
        assert_eq!(report.before_contact.soil, report.intermediate.soil);
        assert!(
            (report.intermediate.litter.total_water.as_kg_m2()
                - report.before_contact.litter.total_water.as_kg_m2()
                - report.fraction)
                .abs()
                <= 1e-9
        );
        assert_eq!(report.terminal_mass.as_kg_m2(), report.fraction);
        assert_eq!(
            report.intermediate.litter.enthalpy,
            report.before_contact.litter.enthalpy
        );
        assert_eq!(ground.state(), &report.bare.poststate);
        let final_snapshot = (ground.clone(), cover.clone(), snow.clone());
        let mut replay = Some(make_collapse());
        assert!(ground
            .consume_resolved_collapse(&mut cover, &mut snow, &mut replay)
            .is_err());
        assert_eq!(
            (&ground, &cover, &snow),
            (&final_snapshot.0, &final_snapshot.1, &final_snapshot.2)
        );
        assert!(replay.is_some());
    }

    #[test]
    #[allow(clippy::too_many_lines, clippy::unreadable_literal)] // Unrounded independent time integration and whole-column reconstruction.
    fn snow_melt_june_event_and_rollback() {
        use openwepp_hillslope_orchestrator::snow_cover::*;
        use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};
        let (column, bare, clock) = june_bare_half_hour();
        let mut pre = column.state;
        pre.litter.temperature = TemperatureKelvin::try_new(273.15).unwrap();
        pre.litter.enthalpy = AreaEnergy::try_new(0.).unwrap();
        let cover = SnowCoverState::new(
            SnowFraction::new(0.4).unwrap(),
            SnowMassKgM2::new(0.05).unwrap(),
            SnowMassKgM2::new(0.).unwrap(),
            SnowCoverSiteIdentity {
                tile: 1,
                provider: 2,
                sigma_topo_m: 25.,
            },
            clock.clone(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .unwrap();
        let packet = |ice| NativeGroundSnowMeltRequest {
            event_id: 25,
            source: SnowReceiptIdentity {
                clock: clock.clone(),
                receipt_id: "manufactured-unresolved".into(),
            },
            ice: AreaMass::try_new(ice).unwrap(),
            bare: bare.clone(),
        };
        let initial = NativeGroundConsumer::new(column.parameters.clone(), pre.clone()).unwrap();
        for (ice, time, soil) in [
            (
                0.001,
                0.1561862192170969,
                [
                    -11.96957361165545,
                    -24.244761338499103,
                    24.244853083714588,
                    -2.274136694369003,
                    0.36996185456356495,
                    1.904285947297772,
                    -1.7675074049257706,
                    -1.9870270522793168,
                    3.7545329636468603,
                    6.984993962387892e-06,
                ],
            ),
            (
                0.000321,
                0.05013271654027977,
                [
                    -3.841946705439401,
                    -7.782227048668834,
                    7.782236501580265,
                    -0.7299804071649821,
                    0.11875174684763783,
                    0.6112401076785838,
                    -0.5673361731572746,
                    -0.6377997405478868,
                    1.2051357598248427,
                    7.196551006678704e-07,
                ],
            ),
            (
                1e-06,
                0.00015617215227684326,
                [
                    -0.011968257564405586,
                    -0.024243190209306934,
                    0.024243190301043546,
                    -0.002274055989654776,
                    0.0003699342144239226,
                    0.0019041218863200923,
                    -0.0017673524453865734,
                    -0.0019868617684021435,
                    0.0037542142122955016,
                    6.983672391993153e-12,
                ],
            ),
        ] {
            let mut ground = initial.clone();
            let mut current = cover.clone();
            let mut request = Some(packet(ice));
            let result = ground
                .consume_snow_melt(&mut current, &mut request)
                .unwrap();
            eprintln!(
                "ice={ice} event={} accepted={} rejected={}",
                result.event_time_s, result.accepted_pairs, result.rejected_pairs
            );
            assert!((result.event_time_s - time).abs() < 1e-6);
            assert!(request.is_none());
            assert_eq!(current.next_clock().exact_start_seconds, 1800);
            assert_eq!(current.fraction().get(), 0.);
            assert_eq!(current.prior_drainage().get(), ice);
            let mid = &result.intermediate;
            let r = &result.receipt;
            assert_eq!(mid.soil.len(), 10);
            assert_eq!(r.soil_faces.len(), 10);
            assert_eq!(r.melt_mass.as_kg_m2(), ice);
            let cond = 4.396509895443074e-5 * result.event_time_s;
            assert!((cond - r.condensation.as_kg_m2()).abs() < 1e-9);
            assert!((mid.litter.liquid.as_kg_m2() - ice - cond).abs() < 1e-9);
            assert!(
                (r.internal_litter_to_snow.as_j_m2()
                    + r.snow_shortwave.as_j_m2()
                    + r.snow_longwave.as_j_m2()
                    - 333600. * ice)
                    .abs()
                    < 1e-6
            );
            let post = ground.state();
            let mut dh = post.litter.enthalpy.as_j_m2();
            let mut dm = post.litter.total_water.as_kg_m2() - ice - cond;
            for (i, expected) in soil.into_iter().enumerate() {
                let initial_heat = pre.soil[i].enthalpy.as_j_m2();
                let observed = mid.soil[i].enthalpy.as_j_m2() - initial_heat;
                assert!(
                    (observed - expected).abs() < 1e-6,
                    "layer {i} observed {observed} expected {expected}"
                );
                dh += post.soil[i].enthalpy.as_j_m2() - initial_heat;
                dm += post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2();
            }
            let external = r.external_shortwave.as_j_m2()
                + r.external_longwave.as_j_m2()
                + (1562.2975662033296 + 126.71332849247877) * result.event_time_s;
            let rest = &result.bare.receipt;
            let l = &rest.ledger;
            assert!(
                (dh - external - 333.7248 * (1800. - result.event_time_s) - rest.q_lw
                    + rest.sensible
                    - l.vapor_energy_in
                    + l.vapor_energy_out
                    + l.drain_energy_out)
                    .abs()
                    < 1e-6
            );
            assert!(
                (dm - l.liquid_in - l.ice_in + l.liquid_out + l.ice_out + l.drain_mass_out).abs()
                    < 1e-9
            );
            let snapshot = (ground.clone(), current.clone());
            let mut replay = Some(packet(ice));
            assert!(ground.consume_snow_melt(&mut current, &mut replay).is_err());
            assert!(replay.is_some());
            assert_eq!((ground, current), snapshot);
        }
        // The bare profile cannot advance a representable proposal after melt.
        let constrained = NativeGroundConsumer::new_with_profile(
            column.parameters.clone(),
            pre.clone(),
            NativeGroundNumericalProfile {
                proposal_cap_s: 1e-12,
                ..NativeGroundNumericalProfile::practical()
            },
        )
        .unwrap();
        let mut ground = constrained.clone();
        let mut current = cover.clone();
        let mut request = Some(packet(1e-6));
        assert_eq!(
            ground
                .consume_snow_melt(&mut current, &mut request)
                .unwrap_err(),
            NativeGroundError::Numerical("nonadvancing support")
        );
        assert!(request.is_some());
        assert_eq!((&ground, &current), (&constrained, &cover));
        for case in 0..2 {
            let mut params = column.parameters.clone();
            if case == 0 {
                params.soil_dry_k_w_m_k[0] = params.soil_dry_k_w_m_k[0].next_up();
            }
            let mut altered = pre.clone();
            if case == 1 {
                altered.soil[0].enthalpy =
                    AreaEnergy::try_new(altered.soil[0].enthalpy.as_j_m2().next_up()).unwrap();
            }
            let mut owner = NativeGroundConsumer::new(params, altered).unwrap();
            let before = owner.clone();
            let mut request = Some(packet(1e-6));
            assert!(matches!(
                owner.consume_snow_melt(&mut current, &mut request),
                Err(NativeGroundError::Invalid("snow melt June column"))
            ));
            assert_eq!((&owner, &current), (&before, &cover));
            assert!(request.is_some());
        }
        for case in 0..13 {
            let mut ground = initial.clone();
            let mut current = cover.clone();
            let mut input = packet(0.001);
            match case {
                0 => input.ice = AreaMass::try_new(0.).unwrap(),
                1 => input.ice = AreaMass::try_new(0.001_f64.next_up()).unwrap(),
                2 => input.ice = AreaMass::try_new(1e-15).unwrap(),
                3 => input.bare.forcing.lw_down_w_m2 = 369.2_f64.next_up(),
                4 => input.bare.forcing.specific_humidity_kg_kg = 0.,
                5 => input.source.clock.ordinal = 1,
                6 => input.bare.boundary.area_id = "tile:3".into(),
                7 => input.bare.boundary.wind_m_s = input.bare.boundary.wind_m_s.next_up(),
                8 => input.bare.boundary.pressure_pa = input.bare.boundary.pressure_pa.next_up(),
                9 => input.bare.boundary.ground_roughness_m = 0.02,
                10 => {
                    input.bare.forcing.boundary_temperature =
                        TemperatureKelvin::try_new(299.).unwrap();
                }
                11 => input.bare.boundary.canopy_provider_id = Some("foreign".into()),
                _ => input.event_id = input.bare.interval.interval_id,
            }
            let mut request = Some(input);
            assert!(ground
                .consume_snow_melt(&mut current, &mut request)
                .is_err());
            assert!(request.is_some());
            assert_eq!((&ground, &current), (&initial, &cover));
        }
    }

    // The snow is manufactured. The June job remains unchanged and snow-free.
    #[test]
    #[allow(clippy::too_many_lines)] // Independent whole-column balances use the same real forcing and seed.
    fn rme_june_dry_contact_conserves_the_ten_layer_column() {
        use openwepp_hillslope_orchestrator::snow_cover::*;
        let (column, bare, clock) = june_bare_half_hour();
        let pre = &column.state;
        let mut reference = None;
        for (fraction, drainage) in [(0.4, 0.), (0.001, 0.01)] {
            let mut cover = SnowCoverState::new(
                SnowFraction::new(fraction).unwrap(),
                SnowMassKgM2::new(0.05).unwrap(),
                SnowMassKgM2::new(drainage).unwrap(),
                SnowCoverSiteIdentity {
                    tile: 1,
                    provider: 2,
                    sigma_topo_m: 25.,
                },
                clock.clone(),
                SnowCoverSourceRegime::SelectedNonlakeNonurban,
            )
            .unwrap();
            let mut packet = Some(NativeGroundSnowContactRequest {
                event_id: 25,
                source: SnowReceiptIdentity {
                    clock: clock.clone(),
                    receipt_id: "manufactured-two-layer-contact".into(),
                },
                layers: vec![
                    DirectSnowLayerState::new(0.000_02, 0.000_2, 100., 0.)
                        .with_stage3_thermal_liquid_state(-2., 0., 84., 0.),
                    DirectSnowLayerState::new(0.000_03, 0.000_2, 150., 0.)
                        .with_stage3_thermal_liquid_state(-4., 0., 252.000_000_000_000_03, 0.),
                ],
                bare: bare.clone(),
            });
            let mut ground =
                NativeGroundConsumer::new(column.parameters.clone(), pre.clone()).unwrap();
            let result = ground
                .consume_snow_contact(&mut cover, &mut packet)
                .unwrap();
            assert!(packet.is_none());
            assert_eq!(cover.next_clock().exact_start_seconds, 1800);
            assert_eq!(cover.fraction().get(), 0.);
            assert!((result.terminal_enthalpy.as_j_m2() - 16_680.).abs() < 1e-6);
            assert!((result.snow_enthalpy.as_j_m2() + 336.).abs() < 1e-6);
            assert!((result.paired_internal_heat.as_j_m2() - 17_016.).abs() < 1e-6);
            let heat = 2600.1 * (307. - 273.15) - 336.;
            let mid = &result.intermediate_litter;
            assert!((mid.enthalpy.as_j_m2() - heat).abs() < 1e-6);
            assert!((mid.liquid.as_kg_m2() - 0.05).abs() < 1e-9);
            assert!(
                ((mid.temperature.as_kelvin() - 273.15) * (2600.1 + 4218. * 0.05) + 16_680. - heat)
                    .abs()
                    < 1e-6
            );
            let post = ground.state();
            if let Some(ref expected) = reference {
                assert_eq!(expected, post);
            } else {
                reference = Some(post.clone());
            }
            assert_eq!(post.soil.len(), 10);
            let mut dh = post.litter.enthalpy.as_j_m2() - heat;
            let mut dm = post.litter.total_water.as_kg_m2() - 0.05;
            for (before, after) in pre.soil.iter().zip(&post.soil) {
                dh += after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2();
                dm += after.total_water.as_kg_m2() - before.total_water.as_kg_m2();
            }
            let r = &result.remainder.receipt;
            let l = &r.ledger;
            let f = &bare.forcing;
            let absorbed = 1800.
                * (0.90 * (f.sw_direct_vis_w_m2 + f.sw_diffuse_vis_w_m2)
                    + 0.82 * (f.sw_direct_nir_w_m2 + f.sw_diffuse_nir_w_m2));
            assert!(
                (dh - absorbed - r.q_lw + r.sensible - l.vapor_energy_in
                    + l.vapor_energy_out
                    + l.drain_energy_out)
                    .abs()
                    < 1e-6
            );
            assert!(
                (dm - l.liquid_in - l.ice_in + l.liquid_out + l.ice_out + l.drain_mass_out).abs()
                    < 1e-9
            );
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Retains all paired-input and Direct guard controls together.
    fn rme_june_runner_inputs_reach_guard_atomically() {
        let analysis = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261212-native-inputs-snow-composition-001/inputs/summer/20240630/column.grib2"
        ))
        .unwrap();
        let forcing = include_bytes!("rme_june.txt");
        let mut bad_analysis = analysis.clone();
        bad_analysis[0] ^= 1;
        assert!(matches!(
            prepare_rme_june_native_inputs(&bad_analysis, forcing),
            Err(RmeJuneInputError::AnalysisDigest)
        ));
        let mut bad_forcing = forcing.to_vec();
        bad_forcing[0] ^= 1;
        assert!(matches!(
            prepare_rme_june_native_inputs(&analysis, &bad_forcing),
            Err(RmeJuneInputError::ForcingDigest)
        ));
        assert!(matches!(
            prepare_rme_june_native_inputs(&analysis, &forcing[..forcing.len() - 1]),
            Err(RmeJuneInputError::ForcingDigest)
        ));
        let mut reordered = forcing.to_vec();
        let first_end = reordered.iter().position(|&b| b == b'\n').unwrap();
        let second_end = reordered[first_end + 1..]
            .iter()
            .position(|&b| b == b'\n')
            .unwrap()
            + first_end
            + 1;
        reordered[..=second_end].rotate_left(first_end + 1);
        assert!(matches!(
            prepare_rme_june_native_inputs(&analysis, &reordered),
            Err(RmeJuneInputError::ForcingDigest)
        ));

        let native = prepare_rme_june_native_inputs(&analysis, forcing).unwrap();
        assert_eq!(
            native.analysis_sha256(),
            "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1"
        );
        assert_eq!(
            native.forcing_sha256(),
            "780b2ab912b1c76eb578e7aa8406dab5167a6b069164cdc21d30b5c5df13cc0c"
        );
        assert!(native
            .requests()
            .iter()
            .all(|request| request.forcing.rain_kg_m2_s == 0.));
        check_receipts(&native);
        let model = native.model();
        let column = model.direct_initial_column();
        let hours = native.requests().clone();

        let source_id = column.source_id.clone();
        let tile_id = column.tile_id.clone();
        let provider_id = hours[0].interval.provider_id.clone();
        let area_id = hours[0].interval.area_id.clone();
        let identity = DirectNativeGroundDayIdentity {
            source_id: source_id.clone(),
            provider_id: provider_id.clone(),
            area_id: area_id.clone(),
            tile_id: tile_id.clone(),
            day_index: 0,
            start: ElapsedTimeSeconds::try_new(0.).unwrap(),
            end: ElapsedTimeSeconds::try_new(86400.).unwrap(),
        };

        let layers = model.direct_subsurface_layers();
        let wb = DirectProductionInfiltrationAuthority {
            effective_conductivity_m_s: None,
            ksatadj_policy: None,
            matric_potential_m: None,
            depression_storage_capacity_m: 0.,
        }
        .inputs(0, &layers, vec![], [0.; 24], None)
        .unwrap()
        .producer_inputs
        .unwrap();
        assert_eq!(wb.effective_conductivity_m_s, layers[0].conductivity_m_s);
        assert_eq!(wb.matric_potential_m, layers[0].field_capacity_m);
        assert_eq!(
            wb.storage_capacity_m,
            layers
                .iter()
                .take(2)
                .map(|l| l.upper_limit_m - l.theta_m)
                .sum::<f64>()
        );
        let eu_m = pt(&hours);
        let (frame, mut day) = unit_plot(column, &layers);
        let rain_receipts = native.rain_receipts().clone();
        for (hour, receipt) in rain_receipts.iter().enumerate() {
            assert_eq!(
                receipt.mass.as_kg_m2(),
                match hour + 1 {
                    15 => 0.04752,
                    16 => 0.049_248,
                    _ => 0.,
                }
            );
        }
        assert!(
            (rain_receipts
                .iter()
                .map(|r| r.enthalpy.as_j_m2())
                .sum::<f64>()
                - 36_446.302_082_451_52)
                .abs()
                < 1e-6
        );
        day.native_ground_day_input = Some(Box::new(DirectNativeGroundHourlyDayInput {
            identity: identity.clone(),
            source_id,
            provider_id,
            area_id,
            requests: hours,
            rain_receipts,
            wb14: DirectNativeGroundWb14Witness {
                identity: identity.clone(),
                tile_id,
                receiver_lineage: "RME-unadjusted".into(),
                effective_conductivity: LinearRateMetersPerSecond::try_new(
                    wb.effective_conductivity_m_s,
                )
                .unwrap(),
                matric_potential: depth(wb.matric_potential_m),
                storage_capacity: depth(wb.storage_capacity_m),
                depression_storage_capacity: depth(wb.depression_storage_capacity_m),
            },
            root_demand: DirectNativeGroundRootDemandWitness {
                identity,
                source_lineage: "RME-sampled-PT-assumed-no-crop".into(),
                root_depth_m: depth(0.),
                lai: FiniteDimensionless::try_new(0.).unwrap(),
                management_pltol: None,
                demand: DirectNativeGroundDemandWitness::Pt { eu_m },
            },
        }));
        let meta = DirectPublicationRunMetadata {
            run_name: "RME".into(),
            runtime_selection: "ProductionDirect".into(),
            output_policy: "no legacy output".into(),
        };
        check_stream(frame, &day, &meta);
    }
    fn check_stream(
        mut frame: DirectRunFrame,
        day: &DirectPublicationDayInput,
        meta: &DirectPublicationRunMetadata,
    ) {
        let before = frame.clone();
        for mode in ["crossed", "duplicate", "late", "joined"] {
            let mut trial = day.clone();
            let packet = trial.native_ground_day_input.as_mut().unwrap();
            match mode {
                "crossed" => {
                    let may = produce_rme_modeled_native_initial_column()
                        .unwrap()
                        .direct_initial_column();
                    packet.source_id = may.source_id;
                    packet.identity.source_id.clone_from(&packet.source_id);
                    packet.root_demand.identity.clone_from(&packet.identity);
                    packet.wb14.identity.clone_from(&packet.identity);
                }
                "duplicate" => {
                    packet.requests[14].forcing.rain_kg_m2_s =
                        packet.rain_receipts[14].mass.as_kg_m2() / 3600.;
                }
                "late" => packet.requests[23].forcing.specific_humidity_kg_kg = -1.,
                "joined" => {}
                _ => unreachable!(),
            }
            let res = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
                .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                    &mut frame,
                    meta.clone(),
                    |_, _, _| Ok(trial.clone()),
                    |_, _| panic!("unexpected legacy output"),
                    |_, _, _| panic!("unexpected commit"),
                );
            println!("Direct {mode} result {res:?}");
            assert_eq!(before, frame);
            match mode {
                "crossed" => assert!(matches!(
                    res,
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_ground_day_input.immutable_binding"
                    })
                )),
                "joined" => assert!(matches!(
                    res,
                    Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                        source: "native daily publication record"
                    })
                )),
                "duplicate" => assert!(
                    matches!(res,Err(DirectRuntimeError::DirectDayExecutionFailure{detail,..}) if detail.contains("rain without receiver"))
                ),
                "late" => assert!(matches!(
                    res,
                    Err(DirectRuntimeError::DirectDayExecutionFailure { detail, .. }) if detail.contains("NG-E-001 pretrial forcing domain")
                )),
                _ => unreachable!(),
            }
        }
    }
}
