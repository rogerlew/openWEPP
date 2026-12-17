//! Engine-owned raw optical basis and actual-forcing thermal projection.
//!
//! This is the raw preparation boundary for SC-NATIVEPARAM-001 revision 16 and
//! SC-NATIVEGROUND-001 revision 36.  It deliberately has no date, ordinal, or
//! historical-response-table selector.

use sha2::{Digest, Sha256};
use std::{fmt, sync::OnceLock};

const BASIS_ID: &[u8] = b"OPENWEPP_COLD_RAW_BASIS_V1\0";
const BASIS_SHA256: &str = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7";
const BASIS_LEN: usize = 9_227_603;
const MASS_COUNT: usize = 33;
const WAVE_COUNT: usize = 4_336;
const THERMAL_CHANNELS: usize = 4;
const SIGMA: f64 = 5.670_374_419_184_429_4e-8;

static EMBEDDED: &[u8] = include_bytes!("../../../assets/cold_raw_basis_v1.bin");
static VALIDATED: OnceLock<Result<ColdRawBasis, ColdRawOpticsError>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColdRawOpticsError {
    BasisLength,
    BasisHeader,
    BasisDigest,
    BasisLayout,
    NonFiniteRawBasis,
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
}

impl ColdRawBasis {
    pub fn embedded() -> Result<Self, ColdRawOpticsError> {
        VALIDATED.get_or_init(|| Self::validate(EMBEDDED)).clone()
    }

