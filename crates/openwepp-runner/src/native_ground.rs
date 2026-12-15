//! Compatibility reexports for the SC-NATIVEGROUND-001 transaction owner.

pub use openwepp_hillslope_orchestrator::{
    NativeGroundCapacityContact, NativeGroundCapacityState, NativeGroundConsumer,
    NativeGroundIdentity, NativeGroundLiquidCaloricModel, NativeGroundLiquidTransfer,
    NativeGroundMaterialClosure, NativeGroundMaterialEvent, NativeGroundMaterialEventReport,
    NativeGroundMaterialLayerReport, NativeGroundMaterialTransferReceipt, NativeGroundRunReport,
    NativeGroundRunRequest,
};

#[cfg(test)]
use openwepp_hillslope_orchestrator::{
    NativeGroundBoundary, NativeGroundError, NativeGroundForcing, NativeGroundInterval,
    NativeGroundNumericalProfile, NativeGroundParameters, NativeGroundState,
};

#[cfg(test)]
#[allow(clippy::float_cmp)] // Exact packet/cursor identities are contract vectors.
mod tests {
    use super::*;
    use openwepp_hillslope_orchestrator::{NativeGroundSeed, project_native_ground_seed};
    use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};

    fn parameters() -> NativeGroundParameters {
        NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1500.0,
            soil_depth_m: vec![0.1],
            soil_porosity: vec![0.45],
            soil_solid_heat_capacity_j_m3_k: vec![2.0e6],
            soil_suction_m: vec![0.2],
            soil_b: vec![4.0],
            soil_solid_k_w_m_k: vec![2.5],
            soil_dry_k_w_m_k: vec![0.2],
        }
    }
    fn state() -> NativeGroundState {
        project_native_ground_seed(
            &parameters(),
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(0.0).expect("energy"),
                litter_raw_liquid: AreaMass::try_new(0.0).expect("mass"),
                litter_raw_ice: AreaMass::try_new(0.0).expect("mass"),
                soil_total_water: vec![AreaMass::try_new(0.0).expect("mass")],
                soil_enthalpy: vec![AreaEnergy::try_new(0.0).expect("energy")],
            },
        )
        .expect("canonical seed")
    }
    fn request(id: u64, start_time_s: f64) -> NativeGroundRunRequest {
        NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: id,
                provider_id: "provider-a".into(),
                area_id: "area-a".into(),
            },
            start_time_s,
            duration_s: 1.0,
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
                specific_humidity_kg_kg: 0.0,
                sw_direct_vis_w_m2: 0.0,
                sw_diffuse_vis_w_m2: 0.0,
                sw_direct_nir_w_m2: 0.0,
                sw_diffuse_nir_w_m2: 0.0,
                lw_down_w_m2: 500.0,
                rain_kg_m2_s: 0.0,
                ground_snow_kg_m2: 0.0,
                terminal_packet: false,
            },
            boundary: NativeGroundBoundary {
                provider_id: "provider-a".into(),
                area_id: "area-a".into(),
                pai: 0.0,
                canopy_provider_id: None,
                pressure_pa: 101_325.0,
                wind_m_s: 2.0,
                reference_height_m: 2.0,
                displacement_m: 0.0,
                momentum_roughness_m: 0.1,
                ground_roughness_m: 0.01,
                vis_albedo: 0.2,
                nir_albedo: 0.2,
                emissivity: 0.96,
                neutral: true,
            },
            trace: false,
        }
    }

    fn material_event(
        event_id: u64,
        time_s: f64,
        transfers: Vec<NativeGroundLiquidTransfer>,
    ) -> NativeGroundMaterialEvent {
        NativeGroundMaterialEvent {
            event_id,
            provider_id: "provider-a".into(),
            area_id: "area-a".into(),
            time_s,
            transfers,
        }
    }

    fn ingress(layer: usize, mass_kg_m2: f64, donor_k: f64) -> NativeGroundLiquidTransfer {
        let mass = AreaMass::try_new(mass_kg_m2).expect("mass");
        let donor_temperature = TemperatureKelvin::try_new(donor_k).expect("temperature");
        NativeGroundLiquidTransfer::ExternalIngress {
            donor_lineage: "external-liquid-source".into(),
            receiver_layer: layer,
            mass,
            enthalpy: AreaEnergy::try_new(mass_kg_m2 * (333_600.0 + 4218.0 * (donor_k - 273.15)))
                .expect("enthalpy"),
            donor_temperature,
            caloric_model: NativeGroundLiquidCaloricModel::V1,
        }
    }

    fn two_layer_consumer() -> NativeGroundConsumer {
        use openwepp_hillslope_orchestrator::{
            NativeGroundMassTemperatureSeed, project_native_ground_mass_temperature_seed,
        };
        let mut params = parameters();
        params.soil_depth_m = vec![0.1, 0.2];
        params.soil_porosity = vec![0.45; 2];
        params.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 2];
        params.soil_suction_m = vec![0.2; 2];
        params.soil_b = vec![4.0; 2];
        params.soil_solid_k_w_m_k = vec![2.5; 2];
        params.soil_dry_k_w_m_k = vec![0.2; 2];
        let seed = project_native_ground_mass_temperature_seed(
            &params,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("mass"),
                litter_temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
                litter_liquid_fraction_at_freezing: Some(0.0),
                soil_total_water: vec![
                    AreaMass::try_new(20.0).expect("mass"),
                    AreaMass::try_new(40.0).expect("mass"),
                ],
                soil_temperature: vec![
                    TemperatureKelvin::try_new(280.0).expect("temperature"),
                    TemperatureKelvin::try_new(265.0).expect("temperature"),
                ],
            },
        )
        .expect("seed");
        NativeGroundConsumer::new(params, seed).expect("consumer")
    }

    fn frozen_consumer() -> NativeGroundConsumer {
        use openwepp_hillslope_orchestrator::{
            NativeGroundMassTemperatureSeed, project_native_ground_mass_temperature_seed,
        };
        let params = parameters();
        let seed = project_native_ground_mass_temperature_seed(
            &params,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("mass"),
                litter_temperature: TemperatureKelvin::try_new(250.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![AreaMass::try_new(40.0).expect("mass")],
                soil_temperature: vec![TemperatureKelvin::try_new(250.0).expect("temperature")],
            },
        )
        .expect("frozen seed");
        NativeGroundConsumer::new(params, seed).expect("frozen consumer")
    }
    #[test]
    fn constructor_rejects_invalid_caloric_seed() {
        let mut invalid = state();
        invalid.litter.enthalpy = AreaEnergy::try_new(1.0).expect("energy");
        assert!(matches!(
            NativeGroundConsumer::new(parameters(), invalid),
            Err(NativeGroundError::Invalid(_))
        ));
    }

    #[test]
    fn profile_constructor_rejects_looser_than_practical_admission() {
        let mut loose = NativeGroundNumericalProfile::practical();
        loose.mass_abs *= 2.0;
        assert!(matches!(
            NativeGroundConsumer::new_with_profile(parameters(), state(), loose),
            Err(NativeGroundError::Invalid(_))
        ));
    }
    #[test]
    fn committed_state_persists_across_contiguous_requests() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        let first = consumer.consume(&request(1, 10.0)).expect("first");
        let mut second_request = request(2, 11.0);
        second_request.trace = true;
        let second = consumer.consume(&second_request).expect("second");
        assert_eq!(consumer.state(), &second.poststate);
        assert_eq!(consumer.last_identity().expect("identity").interval_id, 2);
        assert_ne!(first.poststate, state());
        assert_eq!(second.trace.first().expect("trace").pre, first.poststate);
    }
    #[test]
    fn replay_gap_and_provider_changes_are_rejected_without_mutation() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        consumer.consume(&request(1, 0.0)).expect("first");
        let before = consumer.state().clone();
        assert!(matches!(
            consumer.consume(&request(1, 1.0)),
            Err(NativeGroundError::Invalid(_))
        ));
        assert_eq!(consumer.state(), &before);
        assert!(matches!(
            consumer.consume(&request(2, 3.0)),
            Err(NativeGroundError::Invalid(_))
        ));
        let mut changed_provider = request(2, 1.0);
        changed_provider.interval.provider_id = "provider-b".into();
        changed_provider.boundary.provider_id = "provider-b".into();
        assert!(matches!(
            consumer.consume(&changed_provider),
            Err(NativeGroundError::Invalid(_))
        ));
        assert_eq!(consumer.state(), &before);
    }
    #[test]
    fn batch_failure_rolls_back_state_identity_and_replay_history() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        let before = consumer.state().clone();
        let mut first = request(1, 0.0);
        first.trace = true;
        let mut bad = request(2, 1.0);
        bad.forcing.terminal_packet = true;
        assert!(consumer.consume_batch(&[first, bad]).is_err());
        assert_eq!(consumer.state(), &before);
        assert!(consumer.last_identity().is_none());
        let mut reset_provider = request(1, 0.0);
        reset_provider.interval.provider_id = "provider-b".into();
        reset_provider.boundary.provider_id = "provider-b".into();
        reset_provider.trace = true;
        let report = consumer
            .consume(&reset_provider)
            .expect("history rolled back");
        assert!(!report.trace.is_empty());
        assert_eq!(report.trace.first().expect("trace").pre, before);
    }
    fn negative_fixture() -> (
        NativeGroundParameters,
        NativeGroundState,
        NativeGroundRunRequest,
    ) {
        use openwepp_hillslope_orchestrator::{
            NativeGroundMassTemperatureSeed, project_native_ground_mass_temperature_seed,
        };
        let mut params = parameters();
        params.soil_depth_m = vec![0.1, 0.2, 0.4];
        params.soil_porosity = vec![0.45; 3];
        params.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 3];
        params.soil_suction_m = vec![0.2; 3];
        params.soil_b = vec![4.0; 3];
        params.soil_solid_k_w_m_k = vec![2.5; 3];
        params.soil_dry_k_w_m_k = vec![0.2; 3];
        let seed = project_native_ground_mass_temperature_seed(
            &params,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("mass"),
                litter_temperature: TemperatureKelvin::try_new(283.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: [20.0, 40.0, 80.0]
                    .into_iter()
                    .map(|mass| AreaMass::try_new(mass).expect("mass"))
                    .collect(),
                soil_temperature: vec![TemperatureKelvin::try_new(283.0).expect("temperature"); 3],
            },
        )
        .expect("canonical seed");
        let mut first = request(1, 0.0);
        first.trace = true;
        first.forcing.boundary_temperature =
            TemperatureKelvin::try_new(281.152_240_934_977_44).expect("temperature");
        first.forcing.specific_humidity_kg_kg = 0.003;
        first.forcing.lw_down_w_m2 = 354.305_532_816_672_1;
        (params, seed, first)
    }

    #[test]
    fn negative_matrix_atomic_batches_discard_state_lineage_and_traces() {
        for (case, expected) in [
            ("terminal", "NG-E-003"),
            ("snow", "NG-E-003"),
            ("rain", "NG-E-003"),
            ("missing_canopy", "NG-E-003"),
            ("lineage_mismatch", "NG-E-001"),
            ("replay", "NG-E-001"),
            ("gap", "NG-E-001"),
        ] {
            let (params, seed, first) = negative_fixture();
            let mut consumer = NativeGroundConsumer::new(params, seed).expect("consumer");
            let before = consumer.clone();
            let mut bad = first.clone();
            bad.interval.interval_id = 2;
            bad.start_time_s = 1.0;
            match case {
                "terminal" => bad.forcing.terminal_packet = true,
                "snow" => bad.forcing.ground_snow_kg_m2 = 0.01,
                "rain" => bad.forcing.rain_kg_m2_s = 0.0001,
                "missing_canopy" => bad.boundary.pai = 1.0,
                "lineage_mismatch" => bad.interval.provider_id = "wrong".into(),
                "replay" => bad.interval.interval_id = 1,
                "gap" => bad.start_time_s = 2.0,
                _ => unreachable!("fixed test matrix"),
            }
            let error = consumer
                .consume_batch(&[first.clone(), bad])
                .expect_err(case);
            assert_eq!(error.code(), expected, "{case}");
            assert_eq!(
                consumer, before,
                "all persistent custody restored for {case}"
            );
            let mut rebound = first;
            rebound.interval.provider_id = "provider-b".into();
            rebound.boundary.provider_id = "provider-b".into();
            let mut clean = before;
            let expected_report = clean.consume(&rebound).expect("clean call");
            let report = consumer.consume(&rebound).expect("rebound call");
            assert!(!report.trace.is_empty());
            assert_eq!(
                report, expected_report,
                "no leaked reports or traces for {case}"
            );
            assert_eq!(consumer, clean);
        }
    }

    #[test]
    fn negative_matrix_capacity_without_receiver_is_atomic() {
        use openwepp_hillslope_orchestrator::{
            NativeGroundMassTemperatureSeed, project_native_ground_mass_temperature_seed,
        };
        let (params, initial, mut call) = negative_fixture();
        let seed = project_native_ground_mass_temperature_seed(
            &params,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(2.4).expect("capacity"),
                litter_temperature: TemperatureKelvin::try_new(280.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: initial.soil.iter().map(|layer| layer.total_water).collect(),
                soil_temperature: initial.soil.iter().map(|layer| layer.temperature).collect(),
            },
        )
        .expect("full litter seed");
        call.forcing.boundary_temperature = TemperatureKelvin::try_new(280.0).expect("temperature");
        call.forcing.specific_humidity_kg_kg = 0.02;
        let mut consumer = NativeGroundConsumer::new(params, seed).expect("consumer");
        let before = consumer.clone();
        let error = consumer.consume(&call).expect_err("receiverless overflow");
        assert_eq!(error.code(), "NG-E-003");
        assert_eq!(consumer, before);
    }

    #[test]
    fn material_event_external_ingress_uses_supplied_enthalpy_and_preserves_thermal_cursor() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        consumer.consume(&request(1, 0.0)).expect("thermal cursor");
        let pre = consumer.state().clone();
        let donor_temperature = TemperatureKelvin::try_new(280.0).expect("temperature");
        let mass = AreaMass::try_new(0.5).expect("mass");
        let enthalpy = AreaEnergy::try_new(
            mass.as_kg_m2() * (333_600.0 + 4218.0 * (donor_temperature.as_kelvin() - 273.15)),
        )
        .expect("enthalpy");
        let report = consumer
            .consume_material_event(&openwepp_hillslope_orchestrator::NativeGroundMaterialEvent {
                event_id: 2,
                provider_id: "provider-a".into(),
                area_id: "area-a".into(),
                time_s: 1.0,
                transfers: vec![openwepp_hillslope_orchestrator::NativeGroundLiquidTransfer::ExternalIngress {
                    donor_lineage: "soil-event-source".into(),
                    receiver_layer: 0,
                    mass,
                    enthalpy,
                    donor_temperature,
                    caloric_model: openwepp_hillslope_orchestrator::NativeGroundLiquidCaloricModel::V1,
                }],
            })
            .expect("material event");
        assert_eq!(report.poststate.litter, pre.litter);
        assert_eq!(report.transfers[0].enthalpy, enthalpy);
        assert_eq!(
            report.poststate.soil[0].total_water.as_kg_m2(),
            pre.soil[0].total_water.as_kg_m2() + mass.as_kg_m2()
        );
        consumer
            .consume(&request(3, 1.0))
            .expect("next thermal interval");
    }

    #[test]
    fn material_events_report_warm_cold_internal_external_and_uncancelled_closure() {
        let mut consumer = two_layer_consumer();
        consumer.consume(&request(1, 0.0)).expect("thermal cursor");
        let warm = consumer
            .consume_material_event(&material_event(2, 1.0, vec![ingress(0, 0.25, 280.0)]))
            .expect("warm ingress");
        let cold = consumer
            .consume_material_event(&material_event(3, 1.0, vec![ingress(1, 0.25, 260.0)]))
            .expect("cold ingress");
        let internal = consumer
            .consume_material_event(&material_event(
                4,
                1.0,
                vec![NativeGroundLiquidTransfer::Internal {
                    donor_layer: 0,
                    receiver_layer: 1,
                    donor_lineage: "soil-0".into(),
                    receiver_lineage: "soil-1".into(),
                    mass: AreaMass::try_new(0.1).expect("mass"),
                }],
            ))
            .expect("internal transfer");
        let external = consumer
            .consume_material_event(&material_event(
                5,
                1.0,
                vec![NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 1,
                    donor_lineage: "soil-1".into(),
                    receiver_lineage: "downstream-receiver".into(),
                    mass: AreaMass::try_new(0.1).expect("mass"),
                }],
            ))
            .expect("external egress");
        assert_eq!(warm.event.time_s, 1.0);
        assert_eq!(
            warm.transfers[0].enthalpy.as_j_m2(),
            0.25 * (333_600.0 + 4218.0 * (280.0 - 273.15))
        );
        assert_eq!(cold.transfers[0].donor_temperature.as_kelvin(), 260.0);
        assert!(internal.transfers[0].donor_debit_mass.is_some());
        assert!(internal.transfers[0].receiver_credit_enthalpy.is_some());
        assert!(external.transfers[0].receiver_credit_mass.is_none());
        let internal_h = 0.1
            * (333_600.0 + 4218.0 * (internal.prestate.soil[0].temperature.as_kelvin() - 273.15));
        assert_eq!(internal.transfers[0].enthalpy.as_j_m2(), internal_h);
        assert_eq!(
            internal.transfers[0]
                .donor_debit_enthalpy
                .expect("internal debit")
                .as_j_m2(),
            internal.transfers[0]
                .receiver_credit_enthalpy
                .expect("internal credit")
                .as_j_m2()
        );
        let egress_h = 0.1
            * (333_600.0 + 4218.0 * (external.prestate.soil[1].temperature.as_kelvin() - 273.15));
        assert_eq!(external.transfers[0].enthalpy.as_j_m2(), egress_h);
        for report in [&warm, &cold, &internal, &external] {
            for closure in &report.closures {
                assert!(closure.liquid_mass_residual.abs() <= closure.liquid_mass_tolerance);
                assert!(closure.ice_mass_residual.abs() <= closure.ice_mass_tolerance);
                assert!(closure.total_mass_residual.abs() <= closure.total_mass_tolerance);
                assert!(closure.energy_residual.abs() <= closure.energy_tolerance);
            }
        }
        let mut next = request(6, 1.0);
        next.trace = true;
        let next_report = consumer.consume(&next).expect("next thermal interval");
        assert_eq!(
            next_report.trace.first().expect("trace").pre,
            external.poststate
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)] // One atomic rollback matrix retains all required guards together.
    fn material_events_reject_incoming_financed_overdraw_and_rollback_late_failures() {
        let mut unbound = two_layer_consumer();
        assert!(
            unbound
                .consume_material_event(&material_event(9, 0.0, vec![ingress(0, 0.1, 280.0)]))
                .is_err(),
            "event cannot establish a cursor or binding"
        );
        let mut consumer = two_layer_consumer();
        consumer.consume(&request(1, 0.0)).expect("thermal cursor");
        let before = consumer.clone();
        let error = consumer
            .consume_material_event(&material_event(
                2,
                1.0,
                vec![
                    ingress(0, 1.0, 280.0),
                    NativeGroundLiquidTransfer::ExternalEgress {
                        donor_layer: 0,
                        donor_lineage: "soil-0".into(),
                        receiver_lineage: "receiver".into(),
                        mass: AreaMass::try_new(20.5).expect("mass"),
                    },
                ],
            ))
            .expect_err("incoming mass cannot finance donor overdraw");
        assert_eq!(error.code(), "NG-E-001");
        assert_eq!(consumer, before);
        assert!(
            consumer
                .consume_material_event(&material_event(
                    2,
                    1.0,
                    vec![NativeGroundLiquidTransfer::ExternalEgress {
                        donor_layer: 1,
                        donor_lineage: "cold-soil".into(),
                        receiver_lineage: "receiver".into(),
                        mass: AreaMass::try_new(20.0).expect("mass")
                    }]
                ))
                .is_err()
        );
        assert_eq!(
            consumer, before,
            "cold donor bound is liquid rather than total water"
        );
        let mut bad_packet = ingress(0, 0.1, 280.0);
        if let NativeGroundLiquidTransfer::ExternalIngress { enthalpy, .. } = &mut bad_packet {
            *enthalpy = AreaEnergy::try_new(0.0).expect("enthalpy");
        }
        assert!(
            consumer
                .consume_material_event(&material_event(2, 1.0, vec![bad_packet]))
                .is_err()
        );
        assert_eq!(consumer, before, "packet enthalpy mismatch rolls back");
        let mut bad_temperature = ingress(0, 0.1, 280.0);
        if let NativeGroundLiquidTransfer::ExternalIngress {
            donor_temperature, ..
        } = &mut bad_temperature
        {
            *donor_temperature = TemperatureKelvin::try_new(321.0).expect("temperature");
        }
        assert!(
            consumer
                .consume_material_event(&material_event(2, 1.0, vec![bad_temperature]))
                .is_err()
        );
        assert_eq!(consumer, before, "donor temperature domain rolls back");
        let pore_before = consumer.clone();
        assert!(
            consumer
                .consume_material_event(&material_event(2, 1.0, vec![ingress(0, 30.0, 280.0)]))
                .is_err()
        );
        assert_eq!(
            consumer, pore_before,
            "late pore validation rolls back replay and state"
        );
        let accepted = consumer
            .consume_material_event(&material_event(0, 1.0, vec![ingress(0, 0.1, 280.0)]))
            .expect("opaque zero event ID is valid");
        assert_eq!(accepted.event.event_id, 0);
        let after = consumer.clone();
        let mut wrong_binding = material_event(7, 1.0, vec![ingress(0, 0.1, 280.0)]);
        wrong_binding.provider_id = "other-provider".into();
        assert!(consumer.consume_material_event(&wrong_binding).is_err());
        assert_eq!(consumer, after, "binding failure rolls back completely");
        let mut wrong_area = material_event(7, 1.0, vec![ingress(0, 0.1, 280.0)]);
        wrong_area.area_id = "other-area".into();
        assert!(consumer.consume_material_event(&wrong_area).is_err());
        assert_eq!(consumer, after);
        assert!(
            consumer
                .consume_material_event(&material_event(7, 0.0, vec![ingress(0, 0.1, 280.0)]))
                .is_err()
        );
        assert_eq!(consumer, after, "stale event timestamp rolls back");
        assert!(consumer.consume_material_event(&accepted.event).is_err());
        assert_eq!(consumer, after, "duplicate event does not mutate");
        assert!(
            consumer.consume(&request(0, 1.0)).is_err(),
            "thermal/event IDs share replay namespace"
        );
        assert_eq!(consumer, after);
    }

    #[test]
    fn frozen_liquid_egress_inversion_failure_rolls_back_and_releases_event_id() {
        let mut consumer = frozen_consumer();
        let mut cursor = request(1, 0.0);
        cursor.forcing.boundary_temperature =
            TemperatureKelvin::try_new(250.0).expect("temperature");
        cursor.forcing.lw_down_w_m2 = 5.670_374_419_184_429_4e-8 * 250.0_f64.powi(4);
        consumer.consume(&cursor).expect("equilibrium cursor");
        let before = consumer.clone();
        let event = material_event(
            2,
            1.0,
            vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "frozen-soil".into(),
                receiver_lineage: "receiver".into(),
                mass: AreaMass::try_new(0.1).expect("mass"),
            }],
        );
        let error = consumer
            .consume_material_event(&event)
            .expect_err("lower-bound inversion");
        assert_eq!(error.code(), "NG-E-004");
        assert_eq!(
            consumer, before,
            "inversion failure rolls back all event custody"
        );
        consumer
            .consume_material_event(&material_event(2, 1.0, vec![ingress(0, 0.1, 280.0)]))
            .expect("failed event ID remains available");
    }
}
