//! Engine-owned raw optical basis and actual-forcing thermal projection.
//!
//! This is the raw preparation boundary for SC-NATIVEPARAM-001 revision 16 and
//! SC-NATIVEGROUND-001 revision 36.  It deliberately has no date, ordinal, or
//! historical-response-table selector.

use super::fixed256::Fixed256;
use super::solar_slab::{RawLayer, boundary_response, unresolved_boundary_response};
use sha2::{Digest, Sha256};
use std::{fmt, sync::OnceLock};

const BASIS_V1_ID: &[u8] = b"OPENWEPP_COLD_RAW_BASIS_V1\0";
const BASIS_V1_SHA256: &str = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7";
const BASIS_V2_ID: &[u8] = b"OPENWEPP_COLD_RAW_BASIS_V2\0";
const BASIS_V2_SHA256: &str = "5fb0c7cacfa0adea2a9a71e627d5e5fd2dd9760bc888291573f562ad0f5ea223";
const BASIS_V3_ID: &[u8] = b"OPENWEPP_COLD_RAW_BASIS_V3\0";
const BASIS_V3_SHA256: &str = "620907c850a6f374c59727c9fc144eefd6a4c12e7cd48c5f0aed057205fa8dfa";
// The former 33-node V3 digest is deliberately not retained: revision 45
// denies it.  A 65x17 successor is admitted only after its manifest and
// independent axis-isolated qualification are installed with this source.
const BASIS_LEN: usize = 9_227_603;
const BASIS_V3_LEN: usize = 72_429_395;
const MASS_COUNT: usize = 33;
const UNRESOLVED_MASS_COUNT: usize = 65;
const MAX_NUMERICAL_COVER_FRACTION: f64 = 0.1;
const WAVE_COUNT: usize = 4_336;
const WAVE_COUNT_V3: usize = 17_344;
const THERMAL_CHANNELS: usize = 4;
const SIGMA: f64 = 5.670_374_419_184_429_4e-8;

/// Complete V4 custody for the qualified finite-slab basis.  These hashes
/// name the retained primitive, factorization and source artifacts rather
/// than permitting publication/checkpoint code to invent sidecar identities.
#[must_use]
pub(crate) const fn unresolved_basis_v4_identity() -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    (
        "OPENWEPP_COLD_RAW_BASIS_V3",
        BASIS_V3_SHA256,
        "e13171a0aca3034e624acd28f860cd41c92d015cc86e5e932ffe64e7c4021464",
        "b7d2058a677ea46d7b83276ff590bc36db767ed9f0500c9c100ea1118e6571fb",
        "03e2d0957ce3212c8f46b0325c28386ed92ce13d998059cef9ee767526b547a1",
    )
}

/// Immutable engine asset identities bound into supplied-V2 restart custody.
#[must_use]
pub(crate) const fn embedded_asset_identities() -> (
    &'static str,
    &'static str,
    u64,
    &'static str,
    &'static str,
    u64,
) {
    (
        "OPENWEPP_COLD_RAW_BASIS_V1",
        BASIS_V1_SHA256,
        BASIS_LEN as u64,
        "OPENWEPP_COLD_RAW_BASIS_V2",
        BASIS_V2_SHA256,
        BASIS_LEN as u64,
    )
}

static EMBEDDED_V1: &[u8] = include_bytes!("../../../assets/cold_raw_basis_v1.bin");
static EMBEDDED_V2: &[u8] = include_bytes!("../../../assets/cold_raw_basis_v2.bin");
static EMBEDDED_V3: &[u8] = include_bytes!("../../../assets/cold_raw_basis_v3.bin");
static VALIDATED_V1: OnceLock<Result<ColdRawBasis, ColdRawOpticsError>> = OnceLock::new();
static VALIDATED_V2: OnceLock<Result<ColdRawBasis, ColdRawOpticsError>> = OnceLock::new();
static VALIDATED_V3: OnceLock<Result<ColdRawBasis, ColdRawOpticsError>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColdRawOpticsError {
    BasisLength,
    BasisHeader,
    BasisDigest,
    BasisLayout,
    NonFiniteRawBasis,
    BasisQualificationPending,
    Domain(&'static str),
}

impl fmt::Display for ColdRawOpticsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BasisLength => write!(formatter, "cold raw basis length is invalid"),
            Self::BasisHeader => write!(formatter, "cold raw basis header is invalid"),
            Self::BasisDigest => write!(formatter, "cold raw basis digest is invalid"),
            Self::BasisLayout => write!(formatter, "cold raw basis layout is invalid"),
            Self::NonFiniteRawBasis => {
                write!(formatter, "cold raw basis contains a non-finite value")
            }
            Self::BasisQualificationPending => {
                write!(
                    formatter,
                    "cold unresolved raw basis qualification is pending"
                )
            }
            Self::Domain(message) => write!(formatter, "cold raw optical domain: {message}"),
        }
    }
}

impl std::error::Error for ColdRawOpticsError {}

/// Validated immutable raw optical basis.  The backing bytes are engine-owned.
#[derive(Debug, Clone, Copy)]
pub struct ColdRawBasis {
    bytes: &'static [u8],
    mass_offset: usize,
    nodes_offset: usize,
    thermal_offset: usize,
    wave_count: usize,
    mass_count: usize,
    support_min_kg_m2: f64,
    support_max_kg_m2: f64,
    mass_midpoint_kg_m2: f64,
    mass_half_width_kg_m2: f64,
    sqrt_mass_coordinate: bool,
}

impl ColdRawBasis {
    pub fn embedded() -> Result<Self, ColdRawOpticsError> {
        VALIDATED_V1
            .get_or_init(|| {
                Self::validate(
                    EMBEDDED_V1,
                    BASIS_V1_ID,
                    BASIS_V1_SHA256,
                    BASIS_LEN,
                    WAVE_COUNT,
                    MASS_COUNT,
                    4.0..=11.0,
                )
            })
            .clone()
    }

    pub(crate) fn low_embedded() -> Result<Self, ColdRawOpticsError> {
        VALIDATED_V2
            .get_or_init(|| {
                Self::validate(
                    EMBEDDED_V2,
                    BASIS_V2_ID,
                    BASIS_V2_SHA256,
                    BASIS_LEN,
                    WAVE_COUNT,
                    MASS_COUNT,
                    1.0..=4.0,
                )
            })
            .clone()
    }

    /// Distinct NG45 finite-slab basis.  Its 0..1 support is never selected
    /// by the resolved V1/V2 response path.
    pub(crate) fn unresolved_embedded() -> Result<Self, ColdRawOpticsError> {
        VALIDATED_V3
            .get_or_init(|| Self::validate_unresolved_successor(EMBEDDED_V3, BASIS_V3_SHA256))
            .clone()
    }

    #[cfg(test)]
    fn unresolved_candidate() -> Result<Self, ColdRawOpticsError> {
        Self::validate_unresolved_successor(EMBEDDED_V3, BASIS_V3_SHA256)
    }

    /// Successor admission hook.  The manifest supplier provides the exact
    /// digest only after the frozen 65x17 qualification has passed; callers
    /// cannot select a structural match or the rejected 33-node asset.
    fn validate_unresolved_successor(
        bytes: &'static [u8],
        sha256: &str,
    ) -> Result<Self, ColdRawOpticsError> {
        Self::validate(
            bytes,
            BASIS_V3_ID,
            sha256,
            BASIS_V3_LEN,
            WAVE_COUNT_V3,
            UNRESOLVED_MASS_COUNT,
            0.0..=1.0,
        )
    }

    #[allow(clippy::float_cmp)] // The 0..1 successor basis identity is a canonical discrete asset classification.
    fn validate(
        bytes: &'static [u8],
        basis_id: &[u8],
        basis_sha256: &str,
        basis_len: usize,
        wave_count: usize,
        mass_count: usize,
        support_kg_m2: std::ops::RangeInclusive<f64>,
    ) -> Result<Self, ColdRawOpticsError> {
        let support_min_kg_m2 = *support_kg_m2.start();
        let support_max_kg_m2 = *support_kg_m2.end();
        if bytes.len() != basis_len {
            return Err(ColdRawOpticsError::BasisLength);
        }
        if !bytes.starts_with(basis_id) {
            return Err(ColdRawOpticsError::BasisHeader);
        }
        let digest = format!("{:x}", Sha256::digest(bytes));
        if digest != basis_sha256 {
            return Err(ColdRawOpticsError::BasisDigest);
        }
        let mass_offset = basis_id.len();
        let nodes_offset = mass_offset + mass_count * 8;
        let thermal_offset = nodes_offset + wave_count * 2 * 8;
        let expected = thermal_offset
            + wave_count * 2 * mass_count * THERMAL_CHANNELS * 8
            + 2 * 5 * 3 * 8
            + 2 * 4 * 8;
        if expected != bytes.len() {
            return Err(ColdRawOpticsError::BasisLayout);
        }
        let basis = Self {
            bytes,
            mass_offset,
            nodes_offset,
            thermal_offset,
            wave_count,
            mass_count,
            support_min_kg_m2,
            support_max_kg_m2,
            mass_midpoint_kg_m2: support_min_kg_m2.midpoint(support_max_kg_m2),
            mass_half_width_kg_m2: (support_max_kg_m2 - support_min_kg_m2) / 2.0,
            sqrt_mass_coordinate: mass_count == UNRESOLVED_MASS_COUNT
                && support_min_kg_m2 == 0.
                && support_max_kg_m2 == 1.,
        };
        for offset in (mass_offset..bytes.len()).step_by(8) {
            if !basis.scalar(offset).is_finite() {
                return Err(ColdRawOpticsError::NonFiniteRawBasis);
            }
        }
        Ok(basis)
    }

    const fn wave_count(&self) -> usize {
        self.wave_count
    }

    pub(super) fn supports(&self, covered_mass_kg_m2: f64) -> bool {
        covered_mass_kg_m2.is_finite()
            && (self.support_min_kg_m2..=self.support_max_kg_m2).contains(&covered_mass_kg_m2)
    }

