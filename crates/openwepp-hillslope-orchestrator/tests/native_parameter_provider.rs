#![allow(clippy::excessive_precision, clippy::unreadable_literal)] // Frozen binary64 reference values retain independent artifact precision.

use openwepp_hillslope_orchestrator::{
    CuratedRmeLayer, DeclaredHydraulicLayer, DeclaredHydraulicProfile, DirectLaneConstructorInputs,
    DirectRunConstructorInputs, DirectRunFrame, DirectRunIdentity, DirectSubsurfaceLayerState,
    HydraulicContentBasis, HydraulicDeclaration, HydraulicVolumeConvention,
    NativeGroundMassTemperatureSeed, NativeParameterError, produce_rme_douglas_fir_nrp1,
    produce_rme_modeled_native_initial_column, project_native_ground_mass_temperature_seed,
    project_native_ground_soil_phases,
};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};

const GRID: [(f64, f64, f64, f64); 10] = [
    (0.05, 1.36, 50.65, 21.40),
    (0.05, 1.14, 43.79, 21.30),
    (0.10, 2.21, 31.48, 21.23),
    (0.10, 1.99, 41.92, 23.61),
    (0.20, 3.42, 39.68, 26.20),
    (0.20, 2.24, 42.76, 26.06),
    (0.20, 1.13, 47.21, 28.83),
    (0.15, 0.24, 5.22, 70.87),
    (0.17, 0.24, 2.38, 78.31),
    (0.20, 0.19, 5.43, 73.35),
];

const HYDRAULICS: [(f64, f64, f64); 10] = [
    (0.45, 0.31, 0.12),
    (0.44, 0.30, 0.11),
    (0.43, 0.29, 0.10),
    (0.42, 0.28, 0.095),
    (0.41, 0.27, 0.09),
    (0.40, 0.26, 0.085),
    (0.39, 0.25, 0.08),
    (0.38, 0.24, 0.075),
    (0.37, 0.23, 0.07),
    (0.36, 0.22, 0.065),
];

// Rounded binary64 views of the independent 80-digit reconstruction retained at
// package artifacts/native-parameter-independent-reference-20261212.json.
const REFERENCE: [(f64, f64, f64, f64, f64); 10] = [
    (
        2266195.714514493,
        5.630034954358618,
        0.1725481275751546,
        4.021484590253505,
        0.7518555095024124,
    ),
    (
        2262593.6235035514,
        5.713764208137845,
        0.18357154510484437,
        3.804151104542335,
        0.7839080116289873,
    ),
    (
        2277154.8415860366,
        5.380821912350598,
        0.19049899884674227,
        3.584741557509966,
        0.8199201997596016,
    ),
    (
        2263365.711652913,
        5.696966447546045,
        0.1998020097245593,
        3.5310092894408615,
        0.803961206616371,
    ),
    (
        2265695.1935920785,
        5.644506585400028,
        0.2104971379552815,
        3.4741217306525583,
        0.7883870444261644,
    ),
    (
        2248982.8475622023,
        6.028638830393669,
        0.2264475718815691,
        3.413782767077904,
        0.7732889526291358,
    ),
    (
        2237372.4528082386,
        6.295936952211387,
        0.2429621234842685,
        3.3496559493926196,
        0.7587767324771116,
    ),
    (
        2369001.417754279,
        3.2855591819404147,
        0.2581794023014776,
        3.281356805538786,
        0.7449838530905786,
    ),
    (
        2378750.820216358,
        3.0625552079378707,
        0.2678503360905882,
        3.2084431289113844,
        0.7320744290077302,
    ),
    (
        2368255.8194680414,
        3.3028123645204757,
        0.27848394774359435,
        3.1304025132074048,
        0.7202529387711071,
    ),
];

