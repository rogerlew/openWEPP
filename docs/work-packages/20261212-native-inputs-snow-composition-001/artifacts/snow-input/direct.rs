// Rejection probe only. Never publish a daily result from this input.
use openwepp_hillslope_orchestrator::*;
use openwepp_meteorology::precipitation_caloric::*;
use openwepp_unit_boundary::TemperatureKelvin;
fn scenario() -> (
    RmeModeledNativeColumn,
    DirectNativeGroundInitialColumn,
    Vec<NativeGroundRunRequest>,
) {
    let mut lines = std::io::stdin().lines();
    let header = lines.next().unwrap().unwrap();
    let fields: Vec<_> = header.split_whitespace().collect();
    assert_eq!(fields.len(), 2);
    assert_eq!(fields[0], "20240501T00Z");
    let model =
        produce_rme_modeled_native_initial_column_for_analysis(fields[0], fields[1]).unwrap();
    let column = model.direct_initial_column();
    println!("analysis {} {}", column.source_id, model.analysis_sha256());
    let input = lines.map(|line| {
        line.unwrap()
            .split_whitespace()
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    });
    let mut hours = vec![];
    for (i, v) in input.enumerate() {
        let [t, q, u, w, pressure, rain, lw, vb, vd, nb, nd] = v[..] else {
            panic!("bad record")
        };
        let provider_id = column.provider_id.clone();
        let area_id = column.area_id.clone();
        let e = pressure * q / (0.622 + 0.378 * q);
        let outcome = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(rain * 3600.).unwrap(),
            air_temperature: TemperatureKelvin::try_new(t).unwrap(),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(e).unwrap(),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "External e=PS*q/(0.622+0.378*q)",
                "NOAA flux handbook PSD-311v3 specific humidity",
                "GFS sflux 2024050100 point 1230876",
                format!("UTC hour ending {} prescribed right endpoint", i + 1),
                "Pa",
            )
            .unwrap(),
        });
        let snow = match outcome.unwrap() {
            PrecipitationCaloricResult::ZeroMass(_) => 0.,
            PrecipitationCaloricResult::Receipt(r) => {
                println!(
                    "snow {} {} {} {:?}",
                    i + 1,
                    rain * 3600.,
                    r.temperature().as_kelvin(),
                    r.enthalpy()
                );
                rain * 3600.
            }
        };
        let request = NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: i as u64 + 1,
                provider_id: provider_id.clone(),
                area_id: area_id.clone(),
            },
            start_time_s: i as f64 * 3600.,
            duration_s: 3600.,
            trace: false,
            boundary: NativeGroundBoundary {
                provider_id,
                area_id,
                pai: 0.,
                canopy_provider_id: None,
                pressure_pa: pressure,
                wind_m_s: u.hypot(w),
                reference_height_m: 10.,
                displacement_m: 0.,
                momentum_roughness_m: 0.01,
                ground_roughness_m: 0.01,
                vis_albedo: 0.10,
                nir_albedo: 0.18,
                emissivity: 0.96,
                neutral: true,
            },
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(t).unwrap(),
                specific_humidity_kg_kg: q,
                sw_direct_vis_w_m2: vb,
                sw_diffuse_vis_w_m2: vd,
                sw_direct_nir_w_m2: nb,
                sw_diffuse_nir_w_m2: nd,
                lw_down_w_m2: lw,
                rain_kg_m2_s: 0.,
                ground_snow_kg_m2: snow,
                terminal_packet: false,
            },
        };
        hours.push(request);
    }
    assert_eq!(hours.len(), 24);
    (model, column, hours)
}
use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, ElapsedTimeSeconds, FiniteDimensionless, LinearRateMetersPerSecond,
    WaterDepthMeters,
};
fn depth(x: f64) -> WaterDepthMeters {
    WaterDepthMeters::try_new(x).unwrap()
}
fn main() {
    let (model, column, hours) = scenario();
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
    let soil_water = column
        .state
        .soil
        .iter()
        .map(|x| x.total_water.as_kg_m2())
        .sum::<f64>()
        / 1000.;
    let mut lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).unwrap();
    lane.subsurface_layers = layers.clone();
    lane.water.soil_water_m = soil_water;
    let mut frame = DirectRunFrame::from_typed_inputs_with_native(
        DirectRunConstructorInputs::new(
            DirectRunIdentity::new(20240501, 1, 1, 1).unwrap(),
            vec![lane],
        ),
        vec![Some(Box::new(column))],
    )
    .unwrap();
    let raw = frame.lanes[0].raw_liquid_soil_water_m().unwrap();
    assert!(raw.to_bits().abs_diff(soil_water.to_bits()) <= 8);
    println!("lane liquid m {soil_water}, layer aggregate m {raw}");
    let mut day = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
        year: 2024,
        julian_day: 122,
        month: 5,
        day_of_month: 1,
        water_year: 2024,
    });
    day.precipitation_m = hours
        .iter()
        .map(|r| r.forcing.ground_snow_kg_m2)
        .sum::<f64>()
        / 1000.;
    println!("daily precipitation m {}", day.precipitation_m);
    assert_eq!(
        hours.iter().position(|r| r.forcing.ground_snow_kg_m2 > 0.),
        Some(4)
    );
    day.initial_soil_water_m = Some(raw);
    day.percolation_inputs = Some(DirectPercolationInputs {
        water_balance_cadence: DirectWaterBalanceCadence::Hourly,
        soil_water_initial_m: raw,
        lane_substeps: 24,
        layers: layers.clone(),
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
    let rain_receipts = std::array::from_fn(|i| NativeGroundHourlyRainReceipt {
        mass: AreaMass::try_new(0.).unwrap(),
        enthalpy: AreaEnergy::try_new(0.).unwrap(),
        temperature: TemperatureKelvin::try_new(273.15).unwrap(),
        receiver_lineage: format!("RME-zero-liquid-{}", i + 1),
    });
    day.native_ground_day_input = Some(Box::new(DirectNativeGroundHourlyDayInput {
        identity: identity.clone(),
        source_id,
        provider_id,
        area_id,
        requests: hours.try_into().unwrap(),
        rain_receipts,
        wb14: DirectNativeGroundWb14Witness {
            identity: identity.clone(),
            tile_id,
            receiver_lineage: "RME-unadjusted".into(),
            effective_conductivity: LinearRateMetersPerSecond::try_new(layers[0].conductivity_m_s)
                .unwrap(),
            matric_potential: depth(layers[0].field_capacity_m),
            storage_capacity: depth(
                layers
                    .iter()
                    .take(2)
                    .map(|l| l.upper_limit_m - l.theta_m)
                    .sum(),
            ),
            depression_storage_capacity: depth(0.),
        },
        root_demand: DirectNativeGroundRootDemandWitness {
            identity,
            source_lineage: "diagnostic-zero-root-demand-only".into(),
            root_depth_m: depth(0.),
            lai: FiniteDimensionless::try_new(0.).unwrap(),
            management_pltol: None,
            demand: DirectNativeGroundDemandWitness::Pt { eu_m: depth(0.) },
        },
    }));
    let meta = DirectPublicationRunMetadata {
        run_name: "RME".into(),
        runtime_selection: "ProductionDirect".into(),
        output_policy: "no legacy output".into(),
    };
    let before = frame.clone();
    let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
            &mut frame,
            meta,
            |_, _, _| Ok(day.clone()),
            |_, _| panic!("unexpected legacy output"),
            |_, _, _| panic!("unexpected commit"),
        );
    println!("Direct {result:?}");
    assert_eq!(before, frame);
    println!("rollback exact");
    assert!(
        matches!(result,Err(DirectRuntimeError::DirectDayExecutionFailure{detail,..}) if detail.contains("snow-free non-terminal liquid packets only"))
    );
}
