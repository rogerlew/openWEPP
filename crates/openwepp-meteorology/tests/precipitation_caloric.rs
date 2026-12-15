#![allow(
    clippy::excessive_precision,
    clippy::float_cmp,
    clippy::unreadable_literal
)]

use openwepp_meteorology::precipitation_caloric::{
    ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricError,
    PrecipitationCaloricInput, PrecipitationCaloricModelId, PrecipitationCaloricProducerProfile,
    PrecipitationCaloricResult, PrescribedPrecipitationPhase, VaporPressureProvenance, produce,
};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};

fn provenance() -> VaporPressureProvenance {
    VaporPressureProvenance::try_new(
        HumidityConvention::DirectVaporPressure,
        "direct",
        "station pressure",
        "station-7",
        "daily tile 2",
        "Pa",
    )
    .unwrap()
}

fn input(
    phase: PrescribedPrecipitationPhase,
    air_k: f64,
    ea_pa: f64,
    mass: f64,
) -> PrecipitationCaloricInput {
    PrecipitationCaloricInput {
        phase,
        mass: AreaMass::try_new(mass).unwrap(),
        air_temperature: TemperatureKelvin::try_new(air_k).unwrap(),
        actual_vapor_pressure: ActualVaporPressurePascals::try_new(ea_pa).unwrap(),
        vapor_pressure_provenance: provenance(),
    }
}

fn receipt(
    result: PrecipitationCaloricResult,
) -> openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt {
    match result {
        PrecipitationCaloricResult::Receipt(value) => value,
        PrecipitationCaloricResult::ZeroMass(_) => panic!("expected receipt"),
    }
}

#[test]
fn independent_frozen_vectors_preserve_phase_mass_and_caloric_enthalpy() {
    for (phase, air_k, ea_pa, expected_k, expected_h_j_m2) in [
        (
            PrescribedPrecipitationPhase::Rain,
            293.15,
            1875.6061790746927,
            290.6624070209107,
            814_934.665_628_402_7,
        ),
        (
            PrescribedPrecipitationPhase::Rain,
            278.15,
            611.1958668069135,
            275.8291461643289,
            689_801.277_042_278_4,
        ),
        (
            PrescribedPrecipitationPhase::DrySnow,
            268.15,
            321.37663485394324,
            267.1864960783406,
            -25_118.278_518_029_443,
        ),
        (
            PrescribedPrecipitationPhase::DrySnow,
            263.15,
            129.9362373140131,
            261.35324836421434,
            -49_687.917_889_929_205,
        ),
        (
            PrescribedPrecipitationPhase::DrySnow,
            263.15,
            228.34205384744419,
            262.7206031799847,
            -43_928.619_405_904_37,
        ),
    ] {
        let result = receipt(produce(input(phase, air_k, ea_pa, 2.0)).unwrap());
        assert_eq!(result.phase(), phase);
        assert_eq!(
            result.producer_profile(),
            PrecipitationCaloricProducerProfile::ExternalHpCaloricV1
        );
        assert_eq!(
            result.caloric_model_id(),
            match phase {
                PrescribedPrecipitationPhase::Rain => {
                    PrecipitationCaloricModelId::NativeGroundLiquidV1
                }
                PrescribedPrecipitationPhase::DrySnow => {
                    PrecipitationCaloricModelId::ExternalDrySnowV1
                }
            }
        );
        assert_eq!(result.mass().as_kg_m2(), 2.0);
        assert_eq!(result.vapor_pressure_provenance(), &provenance());
        assert_eq!(
            result.vapor_pressure_provenance().convention(),
            HumidityConvention::DirectVaporPressure
        );
        assert_eq!(result.vapor_pressure_provenance().units(), "Pa");
        assert!((result.temperature().as_kelvin() - expected_k).abs() <= 1.0e-8);
        assert!(result.convergence().half_width_k <= 5.0e-9);
        assert!(result.convergence().absolute_residual_kg_m3 <= 1.0e-12);
        assert!(result.convergence().evaluations <= 42);
        assert!((result.enthalpy().as_j_m2() - expected_h_j_m2).abs() < 1.0e-4);
    }
}