    fn normalized_mass(&self, covered_mass_kg_m2: f64) -> Result<f64, ColdRawOpticsError> {
        if !self.supports(covered_mass_kg_m2) {
            return Err(ColdRawOpticsError::Domain("covered mass"));
        }
        Ok(if self.sqrt_mass_coordinate {
            2. * covered_mass_kg_m2.sqrt() - 1.
        } else {
            (covered_mass_kg_m2 - self.mass_midpoint_kg_m2) / self.mass_half_width_kg_m2
        })
    }

    fn scalar(&self, offset: usize) -> f64 {
        let mut bytes = [0_u8; 8];
        bytes.copy_from_slice(&self.bytes[offset..offset + 8]);
        f64::from_le_bytes(bytes)
    }
    fn wavelength_um(&self, index: usize) -> f64 {
        self.scalar(self.nodes_offset + index * 16)
    }
    fn mass_node(&self, index: usize) -> f64 {
        self.scalar(self.mass_offset + index * 8)
    }
    const fn mass_count(&self) -> usize {
        self.mass_count
    }
    fn weight_um(&self, index: usize) -> f64 {
        self.scalar(self.nodes_offset + index * 16 + 8)
    }
    fn factor(&self, wave: usize, level: usize, mass: usize, channel: usize) -> f64 {
        let index =
            (((wave * 2 + level) * self.mass_count + mass) * THERMAL_CHANNELS + channel) * 8;
        self.scalar(self.thermal_offset + index)
    }

    /// Authenticated trailing solar triple, in stored direct/diffuse band order.
    pub(super) fn solar_triple(
        &self,
        direct: bool,
        band: usize,
    ) -> Result<(f64, f64, f64), ColdRawOpticsError> {
        if band >= 5 {
            return Err(ColdRawOpticsError::BasisLayout);
        }
        let solar_offset =
            self.thermal_offset + self.wave_count * 2 * self.mass_count * THERMAL_CHANNELS * 8;
        let direction = usize::from(!direct);
        let offset = solar_offset + (direction * 5 + band) * 3 * 8;
        Ok((
            self.scalar(offset),
            self.scalar(offset + 8),
            self.scalar(offset + 16),
        ))
    }

    /// Authenticated trailing NIR quadrature weights in stored band order.
    pub(super) fn nir_weights(&self, direct: bool) -> [f64; 4] {
        let solar_offset =
            self.thermal_offset + self.wave_count * 2 * self.mass_count * THERMAL_CHANNELS * 8;
        let weight_offset = solar_offset + 2 * 5 * 3 * 8 + usize::from(!direct) * 4 * 8;
        core::array::from_fn(|band| self.scalar(weight_offset + band * 8))
    }

    /// Normalize one authenticated NIR group in stored band order at the
    /// canonical fixed-256 arithmetic boundary.
    pub(super) fn normalized_nir_weights(
        &self,
        direct: bool,
    ) -> Result<Vec<Fixed256>, ColdRawOpticsError> {
        Fixed256::normalize_positive_group(&self.nir_weights(direct))
            .map_err(|_| ColdRawOpticsError::Domain("NIR quadrature weights"))
    }
}

/// Actual material and sky temperatures for one occupied cold clock.
#[derive(Debug, Clone, Copy)]
pub struct ColdThermalForcing {
    covered_mass_kg_m2: f64,
    cover_fraction: f64,
    snow_temperature_k: f64,
    litter_temperature_k: f64,
    sky_temperature_k: f64,
    lw_down_w_m2: f64,
}

impl ColdThermalForcing {
    pub fn new(
        covered_mass_kg_m2: f64,
        cover_fraction: f64,
        snow_temperature_k: f64,
        litter_temperature_k: f64,
        sky_temperature_k: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        if !covered_mass_kg_m2.is_finite() || !(4.0..=11.0).contains(&covered_mass_kg_m2) {
            return Err(ColdRawOpticsError::Domain("covered mass"));
        }
        if !(cover_fraction.is_finite()
            && cover_fraction > 0.0
            && cover_fraction <= MAX_NUMERICAL_COVER_FRACTION)
        {
            return Err(ColdRawOpticsError::Domain("cover fraction"));
        }
        if !snow_temperature_k.is_finite() || !(265.0..273.15).contains(&snow_temperature_k) {
            return Err(ColdRawOpticsError::Domain("snow temperature"));
        }
        if !litter_temperature_k.is_finite() || !(265.0..=320.0).contains(&litter_temperature_k) {
            return Err(ColdRawOpticsError::Domain("litter temperature"));
        }
        if !sky_temperature_k.is_finite() || sky_temperature_k < 0.0 {
            return Err(ColdRawOpticsError::Domain("sky temperature"));
        }
        let lw_down_w_m2 = SIGMA * sky_temperature_k.powi(4);
        if !lw_down_w_m2.is_finite() {
            return Err(ColdRawOpticsError::Domain("derived downward longwave"));
        }
        Ok(Self {
            covered_mass_kg_m2,
            cover_fraction,
            snow_temperature_k,
            litter_temperature_k,
            sky_temperature_k,
            lw_down_w_m2,
        })
    }

    /// Derive Planck-sky temperature from the actual downward longwave forcing.
    pub fn from_longwave(
        covered_mass_kg_m2: f64,
        cover_fraction: f64,
        snow_temperature_k: f64,
        litter_temperature_k: f64,
        lw_down_w_m2: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        if !lw_down_w_m2.is_finite() || lw_down_w_m2 < 0.0 {
            return Err(ColdRawOpticsError::Domain("downward longwave"));
        }
        let sky_temperature_k = sky_temperature_from_longwave(lw_down_w_m2)?;
        if !covered_mass_kg_m2.is_finite() || !(4.0..=11.0).contains(&covered_mass_kg_m2) {
            return Err(ColdRawOpticsError::Domain("covered mass"));
        }
        if !(cover_fraction.is_finite()
            && cover_fraction > 0.0
            && cover_fraction <= MAX_NUMERICAL_COVER_FRACTION)
        {
            return Err(ColdRawOpticsError::Domain("cover fraction"));
        }
        if !snow_temperature_k.is_finite() || !(265.0..273.15).contains(&snow_temperature_k) {
            return Err(ColdRawOpticsError::Domain("snow temperature"));
        }
        if !litter_temperature_k.is_finite() || !(265.0..=320.0).contains(&litter_temperature_k) {
            return Err(ColdRawOpticsError::Domain("litter temperature"));
        }
        Ok(Self {
            covered_mass_kg_m2,
            cover_fraction,
            snow_temperature_k,
            litter_temperature_k,
            sky_temperature_k,
            lw_down_w_m2,
        })
    }
}

