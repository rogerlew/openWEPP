//! External, prescribed-phase Harder--Pomeroy precipitation caloric producer.
//!
//! This module intentionally has no runtime or relative-humidity conversion
//! dependency.  Callers supply actual vapor pressure and its immutable external
//! provenance; the producer preserves the prescribed phase and areal mass.

use std::error::Error;
use std::fmt;

use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};

use crate::psychrometrics::{
    latent_heat_sublimation_from_celsius, latent_heat_vaporization_from_celsius,
    molecular_diffusivity_water_vapor_in_air_at_kelvin, saturation_ice_exponent_from_celsius,
    saturation_water_exponent_from_celsius, thermal_conductivity_air_at_kelvin,
    vapor_density_from_pressure_pa_at_kelvin,
};

const FREEZING_K: f64 = 273.15;
const MIN_AIR_K: f64 = 250.0;
const MAX_AIR_K: f64 = 320.0;
const MAX_MIDPOINTS: usize = 40;
const HALF_WIDTH_K: f64 = 5.0e-9;
const RESIDUAL_KG_M3: f64 = 1.0e-12;

/// Fixed external phase; no phase selection occurs in this producer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrescribedPrecipitationPhase {
    /// Non-supercooled liquid rain.
    Rain,
    /// Dry solid snow.
    DrySnow,
}

/// Versioned caloric basis carried with an external producer receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecipitationCaloricModelId {
    /// Native liquid reference `Lf + cw*(T-Tf)`.
    NativeGroundLiquidV1,
    /// External-only dry-snow sensible reference `ci*(T-Tf)`.
    ExternalDrySnowV1,
}

/// Versioned external producer profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecipitationCaloricProducerProfile {
    /// Fixed-phase Harder--Pomeroy external preparation profile.
    ExternalHpCaloricV1,
}

/// Humidity convention used before the actual vapor pressure was supplied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HumidityConvention {
    /// The external source supplied actual vapor pressure directly.
    DirectVaporPressure,
    /// The external owner converted relative humidity against water saturation.
    RelativeHumidityWater,
    /// The external owner converted relative humidity against ice saturation.
    RelativeHumidityIce,
}

/// Immutable external lineage for an actual vapor-pressure input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaporPressureProvenance {
    /// The convention used by the external source/conversion.
    convention: HumidityConvention,
    /// External conversion method, or `direct` for directly measured pressure.
    conversion_method: String,
    /// Citation or version of the external conversion/reference.
    conversion_reference: String,
    /// Source identity supplied by the external owner.
    source_identity: String,
    /// Temporal/spatial support identity supplied by the external owner.
    support: String,
    /// Input units; this profile requires the literal `Pa`.
    units: String,
}

impl VaporPressureProvenance {
    /// Construct complete provenance for a Pa actual-vapor-pressure value.
    ///
    /// # Errors
    ///
    /// Returns a typed error for missing lineage fields or units other than Pa.
    pub fn try_new(
        convention: HumidityConvention,
        conversion_method: impl Into<String>,
        conversion_reference: impl Into<String>,
        source_identity: impl Into<String>,
        support: impl Into<String>,
        units: impl Into<String>,
    ) -> Result<Self, PrecipitationCaloricError> {
        let result = Self {
            convention,
            conversion_method: conversion_method.into(),
            conversion_reference: conversion_reference.into(),
            source_identity: source_identity.into(),
            support: support.into(),
            units: units.into(),
        };
        result.validate()?;
        Ok(result)
    }

    fn validate(&self) -> Result<(), PrecipitationCaloricError> {
        for (field, value) in [
            ("conversion_method", self.conversion_method.as_str()),
            ("conversion_reference", self.conversion_reference.as_str()),
            ("source_identity", self.source_identity.as_str()),
            ("support", self.support.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(PrecipitationCaloricError::MissingProvenance { field });
            }
        }
        if self.units != "Pa" {
            return Err(PrecipitationCaloricError::InvalidProvenanceUnits {
                units: self.units.clone(),
            });
        }
        Ok(())
    }

    /// External humidity convention retained without mutation access.
    #[must_use]
    pub const fn convention(&self) -> HumidityConvention {
        self.convention
    }
    /// Declared input units.
    #[must_use]
    pub fn units(&self) -> &str {
        &self.units
    }
    /// External conversion method retained without mutation access.
    #[must_use]
    pub fn conversion_method(&self) -> &str {
        &self.conversion_method
    }
    /// External conversion reference retained without mutation access.
    #[must_use]
    pub fn conversion_reference(&self) -> &str {
        &self.conversion_reference
    }
    /// External source identity retained without mutation access.
    #[must_use]
    pub fn source_identity(&self) -> &str {
        &self.source_identity
    }
    /// External temporal/spatial support retained without mutation access.
    #[must_use]
    pub fn support(&self) -> &str {
        &self.support
    }
}

