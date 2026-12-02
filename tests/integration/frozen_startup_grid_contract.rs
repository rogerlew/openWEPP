use openwepp_hillslope_orchestrator::{
    StartupSoilSourceLayer, StartupTillageGridError, StartupTillageGridInput,
    project_default_startup_tillage_grid,
};

fn source_layer(
    bottom_depth_m: f64,
    sand: f64,
    clay: f64,
    orgmat: f64,
    theta_fc: f64,
    theta_dr: f64,
    rock: f64,
    cec: f64,
    bulk_density: f64,
    ssc_m_s: f64,
) -> StartupSoilSourceLayer {
    StartupSoilSourceLayer {
        bottom_depth_m,
        thickness_m: 0.2,
        sand_fraction: sand,
        clay_fraction: clay,
        orgmat_fraction: orgmat,
        theta_field_capacity: theta_fc,
        theta_residual: theta_dr,
        rock_fraction: rock,
        cec_meq_100g: cec,
        bulk_density_kg_m3: bulk_density,
        unfrozen_ssc_m_s: ssc_m_s,
    }
}

fn p313_normalized_source_grid() -> Vec<StartupSoilSourceLayer> {
    vec![
        source_layer(
            0.2,
            0.3875,
            0.215,
            0.0125,
            0.306775,
            0.1501,
            0.11,
            13.775,
            1460.0,
            4.166666666666667e-6,
        ),
        source_layer(
            0.4, 0.35, 0.26, 0.01165, 0.33343, 0.17833, 0.169, 21.11, 1442.0, 1e-5,
        ),
        source_layer(
            0.6000000000000001,
            0.35,
            0.26,
            0.004,
            0.331,
            0.1786,
            0.16,
            20.3,
            1550.0,
            1e-5,
        ),
        source_layer(
            0.8, 0.35, 0.26, 0.004, 0.331, 0.1786, 0.16, 20.3, 1550.0, 1e-5,
        ),
        source_layer(
            1.0, 0.54, 0.1555, 0.001625, 0.218805, 0.114, 0.1505, 12.32, 1616.5, 2.9e-5,
        ),
        source_layer(
            1.2, 0.55, 0.15, 0.0015, 0.2129, 0.1106, 0.15, 11.9, 1620.0, 3e-5,
        ),
    ]
}

#[test]
fn p313_default_startup_projects_normalized_source_before_scon_and_keeps_frost_inactive() {
    let output = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: p313_normalized_source_grid(),
        parsed_ksflag: 0,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect("p313 normalized source grid has the admitted default startup route");

    assert_eq!(output.source_grid.layers.len(), 6);
    assert_eq!(
        output.source_grid.layers[2].bottom_depth_m,
        0.6000000000000001
    );
    assert_eq!(output.pre_scon_simulation_grid.layers.len(), 7);
    assert_eq!(
        output
            .pre_scon_simulation_grid
            .layers
            .iter()
            .map(|layer| layer.thickness_m)
            .collect::<Vec<_>>(),
        vec![0.10, 0.10, 0.20, 0.20, 0.20, 0.20, 0.20],
    );

    // Independent oracle: INPUT's first normalized 0.2 m interval is copied
    // into both default TILAGE layers before geometry-dependent SCON.
    for layer in &output.pre_scon_simulation_grid.layers[..2] {
        assert!((layer.sand_fraction - 0.3875).abs() < 1e-15);
        assert!((layer.clay_fraction - 0.215).abs() < 1e-15);
        assert!((layer.orgmat_fraction - 0.0125).abs() < 1e-15);
        assert!((layer.cec_meq_100g - 13.775).abs() < 1e-15);
        assert!((layer.bulk_density_kg_m3 - 1460.0).abs() < 1e-12);
        assert!((layer.unfrozen_ssc_m_s - 4.166666666666667e-6).abs() < 1e-20);
    }
    assert_eq!(
        output
            .pre_scon_simulation_grid
            .layers
            .iter()
            .map(|layer| layer.bottom_depth_m)
            .collect::<Vec<_>>(),
        vec![0.1, 0.2, 0.4, 0.6000000000000001, 0.8, 1.0, 1.2],
    );
    for layer in &output.pre_scon_simulation_grid.layers[..2] {
        assert!((layer.theta_field_capacity - 0.306775).abs() < 1e-15);
        assert!((layer.theta_residual - 0.1501).abs() < 1e-15);
        assert!((layer.rock_fraction - 0.11).abs() < 1e-15);
    }

    assert_eq!(output.effective_ksflag, 0);
    assert!(!output.frost_dispatch_enabled);
    assert!(output.snow_dispatch_remains_independent);
}