fn sky_temperature_from_longwave(lw_down_w_m2: f64) -> Result<f64, ColdRawOpticsError> {
    if !lw_down_w_m2.is_finite() || lw_down_w_m2 < 0.0 {
        return Err(ColdRawOpticsError::Domain("downward longwave"));
    }
    let sky_temperature_k = (lw_down_w_m2.sqrt() / SIGMA.sqrt()).sqrt();
    if sky_temperature_k.is_finite() {
        Ok(sky_temperature_k)
    } else {
        Err(ColdRawOpticsError::Domain("derived sky temperature"))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColdThermalOptics {
    pub snow_lw_w_m2: f64,
    pub litter_lw_w_m2: f64,
}

/// Fixed-geometry shortwave response sealed to one covered fraction, four
/// clock groups, and the qualified effective direct cosine.
#[derive(Debug, Clone)]
pub(super) struct ColdSolarPrepared {
    cover_fraction: f64,
    groups: [f64; 4],
    effective_mu: Option<f64>,
    snow: Vec<f64>,
    litter_delta: Vec<f64>,
    support_min_kg_m2: f64,
    support_max_kg_m2: f64,
    mass_midpoint_kg_m2: f64,
    mass_half_width_kg_m2: f64,
    sqrt_mass_coordinate: bool,
    low_response: Option<Box<Self>>,
}

impl ColdSolarPrepared {
    #[allow(
        clippy::too_many_lines,
        clippy::float_cmp,
        reason = "The fixed-256 preparation retains exact zero-group custody and one explicit spectral projection."
    )]
    pub(super) fn from_actual_shortwave(
        basis: ColdRawBasis,
        cover_fraction: f64,
        groups: [f64; 4],
        effective_mu: Option<f64>,
    ) -> Result<Self, ColdRawOpticsError> {
        if !(cover_fraction.is_finite()
            && cover_fraction > 0.
            && cover_fraction <= MAX_NUMERICAL_COVER_FRACTION)
            || groups.iter().any(|value| !value.is_finite() || *value < 0.)
            || effective_mu.is_some_and(|value| !(value.is_finite() && 0. < value && value <= 1.))
            || (groups[0] > 0. || groups[2] > 0.) && effective_mu.is_none()
        {
            return Err(ColdRawOpticsError::Domain("shortwave binding"));
        }
        if groups == [0.; 4] {
            return Ok(Self {
                cover_fraction,
                groups,
                effective_mu,
                snow: vec![0.; 21],
                litter_delta: vec![0.; 21],
                support_min_kg_m2: basis.support_min_kg_m2,
                support_max_kg_m2: basis.support_max_kg_m2,
                mass_midpoint_kg_m2: basis.mass_midpoint_kg_m2,
                mass_half_width_kg_m2: basis.mass_half_width_kg_m2,
                sqrt_mass_coordinate: basis.sqrt_mass_coordinate,
                low_response: None,
            });
        }
        let mass_count = basis.mass_count();
        let mut snow = vec![0.; mass_count];
        let mut delta = vec![0.; mass_count];
        let zero =
            Fixed256::import(0.).map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
        let one =
            Fixed256::import(1.).map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
        let group_fixed: [Fixed256; 4] = groups
            .map(|group| {
                Fixed256::import(group).map_err(|_| ColdRawOpticsError::Domain("solar projection"))
            })
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
        let mut snow_fixed = vec![zero.clone(); mass_count];
        let mut delta_fixed = vec![zero.clone(); mass_count];
        for node in 0..mass_count {
            let mass = basis.mass_node(node);
            for direct in [true, false] {
                let group_index = usize::from(!direct);
                let nir_group_index = if direct { 2 } else { 3 };
                let group = if direct {
                    &group_fixed[0]
                } else {
                    &group_fixed[1]
                };
                let nir_group = &group_fixed[nir_group_index];
                let group_positive = groups[group_index] > 0.;
                let nir_positive = groups[nir_group_index] > 0.;
                if !group_positive && !nir_positive {
                    continue;
                }
                let mu = if direct {
                    effective_mu.ok_or(ColdRawOpticsError::Domain("shortwave cosine"))?
                } else {
                    1.
                };
                let weights = if nir_positive {
                    Some(basis.normalized_nir_weights(direct)?)
                } else {
                    None
                };
                for band in 0..5 {
                    let (k, w, g) = basis.solar_triple(direct, band)?;
                    let albedo = if band == 0 { 0.10 } else { 0.18 };
                    let scale = if band == 0 {
                        if !group_positive {
                            continue;
                        }
                        group.clone()
                    } else {
                        if !nir_positive {
                            continue;
                        }
                        let weight = &weights
                            .as_ref()
                            .ok_or(ColdRawOpticsError::Domain("NIR quadrature weights"))?[band - 1];
                        nir_group
                            .mul(weight)
                            .map_err(|_| ColdRawOpticsError::Domain("NIR projection"))?
                    };
                    let slab_response = if basis.sqrt_mass_coordinate {
                        unresolved_boundary_response
                    } else {
                        boundary_response
                    };
                    let r = slab_response(
                        &[RawLayer {
                            extinction_m2_kg: k,
                            single_scatter_albedo: w,
                            asymmetry: g,
                            covered_mass_kg_m2: mass,
                            cover_fraction,
                        }],
                        mu,
                        albedo,
                        if direct { 1. } else { 0. },
                        if direct { 0. } else { 1. },
                    )
                    .map_err(|_| ColdRawOpticsError::Domain("solar slab"))?;
                    let snow_part = r
                        .snow_absorbed_integral
                        .mul(&scale)
                        .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
                    let floor_part = r
                        .floor_absorbed
                        .mul(&scale)
                        .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
                    let bare = one
                        .sub(
                            &Fixed256::import(albedo)
                                .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?,
                        )
                        .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
                    let bare_part = bare
                        .mul(&scale)
                        .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
                    snow_fixed[node] = snow_fixed[node]
                        .add(&snow_part)
                        .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
                    delta_fixed[node] = delta_fixed[node]
                        .add(
                            &floor_part
                                .sub(&bare_part)
                                .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?,
                        )
                        .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
                }
            }
        }
        for node in 0..mass_count {
            snow[node] = snow_fixed[node]
                .to_f64()
                .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
            delta[node] = delta_fixed[node]
                .to_f64()
                .map_err(|_| ColdRawOpticsError::Domain("solar projection"))?;
        }
        let x: Vec<f64> = (0..mass_count)
            .map(|i| basis.normalized_mass(basis.mass_node(i)))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            cover_fraction,
            groups,
            effective_mu,
            snow: if basis.support_min_kg_m2 < 4.0 {
                fit_boundary_full(&x, &snow, cover_fraction)?
            } else {
                fit_boundary(&x, &snow, cover_fraction)?
            },
            litter_delta: if basis.support_min_kg_m2 < 4.0 {
                fit_boundary_full(&x, &delta, cover_fraction)?
            } else {
                fit_boundary(&x, &delta, cover_fraction)?
            },
            support_min_kg_m2: basis.support_min_kg_m2,
            support_max_kg_m2: basis.support_max_kg_m2,
            mass_midpoint_kg_m2: basis.mass_midpoint_kg_m2,
            mass_half_width_kg_m2: basis.mass_half_width_kg_m2,
            sqrt_mass_coordinate: basis.sqrt_mass_coordinate,
            low_response: None,
        })
    }

    pub(super) fn continuous_actual_shortwave(
        cover_fraction: f64,
        groups: [f64; 4],
        effective_mu: Option<f64>,
    ) -> Result<Self, ColdRawOpticsError> {
        let mut high = Self::from_actual_shortwave(
            ColdRawBasis::embedded()?,
            cover_fraction,
            groups,
            effective_mu,
        )?;
        high.low_response = Some(Box::new(Self::from_actual_shortwave(
            ColdRawBasis::low_embedded()?,
            cover_fraction,
            groups,
            effective_mu,
        )?));
        Ok(high)
    }
    /// Prepare the distinct r45 0..1 finite-slab response.  This never falls
    /// through to V1/V2 and therefore remains unavailable until the 65x17
    /// basis is authenticated and independently qualified.
    pub(super) fn unresolved_actual_shortwave(
        cover_fraction: f64,
        groups: [f64; 4],
        effective_mu: Option<f64>,
    ) -> Result<Self, ColdRawOpticsError> {
        Self::from_actual_shortwave(
            ColdRawBasis::unresolved_embedded()?,
            cover_fraction,
            groups,
            effective_mu,
        )
    }
    pub(super) fn evaluate(&self, mass: f64) -> Result<(f64, f64), ColdRawOpticsError> {
        if mass.is_finite() && mass < 4.0 && self.low_response.is_some() {
            return self
                .low_response
                .as_deref()
                .ok_or(ColdRawOpticsError::Domain("covered mass"))?
                .evaluate(mass);
        }
        if !mass.is_finite() || !(self.support_min_kg_m2..=self.support_max_kg_m2).contains(&mass) {
            return Err(ColdRawOpticsError::Domain("covered mass"));
        }
        let x = prepared_mass_coordinate(
            mass,
            self.sqrt_mass_coordinate,
            self.mass_midpoint_kg_m2,
            self.mass_half_width_kg_m2,
        );
        if self.sqrt_mass_coordinate && mass == 0. {
            return Ok((0., 0.));
        }
        let snow = clenshaw(&self.snow, x);
        let litter_delta = clenshaw(&self.litter_delta, x);
        if !snow.is_finite() || snow < 0.0 || !litter_delta.is_finite() {
            return Err(ColdRawOpticsError::Domain("solar projection"));
        }
        Ok((snow, litter_delta))
    }
    pub(super) const fn groups(&self) -> [f64; 4] {
        self.groups
    }
    pub(super) const fn cover_fraction(&self) -> f64 {
        self.cover_fraction
    }
    pub(super) const fn effective_mu(&self) -> Option<f64> {
        self.effective_mu
    }
    pub(super) fn supports(&self, covered_mass_kg_m2: f64) -> bool {
        if covered_mass_kg_m2.is_finite() && covered_mass_kg_m2 < 4.0 && self.low_response.is_some()
        {
            return self
                .low_response
                .as_deref()
                .is_some_and(|low| low.supports(covered_mass_kg_m2));
        }
        covered_mass_kg_m2.is_finite()
            && (self.support_min_kg_m2..=self.support_max_kg_m2).contains(&covered_mass_kg_m2)
    }
}

/// Canonical r23 thermal preparation: actual sky plus 33x17 material nodes.
/// Coefficients retain mass 0..12 and material-temperature 0..10.
#[derive(Debug, Clone)]
pub struct ColdThermalPrepared {
    cover_fraction: f64,
    lw_down_w_m2: f64,
    boundary_a: Vec<f64>,
    boundary_b: Vec<f64>,
    emission_a: Vec<f64>,
    emission_b: Vec<f64>,
    emission_c: Vec<f64>,
    support_min_kg_m2: f64,
    support_max_kg_m2: f64,
    mass_midpoint_kg_m2: f64,
    mass_half_width_kg_m2: f64,
    sqrt_mass_coordinate: bool,
    full_mass_series: bool,
    low_response: Option<Box<Self>>,
}