/// Actual vapor pressure in pascals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActualVaporPressurePascals(f64);

impl ActualVaporPressurePascals {
    /// Construct a finite, non-negative actual vapor pressure in Pa.
    ///
    /// # Errors
    ///
    /// Returns a typed error for a negative or non-finite pressure.
    pub fn try_new(value_pa: f64) -> Result<Self, PrecipitationCaloricError> {
        if !value_pa.is_finite() {
            return Err(PrecipitationCaloricError::NonFinite {
                quantity: "actual_vapor_pressure_pa",
                value: value_pa,
            });
        }
        if value_pa < 0.0 {
            return Err(PrecipitationCaloricError::BelowMinimum {
                quantity: "actual_vapor_pressure_pa",
                value: value_pa,
                minimum: 0.0,
            });
        }
        Ok(Self(value_pa))
    }

    /// Value in Pa.
    #[must_use]
    pub const fn as_pascals(self) -> f64 {
        self.0
    }
}

/// Input owned by external acquisition/alignment/humidity conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecipitationCaloricInput {
    /// Prescribed phase, fixed throughout the solve.
    pub phase: PrescribedPrecipitationPhase,
    /// Supplied phase mass in kg m^-2.
    pub mass: AreaMass,
    /// Air temperature in K.
    pub air_temperature: TemperatureKelvin,
    /// Actual vapor pressure in Pa.
    pub actual_vapor_pressure: ActualVaporPressurePascals,
    /// Immutable external humidity provenance.
    pub vapor_pressure_provenance: VaporPressureProvenance,
}

/// Bounded solve metadata for a positive-mass result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConvergenceMetadata {
    /// Endpoint plus midpoint residual evaluations.
    pub evaluations: usize,
    /// Bisection midpoint evaluations.
    pub midpoint_evaluations: usize,
    /// Final bracket half width in K.
    pub half_width_k: f64,
    /// Absolute residual at the accepted candidate in kg m^-3.
    pub absolute_residual_kg_m3: f64,
}

/// Output receipt for a nonzero supplied mass.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecipitationCaloricReceipt {
    /// Supplied phase, preserved exactly.
    phase: PrescribedPrecipitationPhase,
    /// Versioned caloric identity for the supplied enthalpy.
    caloric_model_id: PrecipitationCaloricModelId,
    /// Versioned producer profile.
    producer_profile: PrecipitationCaloricProducerProfile,
    /// Supplied mass, preserved exactly.
    mass: AreaMass,
    /// Solved hydrometeor temperature in K.
    temperature: TemperatureKelvin,
    /// Model-qualified phase-reference enthalpy in J m^-2.
    enthalpy: AreaEnergy,
    /// Preserved external humidity provenance.
    vapor_pressure_provenance: VaporPressureProvenance,
    /// Bounded solver evidence.
    convergence: ConvergenceMetadata,
}

impl PrecipitationCaloricReceipt {
    /// Preserved supplied phase.
    #[must_use]
    pub const fn phase(&self) -> PrescribedPrecipitationPhase {
        self.phase
    }
    /// Model identity for the issued enthalpy.
    #[must_use]
    pub const fn caloric_model_id(&self) -> PrecipitationCaloricModelId {
        self.caloric_model_id
    }
    /// Producer profile identity.
    #[must_use]
    pub const fn producer_profile(&self) -> PrecipitationCaloricProducerProfile {
        self.producer_profile
    }
    /// Preserved supplied mass.
    #[must_use]
    pub const fn mass(&self) -> AreaMass {
        self.mass
    }
    /// Solved hydrometeor temperature.
    #[must_use]
    pub const fn temperature(&self) -> TemperatureKelvin {
        self.temperature
    }
    /// Model-qualified phase-reference enthalpy.
    #[must_use]
    pub const fn enthalpy(&self) -> AreaEnergy {
        self.enthalpy
    }
    /// Preserved immutable external provenance.
    #[must_use]
    pub const fn vapor_pressure_provenance(&self) -> &VaporPressureProvenance {
        &self.vapor_pressure_provenance
    }
    /// Bounded solve diagnostics.
    #[must_use]
    pub const fn convergence(&self) -> ConvergenceMetadata {
        self.convergence
    }
}

