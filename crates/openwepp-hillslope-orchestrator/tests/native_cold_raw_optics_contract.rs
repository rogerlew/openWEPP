//! Contract controls for SC-NATIVEPARAM-001 r16 / SC-NATIVEGROUND-001 r36.

use openwepp_hillslope_orchestrator::{
    ColdRawBasis, ColdThermalForcing, ColdThermalPrepared, prepare_cold_thermal_optics,
};

#[test]
fn embedded_basis_projects_actual_sky_and_material_temperatures() {
    let basis = ColdRawBasis::embedded().expect("contract basis is installed");
    let cold_sky = prepare_cold_thermal_optics(
        &basis,
        ColdThermalForcing::new(7.5, 0.0125, 270.0, 265.0, 250.0).expect("domain"),
    )
    .expect("raw thermal projection");
    let warm_sky = prepare_cold_thermal_optics(
        &basis,
        ColdThermalForcing::new(7.5, 0.0125, 270.0, 265.0, 300.0).expect("domain"),
    )
    .expect("raw thermal projection");

    assert!(cold_sky.snow_lw_w_m2.is_finite());
    assert!(cold_sky.litter_lw_w_m2.is_finite());
    assert!((cold_sky.snow_lw_w_m2 + 1.246_474_521_320_871_9).abs() < 1e-11);
    assert!((cold_sky.litter_lw_w_m2 + 54.857_077_195_928_63).abs() < 1e-10);
    assert!((warm_sky.snow_lw_w_m2 - 1.698_103_119_414_268_4).abs() < 1e-11);
    assert!((warm_sky.litter_lw_w_m2 - 170.578_618_458_305_53).abs() < 1e-10);
    assert!(warm_sky.snow_lw_w_m2 > cold_sky.snow_lw_w_m2);
    assert!(warm_sky.litter_lw_w_m2 > cold_sky.litter_lw_w_m2);
}

#[test]
fn prepared_17_temperature_response_matches_raw_control() {
    let basis = ColdRawBasis::embedded().expect("contract basis");
    let prepared = ColdThermalPrepared::from_actual_longwave(
        basis,
        0.0125,
        5.670_374_419_184_429_4e-8 * 250.0_f64.powi(4),
    )
    .expect("17-node preparation");
    let got = prepared
        .evaluate(7.5, 270.0, 265.0)
        .expect("prepared response");
    assert!((got.snow_lw_w_m2 + 1.246_474_521_320_871_9).abs() < 1e-4);
    assert!(
        (got.litter_lw_w_m2 + 54.857_077_195_928_63).abs() < 1e-4,
        "{}",
        got.litter_lw_w_m2
    );
}

#[test]
fn prepared_response_matches_raw_for_all_frozen_bilateral_controls() {
    let basis = ColdRawBasis::embedded().expect("contract basis");
    for sky in [250.0_f64, 300.0] {
        let prepared = ColdThermalPrepared::from_actual_longwave(
            basis,
            0.0125,
            5.670_374_419_184_429_4e-8 * sky.powi(4),
        )
        .expect("qualified preparation");
        for litter in [265.0, 270.0, 280.0] {
            let raw = prepare_cold_thermal_optics(
                &basis,
                ColdThermalForcing::new(7.5, 0.0125, 270.0, litter, sky).expect("control domain"),
            )
            .expect("raw control");
            let got = prepared
                .evaluate(7.5, 270.0, litter)
                .expect("prepared control");
            assert!((got.snow_lw_w_m2 - raw.snow_lw_w_m2).abs() < 1e-4);
            assert!((got.litter_lw_w_m2 - raw.litter_lw_w_m2).abs() < 1e-4);
        }
    }
}

#[test]
fn prepared_response_matches_raw_at_mass_endpoints_and_interior() {
    let basis = ColdRawBasis::embedded().expect("contract basis");
    let prepared = ColdThermalPrepared::from_actual_longwave(
        basis,
        0.04,
        5.670_374_419_184_429_4e-8 * 300.0_f64.powi(4),
    )
    .expect("qualified maximum-cover preparation");
    for mass in [4.0, 5.25, 7.5, 9.75, 11.0] {
        let raw = prepare_cold_thermal_optics(
            &basis,
            ColdThermalForcing::new(mass, 0.04, 270.0, 280.0, 300.0).expect("control domain"),
        )
        .expect("raw control");
        let got = prepared
            .evaluate(mass, 270.0, 280.0)
            .expect("prepared control");
        assert!((got.snow_lw_w_m2 - raw.snow_lw_w_m2).abs() < 1e-4);
        assert!((got.litter_lw_w_m2 - raw.litter_lw_w_m2).abs() < 1e-4);
    }
}