impl ColdThermalPrepared {
    #[allow(clippy::too_many_lines)] // Coupled angular qualification keeps every admissibility bound beside its source basis.
    pub fn from_actual_longwave(
        basis: ColdRawBasis,
        cover_fraction: f64,
        lw_down_w_m2: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        if !(cover_fraction.is_finite()
            && cover_fraction > 0.0
            && cover_fraction <= MAX_NUMERICAL_COVER_FRACTION)
        {
            return Err(ColdRawOpticsError::Domain("cover fraction"));
        }
        if !lw_down_w_m2.is_finite() || lw_down_w_m2 < 0.0 {
            return Err(ColdRawOpticsError::Domain("downward longwave"));
        }
        let sky_temperature_k = sky_temperature_from_longwave(lw_down_w_m2)?;
        let mass_count = basis.mass_count();
        let mass_x: Vec<f64> = (0..mass_count)
            .map(|i| basis.normalized_mass(basis.mass_node(i)))
            .collect::<Result<_, _>>()?;
        // Raw level 0 is retained solely to qualify level-1 angular refinement.
        // The Planck 265--320 K envelope makes this a uniform tile-power bound.
        for m in 0..mass_count {
            let mut angular = 0.0;
            let mut face = 0.0;
            for wave in 0..basis.wave_count() {
                let wavelength = basis.wavelength_um(wave);
                let material =
                    planck_exitance_um(wavelength, 320.0)? - planck_exitance_um(wavelength, 265.0)?;
                let sky = (planck_exitance_um(wavelength, sky_temperature_k)?
                    - planck_exitance_um(wavelength, 273.15)?)
                .abs();
                let envelope =
                    MAX_NUMERICAL_COVER_FRACTION * basis.weight_um(wave) * material.max(sky);
                for channel in 0..THERMAL_CHANNELS {
                    angular += envelope
                        * (basis.factor(wave, 0, m, channel) - basis.factor(wave, 1, m, channel))
                            .abs();
                }
                face +=
                    envelope * (basis.factor(wave, 1, m, 0) - basis.factor(wave, 1, m, 3)).abs();
            }
            qualify_angular(angular, face)?;
        }
        let mut boundary_a = vec![0.; mass_count];
        let mut boundary_b = vec![0.; mass_count];
        let mut emission_a = vec![0.; mass_count * 17];
        let mut emission_b = vec![0.; mass_count * 17];
        let mut emission_c = vec![0.; mass_count * 17];
        for m in 0..mass_count {
            for wave in 0..basis.wave_count() {
                let w = basis.weight_um(wave);
                let l = basis.wavelength_um(wave);
                let a = basis.factor(wave, 1, m, 0);
                let b = basis.factor(wave, 1, m, 1);
                let c = basis.factor(wave, 1, m, 2);
                let sky = planck_exitance_um(l, sky_temperature_k)?;
                let tf = planck_exitance_um(l, 273.15)?;
                boundary_a[m] += cover_fraction * w * a * (sky - tf);
                boundary_b[m] += cover_fraction * w * (b - 0.96) * (sky - tf);
                for t in 0..17 {
                    let temp_index = f64::from(
                        u32::try_from(t)
                            .map_err(|_| ColdRawOpticsError::Domain("temperature node index"))?,
                    );
                    let temp = 292.5 + 27.5 * (temp_index * std::f64::consts::PI / 16.).cos();
                    let d = planck_exitance_um(l, temp)? - tf;
                    let i = m * 17 + t;
                    emission_a[i] += cover_fraction * w * a * d;
                    emission_b[i] += cover_fraction * w * (b - 0.96) * d;
                    emission_c[i] += cover_fraction * w * c * d;
                }
            }
        }
        Ok(Self {
            cover_fraction,
            lw_down_w_m2,
            boundary_a: if basis.support_min_kg_m2 < 4.0 {
                fit_boundary_full(&mass_x, &boundary_a, cover_fraction)?
            } else {
                fit_boundary(&mass_x, &boundary_a, cover_fraction)?
            },
            boundary_b: if basis.support_min_kg_m2 < 4.0 {
                fit_boundary_full(&mass_x, &boundary_b, cover_fraction)?
            } else {
                fit_boundary(&mass_x, &boundary_b, cover_fraction)?
            },
            emission_a: if basis.support_min_kg_m2 < 4.0 {
                fit_2d_full(&mass_x, &emission_a, cover_fraction)?
            } else {
                fit_2d(&mass_x, &emission_a, cover_fraction)?
            },
            emission_b: if basis.support_min_kg_m2 < 4.0 {
                fit_2d_full(&mass_x, &emission_b, cover_fraction)?
            } else {
                fit_2d(&mass_x, &emission_b, cover_fraction)?
            },
            emission_c: if basis.support_min_kg_m2 < 4.0 {
                fit_2d_full(&mass_x, &emission_c, cover_fraction)?
            } else {
                fit_2d(&mass_x, &emission_c, cover_fraction)?
            },
            support_min_kg_m2: basis.support_min_kg_m2,
            support_max_kg_m2: basis.support_max_kg_m2,
            mass_midpoint_kg_m2: basis.mass_midpoint_kg_m2,
            mass_half_width_kg_m2: basis.mass_half_width_kg_m2,
            sqrt_mass_coordinate: basis.sqrt_mass_coordinate,
            full_mass_series: basis.support_min_kg_m2 < 4.0,
            low_response: None,
        })
    }

    pub fn continuous_actual_longwave(
        cover_fraction: f64,
        lw_down_w_m2: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        let mut high =
            Self::from_actual_longwave(ColdRawBasis::embedded()?, cover_fraction, lw_down_w_m2)?;
        high.low_response = Some(Box::new(Self::from_actual_longwave(
            ColdRawBasis::low_embedded()?,
            cover_fraction,
            lw_down_w_m2,
        )?));
        Ok(high)
    }
    /// Prepare the distinct r45 0..1 finite-slab thermal response.  The
    /// pending/failed asset is a typed preparation failure, never V2 reuse.
    pub(crate) fn unresolved_actual_longwave(
        cover_fraction: f64,
        lw_down_w_m2: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        Self::from_actual_longwave(
            ColdRawBasis::unresolved_embedded()?,
            cover_fraction,
            lw_down_w_m2,
        )
    }
    pub fn evaluate(
        &self,
        covered_mass_kg_m2: f64,
        snow_temperature_k: f64,
        litter_temperature_k: f64,
    ) -> Result<ColdThermalOptics, ColdRawOpticsError> {
        if covered_mass_kg_m2.is_finite() && covered_mass_kg_m2 < 4.0 && self.low_response.is_some()
        {
            return self
                .low_response
                .as_deref()
                .ok_or(ColdRawOpticsError::Domain("covered mass"))?
                .evaluate(covered_mass_kg_m2, snow_temperature_k, litter_temperature_k);
        }
        if !covered_mass_kg_m2.is_finite()
            || !(self.support_min_kg_m2..=self.support_max_kg_m2).contains(&covered_mass_kg_m2)
            || !snow_temperature_k.is_finite()
            || !(265.0..273.15).contains(&snow_temperature_k)
            || !litter_temperature_k.is_finite()
            || !(265.0..=320.0).contains(&litter_temperature_k)
        {
            return Err(ColdRawOpticsError::Domain("thermal evaluation"));
        }
        if self.sqrt_mass_coordinate && covered_mass_kg_m2 == 0. {
            return Ok(ColdThermalOptics {
                snow_lw_w_m2: 0.,
                litter_lw_w_m2: 0.96 * (self.lw_down_w_m2 - SIGMA * litter_temperature_k.powi(4)),
            });
        }
        let x = prepared_mass_coordinate(
            covered_mass_kg_m2,
            self.sqrt_mass_coordinate,
            self.mass_midpoint_kg_m2,
            self.mass_half_width_kg_m2,
        );
        let zs = (snow_temperature_k - 292.5) / 27.5;
        let zl = (litter_temperature_k - 292.5) / 27.5;
        let evaluate = |values: &[f64], z| {
            if self.full_mass_series {
                eval_full_2d(values, x, z)
            } else {
                eval_2d(values, x, z)
            }
        };
        let a_s = evaluate(&self.emission_a, zs);
        let b_l = evaluate(&self.emission_b, zl);
        let c_s = evaluate(&self.emission_c, zs);
        let c_l = evaluate(&self.emission_c, zl);
        let snow = clenshaw(&self.boundary_a, x) - a_s + c_l - c_s;
        let litter = 0.96 * (self.lw_down_w_m2 - SIGMA * litter_temperature_k.powi(4))
            + clenshaw(&self.boundary_b, x)
            - b_l
            - c_l
            + c_s;
        Ok(ColdThermalOptics {
            snow_lw_w_m2: snow,
            litter_lw_w_m2: litter,
        })
    }

    #[cfg(test)]
    fn evaluate_full_temperature_for_qualification(
        &self,
        covered_mass_kg_m2: f64,
        node_temperature_k: f64,
    ) -> Result<ColdThermalOptics, ColdRawOpticsError> {
        if !covered_mass_kg_m2.is_finite()
            || !(self.support_min_kg_m2..=self.support_max_kg_m2).contains(&covered_mass_kg_m2)
            || !(265.0..=320.0).contains(&node_temperature_k)
        {
            return Err(ColdRawOpticsError::Domain("thermal qualification"));
        }
        if self.sqrt_mass_coordinate && covered_mass_kg_m2 == 0. {
            return Ok(ColdThermalOptics {
                snow_lw_w_m2: 0.,
                litter_lw_w_m2: 0.96 * (self.lw_down_w_m2 - SIGMA * node_temperature_k.powi(4)),
            });
        }
        let x = prepared_mass_coordinate(
            covered_mass_kg_m2,
            self.sqrt_mass_coordinate,
            self.mass_midpoint_kg_m2,
            self.mass_half_width_kg_m2,
        );
        let z = (node_temperature_k - 292.5) / 27.5;
        let evaluate = |values: &[f64]| {
            if self.full_mass_series {
                eval_full_2d(values, x, z)
            } else {
                eval_2d(values, x, z)
            }
        };
        let a = evaluate(&self.emission_a);
        let b = evaluate(&self.emission_b);
        Ok(ColdThermalOptics {
            snow_lw_w_m2: clenshaw(&self.boundary_a, x) - a,
            litter_lw_w_m2: 0.96 * (self.lw_down_w_m2 - SIGMA * node_temperature_k.powi(4))
                + clenshaw(&self.boundary_b, x)
                - b,
        })
    }

    /// NG40-only Tf endpoint evaluation. Strict cold forcing validation stays
    /// in `evaluate`; this path is reachable only from the typed phase regime.
    pub fn evaluate_isothermal(
        &self,
        covered_mass_kg_m2: f64,
        litter_temperature_k: f64,
    ) -> Result<ColdThermalOptics, ColdRawOpticsError> {
        if covered_mass_kg_m2.is_finite() && covered_mass_kg_m2 < 4.0 && self.low_response.is_some()
        {
            return self
                .low_response
                .as_deref()
                .ok_or(ColdRawOpticsError::Domain("covered mass"))?
                .evaluate_isothermal(covered_mass_kg_m2, litter_temperature_k);
        }
        if !covered_mass_kg_m2.is_finite()
            || !(self.support_min_kg_m2..=self.support_max_kg_m2).contains(&covered_mass_kg_m2)
        {
            return Err(ColdRawOpticsError::Domain("covered mass"));
        }
        if !litter_temperature_k.is_finite() || !(265.0..=320.0).contains(&litter_temperature_k) {
            return Err(ColdRawOpticsError::Domain("litter temperature"));
        }
        if self.sqrt_mass_coordinate && covered_mass_kg_m2 == 0. {
            return Ok(ColdThermalOptics {
                snow_lw_w_m2: 0.,
                litter_lw_w_m2: 0.96 * (self.lw_down_w_m2 - SIGMA * litter_temperature_k.powi(4)),
            });
        }
        let x = prepared_mass_coordinate(
            covered_mass_kg_m2,
            self.sqrt_mass_coordinate,
            self.mass_midpoint_kg_m2,
            self.mass_half_width_kg_m2,
        );
        let zs = (273.15 - 292.5) / 27.5;
        let zl = (litter_temperature_k - 292.5) / 27.5;
        let evaluate = |values: &[f64], z| {
            if self.full_mass_series {
                eval_full_2d(values, x, z)
            } else {
                eval_2d(values, x, z)
            }
        };
        let a_s = evaluate(&self.emission_a, zs);
        let b_l = evaluate(&self.emission_b, zl);
        let c_s = evaluate(&self.emission_c, zs);
        let c_l = evaluate(&self.emission_c, zl);
        Ok(ColdThermalOptics {
            snow_lw_w_m2: clenshaw(&self.boundary_a, x) - a_s + c_l - c_s,
            litter_lw_w_m2: 0.96 * (self.lw_down_w_m2 - SIGMA * litter_temperature_k.powi(4))
                + clenshaw(&self.boundary_b, x)
                - b_l
                - c_l
                + c_s,
        })
    }