/// Sealed zero-mass result payload without a solved temperature or convergence.
#[derive(Debug, Clone, PartialEq)]
pub struct ZeroMassPrecipitationCaloricReceipt {
    phase: PrescribedPrecipitationPhase,
    mass: AreaMass,
    enthalpy: AreaEnergy,
    caloric_model_id: PrecipitationCaloricModelId,
    producer_profile: PrecipitationCaloricProducerProfile,
    vapor_pressure_provenance: VaporPressureProvenance,
}

impl ZeroMassPrecipitationCaloricReceipt {
    /// Preserved supplied phase.
    #[must_use]
    pub const fn phase(&self) -> PrescribedPrecipitationPhase {
        self.phase
    }
    /// Preserved supplied zero mass.
    #[must_use]
    pub const fn mass(&self) -> AreaMass {
        self.mass
    }
    /// Exact zero model-qualified phase-reference enthalpy.
    #[must_use]
    pub const fn enthalpy(&self) -> AreaEnergy {
        self.enthalpy
    }
    /// Model identity retained for provenance.
    #[must_use]
    pub const fn caloric_model_id(&self) -> PrecipitationCaloricModelId {
        self.caloric_model_id
    }
    /// Producer profile identity retained for provenance.
    #[must_use]
    pub const fn producer_profile(&self) -> PrecipitationCaloricProducerProfile {
        self.producer_profile
    }
    /// Preserved immutable external provenance.
    #[must_use]
    pub const fn vapor_pressure_provenance(&self) -> &VaporPressureProvenance {
        &self.vapor_pressure_provenance
    }
}

/// Result distinguishes a valid dry input from a solved precipitation receipt.
#[derive(Debug, Clone, PartialEq)]
pub enum PrecipitationCaloricResult {
    /// Common inputs were valid but mass was exactly zero; no root was evaluated.
    ZeroMass(ZeroMassPrecipitationCaloricReceipt),
    /// Positive prescribed phase mass with a bounded equilibrium solution.
    Receipt(PrecipitationCaloricReceipt),
}