// Independent decimal reconstruction at package artifacts/model/decimal.log.
// These binary64 literals are checked within a narrow ULP bound because Rust
// evaluates the same contract arithmetic through platform libm operations.
const MODELED_REFERENCE: [(f64, f64, f64, f64, f64, f64); 10] = [
    (
        0.51662873734356556,
        0.29542942489638316,
        0.162459572945908,
        0.0000086165425380074161,
        14.771471244819158,
        5756666.2674218741,
    ),
    (
        0.55560703339633872,
        0.31997101105833584,
        0.1678167839629336,
        0.0000095173651907803464,
        15.998550552916792,
        6170828.3841458530,
    ),
    (
        0.53530906331681062,
        0.31645661352127931,
        0.15251164705266824,
        0.0000083980191845940307,
        31.645661352127931,
        11971248.069445818,
    ),
    (
        0.50426717783379259,
        0.30280453775735019,
        0.1637009249551480,
        0.0000066119972364276916,
        30.280453775735019,
        11519518.618931827,
    ),
    (
        0.50662841067288824,
        0.31961031864904280,
        0.1783890973756528,
        0.0000049465667721811374,
        63.922063729808560,
        23925973.450865144,
    ),
    (
        0.43054330352983529,
        0.27696744063947993,
        0.15696563341248720,
        0.0000031259512468613611,
        55.393488127895986,
        20751890.462340875,
    ),
    (
        0.41090685471031162,
        0.27218807820398637,
        0.16481442310118296,
        0.0000024838721245893169,
        54.437615640797274,
        20448938.740615987,
    ),
    (
        0.25170348154036880,
        0.20612292176115789,
        0.18034342499229424,
        0.00000020822371391500615,
        30.918438264173684,
        12080662.930003075,
    ),
    (
        0.25382176553512048,
        0.20812349112547264,
        0.1952579023072968,
        0.00000020342951687178941,
        35.380993491330349,
        13647616.975915231,
    ),
    (
        0.21835016253666229,
        0.18106522048211189,
        0.1614886380107980,
        0.00000014642494861422687,
        36.213044096422378,
        14219643.249422724,
    ),
];

fn declared_hydraulics() -> DeclaredHydraulicProfile {
    DeclaredHydraulicProfile::new(
        HydraulicDeclaration::new(
            "test-only-declared-external-absolute-volumetric-v1",
            "OFE-ground",
            HydraulicContentBasis::AbsoluteVolumetric,
            HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
            "absolute volumetric water content; coarse and entrapped-air convention declared by test only",
        ),
        GRID.into_iter()
            .zip(HYDRAULICS)
            .enumerate()
            .map(
                |(index, ((thickness_m, _, _, _), (porosity, fc_33_kpa, wp_1500_kpa)))| {
                    DeclaredHydraulicLayer::new(
                        index,
                        thickness_m,
                        porosity,
                        fc_33_kpa,
                        wp_1500_kpa,
                    )
                },
            )
            .collect(),
    )
}

fn close_ulp(actual: f64, expected: f64, max_ulp: u64) {
    assert!(actual.is_finite() && expected.is_finite());
    let distance = actual.to_bits().abs_diff(expected.to_bits());
    assert!(
        distance <= max_ulp,
        "{actual} != {expected}; {distance} ULP > {max_ulp}"
    );
}

fn close_relative(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= expected.abs() * relative,
        "{actual} != {expected}"
    );
}