#[test]
fn default_projection_is_generic_over_uniform_normalized_source_cardinality() {
    let output = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: p313_normalized_source_grid()[..3].to_vec(),
        parsed_ksflag: 0,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect("every uniform normalized source interval remains available after the split");

    assert_eq!(output.source_grid.layers.len(), 3);
    assert_eq!(output.pre_scon_simulation_grid.layers.len(), 4);
    assert_eq!(
        output
            .pre_scon_simulation_grid
            .layers
            .iter()
            .map(|layer| layer.thickness_m)
            .collect::<Vec<_>>(),
        vec![0.10, 0.10, 0.20, 0.20],
    );
    assert_eq!(
        output.pre_scon_simulation_grid.layers[2].source_layer_index,
        2
    );
    assert_eq!(
        output.pre_scon_simulation_grid.layers[3].source_layer_index,
        3
    );
}

#[test]
fn startup_projection_rejects_non_normalized_geometry_and_nondefault_management() {
    let mut irregular = p313_normalized_source_grid();
    irregular[0].thickness_m = 0.199;
    let irregular_error = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: irregular,
        parsed_ksflag: 0,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect_err("the default route accepts only exact 0.2 m INPUT intervals");
    assert!(matches!(
        irregular_error,
        StartupTillageGridError::InvalidNormalizedSourceGrid { .. }
    ));

    let nondefault_error = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: p313_normalized_source_grid(),
        parsed_ksflag: 0,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.15, 0.30)),
        single_ofe: true,
    })
    .expect_err("nondefault tillage has no admitted startup projection");
    assert!(matches!(
        nondefault_error,
        StartupTillageGridError::UnsupportedStartupTillage { .. }
    ));
}

#[test]
fn startup_projection_fail_closes_when_scon_would_estimate_conductivity() {
    let mut modern_selection = p313_normalized_source_grid();
    // `scon.for:394-395`: for solwpv >= 2006 the inclusive selector is
    // 0.00000010801 mm h^-1, before any .2 mm h^-1 estimated-value floor.
    modern_selection[0].unfrozen_ssc_m_s = 0.00000010801 / 3.6e6;
    let modern_error = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: modern_selection,
        parsed_ksflag: 0,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect_err("the selected SCON estimation branch is not silently approximated");
    assert!(matches!(
        modern_error,
        StartupTillageGridError::UnsupportedSconConductivityEstimation { .. }
    ));

    let mut legacy_selection = p313_normalized_source_grid();
    // The pre-2006 selector is distinct and strict: ssc < .0701 mm h^-1.
    legacy_selection[0].unfrozen_ssc_m_s = 0.0700 / 3.6e6;
    let legacy_error = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: legacy_selection,
        parsed_ksflag: 0,
        solwpv: 2005,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect_err("the legacy selected SCON estimation branch is not silently approximated");
    assert!(matches!(
        legacy_error,
        StartupTillageGridError::UnsupportedSconConductivityEstimation { .. }
    ));
}

#[test]
fn startup_projection_rejects_multi_ofe_and_nonfinite_source_and_keeps_scon_selector_sides() {
    let multi_ofe = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: p313_normalized_source_grid(),
        parsed_ksflag: 1,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: false,
    })
    .expect_err("the selected startup route has one active OFE only");
    assert!(matches!(
        multi_ofe,
        StartupTillageGridError::UnsupportedMultiOfe
    ));

    let mut nonfinite = p313_normalized_source_grid();
    nonfinite[1].bottom_depth_m = f64::NAN;
    let nonfinite = project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: nonfinite,
        parsed_ksflag: 0,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect_err("source coordinates must be finite before TILAGE");
    assert!(matches!(
        nonfinite,
        StartupTillageGridError::InvalidNormalizedSourceGrid { layer_index: 2 }
    ));

    let mut above_modern_selector = p313_normalized_source_grid();
    above_modern_selector[0].unfrozen_ssc_m_s = 0.00000010802 / 3.6e6;
    project_default_startup_tillage_grid(StartupTillageGridInput {
        normalized_source_layers: above_modern_selector,
        parsed_ksflag: 1,
        solwpv: 9002,
        startup_tillage_depths_m: Some((0.10, 0.20)),
        single_ofe: true,
    })
    .expect("a value above the inclusive 2006 selector stays on parsed conductivity");
}
