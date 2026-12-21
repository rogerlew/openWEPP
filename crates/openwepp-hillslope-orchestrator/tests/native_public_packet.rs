//! External construction probe only; this does not execute a native model day.
use openwepp_hillslope_orchestrator::{
    DirectLaneConstructorInputs, DirectNativeGroundDayIdentity, DirectNativeGroundDemandWitness,
    DirectNativeGroundHourlyDayInput, DirectNativeGroundRootDemandWitness,
    DirectNativeGroundWb14Witness, DirectRunConstructorInputs, DirectRunFrame, DirectRunIdentity,
    NativeGroundHourlyRainReceipt, NativeGroundRunRequest,
};
use openwepp_unit_boundary::{
    FiniteDimensionless, LinearRateMetersPerSecond, SignedDailyDepthMillimeters, WaterDepthMeters,
};

fn construct_packets(
    requests: [NativeGroundRunRequest; 24],
    rain_receipts: [NativeGroundHourlyRainReceipt; 24],
) -> (
    DirectNativeGroundHourlyDayInput,
    DirectNativeGroundHourlyDayInput,
) {
    let pmet = DirectNativeGroundHourlyDayInput {
        identity: DirectNativeGroundDayIdentity {
            source_id: "source".into(),
            provider_id: "provider".into(),
            tile_id: "tile".into(),
            area_id: "area".into(),
            calendar_date: "2026-01-01".into(),
            day_index: 0,
            start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).unwrap(),
            end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0).unwrap(),
        },
        source_id: "source".into(),
        provider_id: "provider".into(),
        area_id: "area".into(),
        requests,
        rain_receipts,
        inter_ofe_liquid_receipts: std::array::from_fn(|_| Vec::new()),
        v4_transfer_capability: None,
        wb14: DirectNativeGroundWb14Witness {
            identity: DirectNativeGroundDayIdentity {
                source_id: "source".into(),
                provider_id: "provider".into(),
                tile_id: "tile".into(),
                area_id: "area".into(),
                calendar_date: "2026-01-01".into(),
                day_index: 0,
                start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).unwrap(),
                end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0).unwrap(),
            },
            tile_id: "tile".into(),
            receiver_lineage: "wb14".into(),
            effective_conductivity: LinearRateMetersPerSecond::try_new(1e-6).unwrap(),
            matric_potential: WaterDepthMeters::try_new(0.1).unwrap(),
            storage_capacity: WaterDepthMeters::try_new(0.1).unwrap(),
            depression_storage_capacity: WaterDepthMeters::try_new(0.0).unwrap(),
        },
        root_demand: DirectNativeGroundRootDemandWitness {
            identity: DirectNativeGroundDayIdentity {
                source_id: "source".into(),
                provider_id: "provider".into(),
                tile_id: "tile".into(),
                area_id: "area".into(),
                calendar_date: "2026-01-01".into(),
                day_index: 0,
                start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).unwrap(),
                end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0).unwrap(),
            },
            source_lineage: "root".into(),
            root_depth_m: WaterDepthMeters::try_new(0.1).unwrap(),
            lai: FiniteDimensionless::try_new(1.0).unwrap(),
            management_pltol: None,
            demand: DirectNativeGroundDemandWitness::Pmet {
                eto_mm_day: SignedDailyDepthMillimeters::try_new(-1.0).unwrap(),
                kcb_adjusted: FiniteDimensionless::try_new(-0.1).unwrap(),
                rawp: FiniteDimensionless::try_new(0.5).unwrap(),
            },
        },
        v3_weather_binding: None,
    };
    let pt = DirectNativeGroundHourlyDayInput {
        root_demand: DirectNativeGroundRootDemandWitness {
            demand: DirectNativeGroundDemandWitness::Pt {
                eu_m: WaterDepthMeters::try_new(0.001).unwrap(),
            },
            ..pmet.root_demand.clone()
        },
        ..pmet.clone()
    };
    (pmet, pt)
}

#[test]
fn external_producers_can_construct_both_native_demand_packets() {
    // The compiler checks both packet constructions from outside the private
    // runtime module. No synthetic forcing is needed for this API-only check.
    let _: fn(
        [NativeGroundRunRequest; 24],
        [NativeGroundHourlyRainReceipt; 24],
    ) -> (
        DirectNativeGroundHourlyDayInput,
        DirectNativeGroundHourlyDayInput,
    ) = construct_packets;
}

#[test]
fn generic_topology_constructor_cannot_claim_management_initial_biology() {
    let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("generic lane");
    let identity = DirectRunIdentity::new(1, 1, 1, 1).expect("identity");
    let frame = DirectRunFrame::from_constructor_inputs(DirectRunConstructorInputs::new(
        identity,
        vec![lane],
    ))
    .expect("generic frame");
    assert!(frame.native_initial_biology_receipt(0).is_none());
}