fn assert_curated_grid(curated: &[CuratedRmeLayer]) {
    let expected: [(&str, f64, f64, f64, f64, f64, f64); 10] = [
        ("IERCO00X4", 0.0, 0.05, 0.05, 1.36, 0.5065, 0.2140),
        ("IERCO00X5", 0.05, 0.10, 0.05, 1.14, 0.4379, 0.2130),
        ("IERCO00X6", 0.10, 0.20, 0.10, 2.21, 0.3148, 0.2123),
        ("IERCO00X7", 0.20, 0.30, 0.10, 1.99, 0.4192, 0.2361),
        ("IERCO00X8", 0.30, 0.50, 0.20, 3.42, 0.3968, 0.2620),
        ("IERCO00X9", 0.50, 0.70, 0.20, 2.24, 0.4276, 0.2606),
        ("IERCO00XA", 0.70, 0.90, 0.20, 1.13, 0.4721, 0.2883),
        ("IERCO00XB", 0.90, 1.05, 0.15, 0.24, 0.0522, 0.7087),
        ("IERCO00XC", 1.05, 1.22, 0.17, 0.24, 0.0238, 0.7831),
        ("IERCO00XD", 1.22, 1.42, 0.20, 0.19, 0.0543, 0.7335),
    ];
    assert_eq!(curated.len(), expected.len());
    for (source, (sample_id, top, bottom, thickness, carbon, sand, clay)) in
        curated.iter().zip(expected)
    {
        assert_eq!(source.sample_id(), sample_id);
        assert_eq!(source.top_m().to_bits(), top.to_bits());
        assert_eq!(source.bottom_m().to_bits(), bottom.to_bits());
        assert_eq!(source.thickness_m().to_bits(), thickness.to_bits());
        assert_eq!(source.carbon_kg_m2().to_bits(), carbon.to_bits());
        assert_eq!(source.sand_fraction().to_bits(), sand.to_bits());
        assert_eq!(source.clay_fraction().to_bits(), clay.to_bits());
    }
}

#[test]
fn rme_singleton_reconstructs_all_model_parameters_and_retains_provenance() {
    let result = produce_rme_douglas_fir_nrp1(declared_hydraulics()).expect("valid producer");
    let parameters = result.parameters();
    let provenance = result.provenance();
    assert_eq!(parameters.soil_depth_m.len(), GRID.len());
    assert_eq!(provenance.profile_id(), "IERCO00TW");
    assert_eq!(
        provenance.archive_sha256(),
        "5b84775f94b0a6d3b742a449e642d04caa2d22348ca753a89ac34782280f8fb4"
    );
    assert_eq!(
        provenance.member_sha256(),
        "625f95aa98df8ae7667b522628df9dd841eb8edc7e4b9c89870be7f3ceb342f5"
    );
    assert_eq!(provenance.hydraulic_profile().layers().len(), 10);
    assert_eq!(
        provenance.hydraulic_profile().declaration().area_id(),
        "OFE-ground"
    );
    assert_eq!(
        provenance.hydraulic_profile().layers()[0]
            .field_capacity_33_kpa()
            .to_bits(),
        0.31_f64.to_bits()
    );
    assert!(
        result
            .limitations()
            .iter()
            .any(|x| x.contains("not site-calibrated"))
    );
    assert!(result.limitations().iter().any(|x| x.contains("2.55")));
    assert_eq!(parameters.litter_depth_m.to_bits(), 0.03_f64.to_bits());
    assert_eq!(
        parameters.litter_dry_density_kg_m3.to_bits(),
        45.0_f64.to_bits()
    );
    assert_eq!(
        parameters.litter_specific_heat_j_kg_k.to_bits(),
        1926.0_f64.to_bits()
    );

    let carbon_total: f64 = GRID.iter().map(|(_, carbon, _, _)| carbon).sum();
    close_relative(carbon_total, 14.16, 1.0e-14);
    assert_eq!(
        provenance.curated_json_sha256(),
        "bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929"
    );
    assert_curated_grid(provenance.curated_layers());
    for (index, ((dz, _, _, _), (phi, _, _))) in GRID.into_iter().zip(HYDRAULICS).enumerate() {
        let (cp, solid_k, dry_k, b, psi) = REFERENCE[index];
        assert_eq!(parameters.soil_depth_m[index].to_bits(), dz.to_bits());
        assert_eq!(parameters.soil_porosity[index].to_bits(), phi.to_bits());
        close_ulp(parameters.soil_solid_k_w_m_k[index], solid_k, 16);
        close_ulp(parameters.soil_dry_k_w_m_k[index], dry_k, 16);
        close_ulp(parameters.soil_solid_heat_capacity_j_m3_k[index], cp, 16);
        close_ulp(parameters.soil_b[index], b, 16);
        close_ulp(parameters.soil_suction_m[index], psi, 32);
    }
}