#[test]
fn longwave_sky_is_not_limited_to_the_material_fit_interval() {
    let forcing = ColdThermalForcing::from_longwave(
        7.5,
        0.0125,
        270.0,
        265.0,
        5.670_374_419_184_429_4e-8 * 250.0_f64.powi(4),
    )
    .expect("250 K sky is an actual Planck input, not a material-bound input");
    let basis = ColdRawBasis::embedded().expect("contract basis is installed");
    let response = prepare_cold_thermal_optics(&basis, forcing).expect("raw thermal projection");
    assert!((response.snow_lw_w_m2 + 1.246_474_521_320_871_9).abs() < 1e-11);
}

#[test]
fn physical_snow_temperature_rejects_melting_endpoint() {
    assert!(ColdThermalForcing::new(7.5, 0.0125, 273.15, 265.0, 250.0).is_err());
}

#[test]
fn public_thermal_domain_rejects_invalid_and_overflow_operands() {
    for (mass, cover, snow, litter, sky) in [
        (3.999, 0.0125, 270.0, 265.0, 250.0),
        (11.001, 0.0125, 270.0, 265.0, 250.0),
        (7.5, 0.0, 270.0, 265.0, 250.0),
        (
            7.5,
            f64::from_bits(0.1_f64.to_bits() + 1),
            270.0,
            265.0,
            250.0,
        ),
        (7.5, 0.0125, 264.999, 265.0, 250.0),
        (7.5, 0.0125, 270.0, 264.999, 250.0),
        (7.5, 0.0125, 270.0, 320.001, 250.0),
        (f64::NAN, 0.0125, 270.0, 265.0, 250.0),
        (7.5, 0.0125, 270.0, 265.0, f64::NAN),
        (7.5, 0.0125, 270.0, 265.0, 1e100),
    ] {
        assert!(ColdThermalForcing::new(mass, cover, snow, litter, sky).is_err());
    }
    assert!(ColdThermalForcing::new(7.5, 0.1, 270.0, 265.0, 250.0).is_ok());
    assert!(ColdThermalForcing::from_longwave(7.5, 0.0125, 270.0, 265.0, f64::INFINITY).is_err());
    assert!(ColdThermalForcing::from_longwave(7.5, 0.0125, 270.0, 265.0, f64::MAX).is_ok());
}

#[test]
fn zero_actual_longwave_reaches_direct_and_prepared_paths() {
    let basis = ColdRawBasis::embedded().expect("basis");
    let forcing =
        ColdThermalForcing::from_longwave(7.5, 0.0125, 270.0, 265.0, 0.0).expect("zero LW");
    let direct = prepare_cold_thermal_optics(&basis, forcing).expect("direct zero LW");
    let prepared =
        ColdThermalPrepared::from_actual_longwave(basis, 0.0125, 0.0).expect("prepared zero LW");
    let response = prepared
        .evaluate(7.5, 270.0, 265.0)
        .expect("prepared response");
    assert!(direct.snow_lw_w_m2.is_finite() && response.litter_lw_w_m2.is_finite());
}

#[test]
fn nonfinite_material_and_invalid_actual_longwave_reject() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (cover, snow, litter) in [
            (invalid, 270.0, 265.0),
            (0.0125, invalid, 265.0),
            (0.0125, 270.0, invalid),
        ] {
            assert!(ColdThermalForcing::new(7.5, cover, snow, litter, 250.0).is_err());
            assert!(ColdThermalForcing::from_longwave(7.5, cover, snow, litter, 213.7).is_err());
        }
    }
    let basis = ColdRawBasis::embedded().expect("basis");
    for invalid in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(ColdThermalForcing::from_longwave(7.5, 0.0125, 270.0, 265.0, invalid).is_err());
        assert!(ColdThermalPrepared::from_actual_longwave(basis, 0.0125, invalid).is_err());
    }
}

#[test]
fn largest_finite_longwave_preserves_forcing_and_reaches_qualification() {
    let basis = ColdRawBasis::embedded().expect("basis");
    let forcing = ColdThermalForcing::from_longwave(7.5, 0.0125, 270.0, 265.0, f64::MAX)
        .expect("finite actual forcing has a representable sky temperature");
    let direct = prepare_cold_thermal_optics(&basis, forcing).expect("finite raw response");
    assert!(direct.snow_lw_w_m2.is_finite());
    // At this limiting sky the finite-band correction is negligible relative
    // to the exact supplied broadband input. Reconstructing sigma*Tsky^4
    // instead would overflow and cannot satisfy this assertion.
    assert!((direct.litter_lw_w_m2 / f64::MAX - 0.96).abs() <= f64::EPSILON);
    assert!(matches!(
        ColdThermalPrepared::from_actual_longwave(basis, 0.0125, f64::MAX),
        Err(openwepp_hillslope_orchestrator::ColdRawOpticsError::Domain(
            "thermal angular refinement"
        ))
    ));
}