#[test]
fn public_frozen_endpoint_literals_return_the_endpoint_after_two_evaluations() {
    // Independently evaluated IEEE-754 literals, retained in
    // hp-finish-independent-f64-endpoints-20261211.log.  Do not derive these
    // from a producer helper: the test is intended to detect a changed
    // saturation expression or endpoint order.
    for (phase, endpoint_k, endpoint_ea_pa) in [
        (PrescribedPrecipitationPhase::Rain, 273.15, 611.0),
        (
            PrescribedPrecipitationPhase::Rain,
            320.0,
            10_588.049_762_545_475,
        ),
        (
            PrescribedPrecipitationPhase::DrySnow,
            250.0,
            76.041_975_085_195_36,
        ),
        (PrescribedPrecipitationPhase::DrySnow, 273.15, 611.15),
    ] {
        let value = receipt(produce(input(phase, endpoint_k, endpoint_ea_pa, 1.0)).unwrap());
        assert_eq!(value.temperature().as_kelvin(), endpoint_k);
        assert_eq!(value.convergence().evaluations, 2);
        assert_eq!(value.convergence().midpoint_evaluations, 0);
    }
}

#[test]
fn phase_specific_brackets_accept_and_reject_without_repartition() {
    let snow = receipt(
        produce(input(
            PrescribedPrecipitationPhase::DrySnow,
            275.15,
            423.6296972908231,
            1.0,
        ))
        .unwrap(),
    );
    assert_eq!(snow.phase(), PrescribedPrecipitationPhase::DrySnow);
    assert!((snow.temperature().as_kelvin() - 272.2510412636734).abs() <= 1.0e-8);
    let rain = produce(input(
        PrescribedPrecipitationPhase::Rain,
        275.15,
        423.6296972908231,
        1.0,
    ));
    assert!(matches!(
        rain,
        Err(PrecipitationCaloricError::IncompatibleBracket { .. })
    ));
    let warm_snow = produce(input(
        PrescribedPrecipitationPhase::DrySnow,
        278.15,
        873.136952581305,
        1.0,
    ));
    assert!(matches!(
        warm_snow,
        Err(PrecipitationCaloricError::IncompatibleBracket { .. })
    ));
}

#[test]
fn zero_mass_validates_common_inputs_then_has_no_temperature() {
    for phase in [
        PrescribedPrecipitationPhase::Rain,
        PrescribedPrecipitationPhase::DrySnow,
    ] {
        let result = produce(input(phase, 293.15, 1875.6061790746927, 0.0)).unwrap();
        match result {
            PrecipitationCaloricResult::ZeroMass(value) => {
                assert_eq!(value.phase(), phase);
                assert_eq!(value.mass().as_kg_m2(), 0.0);
            }
            PrecipitationCaloricResult::Receipt(_) => {
                panic!("zero mass must not solve a temperature")
            }
        }
    }
    let invalid = produce(input(PrescribedPrecipitationPhase::Rain, 249.0, 1.0, 0.0));
    assert!(matches!(
        invalid,
        Err(PrecipitationCaloricError::AirTemperatureOutOfRange { .. })
    ));
}

#[test]
fn input_domains_nonfinite_values_and_temperature_precedence_are_typed() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            ActualVaporPressurePascals::try_new(value),
            Err(PrecipitationCaloricError::NonFinite {
                quantity: "actual_vapor_pressure_pa",
                ..
            })
        ));
    }
    assert!(matches!(
        ActualVaporPressurePascals::try_new(-f64::MIN_POSITIVE),
        Err(PrecipitationCaloricError::BelowMinimum {
            quantity: "actual_vapor_pressure_pa",
            minimum: 0.0,
            ..
        })
    ));

    // Air-temperature range validation precedes the valid zero-mass return.
    for air_k in [249.999_999_999, 320.000_000_001] {
        assert!(matches!(
            produce(input(PrescribedPrecipitationPhase::Rain, air_k, 0.0, 0.0)),
            Err(PrecipitationCaloricError::AirTemperatureOutOfRange { value_k })
                if value_k == air_k
        ));
    }
}