/// Typed rejection for the external prescribed-phase profile.
#[derive(Debug, Clone, PartialEq)]
pub enum PrecipitationCaloricError {
    /// A scalar is non-finite.
    NonFinite { quantity: &'static str, value: f64 },
    /// A scalar is below its declared lower bound.
    BelowMinimum {
        quantity: &'static str,
        value: f64,
        minimum: f64,
    },
    /// Air temperature is outside this producer profile.
    AirTemperatureOutOfRange { value_k: f64 },
    /// Required immutable provenance content was absent.
    MissingProvenance { field: &'static str },
    /// Actual pressure provenance did not identify Pa.
    InvalidProvenanceUnits { units: String },
    /// Both finite endpoints did not strictly bracket the fixed-phase root.
    IncompatibleBracket {
        lower_residual: f64,
        upper_residual: f64,
    },
    /// An arithmetic evaluation produced a non-finite value.
    NonFiniteArithmetic { quantity: &'static str, value: f64 },
    /// Floating-point midpoint ceased to advance its bracket.
    Stagnation { midpoint_evaluations: usize },
    /// The canonical bounded solve exhausted its budget without joint convergence.
    Exhausted {
        midpoint_evaluations: usize,
        half_width_k: f64,
        absolute_residual_kg_m3: f64,
    },
}

impl fmt::Display for PrecipitationCaloricError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl Error for PrecipitationCaloricError {}

/// Produce one external prescribed-phase caloric receipt.
///
/// Validation precedence is provenance, air-temperature range, then zero-mass
/// return; typed wrappers have already rejected invalid mass and vapor pressure.
///
/// # Errors
///
/// Returns typed input, bracket, arithmetic, stagnation, or bounded-convergence
/// errors. It never selects another phase or solver.
pub fn produce(
    input: PrecipitationCaloricInput,
) -> Result<PrecipitationCaloricResult, PrecipitationCaloricError> {
    input.vapor_pressure_provenance.validate()?;
    let air_k = input.air_temperature.as_kelvin();
    if !(MIN_AIR_K..=MAX_AIR_K).contains(&air_k) {
        return Err(PrecipitationCaloricError::AirTemperatureOutOfRange { value_k: air_k });
    }
    if input.mass.as_kg_m2() == 0.0 {
        return Ok(PrecipitationCaloricResult::ZeroMass(
            ZeroMassPrecipitationCaloricReceipt {
                enthalpy: checked_energy(0.0)?,
                phase: input.phase,
                mass: input.mass,
                caloric_model_id: model_id(input.phase),
                producer_profile: PrecipitationCaloricProducerProfile::ExternalHpCaloricV1,
                vapor_pressure_provenance: input.vapor_pressure_provenance,
            },
        ));
    }
    let (temperature, convergence) =
        solve(input.phase, air_k, input.actual_vapor_pressure.as_pascals())?;
    let sensible = match input.phase {
        PrescribedPrecipitationPhase::Rain => 333_600.0 + 4_218.0 * (temperature - FREEZING_K),
        PrescribedPrecipitationPhase::DrySnow => 2_106.0 * (temperature - FREEZING_K),
    };
    let enthalpy = checked_energy(input.mass.as_kg_m2() * sensible)?;
    Ok(PrecipitationCaloricResult::Receipt(
        PrecipitationCaloricReceipt {
            phase: input.phase,
            caloric_model_id: model_id(input.phase),
            producer_profile: PrecipitationCaloricProducerProfile::ExternalHpCaloricV1,
            mass: input.mass,
            temperature: checked_temperature(temperature)?,
            enthalpy,
            vapor_pressure_provenance: input.vapor_pressure_provenance,
            convergence,
        },
    ))
}

const fn model_id(phase: PrescribedPrecipitationPhase) -> PrecipitationCaloricModelId {
    match phase {
        PrescribedPrecipitationPhase::Rain => PrecipitationCaloricModelId::NativeGroundLiquidV1,
        PrescribedPrecipitationPhase::DrySnow => PrecipitationCaloricModelId::ExternalDrySnowV1,
    }
}

#[allow(clippy::float_cmp)] // Exact endpoint/root and representable-midpoint semantics are contractual.
fn solve(
    phase: PrescribedPrecipitationPhase,
    air_k: f64,
    ea_pa: f64,
) -> Result<(f64, ConvergenceMetadata), PrecipitationCaloricError> {
    let (lo, hi) = match phase {
        PrescribedPrecipitationPhase::Rain => (FREEZING_K, MAX_AIR_K),
        PrescribedPrecipitationPhase::DrySnow => (MIN_AIR_K, FREEZING_K),
    };
    solve_canonical_bisector(lo, hi, MAX_MIDPOINTS, |temperature| {
        residual(phase, temperature, air_k, ea_pa)
    })
}

#[allow(clippy::float_cmp)] // Exact endpoint/root and representable-midpoint semantics are contractual.
fn solve_canonical_bisector<F>(
    mut lo: f64,
    mut hi: f64,
    max_midpoints: usize,
    mut evaluate: F,
) -> Result<(f64, ConvergenceMetadata), PrecipitationCaloricError>
where
    F: FnMut(f64) -> Result<f64, PrecipitationCaloricError>,
{
    let flo = checked("residual", evaluate(lo)?)?;
    let fhi = checked("residual", evaluate(hi)?)?;
    if flo == 0.0 {
        return Ok((lo, metadata(2, 0, (hi - lo) / 2.0, 0.0)));
    }
    if fhi == 0.0 {
        return Ok((hi, metadata(2, 0, (hi - lo) / 2.0, 0.0)));
    }
    if !(flo < 0.0 && fhi > 0.0) {
        return Err(PrecipitationCaloricError::IncompatibleBracket {
            lower_residual: flo,
            upper_residual: fhi,
        });
    }
    let mut last_half_width = (hi - lo) / 2.0;
    let mut last_residual = f64::INFINITY;
    for midpoint_evaluations in 1..=max_midpoints {
        let midpoint = lo.midpoint(hi);
        if midpoint == lo || midpoint == hi {
            return Err(PrecipitationCaloricError::Stagnation {
                midpoint_evaluations,
            });
        }
        let fm = checked("residual", evaluate(midpoint)?)?;
        let half_width = (hi - lo) / 4.0;
        last_half_width = half_width;
        last_residual = fm.abs();
        if half_width <= HALF_WIDTH_K && fm.abs() <= RESIDUAL_KG_M3 {
            return Ok((
                midpoint,
                metadata(
                    2 + midpoint_evaluations,
                    midpoint_evaluations,
                    half_width,
                    fm.abs(),
                ),
            ));
        }
        if fm <= 0.0 {
            lo = midpoint;
        } else {
            hi = midpoint;
        }
    }
    Err(PrecipitationCaloricError::Exhausted {
        midpoint_evaluations: max_midpoints,
        half_width_k: last_half_width,
        absolute_residual_kg_m3: last_residual,
    })
}

fn metadata(
    evaluations: usize,
    midpoint_evaluations: usize,
    half_width_k: f64,
    absolute_residual_kg_m3: f64,
) -> ConvergenceMetadata {
    ConvergenceMetadata {
        evaluations,
        midpoint_evaluations,
        half_width_k,
        absolute_residual_kg_m3,
    }
}

fn residual(
    phase: PrescribedPrecipitationPhase,
    temperature_k: f64,
    air_k: f64,
    ea_pa: f64,
) -> Result<f64, PrecipitationCaloricError> {
    let t_c = temperature_k - FREEZING_K;
    let d = molecular_diffusivity_water_vapor_in_air_at_kelvin(air_k);
    let k = thermal_conductivity_air_at_kelvin(air_k);
    let latent = match phase {
        PrescribedPrecipitationPhase::Rain => latent_heat_vaporization_from_celsius(t_c),
        PrescribedPrecipitationPhase::DrySnow => latent_heat_sublimation_from_celsius(t_c),
    };
    let es = match phase {
        PrescribedPrecipitationPhase::Rain => {
            611.0 * saturation_water_exponent_from_celsius(t_c).exp()
        }
        PrescribedPrecipitationPhase::DrySnow => {
            611.15 * saturation_ice_exponent_from_celsius(t_c).exp()
        }
    };
    checked("diffusivity", d)?;
    checked("conductivity", k)?;
    checked("latent_heat", latent)?;
    checked("saturation_pressure", es)?;
    let result = density(es, temperature_k) + (k / d) * (temperature_k - air_k) / latent
        - density(ea_pa, air_k);
    checked("residual", result)
}

fn density(pressure_pa: f64, temperature_k: f64) -> f64 {
    vapor_density_from_pressure_pa_at_kelvin(pressure_pa, temperature_k)
}
fn checked(quantity: &'static str, value: f64) -> Result<f64, PrecipitationCaloricError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(PrecipitationCaloricError::NonFiniteArithmetic { quantity, value })
    }
}
fn checked_energy(value: f64) -> Result<AreaEnergy, PrecipitationCaloricError> {
    checked("enthalpy", value)?;
    AreaEnergy::try_new(value).map_err(|_| PrecipitationCaloricError::NonFiniteArithmetic {
        quantity: "enthalpy",
        value,
    })
}
fn checked_temperature(value: f64) -> Result<TemperatureKelvin, PrecipitationCaloricError> {
    checked("temperature", value)?;
    TemperatureKelvin::try_new(value).map_err(|_| PrecipitationCaloricError::NonFiniteArithmetic {
        quantity: "temperature",
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::float_cmp)] // This test specifically verifies exact endpoint return.
    #[test]
    fn exact_phase_endpoints_are_returned_before_strict_bracketing() {
        for (phase, endpoint, air_k) in [
            (PrescribedPrecipitationPhase::Rain, FREEZING_K, FREEZING_K),
            (PrescribedPrecipitationPhase::Rain, MAX_AIR_K, MAX_AIR_K),
            (PrescribedPrecipitationPhase::DrySnow, MIN_AIR_K, MIN_AIR_K),
            (
                PrescribedPrecipitationPhase::DrySnow,
                FREEZING_K,
                FREEZING_K,
            ),
        ] {
            // At equal air and hydrometeor temperatures the conductive term is
            // zero; use the identical fixed-phase saturation literal as ea.
            let t_c = endpoint - FREEZING_K;
            let ea = match phase {
                PrescribedPrecipitationPhase::Rain => 611.0 * (17.3 * t_c / (237.3 + t_c)).exp(),
                PrescribedPrecipitationPhase::DrySnow => {
                    611.15 * (22.452 * t_c / (272.55 + t_c)).exp()
                }
            };
            let (temperature, metadata) = solve(phase, air_k, ea).unwrap();
            assert_eq!(temperature, endpoint);
            assert_eq!(metadata.evaluations, 2);
        }
    }

    #[test]
    fn dry_snow_uses_sublimation_latent_heat_at_freezing() {
        let snow = residual(
            PrescribedPrecipitationPhase::DrySnow,
            FREEZING_K,
            268.15,
            0.0,
        )
        .unwrap();
        assert!((snow - 0.006_937_570_354_710_735).abs() < 1.0e-15);
        let wrong_lv = 0.007_215_882_932_536_381;
        assert!((snow - wrong_lv).abs() > 1.0e-4);
    }

    // These controls exercise the production canonical bisection seam through
    // a private evaluator injection. They are not a second solver.
    #[test]
    #[allow(clippy::float_cmp)] // Exact endpoint and representable-bound controls are contractual.
    fn canonical_bisector_injection_seam_counts_endpoints_and_midpoints() {
        let mut calls = 0;
        let result = solve_canonical_bisector(0.0, 1.0, 40, |temperature| {
            calls += 1;
            Ok(if temperature == 0.0 { 0.0 } else { 1.0 })
        })
        .unwrap();
        assert_eq!(calls, 2, "the upper endpoint is still evaluated");
        assert_eq!(result.0, 0.0);
        assert_eq!(result.1.evaluations, 2);

        let mut upper_calls = 0;
        let upper = solve_canonical_bisector(0.0, 1.0, 40, |temperature| {
            upper_calls += 1;
            Ok(if temperature == 1.0 { 0.0 } else { -1.0 })
        })
        .unwrap();
        assert_eq!(upper_calls, 2);
        assert_eq!(upper.0, 1.0);
        assert_eq!(upper.1.evaluations, 2);
    }

    #[test]
    #[allow(clippy::float_cmp)] // Adjacent-f64 stagnation requires exact representable bounds.
    fn canonical_bisector_injection_seam_exhaustion_stagnation_and_nonfinite_are_typed() {
        let mut exhaustion_calls = 0;
        let exhausted = solve_canonical_bisector(0.0, 1.0, 40, |temperature| {
            exhaustion_calls += 1;
            // Strictly bracketing but discontinuous/quantized: no residual is
            // small enough to converge, so 40 midpoint calls are consumed.
            Ok(if temperature < 0.5 { -1.0 } else { 1.0 })
        });
        assert_eq!(exhaustion_calls, 42);
        assert!(matches!(
            exhausted,
            Err(PrecipitationCaloricError::Exhausted {
                midpoint_evaluations: 40,
                ..
            })
        ));

        let lo: f64 = 1.0;
        let hi = f64::from_bits(lo.to_bits() + 1);
        let stagnated = solve_canonical_bisector(lo, hi, 40, |temperature| {
            Ok(if temperature == lo { -1.0 } else { 1.0 })
        });
        assert!(matches!(
            stagnated,
            Err(PrecipitationCaloricError::Stagnation {
                midpoint_evaluations: 1
            })
        ));

        let nonfinite = solve_canonical_bisector(0.0, 1.0, 40, |_| Ok(f64::NAN));
        assert!(matches!(
            nonfinite,
            Err(PrecipitationCaloricError::NonFiniteArithmetic {
                quantity: "residual",
                value,
            }) if value.is_nan()
        ));
    }

    #[test]
    #[allow(clippy::float_cmp)] // Zero-mass output is exact by contract.
    fn zero_mass_private_fields_preserve_identity_and_provenance_without_a_temperature() {
        let input = PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.0).unwrap(),
            air_temperature: TemperatureKelvin::try_new(268.15).unwrap(),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(321.376_634_853_943_24)
                .unwrap(),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::RelativeHumidityIce,
                "Buck conversion",
                "Buck 1981",
                "station-7",
                "daily tile 2",
                "Pa",
            )
            .unwrap(),
        };
        let result = produce(input).unwrap();
        match result {
            PrecipitationCaloricResult::ZeroMass(value) => {
                assert_eq!(value.phase(), PrescribedPrecipitationPhase::DrySnow);
                assert_eq!(value.mass().as_kg_m2(), 0.0);
                assert_eq!(value.enthalpy().as_j_m2(), 0.0);
                assert_eq!(
                    value.caloric_model_id(),
                    PrecipitationCaloricModelId::ExternalDrySnowV1
                );
                assert_eq!(
                    value.producer_profile(),
                    PrecipitationCaloricProducerProfile::ExternalHpCaloricV1
                );
                assert_eq!(
                    value.vapor_pressure_provenance().convention(),
                    HumidityConvention::RelativeHumidityIce
                );
                assert_eq!(value.vapor_pressure_provenance().units(), "Pa");
            }
            PrecipitationCaloricResult::Receipt(_) => panic!("zero mass must not solve"),
        }
    }
}
