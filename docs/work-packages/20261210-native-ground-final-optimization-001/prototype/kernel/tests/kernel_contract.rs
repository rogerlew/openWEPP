//! Numerical expected-red obligations for the detached Radau proof.
//!
//! Candidate calls fail today only because the typed implementation is absent.
//! Every comparison below is retained for the implementation gate.

use native_ground_radau_proof::{
    linear_eval, AugmentedDoubleFilter, BlockBanded, BlockBandedRadau10, BranchMetadata, BranchTag,
    ForcingInput, ForwardStage, GeometryInput, LinearInput, PreparedForcing, PreparedGeometry,
    ProjectedLitter, ProjectedSoil, ProjectedState, RadauProofError, RadauResidual,
    StageCoordinate, StageOutput, N_PHYSICAL, N_STAGE,
};
use serde_json::Value;

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual={actual:e}, expected={expected:e}, tolerance={tolerance:e}"
    );
}

fn geometry() -> GeometryInput {
    GeometryInput {
        area_m2: 1.0,
        litter_depth_m: 0.02,
        litter_dry_density_kg_m3: 100.0,
        litter_dry_specific_heat_j_kg_k: 1500.0,
        soil_layer_depths_m: [0.1, 0.2, 0.4],
        soil_porosity: 0.45,
        soil_solid_volumetric_heat_capacity_j_m3_k: 2.0e6,
        soil_saturated_suction_m: 0.2,
        soil_clapp_hornberger_b: 4.0,
        soil_solid_conductivity_w_m_k: 2.5,
        soil_dry_conductivity_w_m_k: 0.2,
        soil_total_water_kg_m2: [20.0, 40.0, 80.0],
    }
}

fn forcing() -> ForcingInput {
    ForcingInput {
        provider_id: "ASSUMED_BARE_ATMOSPHERE".into(),
        canopy_provider_id: None,
        area_id: "assumed_tile_1".into(),
        interval_id: 1,
        start_s: 0.0,
        duration_s: 3600.0,
        temperature_k: 278.304_481_869_954_8,
        specific_humidity_kg_kg: 0.009,
        sw_direct_vis_w_m2: 0.0,
        sw_diffuse_vis_w_m2: 0.0,
        sw_direct_nir_w_m2: 0.0,
        sw_diffuse_nir_w_m2: 0.0,
        lw_down_w_m2: 340.167_280_515_934_64,
        pressure_pa: 101_325.0,
        wind_m_s: 2.0,
        reference_height_m: 2.0,
        displacement_m: 0.0,
        momentum_roughness_m: 0.1,
        ground_roughness_m: 0.01,
        pai: 0.0,
        vis_albedo: 0.2,
        nir_albedo: 0.2,
        emissivity: 0.96,
        rain_kg_m2_s: 0.0,
        ground_snow_kg_m2: 0.0,
        neutral: true,
    }
}

fn stage(z: [f64; N_PHYSICAL]) -> StageCoordinate {
    StageCoordinate { values: z }
}

fn prepared() -> (PreparedGeometry, PreparedForcing) {
    let geometry = must_implement(PreparedGeometry::new(geometry()));
    let forcing = must_implement(PreparedForcing::new(forcing()));
    (geometry, forcing)
}

fn must_implement<T>(result: Result<T, RadauProofError>) -> T {
    match result {
        Ok(value) => value,
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        Err(error) => panic!("candidate returned unexpected error: {error:?}"),
    }
}