#[test]
fn declared_hydraulic_evidence_is_not_site_qualification_and_invalid_tuples_fail_closed() {
    let invalid = DeclaredHydraulicProfile::new(
        HydraulicDeclaration::new(
            "test-only-declared-external-absolute-volumetric-v1",
            "OFE-ground",
            HydraulicContentBasis::AbsoluteVolumetric,
            HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
            "absolute volumetric water content; coarse and entrapped-air convention declared by test only",
        ),
        HYDRAULICS
            .into_iter()
            .enumerate()
            .map(|(index, (porosity, _, wp))| {
                DeclaredHydraulicLayer::new(index, GRID[index].0, porosity, wp, wp)
            })
            .collect(),
    );
    assert!(!invalid.declaration().is_site_qualified());
    assert!(matches!(
        produce_rme_douglas_fir_nrp1(invalid),
        Err(NativeParameterError::HydraulicDomain { .. })
    ));
}

#[test]
fn declared_hydraulic_provenance_basis_area_and_grid_fail_closed() {
    let valid_layers = || {
        HYDRAULICS
            .into_iter()
            .enumerate()
            .map(|(index, (phi, fc, wp))| {
                DeclaredHydraulicLayer::new(index, GRID[index].0, phi, fc, wp)
            })
            .collect()
    };
    for (declaration, expected) in [
        (
            HydraulicDeclaration::new(
                "",
                "OFE-ground",
                HydraulicContentBasis::AbsoluteVolumetric,
                HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
                "test convention",
            ),
            NativeParameterError::HydraulicDeclaration,
        ),
        (
            HydraulicDeclaration::new(
                "test",
                "other-area",
                HydraulicContentBasis::AbsoluteVolumetric,
                HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
                "test convention",
            ),
            NativeParameterError::HydraulicDeclaration,
        ),
        (
            HydraulicDeclaration::new(
                "test",
                "OFE-ground",
                HydraulicContentBasis::StorageAboveResidual,
                HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
                "test convention",
            ),
            NativeParameterError::HydraulicBasis,
        ),
        (
            HydraulicDeclaration::new(
                "test",
                "OFE-ground",
                HydraulicContentBasis::AbsoluteVolumetric,
                HydraulicVolumeConvention::FineEarthOnly,
                "test convention",
            ),
            NativeParameterError::HydraulicBasis,
        ),
        (
            HydraulicDeclaration::new(
                "test",
                "OFE-ground",
                HydraulicContentBasis::AbsoluteVolumetric,
                HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
                "",
            ),
            NativeParameterError::HydraulicDeclaration,
        ),
    ] {
        assert_eq!(
            produce_rme_douglas_fir_nrp1(DeclaredHydraulicProfile::new(
                declaration,
                valid_layers()
            )),
            Err(expected)
        );
    }
    let wrong_index = DeclaredHydraulicProfile::new(
        HydraulicDeclaration::new(
            "test",
            "OFE-ground",
            HydraulicContentBasis::AbsoluteVolumetric,
            HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
            "test convention",
        ),
        HYDRAULICS
            .into_iter()
            .enumerate()
            .map(|(index, (phi, fc, wp))| {
                DeclaredHydraulicLayer::new(index + 1, GRID[index].0, phi, fc, wp)
            })
            .collect(),
    );
    assert!(matches!(
        produce_rme_douglas_fir_nrp1(wrong_index),
        Err(NativeParameterError::HydraulicGrid { .. })
    ));
}