    /// Covered fraction sealed into this forcing-bound response.
    #[must_use]
    pub const fn cover_fraction(&self) -> f64 {
        self.cover_fraction
    }

    /// Actual downward longwave sealed into this response.
    #[must_use]
    pub const fn lw_down_w_m2(&self) -> f64 {
        self.lw_down_w_m2
    }

    pub(super) fn supports(&self, covered_mass_kg_m2: f64) -> bool {
        if covered_mass_kg_m2.is_finite() && covered_mass_kg_m2 < 4.0 && self.low_response.is_some()
        {
            return self
                .low_response
                .as_deref()
                .is_some_and(|low| low.supports(covered_mass_kg_m2));
        }
        covered_mass_kg_m2.is_finite()
            && (self.support_min_kg_m2..=self.support_max_kg_m2).contains(&covered_mass_kg_m2)
    }
}

fn chebyshev_row(x: f64, n: usize) -> Vec<f64> {
    let mut row = vec![1.; n];
    if n > 1 {
        row[1] = x;
        for i in 2..n {
            row[i] = 2. * x * row[i - 1] - row[i - 2];
        }
    }
    row
}

fn prepared_mass_coordinate(
    mass: f64,
    sqrt_mass_coordinate: bool,
    midpoint: f64,
    half_width: f64,
) -> f64 {
    if sqrt_mass_coordinate {
        2. * mass.sqrt() - 1.
    } else {
        (mass - midpoint) / half_width
    }
}
#[allow(
    clippy::needless_range_loop,
    reason = "bounded pivoted Gaussian elimination indexes the augmented matrix"
)]
fn solve(nodes: &[f64], values: &[f64]) -> Result<Vec<f64>, ColdRawOpticsError> {
    let n = nodes.len();
    if n != values.len() || nodes.iter().chain(values).any(|v| !v.is_finite()) {
        return Err(ColdRawOpticsError::Domain("thermal Vandermonde input"));
    }
    let mut a: Vec<Vec<f64>> = nodes
        .iter()
        .zip(values)
        .map(|(x, y)| {
            let mut r = chebyshev_row(*x, n);
            r.push(*y);
            r
        })
        .collect();
    for c in 0..n {
        let p = (c..n)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .ok_or(ColdRawOpticsError::Domain("thermal Vandermonde pivot"))?;
        if !a[p][c].is_finite() || a[p][c].abs() <= 1e-30 {
            return Err(ColdRawOpticsError::Domain("thermal Vandermonde singular"));
        }
        a.swap(c, p);
        let pivot = a[c][c];
        for j in c..=n {
            a[c][j] /= pivot;
        }
        for i in 0..n {
            if i != c {
                let q = a[i][c];
                for j in c..=n {
                    a[i][j] -= q * a[c][j];
                }
            }
        }
    }
    let out: Vec<f64> = a.iter().map(|r| r[n]).collect();
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err(ColdRawOpticsError::Domain("thermal Vandermonde result"))
    }
}
fn fit_boundary(
    nodes: &[f64],
    values: &[f64],
    fraction: f64,
) -> Result<Vec<f64>, ColdRawOpticsError> {
    let full = solve(nodes, values)?;
    let omitted = full[21..].iter().map(|value| value.abs()).sum::<f64>()
        * MAX_NUMERICAL_COVER_FRACTION
        / fraction;
    qualify_boundary_omitted(omitted)?;
    let coarse_nodes: Vec<f64> = (0..17).map(|i| nodes[2 * i]).collect();
    let coarse_values: Vec<f64> = (0..17).map(|i| values[2 * i]).collect();
    let coarse = solve(&coarse_nodes, &coarse_values)?;
    let mut refinement = 0.0_f64;
    for index in 0..257 {
        let x = -1.0 + 2.0 * f64::from(index) / 256.0;
        refinement = refinement.max((clenshaw(&full, x) - clenshaw(&coarse, x)).abs());
    }
    qualify_refinement(refinement * MAX_NUMERICAL_COVER_FRACTION / fraction)?;
    Ok(full[..21].to_vec())
}

/// Low-support material keeps every resolved mass coefficient.  It performs
/// the same 33/17-node refinement qualification as V1, but has no omitted
/// series whose error could be relaxed or hidden.
fn fit_boundary_full(
    nodes: &[f64],
    values: &[f64],
    fraction: f64,
) -> Result<Vec<f64>, ColdRawOpticsError> {
    let full = solve(nodes, values)?;
    if nodes.len() < 3 || nodes.len() % 2 == 0 || values.len() != nodes.len() {
        return Err(ColdRawOpticsError::Domain("thermal full boundary layout"));
    }
    let coarse_nodes: Vec<f64> = nodes.iter().step_by(2).copied().collect();
    let coarse_values: Vec<f64> = values.iter().step_by(2).copied().collect();
    let coarse = solve(&coarse_nodes, &coarse_values)?;
    let mut refinement = 0.0_f64;
    for index in 0..257 {
        let x = -1.0 + 2.0 * f64::from(index) / 256.0;
        refinement = refinement.max((clenshaw(&full, x) - clenshaw(&coarse, x)).abs());
    }
    qualify_refinement(refinement * MAX_NUMERICAL_COVER_FRACTION / fraction)?;
    Ok(full)
}
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_lossless,
    reason = "fixed 17-node temperature indices are exactly representable"
)]
fn fit_2d(
    mass_nodes: &[f64],
    values: &[f64],
    fraction: f64,
) -> Result<Vec<f64>, ColdRawOpticsError> {
    let temp_nodes: Vec<f64> = (0..17)
        .map(|i| 292.5 + 27.5 * ((i as f64) * std::f64::consts::PI / 16.).cos())
        .map(|t| (t - 292.5) / 27.5)
        .collect();
    let mut intermediate = vec![0.; 33 * 17];
    for m in 0..33 {
        intermediate[m * 17..m * 17 + 17]
            .copy_from_slice(&solve(&temp_nodes, &values[m * 17..m * 17 + 17])?);
    }
    let mut full = vec![0.; 33 * 17];
    for l in 0..17 {
        let column: Vec<f64> = (0..33).map(|m| intermediate[m * 17 + l]).collect();
        let fitted = solve(mass_nodes, &column)?;
        for k in 0..33 {
            full[k * 17 + l] = fitted[k];
        }
    }
    let omitted = full
        .iter()
        .enumerate()
        .filter(|(index, _)| index / 17 > 12 || index % 17 > 10)
        .map(|(_, value)| value.abs())
        .sum::<f64>()
        * MAX_NUMERICAL_COVER_FRACTION
        / fraction;
    qualify_omitted(omitted)?;
    let coarse = coarse_2d(mass_nodes, values)?;
    let mut refinement = 0.0_f64;
    for ix in 0..257 {
        let x = -1.0 + 2.0 * ix as f64 / 256.0;
        for iz in 0..129 {
            let z = -1.0 + 2.0 * iz as f64 / 128.0;
            refinement =
                refinement.max((eval_full_2d(&full, x, z) - eval_coarse_2d(&coarse, x, z)).abs());
        }
    }
    qualify_refinement(refinement * MAX_NUMERICAL_COVER_FRACTION / fraction)?;
    let mut out = vec![0.; 13 * 11];
    for k in 0..13 {
        for l in 0..11 {
            out[k * 11 + l] = full[k * 17 + l];
        }
    }
    Ok(out)
}

/// Full low-support tensor counterpart to `fit_2d`: no material or
/// temperature coefficients are omitted after the same dense refinement
/// comparison against the 17x9-node reconstruction.
fn fit_2d_full(
    mass_nodes: &[f64],
    values: &[f64],
    fraction: f64,
) -> Result<Vec<f64>, ColdRawOpticsError> {
    let mass_count = mass_nodes.len();
    if mass_count == 0 || values.len() != mass_count * 17 {
        return Err(ColdRawOpticsError::Domain("thermal full tensor layout"));
    }
    let temp_nodes: Vec<f64> = (0..17)
        .map(|i| (f64::from(i) * std::f64::consts::PI / 16.).cos())
        .collect();
    let mut intermediate = vec![0.; mass_count * 17];
    for mass in 0..mass_count {
        intermediate[mass * 17..mass * 17 + 17]
            .copy_from_slice(&solve(&temp_nodes, &values[mass * 17..mass * 17 + 17])?);
    }
    let mut full = vec![0.; mass_count * 17];
    for temperature in 0..17 {
        let column: Vec<f64> = (0..mass_count)
            .map(|mass| intermediate[mass * 17 + temperature])
            .collect();
        let fitted = solve(mass_nodes, &column)?;
        for coefficient in 0..mass_count {
            full[coefficient * 17 + temperature] = fitted[coefficient];
        }
    }
    let coarse = coarse_2d(mass_nodes, values)?;
    let mut refinement = 0.0_f64;
    for ix in 0..257 {
        let x = -1.0 + 2.0 * f64::from(ix) / 256.0;
        for iz in 0..129 {
            let z = -1.0 + 2.0 * f64::from(iz) / 128.0;
            refinement =
                refinement.max((eval_full_2d(&full, x, z) - eval_coarse_2d(&coarse, x, z)).abs());
        }
    }
    qualify_refinement(refinement * MAX_NUMERICAL_COVER_FRACTION / fraction)?;
    Ok(full)
}

