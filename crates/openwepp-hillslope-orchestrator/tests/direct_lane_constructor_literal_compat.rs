use openwepp_hillslope_orchestrator::{
    DirectGrowthStateSurface, DirectLaneConstructorInputs, DirectPublicationFrame,
    DirectRunConstructorInputs, DirectRunFrame, DirectRunIdentity, DirectRuntimeError,
    DirectTransferBuffers, DirectWaterState, DirectWinterColumnState,
};

// External-crate compatibility control: this is deliberately a complete
// literal, with no update syntax, for the constructor shape available before
// initial-biology custody was introduced.
#[test]
fn external_legacy_direct_lane_constructor_literal_remains_valid() {
    let legacy = DirectLaneConstructorInputs {
        lane_id: 1,
        upstream_lane_id: 0,
        downstream_lane_id: 0,
        upstream_area_ratio: 1.0,
        area_m2: 1.0,
        runoff_publication_q_scale: 1.0,
        runoff_publication_qofe_scale: 1.0,
        runoff_publication_efflen_m: 1.0,
        runoff_publication_cumulative_length_m: 1.0,
        runoff_publication_ofe_length_m: 1.0,
        water: DirectWaterState::zero(),
        transfer: DirectTransferBuffers::zero(),
        publication: DirectPublicationFrame::empty(),
        subsurface_layers: Vec::new(),
        evapotranspiration_stage_state: None,
        plant_growth_state: Box::new(DirectGrowthStateSurface::zero()),
        plant_water_stress: 1.0,
        winter_column: Box::new(DirectWinterColumnState::zero()),
        snow_runtime_carry: None,
        frost_runtime_carry: None,
        day_inputs: Vec::new(),
    };
    let identity = DirectRunIdentity::new(9_996, 9_996, 1, 1).expect("identity");
    let inputs = DirectRunConstructorInputs::new(identity, vec![legacy]);
    let _frame =
        DirectRunFrame::from_constructor_inputs_with_native_initial_biology(inputs, vec![None])
            .expect("separate receipt vector admits ordinary legacy lane inputs");
}

// The generic constructor must measure the supplied lanes rather than allocating
// an optional-receipt vector from an untrusted identity count.
#[test]
fn generic_constructor_rejects_huge_declared_lane_count_before_allocation() {
    let identity = DirectRunIdentity::new(9_997, 9_997, usize::MAX, 1).expect("identity");
    let error = DirectRunFrame::from_constructor_inputs(DirectRunConstructorInputs::new(
        identity,
        Vec::new(),
    ))
    .expect_err("empty supplied lanes must reject before a receipt-vector allocation");
    assert!(matches!(
        error,
        DirectRuntimeError::FrameLaneCountMismatch {
            identity_lane_count: usize::MAX,
            actual_lane_count: 0,
        }
    ));
}