fn stage_fixture(y: [f64; N_PHYSICAL], f_y: [f64; N_PHYSICAL]) -> StageOutput {
    StageOutput {
        y,
        f_y,
        projected: ProjectedState {
            litter: ProjectedLitter {
                liquid_kg_m2: y[0],
                ice_kg_m2: 0.0,
                enthalpy_j_m2: y[1],
                temperature_k: 280.0,
            },
            soil: [ProjectedSoil {
                liquid_kg_m2: 1.0,
                ice_kg_m2: 0.0,
                enthalpy_j_m2: 1.0,
                temperature_k: 280.0,
            }; 3],
        },
        receipts: [0.0; 22],
        receipt_names: &native_ground_radau_proof::NAMES,
        jacobian_by_z: [
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0, 0.0],
            [0.0; 5],
            [0.0; 5],
            [0.0; 5],
        ],
        dy_dz: [
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 3.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 4.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 5.0],
        ],
        passive_derivatives: [[1.0; 5]; 22],
        passive_derivative_names: &native_ground_radau_proof::NAMES,
        vapor_modes: [0; 2],
        branches: BranchMetadata {
            litter: BranchTag::Smooth,
            soil: [BranchTag::Smooth; 3],
            vapor: [BranchTag::Smooth; 2],
            conductivity: [BranchTag::Smooth; 3],
        },
    }
}

#[test]
fn physical_packets_cover_warm_frozen_mixed_and_dry_values() {
    let physical: Value = serde_json::from_str(include_str!(
        "../../../../20261209-native-ground-radau-proof-001/inputs/physical.json"
    ))
    .unwrap();
    for id in ["warm_00", "frozen_00", "mixed", "dry", "dry_frozen"] {
        let sample = physical["samples"]
            .as_array()
            .unwrap()
            .iter()
            .find(|sample| sample["case_id"] == id)
            .unwrap();
        let geometry: GeometryInput = serde_json::from_value(physical["geometry"].clone()).unwrap();
        let z: [f64; N_PHYSICAL] = serde_json::from_value(sample["z"].clone()).unwrap();
        let forcing = forcing_from_parts(&sample["forcing"], &physical["boundary"]);
        let output = must_implement(ForwardStage::evaluate(
            &must_implement(PreparedGeometry::new(geometry)),
            &must_implement(PreparedForcing::new(forcing)),
            stage(z),
        ));
        let expected = &sample["expected"];
        let expected_names = [
            "internal_conduction.0",
            "internal_conduction.1",
            "internal_owner_debits.0",
            "internal_owner_debits.1",
            "internal_receiver_credits.0",
            "internal_receiver_credits.1",
            "ledger.ice_energy_in",
            "ledger.ice_energy_out",
            "ledger.ice_in",
            "ledger.ice_out",
            "ledger.liquid_energy_in",
            "ledger.liquid_energy_out",
            "ledger.liquid_in",
            "ledger.liquid_out",
            "ledger.vapor_energy_in",
            "ledger.vapor_energy_out",
            "q_lw",
            "q_sw",
            "sensible",
            "top_conduction",
            "top_litter_debit",
            "top_soil_credit",
        ];
        assert_eq!(output.receipt_names, expected_names);
        assert_eq!(output.passive_derivative_names, expected_names);
        assert_eq!(output.receipts.len(), 22);
        assert_eq!(output.passive_derivatives.len(), 22);
        for index in 0..5 {
            close(
                output.y[index],
                expected["y"][index].as_f64().unwrap(),
                1.0e-8,
            );
            close(
                output.f_y[index],
                expected["f"][index].as_f64().unwrap(),
                1.0e-8,
            );
        }
        close(
            output.projected.litter.temperature_k,
            expected["litter"]["temperature_k"].as_f64().unwrap(),
            1.0e-8,
        );
        for index in 0..3 {
            close(
                output.projected.soil[index].temperature_k,
                expected["soil"][index]["temperature_k"].as_f64().unwrap(),
                1.0e-8,
            );
            close(
                output.projected.soil[index].liquid_kg_m2,
                expected["soil"][index]["liquid_kg_m2"].as_f64().unwrap(),
                1.0e-8,
            );
            close(
                output.projected.soil[index].ice_kg_m2,
                expected["soil"][index]["ice_kg_m2"].as_f64().unwrap(),
                1.0e-8,
            );
        }
        for (index, name) in output.receipt_names.iter().enumerate() {
            close(
                output.receipts[index],
                receipt_value(&expected["receipts"], name),
                1.0e-8,
            );
        }
    }
}