#[test]
fn retention_domain_boundary_and_representability_guards_are_typed() {
    let make = |phi, fc, wp| {
        DeclaredHydraulicProfile::new(
            HydraulicDeclaration::new(
                "test",
                "OFE-ground",
                HydraulicContentBasis::AbsoluteVolumetric,
                HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
                "test convention",
            ),
            HYDRAULICS
                .into_iter()
                .enumerate()
                .map(|(index, (_, prior_fc, prior_wp))| {
                    let (layer_phi, layer_fc, layer_wp) = if index == 0 {
                        (phi, fc, wp)
                    } else {
                        (HYDRAULICS[index].0, prior_fc, prior_wp)
                    };
                    DeclaredHydraulicLayer::new(index, GRID[index].0, layer_phi, layer_fc, layer_wp)
                })
                .collect(),
        )
    };
    let wp_below_fc = f64::from_bits(0x3fdfffffffffffff);
    let at_porosity =
        produce_rme_douglas_fir_nrp1(make(0.5, 0.5, wp_below_fc)).expect("FC equals phi");
    close_ulp(
        at_porosity.parameters().soil_suction_m[0],
        33000.0 / (1000.0 * 9.80616),
        1,
    );
    assert!(
        produce_rme_douglas_fir_nrp1(make(f64::from_bits(0x3fe0000000000001), 0.5, wp_below_fc))
            .is_ok()
    );
    assert!(matches!(
        produce_rme_douglas_fir_nrp1(make(0.6, 0.5, wp_below_fc)),
        Err(NativeParameterError::Arithmetic { index: 0 })
    ));
    assert!(matches!(
        produce_rme_douglas_fir_nrp1(make(0.5, 0.5, 0.5)),
        Err(NativeParameterError::HydraulicDomain { index: 0 })
    ));
    for (phi, fc, wp) in [
        (f64::NAN, 0.31, 0.12),
        (0.45, f64::NAN, 0.12),
        (0.45, 0.31, f64::NAN),
        (0.45, f64::INFINITY, 0.12),
        (0.45, 0.31, f64::NEG_INFINITY),
        (0.45, 0.46, 0.12),
        (0.45, 0.31, 0.0),
    ] {
        assert!(matches!(
            produce_rme_douglas_fir_nrp1(make(phi, fc, wp)),
            Err(NativeParameterError::HydraulicDomain { index: 0 })
        ));
    }
}

#[test]
fn produced_parameters_feed_canonical_native_seed_projection_without_a_runner_caller() {
    let result = produce_rme_douglas_fir_nrp1(declared_hydraulics()).expect("valid producer");
    let water = vec![AreaMass::try_new(10.0).expect("test mass"); 10];
    let temperature = vec![TemperatureKelvin::try_new(280.0).expect("test temperature"); 10];
    let state = project_native_ground_mass_temperature_seed(
        result.parameters(),
        &NativeGroundMassTemperatureSeed {
            litter_total_water: AreaMass::try_new(0.0).expect("test mass"),
            litter_temperature: TemperatureKelvin::try_new(280.0).expect("test temperature"),
            litter_liquid_fraction_at_freezing: None,
            soil_total_water: water,
            soil_temperature: temperature,
        },
    )
    .expect("canonical warm seed projection");
    let p = result.parameters();
    let expected = p.soil_depth_m[0]
        * (1.0 - p.soil_porosity[0])
        * p.soil_solid_heat_capacity_j_m3_k[0]
        * (280.0 - 273.15)
        + 10.0 * (333600.0 + 4218.0 * (280.0 - 273.15));
    close_relative(state.soil[0].enthalpy.as_j_m2(), expected, 1.0e-12);
    let phases = project_native_ground_soil_phases(&state, p).expect("warm phase reconstruction");
    assert_eq!(phases[0].liquid.as_kg_m2().to_bits(), 10.0_f64.to_bits());
    assert_eq!(phases[0].ice.as_kg_m2().to_bits(), 0.0_f64.to_bits());
}

