//! Detached EXP-005 elementary Radau solve and transactionally published cache.
use crate::{GeometryInput, N_PHYSICAL};
use native_ground_radau_proof::{
    BlockBandedRadau10, BranchMetadata, BranchTag, Factor, ForcingInput, ForwardStage,
    PreparedForcing, PreparedGeometry, RadauProofError, RadauResidual, StageCoordinate,
    StageOutput, ORDER,
};

const MAX_CORRECTIONS: u8 = 8;
const MAX_DAMPING: u8 = 8;
const MAX_ACCEPTED_CACHE: u8 = 4;

// This is deliberately a test-local seam: it proves that a failed *attempted*
// factor build is charged as a build but never as a solve or published cache.
// Thread-local state keeps parallel libtests from perturbing one another.
#[cfg(test)]
thread_local! {
    static FORCE_FIRST_FACTOR_BUILD_ZERO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(crate) fn force_first_factor_build_zero(enable: bool) {
    FORCE_FIRST_FACTOR_BUILD_ZERO.with(|flag| flag.set(enable));
}

#[cfg(test)]
fn take_forced_zero_factor_matrix() -> bool {
    FORCE_FIRST_FACTOR_BUILD_ZERO.with(|flag| {
        let enabled = flag.get();
        flag.set(false);
        enabled
    })
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PredictorHistory {
    /// Preceding accepted derivative.  The current derivative is always fresh.
    pub(crate) previous_zdot: [f64; N_PHYSICAL],
    pub(crate) previous_h_s: f64,
    /// False is the canonical startup/forcing/event reset.
    pub(crate) allow_difference: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ElementaryWork {
    pub(crate) stage_evaluations: u16,
    pub(crate) residual_assemblies: u16,
    pub(crate) matrix_builds: u8,
    pub(crate) matrix_reuses: u8,
    pub(crate) linear_solves: u8,
    pub(crate) damping_trials: u8,
    pub(crate) correction_attempts: u8,
    pub(crate) predictor_domain_backoffs: u8,
    pub(crate) inherited_factor_uses: u8,
    pub(crate) matrix_refreshes: u8,
    pub(crate) accepted_branch_changes: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ElementaryFailure {
    InvalidInput { field: &'static str },
    NonFinite { operand: &'static str },
    DomainPredictionExhausted,
    Primitive { error: RadauProofError },
    NonlinearSupportFailure,
}
#[derive(Debug)]
pub(crate) struct AttemptedElementaryFailure {
    pub(crate) work: ElementaryWork,
    pub(crate) error: ElementaryFailure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BranchSignature {
    litter: BranchTag,
    soil: [BranchTag; 3],
    vapor: [BranchTag; 2],
    conductivity: [BranchTag; 3],
    selected: native_ground_radau_proof::SelectedRegimes,
    vapor_modes: [i8; 2],
}
impl From<&StageOutput> for BranchSignature {
    fn from(stage: &StageOutput) -> Self {
        let x: BranchMetadata = stage.branches;
        Self {
            litter: x.litter,
            soil: x.soil,
            vapor: x.vapor,
            conductivity: x.conductivity,
            selected: stage.selected_regimes,
            vapor_modes: stage.vapor_modes,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct GeometryBinding {
    scalars: [u64; 10],
    depths: [u64; 3],
    water: [u64; 3],
}
impl From<&GeometryInput> for GeometryBinding {
    fn from(g: &GeometryInput) -> Self {
        Self {
            scalars: [
                g.area_m2,
                g.litter_depth_m,
                g.litter_dry_density_kg_m3,
                g.litter_dry_specific_heat_j_kg_k,
                g.soil_porosity,
                g.soil_solid_volumetric_heat_capacity_j_m3_k,
                g.soil_saturated_suction_m,
                g.soil_clapp_hornberger_b,
                g.soil_solid_conductivity_w_m_k,
                g.soil_dry_conductivity_w_m_k,
            ]
            .map(f64::to_bits),
            depths: g.soil_layer_depths_m.map(f64::to_bits),
            water: g.soil_total_water_kg_m2.map(f64::to_bits),
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct ForcingBinding {
    provider: String,
    canopy: Option<String>,
    area: String,
    interval: u64,
    scalars: [u64; 21],
    neutral: bool,
}
impl From<&ForcingInput> for ForcingBinding {
    fn from(f: &ForcingInput) -> Self {
        Self {
            provider: f.provider_id.clone(),
            canopy: f.canopy_provider_id.clone(),
            area: f.area_id.clone(),
            interval: f.interval_id,
            scalars: [
                f.start_s,
                f.duration_s,
                f.temperature_k,
                f.specific_humidity_kg_kg,
                f.sw_direct_vis_w_m2,
                f.sw_diffuse_vis_w_m2,
                f.sw_direct_nir_w_m2,
                f.sw_diffuse_nir_w_m2,
                f.lw_down_w_m2,
                f.pressure_pa,
                f.wind_m_s,
                f.reference_height_m,
                f.displacement_m,
                f.momentum_roughness_m,
                f.ground_roughness_m,
                f.pai,
                f.vis_albedo,
                f.nir_albedo,
                f.emissivity,
                f.rain_kg_m2_s,
                f.ground_snow_kg_m2,
            ]
            .map(f64::to_bits),
            neutral: f.neutral,
        }
    }
}
/// Exact operands plus the actual branch signature identify one factored matrix.
#[derive(Clone, Debug, Eq, PartialEq)]
struct MatrixIdentity {
    h_bits: u64,
    geometry: GeometryBinding,
    forcing: ForcingBinding,
    branches: [BranchSignature; 2],
}

#[derive(Default)]
pub(crate) struct ElementaryCache {
    identity: Option<MatrixIdentity>,
    factor: Option<Factor<10>>,
    accepted_same_identity: u8,
}
impl ElementaryCache {
    pub(crate) fn invalidate(&mut self) {
        self.identity = None;
        self.factor = None;
        self.accepted_same_identity = 0;
    }
    pub(crate) fn record_accepted(&mut self) {
        self.accepted_same_identity = self.accepted_same_identity.saturating_add(1);
        if self.accepted_same_identity >= MAX_ACCEPTED_CACHE {
            self.invalidate();
        }
    }
}
pub(crate) struct ElementaryInput<'a> {
    pub(crate) geometry: &'a GeometryInput,
    pub(crate) forcing: &'a ForcingInput,
    pub(crate) z0: [f64; N_PHYSICAL],
    pub(crate) h_s: f64,
    /// Diagnostics only: exact operands below, not opaque caller tokens, bind reuse.
    pub(crate) geometry_identity: u64,
    pub(crate) forcing_identity: u64,
    pub(crate) regime_identity: u64,
    pub(crate) history: Option<PredictorHistory>,
}
#[derive(Debug)]
pub(crate) struct ElementaryOutput {
    pub(crate) initial_y: [f64; N_PHYSICAL],
    /// Actual canonical start evaluation.  Physical admission must not
    /// recreate it from a rounded dense node or charge an uncounted call.
    pub(crate) initial_stage: StageOutput,
    /// Derivative at this support's actual start, for the next committed predictor.
    pub(crate) initial_zdot: [f64; N_PHYSICAL],
    geometry_binding: GeometryBinding,
    h_bits: u64,
    pub(crate) stage_z: [[f64; N_PHYSICAL]; 2],
    pub(crate) stage_outputs: [StageOutput; 2],
    pub(crate) residual: [[f64; N_PHYSICAL]; 2],
    pub(crate) tau: [f64; N_PHYSICAL],
    pub(crate) work: ElementaryWork,
    pub(crate) cache_reusable: bool,
    #[cfg(test)]
    pub(crate) first_cache_lookup: Option<CacheLookupSignatures>,
}
impl ElementaryOutput {
    pub(crate) fn matches_input(&self, geometry: &GeometryInput, h_s: f64) -> bool {
        h_s.is_finite()
            && self.h_bits == h_s.to_bits()
            && self.geometry_binding == GeometryBinding::from(geometry)
    }
}

/// Test evidence from the first factor-cache lookup of an elementary solve.
/// These are the prior committed final-stage tags and the newly predicted pair,
/// not final tags observed after Newton corrections.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CacheLookupSignatures {
    pub(crate) cached: Option<[BranchSignature; 2]>,
    pub(crate) predicted: [BranchSignature; 2],
}

fn primitive(error: RadauProofError) -> ElementaryFailure {
    ElementaryFailure::Primitive { error }
}
fn finite_coordinate(z: [f64; 5]) -> Result<(), ElementaryFailure> {
    if z.iter().any(|x| !x.is_finite()) {
        return Err(ElementaryFailure::NonFinite {
            operand: "predictor_coordinate",
        });
    }
    Ok(())
}
fn residual_norm(value: &[f64; 10], tau: &[f64; 5]) -> Result<(bool, f64), ElementaryFailure> {
    let (mut done, mut phi) = (true, 0.0);
    for (r, (_, owner)) in value.iter().zip(ORDER) {
        let x = r / tau[owner];
        done &= x.abs() <= 1.0;
        phi += x * x;
    }
    if !phi.is_finite() {
        return Err(ElementaryFailure::NonFinite {
            operand: "newton_merit",
        });
    }
    Ok((done, phi))
}
fn residual_array(v: [f64; 10]) -> [[f64; 5]; 2] {
    let mut out = [[0.0; 5]; 2];
    for (i, (s, j)) in ORDER.into_iter().enumerate() {
        out[s][j] = v[i];
    }
    out
}
fn zdot_from(diagonal: [f64; 5], f: [f64; 5]) -> Result<[f64; 5], ElementaryFailure> {
    let mut out = [0.0; 5];
    for i in 0..5 {
        if !diagonal[i].is_finite() || diagonal[i] <= 0.0 {
            return Err(ElementaryFailure::NonFinite {
                operand: "predictor_dydz_diagonal",
            });
        }
        out[i] = f[i] / diagonal[i];
        if !out[i].is_finite() {
            return Err(ElementaryFailure::NonFinite {
                operand: "predictor_zdot",
            });
        }
    }
    Ok(out)
}
fn zdot(s: &StageOutput) -> Result<[f64; 5], ElementaryFailure> {
    zdot_from(
        [
            s.dy_dz[0][0],
            s.dy_dz[1][1],
            s.dy_dz[2][2],
            s.dy_dz[3][3],
            s.dy_dz[4][4],
        ],
        s.f_y,
    )
}
fn domain_backoff(e: RadauProofError) -> bool {
    matches!(
        e,
        RadauProofError::InvalidInput {
            field: "litter_mass"
                | "litter_temperature"
                | "litter_phase"
                | "soil_temperature"
                | "soil_saturation"
                | "vapor_availability"
        } | RadauProofError::NondifferentiableStage {
            branch: "dry_freezing_intersection",
            ..
        }
    )
}
/// The finite soil-saturation exception is classified only after both stages.
fn pair(
    g: &PreparedGeometry,
    f: &PreparedForcing,
    z: [[f64; 5]; 2],
    w: &mut ElementaryWork,
) -> Result<Option<[StageOutput; 2]>, ElementaryFailure> {
    let a = ForwardStage::evaluate(g, f, StageCoordinate { values: z[0] });
    w.stage_evaluations += 1;
    let b = ForwardStage::evaluate(g, f, StageCoordinate { values: z[1] });
    w.stage_evaluations += 1;
    match (a, b) {
        (Ok(a), Ok(b)) => Ok(Some([a, b])),
        (a, b) => {
            for e in [a.err(), b.err()].into_iter().flatten() {
                if !domain_backoff(e) {
                    return Err(primitive(e));
                }
            }
            Ok(None)
        }
    }
}
fn matrix_id(i: &ElementaryInput<'_>, branches: [BranchSignature; 2]) -> MatrixIdentity {
    let _tokens_are_not_authority = (i.geometry_identity, i.forcing_identity, i.regime_identity);
    MatrixIdentity {
        h_bits: i.h_s.to_bits(),
        geometry: i.geometry.into(),
        forcing: i.forcing.into(),
        branches,
    }
}

pub(crate) fn solve_elementary(
    i: ElementaryInput<'_>,
    cache: &mut ElementaryCache,
) -> Result<ElementaryOutput, AttemptedElementaryFailure> {
    let mut w = ElementaryWork::default();
    let outcome = (|| {
        if !i.h_s.is_finite() || i.h_s <= 0.0 {
            return Err(ElementaryFailure::InvalidInput { field: "h_s" });
        }
        if i.z0.iter().any(|x| !x.is_finite()) {
            return Err(ElementaryFailure::InvalidInput { field: "z0" });
        }
        let g = PreparedGeometry::new(i.geometry.clone()).map_err(primitive)?;
        let f = PreparedForcing::new(i.forcing.clone()).map_err(primitive)?;
        w.stage_evaluations += 1;
        let initial =
            ForwardStage::evaluate(&g, &f, StageCoordinate { values: i.z0 }).map_err(primitive)?;
        let tau = std::array::from_fn(|j| {
            ((if j == 0 { 1e-9 } else { 1e-6 }) + 1e-8 * initial.y[j].abs()) / 64.0
        });
        let current_dot = zdot(&initial)?;
        let previous = match i.history {
            Some(h) if h.allow_difference => {
                if !h.previous_h_s.is_finite()
                    || h.previous_h_s <= 0.0
                    || h.previous_zdot.iter().any(|x| !x.is_finite())
                {
                    return Err(ElementaryFailure::NonFinite {
                        operand: "predictor_history",
                    });
                }
                Some(h)
            }
            _ => None,
        };
        let raw: [[f64; N_PHYSICAL]; 2] = std::array::from_fn(|s| {
            let c = [1.0 / 3.0, 1.0][s];
            std::array::from_fn(|j| {
                i.z0[j]
                    + c * i.h_s * current_dot[j]
                    + previous.map_or(0.0, |h| {
                        (c * i.h_s).powi(2) * (current_dot[j] - h.previous_zdot[j])
                            / (2.0 * h.previous_h_s)
                    })
            })
        });
        let mut predicted = None;
        let mut predictor_domain_backoff = false;
        for m in [
            1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.0,
        ] {
            let candidate = raw.map(|z| std::array::from_fn(|j| i.z0[j] + m * (z[j] - i.z0[j])));
            finite_coordinate(candidate[0])?;
            finite_coordinate(candidate[1])?;
            if let Some(stages) = pair(&g, &f, candidate, &mut w)? {
                predicted = Some((candidate, stages));
                break;
            } else {
                predictor_domain_backoff = true;
                w.predictor_domain_backoffs += 1;
            }
        }
        let (mut z, mut stages) = predicted.ok_or(ElementaryFailure::DomainPredictionExhausted)?;
        w.residual_assemblies += 1;
        let mut r =
            RadauResidual::evaluate(initial.y, i.h_s, &stages[0], &stages[1]).map_err(primitive)?;
        let (mut converged, mut phi) = residual_norm(&r.value, &tau)?;
        let (mut local_factor, mut local_id): (Option<Factor<10>>, Option<MatrixIdentity>) =
            (None, None);
        #[cfg(test)]
        let mut first_cache_lookup = None;
        let (mut factor_slots, mut refresh, mut domain_rejected) =
            (0u8, false, predictor_domain_backoff);
        for _ in 0..MAX_CORRECTIONS {
            if converged {
                break;
            }
            // A factorization is correction work; a solve is charged only when called.
            w.correction_attempts += 1;
            let wanted = matrix_id(&i, [(&stages[0]).into(), (&stages[1]).into()]);
            #[cfg(test)]
            if first_cache_lookup.is_none() {
                first_cache_lookup = Some(CacheLookupSignatures {
                    cached: cache.identity.as_ref().map(|identity| identity.branches),
                    predicted: wanted.branches,
                });
            }
            let local = !refresh && local_id.as_ref() == Some(&wanted);
            let inherited = !refresh
                && local_factor.is_none()
                && cache.identity.as_ref() == Some(&wanted)
                && cache.factor.is_some()
                && cache.accepted_same_identity < MAX_ACCEPTED_CACHE;
            let delta = if local {
                w.matrix_reuses += 1;
                w.linear_solves += 1;
                local_factor
                    .as_ref()
                    .ok_or(ElementaryFailure::NonlinearSupportFailure)?
                    .solve(r.value.map(|x| -x))
                    .map_err(primitive)?
            } else if inherited {
                // Inherited identity consumes the first of the two allowed slots.
                factor_slots = 1;
                w.inherited_factor_uses += 1;
                w.matrix_reuses += 1;
                w.linear_solves += 1;
                cache
                    .factor
                    .as_ref()
                    .ok_or(ElementaryFailure::NonlinearSupportFailure)?
                    .solve(r.value.map(|x| -x))
                    .map_err(primitive)?
            } else {
                if factor_slots >= 2 {
                    return Err(ElementaryFailure::NonlinearSupportFailure);
                }
                w.matrix_builds += 1;
                #[cfg(test)]
                let matrix = if take_forced_zero_factor_matrix() {
                    [[0.0; 10]; 10]
                } else {
                    r.jacobian
                };
                #[cfg(not(test))]
                let matrix = r.jacobian;
                local_factor = Some(BlockBandedRadau10::factor(matrix).map_err(primitive)?);
                local_id = Some(wanted);
                if refresh {
                    w.matrix_refreshes += 1;
                }
                factor_slots += 1;
                w.linear_solves += 1;
                local_factor
                    .as_ref()
                    .ok_or(ElementaryFailure::NonlinearSupportFailure)?
                    .solve(r.value.map(|x| -x))
                    .map_err(primitive)?
            };
            refresh = false;
            let old_phi = phi;
            let mut accepted = None;
            for d in 0..MAX_DAMPING {
                w.damping_trials += 1;
                let lambda = 2_f64.powi(-(d as i32));
                let mut trial = z;
                for (k, (s, j)) in ORDER.into_iter().enumerate() {
                    trial[s][j] += lambda * delta[k];
                }
                finite_coordinate(trial[0])?;
                finite_coordinate(trial[1])?;
                let Some(next) = pair(&g, &f, trial, &mut w)? else {
                    domain_rejected = true;
                    continue;
                };
                let trial_branches: [BranchSignature; 2] = [(&next[0]).into(), (&next[1]).into()];
                if trial_branches != [(&stages[0]).into(), (&stages[1]).into()] {
                    domain_rejected = true;
                }
                w.residual_assemblies += 1;
                let candidate = RadauResidual::evaluate(initial.y, i.h_s, &next[0], &next[1])
                    .map_err(primitive)?;
                let (done, merit) = residual_norm(&candidate.value, &tau)?;
                if done || merit <= (1.0 - 1e-4 * lambda) * old_phi {
                    accepted = Some((trial, next, candidate, done, merit));
                    break;
                }
            }
            let Some((trial, next, candidate, done, merit)) = accepted else {
                if factor_slots >= 2 {
                    return Err(ElementaryFailure::NonlinearSupportFailure);
                }
                refresh = true;
                continue;
            };
            let current_branches: [BranchSignature; 2] = [(&stages[0]).into(), (&stages[1]).into()];
            let next_branches: [BranchSignature; 2] = [(&next[0]).into(), (&next[1]).into()];
            let branch_changed = current_branches != next_branches;
            if branch_changed {
                w.accepted_branch_changes += 1;
            }
            z = trial;
            stages = next;
            r = candidate;
            converged = done;
            if !converged && (branch_changed || (old_phi > 0.0 && (merit / old_phi).sqrt() > 0.5)) {
                if factor_slots >= 2 {
                    return Err(ElementaryFailure::NonlinearSupportFailure);
                }
                refresh = true;
            }
            phi = merit;
        }
        if !converged {
            return Err(ElementaryFailure::NonlinearSupportFailure);
        }
        // A convergence before any correction must not report an unrelated old
        // factor reusable.  The final selected-side identity is authoritative.
        let final_identity = matrix_id(&i, [(&stages[0]).into(), (&stages[1]).into()]);
        let inherited_final =
            cache.identity.as_ref() == Some(&final_identity) && cache.factor.is_some();
        // Cache mutation is the commit point. Any failed/domain-rejected work is uncacheable.
        let local_final = local_factor.is_some() && local_id.as_ref() == Some(&final_identity);
        // A local stale factor must neither be published nor shadow a valid
        // inherited factor after a final branch-changing correction.
        let reusable = !domain_rejected
            && if local_factor.is_some() {
                local_final
            } else {
                inherited_final
            };
        if reusable {
            if let Some(factor) = local_factor {
                cache.factor = Some(factor);
                cache.identity = local_id;
                cache.accepted_same_identity = 0;
            }
        } else {
            cache.invalidate();
        }
        Ok(ElementaryOutput {
            initial_y: initial.y,
            initial_stage: initial.clone(),
            initial_zdot: zdot(&initial)?,
            geometry_binding: (&*i.geometry).into(),
            h_bits: i.h_s.to_bits(),
            stage_z: z,
            stage_outputs: stages,
            residual: residual_array(r.value),
            tau,
            work: w,
            cache_reusable: reusable,
            #[cfg(test)]
            first_cache_lookup,
        })
    })();
    if outcome.is_err() {
        cache.invalidate();
    }
    outcome.map_err(|error| AttemptedElementaryFailure { work: w, error })
}

#[cfg(test)]
#[path = "adaptive_solver_controls.rs"]
mod controls;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primitive_emits_each_actual_litter_regime_including_dry_sides() {
        use native_ground_radau_proof::LitterRegime;
        let (g, f) = input(10.);
        let pg = PreparedGeometry::new(g).unwrap();
        let pf = PreparedForcing::new(f).unwrap();
        let mut signatures = Vec::new();
        for (m, h, expected) in [
            (0.1, -100., LitterRegime::AllIce),
            (0.1, 100., LitterRegime::Mixed),
            (0.1, 33460., LitterRegime::AllLiquid),
            (0., -100., LitterRegime::AllIce),
            (0., 100., LitterRegime::AllLiquid),
        ] {
            let stage = ForwardStage::evaluate(
                &pg,
                &pf,
                StageCoordinate {
                    values: [m, h, 280., 280., 280.],
                },
            )
            .unwrap();
            assert_eq!(stage.selected_regimes.litter, expected);
            signatures.push(BranchSignature::from(&stage));
        }
        assert_ne!(signatures[0], signatures[1]);
        assert_ne!(signatures[1], signatures[2]);
        assert_ne!(signatures[3], signatures[4]);
    }
    fn input(h: f64) -> (GeometryInput, ForcingInput) {
        let g = GeometryInput {
            area_m2: 1.0,
            litter_depth_m: 0.01,
            litter_dry_density_kg_m3: 40.0,
            litter_dry_specific_heat_j_kg_k: 1500.0,
            soil_layer_depths_m: [0.1; 3],
            soil_porosity: 0.4,
            soil_solid_volumetric_heat_capacity_j_m3_k: 2e6,
            soil_saturated_suction_m: 0.1,
            soil_clapp_hornberger_b: 4.0,
            soil_solid_conductivity_w_m_k: 2.0,
            soil_dry_conductivity_w_m_k: 0.2,
            soil_total_water_kg_m2: [20.0; 3],
        };
        let f = ForcingInput {
            provider_id: "p".into(),
            canopy_provider_id: None,
            area_id: "a".into(),
            interval_id: 1,
            start_s: 0.0,
            duration_s: h,
            temperature_k: 280.0,
            specific_humidity_kg_kg: 0.005,
            sw_direct_vis_w_m2: 0.0,
            sw_diffuse_vis_w_m2: 0.0,
            sw_direct_nir_w_m2: 0.0,
            sw_diffuse_nir_w_m2: 0.0,
            lw_down_w_m2: 300.0,
            pressure_pa: 101325.0,
            wind_m_s: 1.0,
            reference_height_m: 2.0,
            displacement_m: 0.0,
            momentum_roughness_m: 0.01,
            ground_roughness_m: 0.01,
            pai: 0.0,
            vis_albedo: 0.2,
            nir_albedo: 0.2,
            emissivity: 0.95,
            rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0,
            neutral: true,
        };
        (g, f)
    }
    fn solve(
        g: &GeometryInput,
        f: &ForcingInput,
        c: &mut ElementaryCache,
        history: Option<PredictorHistory>,
    ) -> Result<ElementaryOutput, AttemptedElementaryFailure> {
        solve_elementary(
            ElementaryInput {
                geometry: g,
                forcing: f,
                z0: [0.1, 100.0, 280.0, 280.0, 280.0],
                h_s: f.duration_s,
                geometry_identity: 1,
                forcing_identity: 2,
                regime_identity: 3,
                history,
            },
            c,
        )
    }
    #[test]
    fn smooth_output_retains_actual_stages_residual_and_tau() {
        let (g, f) = input(10.0);
        let mut c = ElementaryCache::default();
        let out = solve(&g, &f, &mut c, None).unwrap();
        assert!(out
            .residual
            .iter()
            .flatten()
            .enumerate()
            .all(|(k, r)| r.abs() <= out.tau[k % 5]));
    }
    #[test]
    fn cache_binds_exact_operands_not_caller_tokens() {
        let (g, mut f) = input(10.0);
        let mut c = ElementaryCache::default();
        solve(&g, &f, &mut c, None).unwrap();
        c.record_accepted();
        f.temperature_k = f.temperature_k.next_up();
        assert_eq!(solve(&g, &f, &mut c, None).unwrap().work.matrix_reuses, 0);
    }
    #[test]
    fn failed_attempt_removes_previously_published_cache() {
        let (g, f) = input(10.0);
        let mut c = ElementaryCache::default();
        solve(&g, &f, &mut c, None).unwrap();
        assert!(c.factor.is_some());
        let bad = PredictorHistory {
            previous_zdot: [f64::NAN; 5],
            previous_h_s: 1.0,
            allow_difference: true,
        };
        assert!(solve(&g, &f, &mut c, Some(bad)).is_err());
        assert!(c.factor.is_none() && c.identity.is_none());
    }
    #[test]
    fn invalid_history_is_hard_but_disabled_history_resets() {
        let (g, f) = input(10.0);
        let mut c = ElementaryCache::default();
        let bad = PredictorHistory {
            previous_zdot: [f64::NAN; 5],
            previous_h_s: 1.0,
            allow_difference: true,
        };
        assert!(matches!(
            solve(&g, &f, &mut c, Some(bad)).unwrap_err().error,
            ElementaryFailure::NonFinite {
                operand: "predictor_history"
            }
        ));
        let reset = PredictorHistory {
            previous_zdot: [f64::NAN; 5],
            previous_h_s: f64::NAN,
            allow_difference: false,
        };
        assert!(solve(&g, &f, &mut c, Some(reset)).is_ok());
    }
    #[test]
    fn tiny_positive_caloric_derivative_is_valid() {
        assert!(zdot_from([1e-300; 5], [1e-300; 5]).is_ok());
        assert!(zdot_from([0.0; 5], [1.0; 5]).is_err());
    }
}