fn qualify_angular(angular: f64, face: f64) -> Result<(), ColdRawOpticsError> {
    if !angular.is_finite() || angular > 1e-6 {
        return Err(ColdRawOpticsError::Domain("thermal angular refinement"));
    }
    if !face.is_finite() || face > 1e-8 {
        return Err(ColdRawOpticsError::Domain("thermal face absorption"));
    }
    Ok(())
}
fn qualify_boundary_omitted(value: f64) -> Result<(), ColdRawOpticsError> {
    if value.is_finite() && value <= 1e-12 {
        Ok(())
    } else {
        Err(ColdRawOpticsError::Domain(
            "thermal boundary omitted coefficient",
        ))
    }
}
fn qualify_omitted(omitted: f64) -> Result<(), ColdRawOpticsError> {
    if omitted.is_finite() && omitted <= 1e-12 {
        Ok(())
    } else {
        Err(ColdRawOpticsError::Domain("thermal omitted coefficient"))
    }
}
fn qualify_refinement(value: f64) -> Result<(), ColdRawOpticsError> {
    if value.is_finite() && value <= 1e-4 {
        Ok(())
    } else {
        Err(ColdRawOpticsError::Domain("thermal refinement"))
    }
}

#[allow(
    clippy::cast_lossless,
    reason = "fixed nine-node temperature indices are exactly representable"
)]
fn coarse_2d(mass_nodes: &[f64], values: &[f64]) -> Result<Vec<f64>, ColdRawOpticsError> {
    if mass_nodes.len() < 3 || mass_nodes.len() % 2 == 0 || values.len() != mass_nodes.len() * 17 {
        return Err(ColdRawOpticsError::Domain("thermal coarse tensor layout"));
    }
    let coarse_count = mass_nodes.len().div_ceil(2);
    let coarse_mass: Vec<f64> = (0..coarse_count).map(|i| mass_nodes[2 * i]).collect();
    let coarse_temp: Vec<f64> = (0..9)
        .map(|i| ((2 * i) as f64 * std::f64::consts::PI / 16.).cos())
        .collect();
    let mut intermediate = vec![0.; coarse_count * 9];
    for m in 0..coarse_count {
        let row: Vec<f64> = (0..9).map(|t| values[(2 * m) * 17 + 2 * t]).collect();
        intermediate[m * 9..m * 9 + 9].copy_from_slice(&solve(&coarse_temp, &row)?);
    }
    let mut out = vec![0.; coarse_count * 9];
    for l in 0..9 {
        let col: Vec<f64> = (0..coarse_count).map(|m| intermediate[m * 9 + l]).collect();
        let coeff = solve(&coarse_mass, &col)?;
        for k in 0..coarse_count {
            out[k * 9 + l] = coeff[k];
        }
    }
    Ok(out)
}
fn eval_full_2d(c: &[f64], x: f64, z: f64) -> f64 {
    let rows: Vec<f64> = (0..c.len() / 17)
        .map(|k| clenshaw(&c[k * 17..k * 17 + 17], z))
        .collect();
    clenshaw(&rows, x)
}
fn eval_coarse_2d(c: &[f64], x: f64, z: f64) -> f64 {
    let rows: Vec<f64> = (0..c.len() / 9)
        .map(|k| clenshaw(&c[k * 9..k * 9 + 9], z))
        .collect();
    clenshaw(&rows, x)
}
fn clenshaw(c: &[f64], x: f64) -> f64 {
    let (mut a, mut b) = (0., 0.);
    for v in c.iter().skip(1).rev() {
        let n = *v + 2. * x * a - b;
        b = a;
        a = n;
    }
    c[0] + x * a - b
}
fn eval_2d(c: &[f64], x: f64, z: f64) -> f64 {
    let rows: Vec<f64> = (0..13)
        .map(|k| clenshaw(&c[k * 11..k * 11 + 11], z))
        .collect();
    clenshaw(&rows, x)
}

/// Project raw level-1 (refined-angle) thermal factors for the actual forcing.
pub fn prepare_cold_thermal_optics(
    basis: &ColdRawBasis,
    forcing: ColdThermalForcing,
) -> Result<ColdThermalOptics, ColdRawOpticsError> {
    let x = basis.normalized_mass(forcing.covered_mass_kg_m2)?;
    let mut snow = 0.0;
    let mut litter_change = 0.0;
    for wave in 0..basis.wave_count() {
        let a = chebyshev_factor(basis, wave, 0, x)?;
        let b = chebyshev_factor(basis, wave, 1, x)?;
        let c = chebyshev_factor(basis, wave, 2, x)?;
        let wavelength = basis.wavelength_um(wave);
        let weight = basis.weight_um(wave);
        let snow_exitance = planck_exitance_um(wavelength, forcing.snow_temperature_k)?;
        let litter_exitance = planck_exitance_um(wavelength, forcing.litter_temperature_k)?;
        let sky_exitance = planck_exitance_um(wavelength, forcing.sky_temperature_k)?;
        snow +=
            weight * (a * (sky_exitance - snow_exitance) + c * (litter_exitance - snow_exitance));
        litter_change += weight
            * ((b - 0.96) * (sky_exitance - litter_exitance)
                - c * (litter_exitance - snow_exitance));
    }
    let result = ColdThermalOptics {
        snow_lw_w_m2: forcing.cover_fraction * snow,
        litter_lw_w_m2: 0.96
            * (forcing.lw_down_w_m2 - SIGMA * forcing.litter_temperature_k.powi(4))
            + forcing.cover_fraction * litter_change,
    };
    if !result.snow_lw_w_m2.is_finite() || !result.litter_lw_w_m2.is_finite() {
        return Err(ColdRawOpticsError::Domain("non-finite projection"));
    }
    Ok(result)
}

#[allow(
    clippy::needless_range_loop,
    clippy::cast_precision_loss,
    reason = "legacy direct helper uses fixed 33-node indices"
)]
fn chebyshev_factor(
    basis: &ColdRawBasis,
    wave: usize,
    channel: usize,
    x: f64,
) -> Result<f64, ColdRawOpticsError> {
    let nodes: Vec<f64> = (0..basis.mass_count())
        .map(|i| basis.normalized_mass(basis.mass_node(i)))
        .collect::<Result<_, _>>()?;
    let values: Vec<f64> = (0..basis.mass_count())
        .map(|i| basis.factor(wave, 1, i, channel))
        .collect();
    let coefficient = solve(&nodes, &values)?;
    let result = clenshaw(&coefficient, x);
    if result.is_finite() {
        Ok(result)
    } else {
        Err(ColdRawOpticsError::NonFiniteRawBasis)
    }
}

#[allow(
    clippy::similar_names,
    reason = "unit-bearing wavelength names make the conversion explicit"
)]
fn planck_exitance_um(wavelength_um: f64, temperature_k: f64) -> Result<f64, ColdRawOpticsError> {
    if temperature_k == 0.0 {
        return Ok(0.0);
    }
    let wavelength_m = wavelength_um * 1e-6;
    let exponent =
        6.626_070_15e-34 * 299_792_458.0 / (1.380_649e-23 * temperature_k * wavelength_m);
    let value = 2.0 * std::f64::consts::PI * 6.626_070_15e-34 * 299_792_458.0_f64.powi(2)
        / (wavelength_m.powi(5) * exponent.exp_m1())
        * 1e-6;
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(ColdRawOpticsError::Domain("Planck exitance"))
    }
}

#[cfg(test)]
mod qualification_tests {
    use super::{
        ColdRawBasis, ColdRawOpticsError, ColdSolarPrepared, fit_2d, fit_boundary, qualify_angular,
        qualify_boundary_omitted, qualify_refinement,
    };
    use sha2::{Digest, Sha256};

    fn f64_hex(value: &serde_json::Value) -> f64 {
        f64::from_bits(
            u64::from_str_radix(value["f64_hex"].as_str().expect("binary64 hex"), 16)
                .expect("binary64 bits"),
        )
    }