#[test]
fn modeled_rme_column_reconstructs_saxton_rawls_fc_overlap_and_enters_direct() {
    let modeled = produce_rme_modeled_native_initial_column().expect("adopted modeled RME column");
    assert_eq!(
        modeled.hydraulic_method(),
        "Saxton-Rawls-2006-Table-1-volume-gravel-random-inclusion-isotropic-v1"
    );
    assert_eq!(
        modeled.analysis_sha256(),
        "40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8"
    );
    assert_eq!(modeled.modeled_hydraulics().len(), 10);
    let h = &modeled.modeled_hydraulics()[0];
    let sand = 0.5065;
    let clay = 0.2140;
    let om = 8.17;
    let gravel = 0.1086;
    let wp_t = -0.024 * sand + 0.487 * clay + 0.006 * om + 0.005 * sand * om - 0.013 * clay * om
        + 0.068 * sand * clay
        + 0.031;
    let wp = wp_t + (0.14 * wp_t - 0.02);
    let fc_t = -0.251 * sand + 0.195 * clay + 0.011 * om + 0.006 * sand * om - 0.027 * clay * om
        + 0.452 * sand * clay
        + 0.299;
    let fc = fc_t + (1.283 * fc_t * fc_t - 0.374 * fc_t - 0.015);
    let ps_t = 0.278 * sand + 0.034 * clay + 0.022 * om
        - 0.018 * sand * om
        - 0.027 * clay * om
        - 0.584 * sand * clay
        + 0.078;
    let porosity = (1.0 - gravel) * (fc + ps_t + 0.636 * ps_t - 0.107 - 0.097 * sand + 0.043);
    close_ulp(h.porosity(), porosity, 8);
    close_ulp(h.field_capacity_33_kpa(), (1.0 - gravel) * fc, 8);
    close_ulp(h.wilting_point_1500_kpa(), (1.0 - gravel) * wp, 8);
    assert_eq!(
        h.lateral_to_vertical_conductivity_ratio().to_bits(),
        1.0_f64.to_bits()
    );
    assert!(h.saturated_conductivity_m_s() > 0.0);

    let column = modeled.direct_initial_column();
    assert_eq!(column.state.soil.len(), 10);
    assert_eq!(
        column.state.litter.total_water.as_kg_m2().to_bits(),
        0.0_f64.to_bits()
    );
    close_ulp(
        column.state.soil[0].total_water.as_kg_m2(),
        1000.0 * 0.05 * h.field_capacity_33_kpa(),
        4,
    );
    for (index, (hydraulic, expected)) in modeled
        .modeled_hydraulics()
        .iter()
        .zip(MODELED_REFERENCE)
        .enumerate()
    {
        let (porosity, fc, wp, ks, mass, enthalpy) = expected;
        close_ulp(hydraulic.porosity(), porosity, 8);
        close_ulp(hydraulic.field_capacity_33_kpa(), fc, 8);
        close_ulp(hydraulic.wilting_point_1500_kpa(), wp, 8);
        close_ulp(hydraulic.saturated_conductivity_m_s(), ks, 16);
        close_ulp(column.state.soil[index].total_water.as_kg_m2(), mass, 8);
        close_ulp(column.state.soil[index].enthalpy.as_j_m2(), enthalpy, 32);
    }
    close_ulp(column.state.litter.enthalpy.as_j_m2(), 23010.885, 2);
    DirectRunFrame::from_typed_inputs_with_native(
        DirectRunConstructorInputs::new(
            DirectRunIdentity::new(7, 11, 1, 1).expect("identity"),
            vec![DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane")],
        ),
        vec![Some(Box::new(column))],
    )
    .expect("actual Direct native owner admission");
}

#[test]
fn dated_initializer_binds_source_and_all_overlap_energies() {
    use openwepp_hillslope_orchestrator::produce_rme_modeled_native_initial_column_for_analysis as select;
    let may = produce_rme_modeled_native_initial_column().unwrap();
    let june_hash = "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1";
    assert_eq!(select("20240501T00Z", may.analysis_sha256()).unwrap(), may);
    for (cycle, digest) in [
        ("20240501T00Z", june_hash),
        ("20240630T00Z", may.analysis_sha256()),
        ("20240630T00Z", ""),
        ("", june_hash),
        ("20240630T06Z", june_hash),
        ("20240630T00Z ", june_hash),
        ("20240630T00Z", &june_hash.to_uppercase()),
    ] {
        assert_eq!(
            select(cycle, digest),
            Err(NativeParameterError::InitialAnalysis)
        );
    }
    let june = select("20240630T00Z", june_hash).unwrap();
    assert_eq!(june.analysis_sha256(), june_hash);
    assert_eq!(
        june.initial_column_method(),
        "FC33-mass-exact-GFS-temperature-overlap-dry-Napoly-307K-v1"
    );
    assert_eq!(june.modeled_hydraulics(), may.modeled_hydraulics());
    let column = june.direct_initial_column();
    assert_eq!(
        column.source_id,
        "GFS-sflux-20240630T00Z-f000-diagnostic-only"
    );
    assert_eq!(
        may.direct_initial_column().source_id,
        "GFS-sflux-20240501T00Z-f000-diagnostic-only"
    );
    assert_eq!(&column.state, june.state());
    // 52-digit decimal cumulative depth integral in artifacts/dated/vectors.log.
    let heat = [
        7954197.0508991778,
        8381107.0186986877,
        14541316.33528636,
        14096317.642719096,
        28786352.943258118,
        25145301.393631119,
        24873140.240773048,
        15309360.450483741,
        16579001.830890357,
        17618987.088680774,
    ];
    assert_eq!(column.state.soil.len(), heat.len());
    for ((state, expected), may_row) in column.state.soil.iter().zip(heat).zip(MODELED_REFERENCE) {
        close_ulp(state.total_water.as_kg_m2(), may_row.4, 8);
        close_ulp(state.enthalpy.as_j_m2(), expected, 32);
    }
    close_ulp(column.state.litter.enthalpy.as_j_m2(), 88013.385, 2);
    assert_eq!(
        column.state.litter.total_water.as_kg_m2().to_bits(),
        0.0_f64.to_bits()
    );
    DirectRunFrame::from_typed_inputs_with_native(
        DirectRunConstructorInputs::new(
            DirectRunIdentity::new(20240630, 1, 1, 1).unwrap(),
            vec![DirectLaneConstructorInputs::from_topology(0, 1, 1).unwrap()],
        ),
        vec![Some(Box::new(column))],
    )
    .expect("June Direct admission");
}

#[test]
fn modeled_rme_columns_project_all_direct_subsurface_fields_for_both_cycles() {
    use openwepp_hillslope_orchestrator::produce_rme_modeled_native_initial_column_for_analysis as select;

    let columns = [
        produce_rme_modeled_native_initial_column().expect("May modeled column"),
        select(
            "20240630T00Z",
            "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1",
        )
        .expect("June modeled column"),
    ];

    for column in columns {
        let actual = column.direct_subsurface_layers();
        assert_eq!(actual.len(), GRID.len());
        for (index, layer) in actual.iter().enumerate() {
            let (reference_porosity, reference_fc, reference_wp, reference_ks, _, _) =
                MODELED_REFERENCE[index];
            let depth = GRID[index].0;
            let hydraulic = &column.modeled_hydraulics()[index];
            close_ulp(hydraulic.porosity(), reference_porosity, 8);
            close_ulp(hydraulic.field_capacity_33_kpa(), reference_fc, 8);
            close_ulp(hydraulic.wilting_point_1500_kpa(), reference_wp, 8);
            close_ulp(hydraulic.saturated_conductivity_m_s(), reference_ks, 16);
            let expected = DirectSubsurfaceLayerState {
                theta_m: hydraulic.field_capacity_33_kpa() * depth
                    - hydraulic.wilting_point_1500_kpa() * depth,
                field_capacity_m: (hydraulic.field_capacity_33_kpa()
                    - hydraulic.wilting_point_1500_kpa())
                    * depth,
                upper_limit_m: hydraulic.porosity() * depth
                    - hydraulic.wilting_point_1500_kpa() * depth,
                conductivity_m_s: hydraulic.saturated_conductivity_m_s(),
                depth_m: depth,
                residual_theta: hydraulic.wilting_point_1500_kpa(),
                frozen_depth_m: 0.0,
                frozen_water_m: 0.0,
                porosity: hydraulic.porosity(),
                field_capacity_theta: hydraulic.field_capacity_33_kpa(),
                coca: 1.0,
                lateral_conductivity_m_s: hydraulic.saturated_conductivity_m_s(),
            };
            assert_eq!(layer, &expected, "layer {index}");
            assert_eq!(layer.frozen_depth_m.to_bits(), 0);
            assert_eq!(layer.frozen_water_m.to_bits(), 0);
        }
    }
}
