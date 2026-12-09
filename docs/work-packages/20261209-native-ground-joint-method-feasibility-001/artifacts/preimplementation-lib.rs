//! Expected-red API gate for isolated `NG-JM-EXP-001`; no method is implemented here.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateError {
    NotImplemented,
    NonFinite,
    OutwardPhaseSupport,
    StagedFailure,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Bs32Result<const N: usize> {
    pub stages: [[f64; N]; 4],
    pub high: [f64; N],
    pub low: [f64; N],
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventPolynomial {
    pub identity: u32,
    pub coefficients: [f64; 4],
}
#[derive(Debug, Clone, PartialEq)]
pub struct EventGroup {
    pub theta: f64,
    pub identities: Vec<u32>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrossVariation {
    pub positive: f64,
    pub negative: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoilParameters {
    pub depth_m: f64,
    pub porosity: f64,
    pub solid_heat_capacity_j_m3_k: f64,
    pub suction_m: f64,
    pub clapp_hornberger_b: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaloricInverseInput {
    pub enthalpy_j_m2: f64,
    pub total_water_kg_m2: f64,
    pub soil: SoilParameters,
    pub seed_temperature_k: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaloricInverseResult {
    pub temperature_k: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub lo_k: f64,
    pub hi_k: f64,
    pub residual_j_m2: f64,
    pub evaluations: u8,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapshot {
    pub mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub directional_receipt_kg_m2: f64,
}

/// Future generic BS3(2) API. The RHS is intentionally not invoked before authorization.
pub fn bs32_step<const N: usize, F>(
    _initial: [f64; N],
    _h_s: f64,
    _rhs: F,
) -> Result<Bs32Result<N>, CandidateError>
where
    F: Fn(&[f64; N]) -> Result<[f64; N], CandidateError>,
{
    Err(CandidateError::NotImplemented)
}
/// Future root finder; coefficients are ascending powers of theta.
pub fn dense_cubic_roots(_coefficients: [f64; 4]) -> Result<Vec<f64>, CandidateError> {
    Err(CandidateError::NotImplemented)
}
/// Future simultaneous-event grouping retaining physical identities.
pub fn group_dense_events(_events: &[EventPolynomial]) -> Result<Vec<EventGroup>, CandidateError> {
    Err(CandidateError::NotImplemented)
}
/// Future gross phase variation over a cubic cumulative conversion.
pub fn cubic_total_variation(_coefficients: [f64; 4]) -> Result<GrossVariation, CandidateError> {
    Err(CandidateError::NotImplemented)
}
/// Future dry/warm/cold inverse from actual caloric operands.
pub fn invert_soil_caloric(
    _input: CaloricInverseInput,
) -> Result<CaloricInverseResult, CandidateError> {
    Err(CandidateError::NotImplemented)
}
/// Future per-stage own-phase support predicate.
pub fn stage_own_phase_support(
    _mass: f64,
    _h_s: f64,
    _outward_flux: f64,
) -> Result<(), CandidateError> {
    Err(CandidateError::NotImplemented)
}
/// Future transaction: a failing staged callback must not mutate the caller snapshot.
pub fn transactional_proposal<F>(_snapshot: &mut Snapshot, _stage: F) -> Result<(), CandidateError>
where
    F: FnOnce(&mut Snapshot) -> Result<(), CandidateError>,
{
    Err(CandidateError::NotImplemented)
}

#[cfg(test)]
mod expected_red {
    use super::*;
    const EPS: f64 = 1e-12;
    const TF: f64 = 273.15;
    const LF: f64 = 333_600.0;
    const CI: f64 = 2106.0;
    const CW: f64 = 4218.0;
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= EPS, "{a:.17e} != {b:.17e}");
    }
    fn close_array<const N: usize>(actual: [f64; N], expected: [f64; N]) {
        for (actual, expected) in actual.into_iter().zip(expected) {
            close(actual, expected);
        }
    }
    fn caloric(t: f64, m: f64, p: SoilParameters) -> f64 {
        let cd = p.depth_m * (1.0 - p.porosity) * p.solid_heat_capacity_j_m3_k;
        if m == 0.0 {
            return cd * (t - TF);
        }
        if t >= TF {
            return cd * (t - TF) + m * (LF + CW * (t - TF));
        }
        let x = LF * (TF - t) / (9.80616 * t * p.suction_m);
        let w = (1000.0 * p.depth_m * p.porosity * x.powf(-1.0 / p.clapp_hornberger_b)).min(m);
        cd * (t - TF) + (m - w) * CI * (t - TF) + w * (LF + CW * (t - TF))
    }
    fn phases(t: f64, m: f64, p: SoilParameters) -> (f64, f64) {
        if m == 0.0 {
            return (0.0, 0.0);
        }
        if t >= TF {
            return (m, 0.0);
        }
        let x = LF * (TF - t) / (9.80616 * t * p.suction_m);
        let liquid = (1000.0 * p.depth_m * p.porosity * x.powf(-1.0 / p.clapp_hornberger_b)).min(m);
        (liquid, m - liquid)
    }
    fn assert_inverse(r: CaloricInverseResult, input: CaloricInverseInput, t: f64) {
        assert!((r.temperature_k - t).abs() <= 1e-10);
        close(r.liquid_kg_m2 + r.ice_kg_m2, input.total_water_kg_m2);
        assert!(r.lo_k <= r.temperature_k && r.temperature_k <= r.hi_k && r.hi_k - r.lo_k <= 1e-10);
        assert!(r.evaluations <= 96);
        assert!(r.liquid_kg_m2.is_finite() && r.ice_kg_m2.is_finite());
        assert!(
            (0.0..=input.total_water_kg_m2).contains(&r.liquid_kg_m2)
                && (0.0..=input.total_water_kg_m2).contains(&r.ice_kg_m2)
        );
        let (expected_liquid, expected_ice) =
            phases(r.temperature_k, input.total_water_kg_m2, input.soil);
        assert!((r.liquid_kg_m2 - expected_liquid).abs() <= 1e-10);
        assert!((r.ice_kg_m2 - expected_ice).abs() <= 1e-10);
        let reconstructed = caloric(r.temperature_k, input.total_water_kg_m2, input.soil);
        let residual = reconstructed - input.enthalpy_j_m2;
        let residual_limit =
            1e-6_f64.max(1e-12 * (reconstructed.abs() + input.enthalpy_j_m2.abs()));
        assert!(residual.abs() <= residual_limit);
        assert!((r.residual_j_m2 - residual).abs() <= residual_limit);
        assert!(caloric(r.lo_k, input.total_water_kg_m2, input.soil) - input.enthalpy_j_m2 <= 0.0);
        assert!(caloric(r.hi_k, input.total_water_kg_m2, input.soil) - input.enthalpy_j_m2 >= 0.0);
    }
    #[test]
    fn bs32_generic_rhs_has_fixed_tableau_and_third_order_outputs() {
        let c = bs32_step([2.0], 0.5, |_| Ok([1.0])).expect("expected-red constant");
        for (actual, expected) in c.stages.into_iter().zip([[2.0], [2.25], [2.375], [2.5]]) {
            close_array(actual, expected);
        }
        close_array(c.high, [2.5]);
        close_array(c.low, [2.5]);
        let x = bs32_step([1.0], 0.1, |y| Ok([y[0]])).expect("expected-red exponential");
        for (actual, expected) in
            x.stages
                .into_iter()
                .zip([[1.0], [1.05], [1.07875], [1.1051666666666666]])
        {
            close_array(actual, expected);
        }
        close(x.high[0], 1.1051666666666666);
        close(x.low[0], 1.1051895833333333);
    }
    #[test]
    fn bs32_halving_has_third_order_error_ratio() {
        let whole = bs32_step([1.0], 0.02, |y| Ok([y[0]])).expect("expected-red whole");
        let half = bs32_step([1.0], 0.01, |y| Ok([y[0]])).expect("expected-red first half");
        let twice = bs32_step(half.high, 0.01, |y| Ok([y[0]])).expect("expected-red second half");
        let exact = 0.02_f64.exp();
        let ratio = (whole.high[0] - exact).abs() / (twice.high[0] - exact).abs();
        assert!((ratio - 8.0).abs() < 0.2, "ratio={ratio}");
    }
    #[test]
    fn bs32_augmented_receipts_integrate_distinct_components_and_close() {
        let initial = [5.0, 20.0, 0.0, 0.0, 0.0, 0.0];
        let r = bs32_step(initial, 0.25, |_| Ok([-2.0, -2.0, 3.0, 5.0, 11.0, 13.0]))
            .expect("expected-red augmented");
        close_array(r.high, [4.5, 19.5, 0.75, 1.25, 2.75, 3.25]);
        close(r.high[0] - initial[0], r.high[2] - r.high[3]);
        close(r.high[1] - initial[1], r.high[4] - r.high[5]);
        assert_ne!(r.high[2], r.high[3]);
        assert_ne!(r.high[4], r.high[5]);
    }
    #[test]
    fn dense_roots_and_same_time_distinct_event_ids_are_concrete() {
        let coeff = [0.1875, -1.0, 1.0, 0.0];
        let roots = dense_cubic_roots(coeff).expect("expected-red roots");
        assert_eq!(roots.len(), 2);
        assert!((roots[0] - 0.25).abs() <= 1e-6 && (roots[1] - 0.75).abs() <= 1e-6);
        let groups = group_dense_events(&[
            EventPolynomial {
                identity: 11,
                coefficients: coeff,
            },
            EventPolynomial {
                identity: 29,
                coefficients: coeff,
            },
        ])
        .expect("expected-red groups");
        assert_eq!(groups.len(), 2);
        assert!((groups[0].theta - 0.25).abs() <= 1e-6 && (groups[1].theta - 0.75).abs() <= 1e-6);
        assert_eq!(groups[0].identities, vec![11, 29]);
        assert_eq!(groups[1].identities, vec![11, 29]);
    }
    #[test]
    fn cubic_variation_preserves_reversal_and_monotone_partition() {
        let reversal = cubic_total_variation([0.0, 4.0, -4.0, 0.0]).expect("expected-red reversal");
        close(reversal.positive, 1.0);
        close(reversal.negative, 1.0);
        let monotone = cubic_total_variation([0.0, 1.0, 0.0, 0.0]).expect("expected-red monotone");
        close(monotone.positive, 1.0);
        close(monotone.negative, 0.0);
    }
    #[test]
    fn inverse_uses_actual_dry_warm_cold_and_kink_operands() {
        let p = SoilParameters {
            depth_m: 0.1,
            porosity: 0.45,
            solid_heat_capacity_j_m3_k: 2e6,
            suction_m: 0.2,
            clapp_hornberger_b: 4.0,
        };
        for (t, m) in [(270.0, 0.0), (280.0, 20.0), (268.0, 20.0)] {
            let input = CaloricInverseInput {
                enthalpy_j_m2: caloric(t, m, p),
                total_water_kg_m2: m,
                soil: p,
                seed_temperature_k: 269.0,
            };
            assert_inverse(
                invert_soil_caloric(input).expect("expected-red inverse"),
                input,
                t,
            );
        }
        let t = 270.0;
        let x = LF * (TF - t) / (9.80616 * t * p.suction_m);
        let m = 1000.0 * p.depth_m * p.porosity * x.powf(-1.0 / p.clapp_hornberger_b);
        let input = CaloricInverseInput {
            enthalpy_j_m2: caloric(t, m, p),
            total_water_kg_m2: m,
            soil: p,
            seed_temperature_k: 271.0,
        };
        assert_inverse(
            invert_soil_caloric(input).expect("expected-red kink"),
            input,
            t,
        );
    }
    #[test]
    fn own_phase_support_zero_case_and_nonfinite_precedence_are_typed() {
        assert_eq!(
            stage_own_phase_support(1.0, 2.0, 0.5),
            Err(CandidateError::OutwardPhaseSupport)
        );
        assert_eq!(stage_own_phase_support(0.0, 2.0, 0.0), Ok(()));
        assert_eq!(
            stage_own_phase_support(f64::NAN, 2.0, 0.5),
            Err(CandidateError::NonFinite)
        );
    }
    #[test]
    fn staged_failure_rolls_back_a_mutable_snapshot_after_tentative_mutation() {
        let mut caller = Snapshot {
            mass_kg_m2: 1.0,
            enthalpy_j_m2: -5.0,
            directional_receipt_kg_m2: 0.25,
        };
        let before = caller;
        let result = transactional_proposal(&mut caller, |trial| {
            trial.mass_kg_m2 = 0.0;
            trial.enthalpy_j_m2 = 99.0;
            trial.directional_receipt_kg_m2 += 3.0;
            Err(CandidateError::StagedFailure)
        });
        assert_eq!(result, Err(CandidateError::StagedFailure));
        assert_eq!(caller, before);
    }
}
