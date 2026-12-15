// External readback of the production June provider and melt transaction.
use openwepp_hillslope_orchestrator::{
    snow_cover::*, NativeGroundConsumer, NativeGroundResolvedRequest,
    NativeGroundSnowDepositionRequest,
};
use openwepp_runner::prepare_rme_june_native_inputs;
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use std::{fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let analysis = fs::read(root.join("inputs/summer/20240630/column.grib2")).unwrap();
    let raw = fs::read_to_string(root.join("artifacts/june/point.txt")).unwrap();
    let forcing = raw.split_inclusive('\n').skip(11).collect::<String>();
    let inputs = prepare_rme_june_native_inputs(&analysis, forcing.as_bytes()).unwrap();
    let mut bare = inputs.requests()[0].clone();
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
    use openwepp_meteorology::precipitation_caloric::*;
    let column = inputs.model().direct_initial_column();
    let source = SnowReceiptIdentity {
        clock: clock.clone(),
        receipt_id: "prescribed-endpoint".into(),
    };
    let (air, pressure, description) = match std::env::args().nth(2).as_deref() {
        Some("nominal") => (
            268.15,
            321.376_634_853_943_24,
            "SC-PRECIPCALORIC frozen vector",
        ),
        Some(value @ ("265.025" | "273.149")) => {
            let air = value.parse::<f64>().unwrap();
            let c = air - 273.15;
            (
                air,
                611.15 * (22.452 * c / (272.55 + c)).exp(),
                "saturated ice sensitivity",
            )
        }
        _ => panic!("unsupported receipt"),
    };
    let PrecipitationCaloricResult::Receipt(receipt) = produce(PrecipitationCaloricInput {
        phase: PrescribedPrecipitationPhase::DrySnow,
        mass: AreaMass::try_new(0.125).unwrap(),
        air_temperature: TemperatureKelvin::try_new(air).unwrap(),
        actual_vapor_pressure: ActualVaporPressurePascals::try_new(pressure).unwrap(),
        vapor_pressure_provenance: VaporPressureProvenance::try_new(
            HumidityConvention::DirectVaporPressure,
            "prescribed",
            description,
            source.receipt_id.clone(),
            "tile:1:provider:2:clock:0:end:1800:event:25:kg_m2_tile",
            "Pa",
        )
        .unwrap(),
    })
    .unwrap() else {
        panic!("positive solid receipt")
    };
    let density = 150.;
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
    let _report = ground
        .consume_snow_deposition(&mut cover, &mut snow, &mut request)
        .unwrap();
    let state = ground.state();
    let mut row = vec![
        receipt.enthalpy().as_j_m2(),
        cover.fraction().get(),
        state.litter.total_water.as_kg_m2(),
        state.litter.enthalpy.as_j_m2(),
        state.litter.temperature.as_kelvin(),
    ];
    for layer in &state.soil {
        row.extend([
            layer.temperature.as_kelvin(),
            layer.enthalpy.as_j_m2(),
            layer.total_water.as_kg_m2(),
        ]);
    }
    println!("{row:?}");
    let mut interval = bare;
    interval.start_time_s = 1800.;
    interval.interval.interval_id = 26;
    let mut continuation = Some(NativeGroundResolvedRequest {
        event_id: 27,
        source: SnowReceiptIdentity {
            clock: cover.next_clock().clone(),
            receipt_id: "clock-1-no-snow".into(),
        },
        interval,
    });
    let r = ground
        .consume_resolved_snow(&mut cover, &mut snow, &mut continuation)
        .unwrap();
    assert!(continuation.is_none());
    let before = ground.state().clone();
    let mut hour = inputs.requests()[1].clone();
    assert_eq!(hour.start_time_s, 3600.);
    assert_eq!(hour.duration_s, 3600.);
    hour.duration_s = 1800.;
    hour.interval.interval_id = 28;
    hour.interval.provider_id = "provider:2".into();
    hour.interval.area_id = "tile:1".into();
    hour.boundary
        .provider_id
        .clone_from(&hour.interval.provider_id);
    hour.boundary.area_id.clone_from(&hour.interval.area_id);
    let mut collapse = Some(NativeGroundResolvedRequest {
        event_id: 29,
        source: SnowReceiptIdentity {
            clock: cover.next_clock().clone(),
            receipt_id: "clock-2-no-snow".into(),
        },
        interval: hour.clone(),
    });
    let old = cover.clone();
    let event = ground
        .consume_resolved_collapse(&mut cover, &mut snow, &mut collapse)
        .unwrap();
    assert!(collapse.is_none() && snow.is_none());
    assert_eq!(cover.fraction().get(), 0.);
    assert_eq!(cover.history().get(), 0.);
    assert_eq!(cover.next_clock().exact_start_seconds, 5400);
    let mut meta = vec![
        r.final_ice.as_kg_m2(),
        old.history().get(),
        old.prior_drainage().get(),
        event.fraction,
        event.terminal_mass.as_kg_m2(),
        event.paired_internal_heat.as_j_m2(),
        cover.prior_drainage().get(),
    ];
    let r = &event.prefix;
    eprintln!(
        "accepted {} rejected {}",
        r.accepted_pairs, r.rejected_pairs
    );
    assert_eq!(r.warming_s, 0.);
    let state = &event.before_contact;
    let mut values = vec![
        event.elapsed_s,
        r.final_ice.as_kg_m2(),
        0.,
        state.litter.total_water.as_kg_m2(),
        state.litter.enthalpy.as_j_m2(),
    ];
    for (layer, old) in state.soil.iter().zip(&before.soil) {
        values.push(layer.enthalpy.as_j_m2() - old.enthalpy.as_j_m2());
    }
    values.extend([
        r.frost.as_kg_m2(),
        r.condensation.as_kg_m2(),
        r.drainage.as_kg_m2(),
        r.snow_sw.as_j_m2(),
        r.snow_lw.as_j_m2(),
        r.snow_sensible.as_j_m2(),
        r.snow_vapor.as_j_m2(),
        r.litter_sw.as_j_m2(),
        r.litter_lw.as_j_m2(),
        r.litter_sensible.as_j_m2(),
        r.litter_vapor.as_j_m2(),
        r.litter_condensation.as_kg_m2() - r.litter_evaporation.as_kg_m2(),
        r.litter_to_snow.as_j_m2(),
    ]);
    values.extend(r.soil_faces.iter().map(|x| x.as_j_m2()));
    println!("{values:?}");
    hour.start_time_s = 5400.;
    hour.interval.interval_id = 30;
    let next = ground.consume(&hour).unwrap();
    for state in [
        &before,
        &event.before_contact,
        &event.intermediate,
        &event.bare.poststate,
        &next.poststate,
    ] {
        meta.extend([
            state.litter.total_water.as_kg_m2(),
            state.litter.enthalpy.as_j_m2(),
        ]);
        for s in &state.soil {
            meta.extend([s.total_water.as_kg_m2(), s.enthalpy.as_j_m2()]);
        }
    }
    for rest in [&event.bare.receipt, &next.receipt] {
        let l = &rest.ledger;
        meta.extend([
            rest.q_sw,
            rest.q_lw,
            rest.sensible,
            l.vapor_energy_in,
            l.vapor_energy_out,
            l.drain_energy_out,
            l.liquid_in,
            l.liquid_out,
            l.ice_in,
            l.ice_out,
            l.drain_mass_out,
        ]);
    }
    println!("{meta:?}");
}
