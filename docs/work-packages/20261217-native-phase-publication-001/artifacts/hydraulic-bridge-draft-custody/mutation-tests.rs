// UNAPPLIED TEST DRAFT — append inside `mod tests` in supplied_native_publication.rs.
// Expected values are hand-derived from the fixture's zero ground state and
// SC-NATIVEGROUND-001 daily equations, never from the validator under test.

fn add_soil_state(state: &mut serde_json::Value, layer: usize, dm: f64, dl: f64, di: f64, dh: f64) {
    for (field, delta) in [("total_water_kg_m2", dm), ("liquid_kg_m2", dl), ("ice_kg_m2", di), ("enthalpy_j_m2", dh)] {
        let old = state["soil"][layer][field].as_f64().expect("fixture soil");
        state["soil"][layer][field] = (old + delta).into();
    }
}
fn add_ground_zero_state(ground: &mut serde_json::Value, dm: f64, dl: f64, di: f64, dh: f64) {
    add_soil_state(&mut ground["pre_state"], 0, dm, dl, di, dh);
    add_soil_state(&mut ground["post_state"], 0, dm, dl, di, dh);
}
/// Internal transfer is .25 kg/m2/+2 J/m2 from layer 0 to 1 and post-thermal
/// layer-0 freeze is .1 kg/m2. A static 1 kg/m2 layer-0 seed makes its donor
/// physical. The analytic daily scales are M=W=3.5, I=.2, H=333604; combined
/// scales add unchanged snow: M=7.9 W=3.5 I=4.6 H=667404.
fn v3_nonzero_edge_transport_fixture() -> serde_json::Value {
    let mut value = v3_phase_fixture();
    value["diagnostics"]["wb14_partitions"] = serde_json::Value::Array((0..24).map(|hour_ordinal| serde_json::json!({
        "hour_ordinal":hour_ordinal, "ingress_kg_m2":0.0, "infiltration_kg_m2":0.0,
        "retention_kg_m2":0.0, "runoff_kg_m2":0.0, "ingress_j_m2":0.0,
        "infiltration_j_m2":0.0, "retention_j_m2":0.0, "runoff_j_m2":0.0
    })).collect());
    value["diagnostics"]["hourly"][0]["edges"] = serde_json::json!([{
        "kind":"internal", "mass_kg_m2":0.25, "enthalpy_j_m2":2.0,
        "donor_debit_mass_kg_m2":0.25, "donor_debit_enthalpy_j_m2":2.0,
        "receiver_credit_mass_kg_m2":0.25, "receiver_credit_enthalpy_j_m2":2.0,
        "donor_layer":0, "receiver_layer":1, "donor_lineage":"test-donor",
        "receiver_lineage":"test-receiver", "source":"Percolation"
    }]);
    value["diagnostics"]["hourly"][0]["transport_soil_freeze_kg_m2"][0] = 0.1.into();
    // Seed every carried state before applying the hour-0 internal transfer.
    add_soil_state(&mut value["initial_state"], 0, 1., 1., 0., 0.);
    add_soil_state(&mut value["final_state"], 0, 1., 1., 0., 0.);
    for clock in value["cold_snow"]["clocks"].as_array_mut().expect("fixture clocks").iter_mut() {
        let ground = if clock.get("cold").is_some() { &mut clock["cold"]["ground"] } else { &mut clock["phase"]["ground"] };
        add_ground_zero_state(ground, 1., 1., 0., 0.);
    }
    for hour in value["diagnostics"]["hourly"].as_array_mut().expect("fixture hours").iter_mut() { add_soil_state(&mut hour["pre_state"], 0, 1., 1., 0., 0.); add_soil_state(&mut hour["post_state"], 0, 1., 1., 0., 0.); }
    add_soil_state(&mut value["diagnostics"]["hourly"][0]["post_state"], 0, -.25, -.35, .1, -2.); add_soil_state(&mut value["diagnostics"]["hourly"][0]["post_state"], 1, .25, .25, 0., 2.);
    for clock in value["cold_snow"]["clocks"].as_array_mut().expect("fixture clocks").iter_mut().skip(2) {
        let ground = if clock.get("cold").is_some() { &mut clock["cold"]["ground"] } else { &mut clock["phase"]["ground"] };
        add_ground_zero_state(ground, -.25, -.35, .1, -2.); add_soil_state(&mut ground["pre_state"], 1, .25, .25, 0., 2.); add_soil_state(&mut ground["post_state"], 1, .25, .25, 0., 2.);
    }
    for hour in value["diagnostics"]["hourly"].as_array_mut().expect("fixture hours").iter_mut().skip(1) {
        add_soil_state(&mut hour["pre_state"], 0, -.25, -.35, .1, -2.); add_soil_state(&mut hour["post_state"], 0, -.25, -.35, .1, -2.); add_soil_state(&mut hour["pre_state"], 1, .25, .25, 0., 2.); add_soil_state(&mut hour["post_state"], 1, .25, .25, 0., 2.);
    }
    add_soil_state(&mut value["final_state"], 0, -.25, -.35, .1, -2.); add_soil_state(&mut value["final_state"], 1, .25, .25, 0., 2.);
    value["authoritative"]["internal_debit_mass_kg_m2"] = .25.into(); value["authoritative"]["internal_credit_mass_kg_m2"] = .25.into(); value["authoritative"]["internal_debit_energy_j_m2"] = 2.0.into(); value["authoritative"]["internal_credit_energy_j_m2"] = 2.0.into();
    value["diagnostics"]["gross_freeze_kg_m2"] = .1.into();
    for (key, amount) in [("mass_scale_kg_m2", 3.5), ("liquid_scale_kg_m2", 3.5), ("ice_scale_kg_m2", .2), ("energy_scale_j_m2", 333604.)] { value["residuals"][key] = amount.into(); }
    for (key, amount) in [("mass_scale_kg_m2", 7.9), ("liquid_scale_kg_m2", 3.5), ("ice_scale_kg_m2", 4.6), ("energy_scale_j_m2", 667404.)] { value["cold_snow"]["combined_residuals"][key] = amount.into(); }
    value
}
#[test]
fn v3_raw_ground_accepts_nonzero_hydraulic_edge_and_transport_phase() { assert!(validate_v3_phase_body(&v3_nonzero_edge_transport_fixture()).is_ok()); }
#[test]
fn v3_raw_ground_rejects_nonzero_edge_authoritative_and_footer_aliases() {
    let valid = v3_nonzero_edge_transport_fixture(); let mut auth = valid.clone(); auth["authoritative"]["internal_credit_energy_j_m2"] = 2.1.into(); assert!(validate_v3_phase_body(&auth).is_err());
    let mut footer = valid; footer["residuals"]["energy_j_m2"] = .1.into(); footer["cold_snow"]["combined_residuals"]["energy_j_m2"] = .1.into(); assert!(validate_v3_phase_body(&footer).is_err());
}
#[test]
fn v3_raw_ground_rejects_detached_closed_clock_and_vapor_alias() {
    let valid = v3_nonzero_edge_transport_fixture(); let mut detached = valid.clone(); add_soil_state(&mut detached["diagnostics"]["hourly"][0]["post_state"], 0, .25, .35, -.1, 2.); assert!(validate_v3_phase_body(&detached).is_err());
    let mut vapor = valid; vapor["diagnostics"]["hourly"][0]["ledger"]["vapor_energy_in_j_m2"] = 1.0.into(); vapor["diagnostics"]["vapor_energy_in_j_m2"] = 1.0.into(); assert!(validate_v3_phase_body(&vapor).is_err());
}
#[test]
fn v3_raw_ground_rejects_wb14_ingress_and_floor_partition_aliases() {
    let valid = v3_nonzero_edge_transport_fixture();
    let mut ingress = valid.clone(); ingress["diagnostics"]["wb14_partitions"][0]["ingress_kg_m2"] = .1.into();
    assert!(validate_v3_phase_body(&ingress).is_err());
    let mut floor = valid; floor["diagnostics"]["wb14_partitions"][0]["runoff_j_m2"] = .1.into();
    assert!(validate_v3_phase_body(&floor).is_err());
}
