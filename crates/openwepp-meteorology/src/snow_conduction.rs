//! SNOBAL snow conductivity and shared thermodynamic properties.
use crate::error::MeteorologyError;
use openwepp_unit_boundary::{BoundaryError, TemperatureCelsius};

pub(crate) const LIBSNOBAL_FREEZE_K: f64 = 273.16;
pub(crate) const MOLAR_MASS_DRY_AIR_KG_PER_KMOL: f64 = 28.9644;
pub(crate) const MOLAR_MASS_WATER_KG_PER_KMOL: f64 = 18.0153;
pub(crate) const SEA_LEVEL_PRESSURE_PA: f64 = 1.013_246e5;
const BOILING_POINT_K: f64 = 373.15;
pub(crate) const CALORIE_TO_JOULE: f64 = 4.186_798_188;
const SNOBAL_SNOW_CONDUCTIVITY_COEFFICIENT_CAL_M_S_K: f64 = 0.0077;
const SNOBAL_POROUS_LAYER_DIFFUSIVITY_SCALE_M2_S: f64 = 0.0001;
/// Atmospheric or vapor pressure in pascals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressurePascals(f64);

impl PressurePascals {
    /// Construct a positive finite pressure.
    ///
    /// # Errors
    ///
    /// Returns a typed error when `value_pa` is not finite or is not positive.
    pub fn try_new(value_pa: f64) -> Result<Self, MeteorologyError> {
        validate_positive("pressure_pa", value_pa)?;
        Ok(Self(value_pa))
    }

    /// Construct pressure from kilopascals.
    ///
    /// # Errors
    ///
    /// Returns a typed error when the converted pressure is invalid.
    pub fn from_kilopascals(value_kpa: f64) -> Result<Self, MeteorologyError> {
        validate_finite("pressure_kpa", value_kpa)?;
        // UNIT-CONVERSION-ALLOW: mm_m_scale named Pa/kPa boundary conversion.
        Self::try_new(value_kpa * 1_000.0)
    }

    /// Raw value in pascals.
    #[must_use]
    pub const fn as_pascals(self) -> f64 {
        self.0
    }

    /// Raw value converted to kilopascals.
    #[must_use]
    pub const fn as_kilopascals(self) -> f64 {
        // UNIT-CONVERSION-ALLOW: mm_m_scale named Pa/kPa boundary conversion.
        self.0 / 1_000.0
    }
}

/// Thermal conductivity in watts per meter per kelvin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalConductivityWattsPerMeterKelvin(f64);

impl ThermalConductivityWattsPerMeterKelvin {
    /// Construct a positive finite thermal conductivity.
    ///
    /// # Errors
    ///
    /// Returns a typed error when `value_w_m_k` is not finite or is not positive.
    pub fn try_new(value_w_m_k: f64) -> Result<Self, MeteorologyError> {
        validate_positive("thermal_conductivity_w_m_k", value_w_m_k)?;
        Ok(Self(value_w_m_k))
    }

    /// Raw value in watts per meter per kelvin.
    #[must_use]
    pub const fn as_watts_per_meter_kelvin(self) -> f64 {
        self.0
    }
}

/// Latent heat in joules per kilogram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatentHeatJoulesPerKilogram(f64);

impl LatentHeatJoulesPerKilogram {
    /// Construct a positive finite latent heat.
    ///
    /// # Errors
    ///
    /// Returns a typed error when `value_j_kg` is not finite or is not positive.
    pub fn try_new(value_j_kg: f64) -> Result<Self, MeteorologyError> {
        validate_positive("latent_heat_j_kg", value_j_kg)?;
        Ok(Self(value_j_kg))
    }

    /// Raw value in joules per kilogram.
    #[must_use]
    pub const fn as_joules_per_kilogram(self) -> f64 {
        self.0
    }
}

/// SNOBAL effective snow conductivity after Yen (1965) and Anderson (1976).
///
/// This is the exact `KTS` plus `efcon` formulation used by libsnobal:
/// dry snow conduction is augmented by saturated pore-vapor diffusion at the
/// supplied layer temperature and atmospheric pressure.
///
/// # Errors
///
/// Returns a typed error for non-positive density, invalid temperature or
/// pressure, saturation pressure at/above atmospheric pressure, or a
/// non-finite/non-positive effective conductivity.
pub fn snow_effective_thermal_conductivity_snobal(
    snow_density_kg_m3: f64,
    snow_temperature: TemperatureCelsius,
    air_pressure: PressurePascals,
) -> Result<ThermalConductivityWattsPerMeterKelvin, MeteorologyError> {
    validate_positive("snow_density_kg_m3", snow_density_kg_m3)?;
    let temperature_kelvin = libsnobal_kelvin(snow_temperature)?;
    let pressure_pa = air_pressure.as_pascals();
    let saturation_pressure_pa =
        saturation_vapor_pressure_snobal_pa(snow_temperature)?.as_pascals();
    if saturation_pressure_pa >= pressure_pa {
        return Err(MeteorologyError::OutOfAuthority {
            quantity: "snow_saturation_pressure_pa",
            value: saturation_pressure_pa,
            minimum: 0.0,
            maximum: pressure_pa,
        });
    }
    // UNIT-CONVERSION-ALLOW: mm_m_scale exact libsnobal KTS density ratio.
    let relative_density = snow_density_kg_m3 / 1_000.0;
    let dry_conductivity_w_m_k = CALORIE_TO_JOULE
        * SNOBAL_SNOW_CONDUCTIVITY_COEFFICIENT_CAL_M_S_K
        * relative_density
        * relative_density;
    let diffusivity_m2_s = 0.65
        * (SEA_LEVEL_PRESSURE_PA / pressure_pa)
        * (temperature_kelvin / LIBSNOBAL_FREEZE_K).powf(14.0)
        * SNOBAL_POROUS_LAYER_DIFFUSIVITY_SCALE_M2_S;
    let latent_heat_j_kg =
        latent_heat_for_surface_temperature(snow_temperature)?.as_joules_per_kilogram();
    let mixing_ratio = (MOLAR_MASS_WATER_KG_PER_KMOL / MOLAR_MASS_DRY_AIR_KG_PER_KMOL)
        * saturation_pressure_pa
        / (pressure_pa - saturation_pressure_pa);
    ThermalConductivityWattsPerMeterKelvin::try_new(
        dry_conductivity_w_m_k + latent_heat_j_kg * diffusivity_m2_s * mixing_ratio,
    )
}