#[test]
fn each_provenance_field_and_every_nonliteral_pa_units_are_rejected() {
    for (missing_field, method, reference, source, support) in [
        ("conversion_method", "", "reference", "source", "support"),
        ("conversion_reference", "method", "", "source", "support"),
        ("source_identity", "method", "reference", "", "support"),
        ("support", "method", "reference", "source", ""),
    ] {
        assert!(matches!(
            VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                method,
                reference,
                source,
                support,
                "Pa",
            ),
            Err(PrecipitationCaloricError::MissingProvenance { field }) if field == missing_field
        ));
    }
    for units in ["", "pa", "kPa", " Pa", "Pa "] {
        assert!(matches!(
            VaporPressureProvenance::try_new(
                HumidityConvention::RelativeHumidityWater,
                "method",
                "reference",
                "source",
                "support",
                units,
            ),
            Err(PrecipitationCaloricError::InvalidProvenanceUnits { units: rejected }) if rejected == units
        ));
    }
}

#[test]
fn huge_finite_mass_reports_actual_enthalpy_overflow() {
    let result = produce(input(
        PrescribedPrecipitationPhase::Rain,
        293.15,
        1_875.606_179_074_692_7,
        f64::MAX,
    ));
    assert!(matches!(
        result,
        Err(PrecipitationCaloricError::NonFiniteArithmetic {
            quantity: "enthalpy",
            value,
        }) if value.is_infinite() && value.is_sign_positive()
    ));
}

#[test]
fn typed_pressure_and_provenance_reject_invalid_external_inputs() {
    assert!(matches!(
        ActualVaporPressurePascals::try_new(-1.0),
        Err(PrecipitationCaloricError::BelowMinimum { .. })
    ));
    assert!(matches!(
        ActualVaporPressurePascals::try_new(f64::NAN),
        Err(PrecipitationCaloricError::NonFinite { .. })
    ));
    assert!(matches!(
        ActualVaporPressurePascals::try_new(f64::INFINITY),
        Err(PrecipitationCaloricError::NonFinite { .. })
    ));
    assert!(
        VaporPressureProvenance::try_new(
            HumidityConvention::RelativeHumidityIce,
            "",
            "Buck",
            "x",
            "y",
            "Pa"
        )
        .is_err()
    );
    assert!(
        VaporPressureProvenance::try_new(
            HumidityConvention::RelativeHumidityWater,
            "formula",
            "ref",
            "x",
            "y",
            "kPa"
        )
        .is_err()
    );
}

#[test]
fn issued_results_expose_read_only_accessors_for_complete_sealed_payloads() {
    let positive = receipt(
        produce(input(
            PrescribedPrecipitationPhase::Rain,
            293.15,
            1_875.606_179_074_692_7,
            1.0,
        ))
        .unwrap(),
    );
    assert_eq!(positive.phase(), PrescribedPrecipitationPhase::Rain);
    assert_eq!(
        positive.caloric_model_id(),
        PrecipitationCaloricModelId::NativeGroundLiquidV1
    );
    assert_eq!(
        positive.producer_profile(),
        PrecipitationCaloricProducerProfile::ExternalHpCaloricV1
    );
    assert_eq!(positive.mass().as_kg_m2(), 1.0);
    assert!(positive.temperature().as_kelvin().is_finite());
    assert!(positive.enthalpy().as_j_m2().is_finite());
    assert_eq!(positive.vapor_pressure_provenance(), &provenance());
    assert_eq!(
        positive.vapor_pressure_provenance().conversion_method(),
        "direct"
    );
    assert_eq!(
        positive.vapor_pressure_provenance().conversion_reference(),
        "station pressure"
    );
    assert_eq!(
        positive.vapor_pressure_provenance().source_identity(),
        "station-7"
    );
    assert_eq!(
        positive.vapor_pressure_provenance().support(),
        "daily tile 2"
    );
    assert!(positive.convergence().evaluations <= 42);

    let zero = produce(input(
        PrescribedPrecipitationPhase::DrySnow,
        268.15,
        321.376_634_853_943_24,
        0.0,
    ))
    .unwrap();
    let PrecipitationCaloricResult::ZeroMass(zero) = zero else {
        panic!("zero mass must not produce a temperature receipt");
    };
    assert_eq!(zero.phase(), PrescribedPrecipitationPhase::DrySnow);
    assert_eq!(zero.mass().as_kg_m2(), 0.0);
    assert_eq!(zero.enthalpy().as_j_m2(), 0.0);
    assert_eq!(
        zero.caloric_model_id(),
        PrecipitationCaloricModelId::ExternalDrySnowV1
    );
    assert_eq!(
        zero.producer_profile(),
        PrecipitationCaloricProducerProfile::ExternalHpCaloricV1
    );
    assert_eq!(zero.vapor_pressure_provenance(), &provenance());
}