    fn validate(bytes: &'static [u8]) -> Result<Self, ColdRawOpticsError> {
        if bytes.len() != BASIS_LEN {
            return Err(ColdRawOpticsError::BasisLength);
        }
        if !bytes.starts_with(BASIS_ID) {
            return Err(ColdRawOpticsError::BasisHeader);
        }
        let digest = format!("{:x}", Sha256::digest(bytes));
        if digest != BASIS_SHA256 {
            return Err(ColdRawOpticsError::BasisDigest);
        }
        let mass_offset = BASIS_ID.len();
        let nodes_offset = mass_offset + MASS_COUNT * 8;
        let thermal_offset = nodes_offset + WAVE_COUNT * 2 * 8;
        let expected = thermal_offset
            + WAVE_COUNT * 2 * MASS_COUNT * THERMAL_CHANNELS * 8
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
        };
        for offset in (mass_offset..bytes.len()).step_by(8) {
            if !basis.scalar(offset).is_finite() {
                return Err(ColdRawOpticsError::NonFiniteRawBasis);
            }
        }
        Ok(basis)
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
    fn weight_um(&self, index: usize) -> f64 {
        self.scalar(self.nodes_offset + index * 16 + 8)
    }
    fn factor(&self, wave: usize, level: usize, mass: usize, channel: usize) -> f64 {
        let index = (((wave * 2 + level) * MASS_COUNT + mass) * THERMAL_CHANNELS + channel) * 8;
        self.scalar(self.thermal_offset + index)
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
        if !(cover_fraction.is_finite() && cover_fraction > 0.0 && cover_fraction <= 0.04) {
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
        if !(cover_fraction.is_finite() && cover_fraction > 0.0 && cover_fraction <= 0.04) {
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
}

impl ColdThermalPrepared {
    pub fn from_actual_longwave(
        basis: ColdRawBasis,
        cover_fraction: f64,
        lw_down_w_m2: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        if !(cover_fraction.is_finite() && cover_fraction > 0.0 && cover_fraction <= 0.04) {
            return Err(ColdRawOpticsError::Domain("cover fraction"));
        }
        if !lw_down_w_m2.is_finite() || lw_down_w_m2 < 0.0 {
            return Err(ColdRawOpticsError::Domain("downward longwave"));
        }
        let sky_temperature_k = sky_temperature_from_longwave(lw_down_w_m2)?;
        let mass_x: Vec<f64> = (0..MASS_COUNT)
            .map(|i| (basis.mass_node(i) - 7.5) / 3.5)
            .collect();
        // Raw level 0 is retained solely to qualify level-1 angular refinement.
        // The Planck 265--320 K envelope makes this a uniform tile-power bound.
        for m in 0..MASS_COUNT {
            let mut angular = 0.0;
            let mut face = 0.0;
            for wave in 0..WAVE_COUNT {
                let wavelength = basis.wavelength_um(wave);
                let material =
                    planck_exitance_um(wavelength, 320.0)? - planck_exitance_um(wavelength, 265.0)?;
                let sky = (planck_exitance_um(wavelength, sky_temperature_k)?
                    - planck_exitance_um(wavelength, 273.15)?)
                .abs();
                let envelope = 0.04 * basis.weight_um(wave) * material.max(sky);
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
        let mut boundary_a = vec![0.; MASS_COUNT];
        let mut boundary_b = vec![0.; MASS_COUNT];
        let mut emission_a = vec![0.; MASS_COUNT * 17];
        let mut emission_b = vec![0.; MASS_COUNT * 17];
        let mut emission_c = vec![0.; MASS_COUNT * 17];
        for m in 0..MASS_COUNT {
            for wave in 0..WAVE_COUNT {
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
            boundary_a: fit_boundary(&mass_x, &boundary_a, cover_fraction)?,
            boundary_b: fit_boundary(&mass_x, &boundary_b, cover_fraction)?,
            emission_a: fit_2d(&mass_x, &emission_a, cover_fraction)?,
            emission_b: fit_2d(&mass_x, &emission_b, cover_fraction)?,
            emission_c: fit_2d(&mass_x, &emission_c, cover_fraction)?,
        })
    }
    pub fn evaluate(
        &self,
        covered_mass_kg_m2: f64,
        snow_temperature_k: f64,
        litter_temperature_k: f64,
    ) -> Result<ColdThermalOptics, ColdRawOpticsError> {
        let check = ColdThermalForcing::from_longwave(
            covered_mass_kg_m2,
            self.cover_fraction,
            snow_temperature_k,
            litter_temperature_k,
            self.lw_down_w_m2,
        )?;
        let x = (covered_mass_kg_m2 - 7.5) / 3.5;
        let zs = (snow_temperature_k - 292.5) / 27.5;
        let zl = (litter_temperature_k - 292.5) / 27.5;
        let a_s = eval_2d(&self.emission_a, x, zs);
        let b_l = eval_2d(&self.emission_b, x, zl);
        let c_s = eval_2d(&self.emission_c, x, zs);
        let c_l = eval_2d(&self.emission_c, x, zl);
        let snow = clenshaw(&self.boundary_a, x) - a_s + c_l - c_s;
        let litter = 0.96 * (self.lw_down_w_m2 - SIGMA * litter_temperature_k.powi(4))
            + clenshaw(&self.boundary_b, x)
            - b_l
            - c_l
            + c_s;
        let _ = check;
        Ok(ColdThermalOptics {
            snow_lw_w_m2: snow,
            litter_lw_w_m2: litter,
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
    let omitted = full[21..].iter().map(|value| value.abs()).sum::<f64>() * 0.04 / fraction;
    qualify_boundary_omitted(omitted)?;
    let coarse_nodes: Vec<f64> = (0..17).map(|i| nodes[2 * i]).collect();
    let coarse_values: Vec<f64> = (0..17).map(|i| values[2 * i]).collect();
    let coarse = solve(&coarse_nodes, &coarse_values)?;
    let mut refinement = 0.0_f64;
    for index in 0..257 {
        let x = -1.0 + 2.0 * f64::from(index) / 256.0;
        refinement = refinement.max((clenshaw(&full, x) - clenshaw(&coarse, x)).abs());
    }
    qualify_refinement(refinement * 0.04 / fraction)?;
    Ok(full[..21].to_vec())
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
        * 0.04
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
    qualify_refinement(refinement * 0.04 / fraction)?;
    let mut out = vec![0.; 13 * 11];
    for k in 0..13 {
        for l in 0..11 {
            out[k * 11 + l] = full[k * 17 + l];
        }
    }
    Ok(out)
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
    let coarse_mass: Vec<f64> = (0..17).map(|i| mass_nodes[2 * i]).collect();
    let coarse_temp: Vec<f64> = (0..9)
        .map(|i| ((2 * i) as f64 * std::f64::consts::PI / 16.).cos())
        .collect();
    let mut intermediate = vec![0.; 17 * 9];
    for m in 0..17 {
        let row: Vec<f64> = (0..9).map(|t| values[(2 * m) * 17 + 2 * t]).collect();
        intermediate[m * 9..m * 9 + 9].copy_from_slice(&solve(&coarse_temp, &row)?);
    }
    let mut out = vec![0.; 17 * 9];
    for l in 0..9 {
        let col: Vec<f64> = (0..17).map(|m| intermediate[m * 9 + l]).collect();
        let coeff = solve(&coarse_mass, &col)?;
        for k in 0..17 {
            out[k * 9 + l] = coeff[k];
        }
    }
    Ok(out)
}
fn eval_full_2d(c: &[f64], x: f64, z: f64) -> f64 {
    let rows: Vec<f64> = (0..33)
        .map(|k| clenshaw(&c[k * 17..k * 17 + 17], z))
        .collect();
    clenshaw(&rows, x)
}
fn eval_coarse_2d(c: &[f64], x: f64, z: f64) -> f64 {
    let rows: Vec<f64> = (0..17).map(|k| clenshaw(&c[k * 9..k * 9 + 9], z)).collect();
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
    let x = (forcing.covered_mass_kg_m2 - 7.5) / 3.5;
    let mut snow = 0.0;
    let mut litter_change = 0.0;
    for wave in 0..WAVE_COUNT {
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
    let nodes: Vec<f64> = (0..MASS_COUNT)
        .map(|i| (basis.mass_node(i) - 7.5) / 3.5)
        .collect();
    let values: Vec<f64> = (0..MASS_COUNT)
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
        ColdRawOpticsError, fit_2d, fit_boundary, qualify_angular, qualify_boundary_omitted,
        qualify_refinement,
    };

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