    #[test]
    fn authenticated_solar_triples_match_every_direct_and_diffuse_r5_band() {
        let reference: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-daylight-control-r1/solar-reference-r5.json"
        )))
        .expect("frozen r5 reference");
        let vectors = reference["response_vectors"]
            .as_array()
            .expect("response vectors");
        let basis = ColdRawBasis::embedded().expect("authenticated basis");
        for (direct, level) in [(true, "direct"), (false, "diffuse")] {
            for band in 1..=5 {
                let vector = vectors
                    .iter()
                    .find(|vector| vector["level"] == level && vector["band"] == band)
                    .expect("one vector per authenticated band");
                let layer = &vector["input"]["layers"][0];
                let actual = basis.solar_triple(direct, band - 1).expect("valid band");
                let expected = [
                    f64_hex(&layer["extinction_m2_kg"]),
                    f64_hex(&layer["omega"]),
                    f64_hex(&layer["g"]),
                ];
                assert_eq!(
                    [actual.0.to_bits(), actual.1.to_bits(), actual.2.to_bits()],
                    expected.map(f64::to_bits),
                    "{level} band {band} raw triple"
                );
            }
        }
        assert!(basis.solar_triple(true, 5).is_err());
    }

    #[test]
    fn v2_authentication_rejects_length_header_digest_and_layout_damage() {
        let bytes = super::EMBEDDED_V2;
        assert!(matches!(
            ColdRawBasis::validate(
                &bytes[..bytes.len() - 1],
                super::BASIS_V2_ID,
                super::BASIS_V2_SHA256,
                super::BASIS_LEN,
                super::WAVE_COUNT,
                super::MASS_COUNT,
                1.0..=4.0,
            ),
            Err(ColdRawOpticsError::BasisLength)
        ));
        let mut header = bytes.to_vec();
        header[0] ^= 1;
        let header = Box::leak(header.into_boxed_slice());
        let header_digest = format!("{:x}", Sha256::digest(&*header));
        assert!(matches!(
            ColdRawBasis::validate(
                header,
                super::BASIS_V2_ID,
                &header_digest,
                super::BASIS_LEN,
                super::WAVE_COUNT,
                super::MASS_COUNT,
                1.0..=4.0
            ),
            Err(ColdRawOpticsError::BasisHeader)
        ));
        assert!(matches!(
            ColdRawBasis::validate(
                bytes,
                super::BASIS_V2_ID,
                "00",
                super::BASIS_LEN,
                super::WAVE_COUNT,
                super::MASS_COUNT,
                1.0..=4.0
            ),
            Err(ColdRawOpticsError::BasisDigest)
        ));
        assert!(matches!(
            ColdRawBasis::validate(
                bytes,
                b"",
                super::BASIS_V2_SHA256,
                super::BASIS_LEN,
                super::WAVE_COUNT,
                super::MASS_COUNT,
                1.0..=4.0
            ),
            Err(ColdRawOpticsError::BasisLayout)
        ));
    }

    #[test]
    fn unresolved_basis_is_authenticated_and_never_reuses_v2() {
        let basis = ColdRawBasis::unresolved_embedded().expect("qualified 65x17 basis");
        assert_eq!(basis.mass_count(), 65);
        assert_eq!(basis.wave_count(), 17_344);
        assert!(super::ColdThermalPrepared::unresolved_actual_longwave(0.1, 250.0).is_ok());
        assert!(ColdSolarPrepared::unresolved_actual_shortwave(0.1, [0.; 4], None).is_ok());
        assert!(matches!(
            ColdRawBasis::validate_unresolved_successor(
                super::EMBEDDED_V3,
                "c2e2973f35e71bc941f93db5d75f4d0d54eb83651fae0e4edbe6c6acbff3ad8a"
            ),
            Err(ColdRawOpticsError::BasisDigest)
        ));
    }

    #[test]
    fn unresolved_65_candidate_authenticates_and_prepares_thermal_response() {
        let basis = ColdRawBasis::unresolved_candidate().expect("65x17 candidate layout/digest");
        assert_eq!(basis.mass_count(), 65);
        assert_eq!(basis.wave_count(), 17_344);
        let prepared = super::ColdThermalPrepared::from_actual_longwave(basis, 0.1, 250.)
            .expect("candidate thermal preparation");
        assert!(prepared.supports(0.));
        assert!(prepared.supports(1.));
    }

    #[test]
    fn unresolved_prepared_thermal_matches_frozen_reference_rows() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-sqrt65-spectral64-prepared-golden.json"))).expect("thermal fixture JSON");
        let mut prepared = Vec::new();
        for row in fixture["rows"].as_array().expect("thermal rows") {
            let number = |name| row[name].as_f64().expect("thermal number");
            let key = (
                number("cover_fraction").to_bits(),
                number("lw_down_w_m2").to_bits(),
            );
            if !prepared.iter().any(|(saved, _)| *saved == key) {
                prepared.push((
                    key,
                    super::ColdThermalPrepared::unresolved_actual_longwave(
                        number("cover_fraction"),
                        number("lw_down_w_m2"),
                    )
                    .expect("qualified thermal preparation"),
                ));
            }
            let response = &prepared
                .iter()
                .find(|(saved, _)| *saved == key)
                .expect("cached preparation")
                .1;
            let actual = response
                .evaluate_full_temperature_for_qualification(
                    number("covered_mass_kg_m2"),
                    number("node_temperature_k"),
                )
                .expect("thermal qualification support");
            assert!((actual.snow_lw_w_m2 - number("snow_w_m2")).abs() <= 1e-4);
            assert!((actual.litter_lw_w_m2 - number("litter_total_w_m2")).abs() <= 1e-4);
        }
        assert_eq!(prepared.len(), 3);
    }

    #[test]
    fn unresolved_thermal_exact_bare_endpoint_is_shared_by_cold_and_isothermal_paths() {
        let prepared = super::ColdThermalPrepared::unresolved_actual_longwave(0.1, 250.)
            .expect("qualified thermal");
        let bare = 0.96 * (250. - super::SIGMA * 273.15_f64.powi(4));
        let cold = prepared
            .evaluate(0., 270., 273.15)
            .expect("cold bare endpoint");
        let isothermal = prepared
            .evaluate_isothermal(0., 273.15)
            .expect("isothermal bare endpoint");
        assert_eq!(cold.snow_lw_w_m2.to_bits(), 0_f64.to_bits());
        assert_eq!(isothermal.snow_lw_w_m2.to_bits(), 0_f64.to_bits());
        assert_eq!(cold.litter_lw_w_m2.to_bits(), bare.to_bits());
        assert_eq!(isothermal.litter_lw_w_m2.to_bits(), bare.to_bits());
    }

    #[test]
    fn unresolved_prepared_nonzero_shortwave_matches_frozen_reference_rows() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-solar-prepared-golden.json"))).expect("solar fixture JSON");
        for row in fixture["rows"].as_array().expect("solar rows") {
            let number = |name| row[name].as_f64().expect("solar number");
            let input = row["groups_w_m2"].as_array().expect("solar groups");
            let groups = std::array::from_fn(|index| input[index].as_f64().expect("group"));
            let prepared = ColdSolarPrepared::unresolved_actual_shortwave(
                number("cover_fraction"),
                groups,
                Some(number("mu")),
            )
            .expect("qualified nonzero solar preparation");
            let (snow, litter_delta) = prepared
                .evaluate(number("covered_mass_kg_m2"))
                .expect("unresolved solar support");
            assert!((snow - number("snow_w_m2")).abs() <= 1e-4);
            assert!((litter_delta - number("litter_delta_w_m2")).abs() <= 1e-4);
        }
    }

    #[test]
    fn full_65_by_17_tensor_keeps_every_coefficient() {
        let mass_nodes: Vec<f64> = (0..65)
            .map(|index| -(f64::from(index) * std::f64::consts::PI / 64.0).cos())
            .collect();
        let values: Vec<f64> = mass_nodes
            .iter()
            .flat_map(|mass| {
                (0..17).map(move |temperature| {
                    let z = (f64::from(temperature) * std::f64::consts::PI / 16.0).cos();
                    2.0 + 0.5 * mass + 0.25 * z + 0.125 * mass * z
                })
            })
            .collect();
        let coefficients = super::fit_2d_full(&mass_nodes, &values, 0.1)
            .expect("65x17 full tensor is a qualified complete fit");
        assert_eq!(coefficients.len(), 65 * 17);
        let reconstructed = super::eval_full_2d(&coefficients, 0.125, -0.25);
        assert!(
            (reconstructed - (2.0 + 0.5 * 0.125 - 0.25 * 0.25 - 0.125 * 0.125 * 0.25)).abs()
                < 1e-10
        );
    }

    #[test]
    fn low_basis_is_internal_and_preserves_the_v1_join() {
        let low = ColdRawBasis::low_embedded().expect("authenticated V2 basis");
        let high = ColdRawBasis::embedded().expect("authenticated V1 basis");
        assert_eq!(low.mass_node(0).to_bits(), high.mass_node(32).to_bits());
        assert!(low.supports(2.902_457_092_008_103));
        assert!(!high.supports(2.902_457_092_008_103));
        assert!(high.supports(4.0));
        assert!(low.supports(4.0));
        assert!(!low.supports(1.0_f64.next_down()));
        assert!(!high.supports(11.0_f64.next_up()));
    }

    #[test]
    fn low_basis_prepares_actual_shortwave_without_v1_extrapolation() {
        let low = ColdRawBasis::low_embedded().expect("authenticated V2 basis");
        let prepared = ColdSolarPrepared::from_actual_shortwave(
            low,
            0.027_676_284_124_843_353,
            [1.0, 0.25, 2.0, 0.5],
            Some(0.765_666_941_626_305_6),
        )
        .expect("low actual shortwave preparation");
        let (snow, litter_change) = prepared
            .evaluate(2.902_457_092_008_103)
            .expect("low shortwave evaluation");
        assert!(snow.is_finite() && snow >= 0.0 && litter_change.is_finite());
        assert!(prepared.evaluate(4.0_f64.next_up()).is_err());
    }

    #[test]
    fn low_basis_prepares_actual_longwave_without_v1_extrapolation() {
        let low = ColdRawBasis::low_embedded().expect("authenticated V2 basis");
        let prepared =
            super::ColdThermalPrepared::from_actual_longwave(low, 0.027_676_284_124_843_353, 230.0)
                .expect("low actual longwave preparation");
        let response = prepared
            .evaluate(2.902_457_092_008_103, 270.0, 275.0)
            .expect("low longwave evaluation");
        assert!(response.snow_lw_w_m2.is_finite() && response.litter_lw_w_m2.is_finite());
    }

    #[test]
    fn continuous_preparation_selects_both_sides_of_the_node_four_join() {
        for fraction in [
            0.027_676_284_124_843_353,
            super::MAX_NUMERICAL_COVER_FRACTION,
        ] {
            let thermal = super::ColdThermalPrepared::continuous_actual_longwave(fraction, 229.9)
                .expect("actual composite longwave preparation");
            let solar = ColdSolarPrepared::continuous_actual_shortwave(
                fraction,
                [
                    179.883_260_501_338_55,
                    194.437_377_353_795_8,
                    255.591_673_102_968_14,
                    163.387_413_328_121_34,
                ],
                Some(0.765_666_941_626_305_6),
            )
            .expect("actual composite shortwave preparation");
            for mass in [
                1.000_001,
                2.902_457_092_008_103,
                3.0_f64.next_down(),
                3.0_f64.next_up(),
                4.0_f64.next_down(),
                4.0,
                4.0_f64.next_up(),
                11.0,
            ] {
                assert!(thermal.supports(mass), "thermal support {mass}");
                assert!(solar.supports(mass), "solar support {mass}");
                assert!(thermal.evaluate(mass, 270.0, 275.0).is_ok());
                assert!(solar.evaluate(mass).is_ok());
            }
            // One forcing-bound response remains prepared while RK stages cross the
            // interpolation partition in either direction; neither child delegates
            // to a second basis or retries a failed preparation.
            for stages in [
                [
                    4.0_f64.next_up(),
                    4.0_f64.next_down(),
                    2.902_457_092_008_103,
                ],
                [
                    2.902_457_092_008_103,
                    4.0_f64.next_down(),
                    4.0_f64.next_up(),
                ],
            ] {
                for mass in stages {
                    assert!(thermal.evaluate(mass, 270.0, 275.0).is_ok());
                    assert!(solar.evaluate(mass).is_ok());
                }
            }
            assert!(!thermal.supports(1.0_f64.next_down()));
            assert!(!solar.supports(1.0_f64.next_down()));
            assert!(!thermal.supports(11.0_f64.next_up()));
            assert!(!solar.supports(11.0_f64.next_up()));
        }
    }

    #[test]
    fn all_zero_shortwave_is_exactly_zero_at_mass_endpoints_and_center() {
        let basis = ColdRawBasis::embedded().expect("authenticated basis");
        let prepared = ColdSolarPrepared::from_actual_shortwave(basis, 0.02, [0.; 4], None)
            .expect("zero shortwave");
        for mass in [4.0, 7.5, 11.0] {
            let (snow, delta) = prepared.evaluate(mass).expect("zero evaluation");
            assert_eq!(snow.to_bits(), 0);
            assert_eq!(delta.to_bits(), 0);
        }
        assert!(prepared.snow.iter().all(|value| value.to_bits() == 0));
        assert!(
            prepared
                .litter_delta
                .iter()
                .all(|value| value.to_bits() == 0)
        );
    }

    #[test]
    fn cold_thermal_forcing_rejects_tf_and_the_next_representable_warm_value() {
        let tf = 273.15_f64;
        let just_warm = f64::from_bits(tf.to_bits() + 1);
        assert!(super::ColdThermalForcing::from_longwave(8., 0.02, tf, 282., 330.).is_err());
        assert!(matches!(
            super::ColdThermalForcing::from_longwave(8., 0.02, just_warm, 282., 330.),
            Err(ColdRawOpticsError::Domain("snow temperature"))
        ));
    }

    #[test]
    fn shortwave_binding_rejects_invalid_cover_groups_and_missing_direct_cosine() {
        let basis = ColdRawBasis::embedded().expect("authenticated basis");
        for (cover, groups, mu) in [
            (0.0, [0.; 4], None),
            (0.02, [-1.0, 0., 0., 0.], None),
            (0.02, [1.0, 0., 0., 0.], None),
            (0.02, [0.; 4], Some(0.0)),
        ] {
            assert!(ColdSolarPrepared::from_actual_shortwave(basis, cover, groups, mu).is_err());
        }
        assert!(
            ColdSolarPrepared::from_actual_shortwave(basis, 0.02, [0., 0., 1., 0.], None).is_err()
        );
    }

    #[test]
    fn each_positive_shortwave_group_has_finite_forcing_response() {
        let basis = ColdRawBasis::embedded().expect("authenticated basis");
        for (groups, mu) in [
            ([1.0, 0., 0., 0.], Some(0.7)),
            ([0., 1.0, 0., 0.], None),
            ([0., 0., 1.0, 0.], Some(0.7)),
            ([0., 0., 0., 1.0], None),
        ] {
            let prepared = ColdSolarPrepared::from_actual_shortwave(basis, 0.02, groups, mu)
                .expect("positive shortwave");
            let (snow, delta) = prepared.evaluate(7.5).expect("positive evaluation");
            assert!(snow.is_finite() && snow > 0.0);
            assert!(delta.is_finite());
        }
    }

    #[test]
    fn prepared_receipts_match_independent_r5_group_projection_at_center() {
        const R5: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-daylight-control-r1/solar-reference-r5.json"
        ));
        const SCALARS: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-daylight-control-r1/fixed256-exact-scalars-r1.json"
        ));
        assert_eq!(
            format!("{:x}", Sha256::digest(R5.as_bytes())),
            "7ecaf3e806403ec134442c654e82c7ddf0884e9599506dbe9bcaeceedace6268"
        );
        let reference: serde_json::Value = serde_json::from_str(R5).expect("frozen r5 JSON");
        let scalars: serde_json::Value = serde_json::from_str(SCALARS).expect("frozen scalars");
        let weights: [[f64; 4]; 2] = core::array::from_fn(|group| {
            core::array::from_fn(|band| {
                let value = &scalars["groups"][group]["normalized"][band];
                value["exact_numerator"]
                    .as_str()
                    .expect("exact numerator")
                    .parse::<f64>()
                    .expect("numerator")
                    / value["exact_denominator"]
                        .as_str()
                        .expect("exact denominator")
                        .parse::<f64>()
                        .expect("denominator")
            })
        });
        let vectors = reference["boundary_vectors"]
            .as_array()
            .expect("boundary vectors");
        let receipt = |incidence: &str, band: usize, albedo: f64, field: &str| {
            let vector = vectors
                .iter()
                .find(|vector| {
                    vector["cover_id"] == "admission_max"
                        && vector["incidence"] == incidence
                        && vector["level"] == incidence
                        && vector["band"] == band
                        && vector["floor_albedo"].as_f64() == Some(albedo)
                })
                .expect("center admission vector");
            f64::from_bits(
                u64::from_str_radix(
                    vector["receipt"][field]["f64_hex"]
                        .as_str()
                        .expect("receipt hex"),
                    16,
                )
                .expect("receipt bits"),
            )
        };
        let expected = |groups: [f64; 4]| {
            let mut snow = 0.;
            let mut delta = 0.;
            for (direct, incidence, offset) in [(true, "direct", 0), (false, "diffuse", 1)] {
                let vis_group = groups[offset];
                let nir_group = groups[offset + 2];
                let albedo = 0.10;
                snow += vis_group * receipt(incidence, 1, albedo, "snow_absorbed_integral");
                delta += vis_group * (receipt(incidence, 1, albedo, "floor_net") - (1. - albedo));
                #[allow(
                    clippy::needless_range_loop,
                    reason = "The retained group/vector ordering is part of the authenticated raw vector."
                )]
                for band in 0..4 {
                    let albedo = 0.18;
                    let scale = nir_group * weights[usize::from(!direct)][band];
                    snow += scale * receipt(incidence, band + 2, albedo, "snow_absorbed_integral");
                    delta +=
                        scale * (receipt(incidence, band + 2, albedo, "floor_net") - (1. - albedo));
                }
            }
            (snow, delta)
        };
        let basis = ColdRawBasis::embedded().expect("authenticated basis");
        let groups = [1., 1., 1., 1.];
        let prepared = ColdSolarPrepared::from_actual_shortwave(basis, 0.04, groups, Some(0.5))
            .expect("prepared center response");
        let actual = prepared.evaluate(7.5).expect("prepared center evaluation");
        let expected = expected(groups);
        for (actual, expected) in [actual.0, actual.1]
            .into_iter()
            .zip([expected.0, expected.1])
        {
            assert!(actual.is_finite() && expected.is_finite());
            assert!(
                (actual - expected).abs() <= 8. * f64::EPSILON * expected.abs().max(1.),
                "prepared projection differs from independent r5 receipt sum: actual={actual:?} expected={expected:?}",
            );
        }
        let perturbed =
            ColdSolarPrepared::from_actual_shortwave(basis, 0.04, [1., 1., 1.5, 1.], Some(0.5))
                .expect("perturbed center response")
                .evaluate(7.5)
                .expect("perturbed center evaluation");
        assert!((perturbed.0 - actual.0).abs() > 1e-8);
        assert!((perturbed.1 - actual.1).abs() > 1e-8);
    }

    #[test]
    fn prepared_evaluate_and_binding_reject_nonfinite_or_out_of_domain_values() {
        let basis = ColdRawBasis::embedded().expect("authenticated basis");
        let prepared =
            ColdSolarPrepared::from_actual_shortwave(basis, 0.04, [1., 1., 1., 1.], Some(0.5))
                .expect("prepared response");
        for mass in [f64::NAN, f64::NEG_INFINITY, 3.999, 11.001] {
            assert!(prepared.evaluate(mass).is_err());
        }
        for (cover, groups, mu) in [
            (f64::NAN, [1., 1., 1., 1.], Some(0.5)),
            (0.100_000_000_000_000_02, [1., 1., 1., 1.], Some(0.5)),
            (0.04, [f64::NAN, 1., 1., 1.], Some(0.5)),
            (0.04, [1., 1., 1., 1.], Some(f64::NAN)),
        ] {
            assert!(ColdSolarPrepared::from_actual_shortwave(basis, cover, groups, mu).is_err());
        }
    }

    #[test]
    fn high_order_emission_coefficient_rejects_at_maximum_cover() {
        let values: Vec<f64> = (0..33)
            .flat_map(|mass| (0..17).map(move |_| if mass % 2 == 0 { 1.0 } else { -1.0 }))
            .collect();
        assert_eq!(
            fit_2d(
                &(0..33)
                    .map(|i| (f64::from(i) * std::f64::consts::PI / 32.).cos())
                    .collect::<Vec<_>>(),
                &values,
                0.04
            ),
            Err(ColdRawOpticsError::Domain("thermal omitted coefficient"))
        );
    }

    #[test]
    fn injected_angular_face_boundary_and_refinement_failures_reject() {
        assert_eq!(
            qualify_angular(1.000_001e-6, 0.0),
            Err(ColdRawOpticsError::Domain("thermal angular refinement"))
        );
        assert_eq!(
            qualify_angular(0.0, 1.000_001e-8),
            Err(ColdRawOpticsError::Domain("thermal face absorption"))
        );
        assert_eq!(
            qualify_boundary_omitted(1.000_001e-12),
            Err(ColdRawOpticsError::Domain(
                "thermal boundary omitted coefficient"
            ))
        );
        assert_eq!(
            qualify_refinement(1.000_001e-4),
            Err(ColdRawOpticsError::Domain("thermal refinement"))
        );
    }

    #[test]
    fn boundary_alternating_fit_refinement_rejects_between_node_mode() {
        let nodes: Vec<f64> = (0..33)
            .map(|i| (f64::from(i) * std::f64::consts::PI / 32.0).cos())
            .collect();
        let values: Vec<f64> = nodes
            .iter()
            .map(|x| super::chebyshev_row(*x, 18)[17])
            .collect();
        assert_eq!(
            fit_boundary(&nodes, &values, 0.04),
            Err(ColdRawOpticsError::Domain("thermal refinement"))
        );
    }
}