#[test]
fn smooth_stage_fd_compares_returned_tendency_to_returned_analytic_jacobian() {
    let (geometry, forcing) = prepared();
    let center = [0.6, 238_045.980_000_000_13, 281.0, 282.0, 283.0];
    let scales = [1.0, 1.0e5, 10.0, 10.0, 10.0];
    let at = must_implement(ForwardStage::evaluate(&geometry, &forcing, stage(center)));
    for column in 0..N_PHYSICAL {
        let delta = 1.0e-5 * scales[column];
        let mut plus = center;
        let mut minus = center;
        plus[column] += delta;
        minus[column] -= delta;
        let plus = must_implement(ForwardStage::evaluate(&geometry, &forcing, stage(plus)));
        let minus = must_implement(ForwardStage::evaluate(&geometry, &forcing, stage(minus)));
        for row in 0..N_PHYSICAL {
            close(
                at.jacobian_by_z[row][column],
                (plus.f_y[row] - minus.f_y[row]) / (2.0 * delta),
                2.0e-5,
            );
        }
    }
}

#[test]
fn selected_sides_are_bound_to_independent_fixture_not_candidate_fd() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../20261209-native-ground-radau-proof-001/inputs/boundary-derivatives.json"
    ))
    .unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 12);
    for case in cases {
        let input = &case["input"];
        let geometry: GeometryInput = serde_json::from_value(input["geometry"].clone()).unwrap();
        let z: [f64; N_PHYSICAL] = serde_json::from_value(input["z"].clone()).unwrap();
        let geometry = must_implement(PreparedGeometry::new(geometry));
        let forcing = must_implement(PreparedForcing::new(forcing_from_parts(
            &input["forcing"],
            &input["boundary"],
        )));
        let output = must_implement(ForwardStage::evaluate(&geometry, &forcing, stage(z)));
        let branches = &case["expected_branches"];
        assert_eq!(
            output.branches.litter,
            branch(branches["litter"].as_str().unwrap())
        );
        for index in 0..3 {
            assert_eq!(
                output.branches.soil[index],
                branch(branches["soil"][index].as_str().unwrap())
            );
            assert_eq!(
                output.branches.conductivity[index],
                branch(branches["conductivity"][index].as_str().unwrap())
            );
        }
        for index in 0..2 {
            assert_eq!(
                output.branches.vapor[index],
                branch(branches["vapor"][index].as_str().unwrap())
            );
        }
        let rows = case["jacobian_rows"].as_array().unwrap();
        let names: Vec<&str> = case["receipt_names"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry.as_str().unwrap())
            .collect();
        assert_eq!(output.receipt_names, names.as_slice());
        assert_eq!(output.passive_derivative_names, names.as_slice());
        assert_eq!(output.receipts.len(), names.len());
        assert_eq!(output.passive_derivatives.len(), names.len());
        for row in 0..5 {
            assert_row(
                &output.dy_dz[row],
                &rows[row],
                [1.0, 1.0e5, 1.0e7, 2.0e7, 4.0e7][row],
            );
            assert_row(
                &output.jacobian_by_z[row],
                &rows[row + 5],
                [1.0e-3, 1.0e3, 1.0e3, 1.0e3, 1.0e3][row],
            );
        }
        for (row, name) in output.passive_derivative_names.iter().enumerate() {
            let receipt = case["receipt_names"]
                .as_array()
                .unwrap()
                .iter()
                .position(|entry| entry.as_str() == Some(name))
                .unwrap();
            assert_row(
                &output.passive_derivatives[row],
                &rows[receipt + 10],
                receipt_scale(name),
            );
        }
    }
}