/// Saturation vapor pressure over ice at/below freezing and water above.
///
/// # Errors
///
/// Returns a typed error if temperature conversion or pressure construction
/// fails.
pub fn saturation_vapor_pressure_snobal_pa(
    temperature: TemperatureCelsius,
) -> Result<PressurePascals, MeteorologyError> {
    let temperature_kelvin = libsnobal_kelvin(temperature)?;
    if temperature.as_celsius() <= 0.0 {
        saturation_vapor_pressure_ice_pa(temperature_kelvin)
    } else {
        saturation_vapor_pressure_water_pa(temperature_kelvin)
    }
}

/// Latent heat of vaporization, or sublimation at/below freezing.
///
/// # Errors
///
/// Returns a typed error if the temperature or output latent heat is invalid.
pub fn latent_heat_for_surface_temperature(
    temperature: TemperatureCelsius,
) -> Result<LatentHeatJoulesPerKilogram, MeteorologyError> {
    let temperature_kelvin = libsnobal_kelvin(temperature)?;
    let value = latent_heat_vaporization_j_kg(temperature_kelvin);
    if temperature.as_celsius() <= 0.0 {
        LatentHeatJoulesPerKilogram::try_new(value + latent_heat_fusion_j_kg(temperature_kelvin))
    } else {
        LatentHeatJoulesPerKilogram::try_new(value)
    }
}

fn saturation_vapor_pressure_ice_pa(
    temperature_kelvin: f64,
) -> Result<PressurePascals, MeteorologyError> {
    let log_10 = 10.0_f64.ln();
    let exponent = -9.09718 * ((LIBSNOBAL_FREEZE_K / temperature_kelvin) - 1.0)
        - 3.56654 * (LIBSNOBAL_FREEZE_K / temperature_kelvin).ln() / log_10
        + 0.876_793 * (1.0 - (temperature_kelvin / LIBSNOBAL_FREEZE_K))
        + 6.1071_f64.log10();
    // UNIT-CONVERSION-ALLOW: cm_m_scale retained SNOBAL millibar-to-pascal conversion.
    PressurePascals::try_new(10.0_f64.powf(exponent) * 100.0)
}

pub(crate) fn saturation_vapor_pressure_water_pa(
    temperature_kelvin: f64,
) -> Result<PressurePascals, MeteorologyError> {
    let log_10 = 10.0_f64.ln();
    let exponent = -7.90298 * (BOILING_POINT_K / temperature_kelvin - 1.0)
        + 5.02808 * (BOILING_POINT_K / temperature_kelvin).ln() / log_10
        - 1.3816e-7 * (10.0_f64.powf(11.344 * (1.0 - temperature_kelvin / BOILING_POINT_K)) - 1.0)
        + 8.1328e-3
            * (10.0_f64.powf(-3.49149 * (BOILING_POINT_K / temperature_kelvin - 1.0)) - 1.0)
        + SEA_LEVEL_PRESSURE_PA.log10();
    PressurePascals::try_new(10.0_f64.powf(exponent))
}

fn latent_heat_vaporization_j_kg(temperature_kelvin: f64) -> f64 {
    2.5e6 - 2.955_73e3 * (temperature_kelvin - LIBSNOBAL_FREEZE_K)
}

fn latent_heat_fusion_j_kg(temperature_kelvin: f64) -> f64 {
    3.336e5 + 1.6667e2 * (LIBSNOBAL_FREEZE_K - temperature_kelvin)
}

pub(crate) fn libsnobal_kelvin(temperature: TemperatureCelsius) -> Result<f64, MeteorologyError> {
    let value_c = temperature.as_celsius();
    if value_c <= -LIBSNOBAL_FREEZE_K {
        return Err(MeteorologyError::BelowAbsoluteZero {
            quantity: "temperature_c",
            value_c,
        });
    }
    Ok(value_c + LIBSNOBAL_FREEZE_K)
}

pub(crate) fn validate_finite(boundary: &'static str, value: f64) -> Result<(), MeteorologyError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(BoundaryError::NonFinite { boundary, value }.into())
    }
}

pub(crate) fn validate_positive(
    boundary: &'static str,
    value: f64,
) -> Result<(), MeteorologyError> {
    validate_finite(boundary, value)?;
    if value <= 0.0 {
        return Err(MeteorologyError::NonPositive {
            quantity: boundary,
            value,
        });
    }
    Ok(())
}