fn forcing_from_parts(f: &Value, b: &Value) -> ForcingInput {
    ForcingInput {
        provider_id: b["provider"].as_str().unwrap().into(),
        canopy_provider_id: b
            .get("canopy_provider_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        area_id: b["area_id"].as_str().unwrap().into(),
        interval_id: f["interval_id"].as_u64().unwrap(),
        start_s: f["start_s"].as_f64().unwrap(),
        duration_s: f["duration_s"].as_f64().unwrap(),
        temperature_k: f["temperature_k"].as_f64().unwrap(),
        specific_humidity_kg_kg: f["specific_humidity_kg_kg"].as_f64().unwrap(),
        sw_direct_vis_w_m2: f["sw_direct_vis_w_m2"].as_f64().unwrap(),
        sw_diffuse_vis_w_m2: f["sw_diffuse_vis_w_m2"].as_f64().unwrap(),
        sw_direct_nir_w_m2: f["sw_direct_nir_w_m2"].as_f64().unwrap(),
        sw_diffuse_nir_w_m2: f["sw_diffuse_nir_w_m2"].as_f64().unwrap(),
        lw_down_w_m2: f["lw_down_w_m2"].as_f64().unwrap(),
        pressure_pa: b["pressure_pa"].as_f64().unwrap(),
        wind_m_s: b["wind_m_s"].as_f64().unwrap(),
        reference_height_m: b["reference_height_m"].as_f64().unwrap(),
        displacement_m: b["displacement_m"].as_f64().unwrap(),
        momentum_roughness_m: b["momentum_roughness_m"].as_f64().unwrap(),
        ground_roughness_m: b["ground_roughness_m"].as_f64().unwrap(),
        pai: b["pai"].as_f64().unwrap(),
        vis_albedo: b["vis_albedo"].as_f64().unwrap(),
        nir_albedo: b["nir_albedo"].as_f64().unwrap(),
        emissivity: b["emissivity"].as_f64().unwrap(),
        rain_kg_m2_s: b["rain_kg_m2_s"].as_f64().unwrap(),
        ground_snow_kg_m2: b["ground_snow_kg_m2"].as_f64().unwrap(),
        neutral: b["neutral"].as_bool().unwrap(),
    }
}
fn receipt_value(receipts: &Value, name: &str) -> f64 {
    let mut value = receipts;
    for segment in name.split('.') {
        if let Some(items) = value.as_array() {
            value = &items[segment.parse::<usize>().unwrap()];
        } else {
            value = &value[segment];
        }
    }
    value.as_f64().unwrap()
}
fn branch(name: &str) -> BranchTag {
    match name {
        "Smooth" => BranchTag::Smooth,
        "DryOneSided" => BranchTag::DryOneSided,
        "LitterMixedAtZero" => BranchTag::LitterMixedAtZero,
        "LitterMixedAtLatentLimit" => BranchTag::LitterMixedAtLatentLimit,
        "SoilCappedAtFreezing" => BranchTag::SoilCappedAtFreezing,
        "SoilCappedAtWaterOnset" => BranchTag::SoilCappedAtWaterOnset,
        "VaporDeadBandLower" => BranchTag::VaporDeadBandLower,
        "VaporDeadBandUpper" => BranchTag::VaporDeadBandUpper,
        "ConductivityDryAtSr1e7" => BranchTag::ConductivityDryAtSr1e7,
        "ConductivityWarmZeroAtSr01" => BranchTag::ConductivityWarmZeroAtSr01,
        "SoilDryAtZeroMass" => BranchTag::SoilDryAtZeroMass,
        "ConductivityWarmAtFreezing" => BranchTag::ConductivityWarmAtFreezing,
        other => panic!("unknown fixture branch {other}"),
    }
}
fn receipt_scale(name: &str) -> f64 {
    if name.starts_with("ledger.") && !name.contains("energy") {
        1.0e-3
    } else {
        1.0e3
    }
}
fn assert_row(actual: &[f64; N_PHYSICAL], expected: &Value, row_scale: f64) {
    let column_scales = [1.0, 1.0e5, 10.0, 10.0, 10.0];
    for ((actual, expected), column_scale) in actual
        .iter()
        .zip(expected.as_array().unwrap())
        .zip(column_scales)
    {
        let expected = expected.as_f64().unwrap();
        let actual = actual * column_scale / row_scale;
        let expected = expected * column_scale / row_scale;
        close(
            actual,
            expected,
            1.0e-7 + 2.0e-5 * actual.abs().max(expected.abs()),
        );
    }
}

#[test]
fn radau_residual_is_interleaved_and_uses_evaluated_stages() {
    let stage_one = stage_fixture([1.0, 2.0, 3.0, 4.0, 5.0], [4.0, 3.0, 5.0, 7.0, 11.0]);
    let stage_two = stage_fixture([1.0, 2.0, 3.0, 4.0, 5.0], [4.0, 3.0, 5.0, 7.0, 11.0]);
    let output = must_implement(RadauResidual::evaluate(
        [1.0, 2.0, 3.0, 4.0, 5.0],
        1.0,
        &stage_one,
        &stage_two,
    ));
    close(output.value[0], -4.0 / 3.0, 1.0e-12);
    close(output.value[1], -1.0, 1.0e-12);
    close(output.value[2], -4.0, 1.0e-12);
    close(output.value[3], -3.0, 1.0e-12);
    close(output.value[4], -5.0 / 3.0, 1.0e-12);
    close(output.value[5], -5.0, 1.0e-12);
    close(output.value[6], -7.0 / 3.0, 1.0e-12);
    close(output.value[7], -7.0, 1.0e-12);
    close(output.value[8], -11.0 / 3.0, 1.0e-12);
    close(output.value[9], -11.0, 1.0e-12);
    close(output.jacobian[0][0], 7.0 / 12.0, 1.0e-12);
    close(output.jacobian[0][2], 1.0 / 12.0, 1.0e-12);
    close(output.jacobian[2][0], -3.0 / 4.0, 1.0e-12);
    close(output.jacobian[2][2], 3.0 / 4.0, 1.0e-12);
    close(output.jacobian[3][3], 1.0 / 2.0, 1.0e-12);
    close(output.jacobian[4][4], 3.0, 1.0e-12);
}

#[allow(clippy::needless_range_loop)] // Keep independent Gaussian matrix coordinates explicit.
fn dense_solve(mut matrix: [[f64; N_STAGE]; N_STAGE], mut rhs: [f64; N_STAGE]) -> [f64; N_STAGE] {
    for column in 0..N_STAGE {
        let pivot = (column..N_STAGE)
            .max_by(|&left, &right| {
                matrix[left][column]
                    .abs()
                    .total_cmp(&matrix[right][column].abs())
            })
            .unwrap();
        assert!(matrix[pivot][column].abs() > 1.0e-12);
        matrix.swap(column, pivot);
        rhs.swap(column, pivot);
        for row in (column + 1)..N_STAGE {
            let factor = matrix[row][column] / matrix[column][column];
            for entry in column..N_STAGE {
                matrix[row][entry] -= factor * matrix[column][entry];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    let mut x = [0.0; N_STAGE];
    for row in (0..N_STAGE).rev() {
        x[row] = (rhs[row]
            - ((row + 1)..N_STAGE)
                .map(|column| matrix[row][column] * x[column])
                .sum::<f64>())
            / matrix[row][row];
    }
    x
}

#[test]
fn block_tridiagonal_ten_by_ten_matches_independent_dense_solve() {
    let mut matrix = [[0.0; N_STAGE]; N_STAGE];
    for row in 0..N_STAGE {
        matrix[row][row] = 4.0;
        if row + 1 < N_STAGE {
            matrix[row][row + 1] = -1.0;
            matrix[row + 1][row] = -1.0;
        }
    }
    let rhs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let reference = dense_solve(matrix, rhs);
    let candidate = must_implement(BlockBandedRadau10::factor_solve(matrix, rhs));
    for (actual, expected) in candidate.x.into_iter().zip(reference) {
        close(actual, expected, 1.0e-11);
    }
}

#[test]
fn filter_five_by_five_core_matches_independent_dense_solve() {
    let matrix = [
        [2.0, -1.0, 0.0, 0.0, 0.0],
        [-1.0, 2.0, -1.0, 0.0, 0.0],
        [0.0, -1.0, 2.0, -1.0, 0.0],
        [0.0, 0.0, -1.0, 2.0, -1.0],
        [0.0, 0.0, 0.0, -1.0, 2.0],
    ];
    let rhs = [1.0, 2.0, 3.0, 4.0, 5.0];
    let candidate = must_implement(BlockBanded::factor_solve(matrix, rhs));
    let reference = [35.0 / 6.0, 32.0 / 3.0, 81.0 / 6.0, 40.0 / 3.0, 55.0 / 6.0];
    for (actual, expected) in candidate.x.into_iter().zip(reference) {
        close(actual, expected, 1.0e-11);
    }
}

#[test]
fn pivot_failures_are_typed_and_unimplemented_is_not_accepted() {
    let zero = [[0.0; N_STAGE]; N_STAGE];
    match BlockBandedRadau10::factor_solve(zero, [0.0; N_STAGE]) {
        Err(RadauProofError::BlockPivotFailure { block, pivot }) => {
            assert_eq!((block, pivot), (0, 0));
        }
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected typed block pivot failure, got {other:?}"),
    }
}

#[test]
fn threshold_pivot_failure_preserves_fixed_row_scale() {
    let mut threshold = [[0.0; N_STAGE]; N_STAGE];
    for (index, row) in threshold.iter_mut().enumerate() {
        row[index] = 1.0;
    }
    threshold[0][0] = 1.0;
    threshold[0][1] = 1.0;
    threshold[1][0] = 1.0;
    threshold[1][1] = 1.0 + 64.0 * f64::EPSILON;
    match BlockBandedRadau10::factor_solve(threshold, [0.0; N_STAGE]) {
        Err(RadauProofError::BlockPivotFailure { block, pivot }) => {
            assert_eq!((block, pivot), (0, 1));
        }
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected fixed-scale threshold failure, got {other:?}"),
    }
}

#[test]
fn filter_uses_explicit_diagonal_and_passive_fixture() {
    let jacobian = [
        [-1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, -2.0, 0.0, 0.0, 0.0],
        [0.0; 5],
        [0.0; 5],
        [0.0; 5],
    ];
    let output = must_implement(AugmentedDoubleFilter::apply(
        1.0,
        jacobian,
        &[[3.0, 0.0, 0.0, 0.0, 0.0]],
        [1.0, 2.0, 0.0, 0.0, 0.0],
        &[4.0],
    ));
    close(output.filtered_y[0], 2.0, 1.0e-12);
    close(output.filtered_y[1], 16.0 / 9.0, 1.0e-12);
    close(output.filtered_receipts[0], 50.0, 1.0e-12);
}

#[test]
fn scalar_linear_diagnostic_has_frozen_radau_and_passive_identity() {
    let output = must_implement(linear_eval(LinearInput {
        h: 1.0,
        a: [
            [-1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0; 5],
            [0.0; 5],
            [0.0; 5],
            [0.0; 5],
        ],
        b: [0.0; 5],
        k_receipts: vec![[2.0, 0.0, 0.0, 0.0, 0.0]],
        c_receipts: vec![0.0],
        y0: [1.0, 0.0, 0.0, 0.0, 0.0],
        a0: vec![3.0],
    }));
    close(output.high_y[0], 4.0 / 11.0, 1.0e-12);
    close(output.raw_defect_y[0], 1.0 / 44.0, 1.0e-12);
    close(output.estimated_error_y[0], 1.0 / 22.0, 1.0e-12);
    close(output.passive_receipts[0], 47.0 / 11.0, 1.0e-12);
    close(output.raw_defect_receipts[0], -1.0 / 22.0, 1.0e-12);
    close(output.estimated_error_receipts[0], -1.0 / 11.0, 1.0e-12);
}

#[test]
fn singular_filter_is_typed_and_unimplemented_is_not_accepted() {
    let mut singular = [[0.0; N_PHYSICAL]; N_PHYSICAL];
    singular[0][0] = 1.0;
    match AugmentedDoubleFilter::apply(1.0, singular, &[], [1.0; N_PHYSICAL], &[]) {
        Err(RadauProofError::FilterPivotFailure { block, pivot }) => {
            assert_eq!((block, pivot), (0, 0));
        }
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected typed filter pivot failure, got {other:?}"),
    }
}

#[test]
fn invalid_input_is_typed_and_unimplemented_is_not_accepted() {
    let mut invalid = forcing();
    invalid.pressure_pa = f64::NAN;
    match PreparedForcing::new(invalid) {
        Err(RadauProofError::InvalidInput { field }) => assert_eq!(field, "pressure_pa"),
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected invalid-input guard, got {other:?}"),
    }
}

#[test]
fn litter_capacity_stage_is_typed_invalid_input() {
    let (geometry, forcing) = prepared();
    match ForwardStage::evaluate(&geometry, &forcing, stage([2.41, 1.0, 281.0, 282.0, 283.0])) {
        Err(RadauProofError::InvalidInput { .. }) => {}
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected typed capacity invalid input, got {other:?}"),
    }
}

#[test]
fn residual_nonpositive_h_and_finite_source_overflow_are_typed() {
    let stage = stage_fixture([1.0, 2.0, 3.0, 4.0, 5.0], [4.0, 3.0, 5.0, 7.0, 11.0]);
    for h in [0.0, -1.0] {
        match RadauResidual::evaluate([1.0, 2.0, 3.0, 4.0, 5.0], h, &stage, &stage) {
            Err(RadauProofError::InvalidInput { .. }) => {}
            Err(RadauProofError::Unimplemented { operation }) => {
                panic!("expected-red: {operation} intentionally unimplemented")
            }
            other => panic!("expected typed nonpositive-h input, got {other:?}"),
        }
    }
    match RadauResidual::evaluate([1.0, 2.0, 3.0, 4.0, 5.0], 1.0e308, &stage, &stage) {
        Err(RadauProofError::NonFiniteResidual { .. }) => {}
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected typed residual overflow, got {other:?}"),
    }
}

#[test]
fn dry_freezing_intersection_is_a_typed_nondifferentiable_stage() {
    let (geometry, forcing) = prepared();
    match ForwardStage::evaluate(&geometry, &forcing, stage([0.0, 0.0, 281.0, 282.0, 283.0])) {
        Err(RadauProofError::NondifferentiableStage { stage, branch }) => {
            assert_eq!((stage, branch), (0, "dry_freezing_intersection"))
        }
        Err(RadauProofError::Unimplemented { operation }) => {
            panic!("expected-red: {operation} intentionally unimplemented")
        }
        other => panic!("expected typed nondifferentiable stage, got {other:?}"),
    }
}

#[test]
fn inherited_provenance_geometry_and_finite_capacity_guards() {
    let mut f = forcing();
    f.pai = 1.;
    assert!(matches!(
        PreparedForcing::new(f.clone()),
        Err(RadauProofError::InvalidInput { .. })
    ));
    f.canopy_provider_id = Some("declared_external_canopy".into());
    assert!(PreparedForcing::new(f).is_ok());
    let mut f = forcing();
    f.displacement_m = -1.;
    assert!(matches!(
        PreparedForcing::new(f),
        Err(RadauProofError::InvalidInput { .. })
    ));
    let mut f = forcing();
    f.reference_height_m = 0.;
    assert!(matches!(
        PreparedForcing::new(f),
        Err(RadauProofError::InvalidInput { .. })
    ));
    let mut g = geometry();
    g.litter_depth_m = 1e305;
    g.litter_dry_density_kg_m3 = 1e-150;
    g.litter_dry_specific_heat_j_kg_k = 1e-150;
    assert!(matches!(
        PreparedGeometry::new(g),
        Err(RadauProofError::InvalidInput { .. })
    ));
}
