//! Default-off, package-local observational cost accounting.
//!
//! A category's wall time is **inclusive**: a parent includes time in all
//! instrumented descendants.  Consequently category times intentionally do
//! not sum to a wall-clock total.  Counters and timers are thread-local because
//! the campaign consumer is single-threaded.  This module never changes solver
//! inputs, predicates, arithmetic, or published errors.

#[cfg(feature = "diagnostics")]
mod enabled {
    use std::{cell::RefCell, collections::BTreeMap, time::Instant};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Category {
        Advance,
        Probe,
        Proposal,
        Project,
        Rhs,
        Cfl,
        DenseDomain,
        PhaseTotals,
        Events,
        Replay,
        FullLte,
        SoilInverse,
        Closure,
    }
    impl Category {
        const ALL: [Self; 13] = [
            Self::Advance,
            Self::Probe,
            Self::Proposal,
            Self::Project,
            Self::Rhs,
            Self::Cfl,
            Self::DenseDomain,
            Self::PhaseTotals,
            Self::Events,
            Self::Replay,
            Self::FullLte,
            Self::SoilInverse,
            Self::Closure,
        ];
        const fn index(self) -> usize {
            match self {
                Self::Advance => 0,
                Self::Probe => 1,
                Self::Proposal => 2,
                Self::Project => 3,
                Self::Rhs => 4,
                Self::Cfl => 5,
                Self::DenseDomain => 6,
                Self::PhaseTotals => 7,
                Self::Events => 8,
                Self::Replay => 9,
                Self::FullLte => 10,
                Self::SoilInverse => 11,
                Self::Closure => 12,
            }
        }
        pub(crate) const fn name(self) -> &'static str {
            match self {
                Self::Advance => "advance",
                Self::Probe => "probe",
                Self::Proposal => "proposal",
                Self::Project => "project",
                Self::Rhs => "rhs",
                Self::Cfl => "cfl",
                Self::DenseDomain => "dense_domain",
                Self::PhaseTotals => "phase_totals",
                Self::Events => "events",
                Self::Replay => "replay",
                Self::FullLte => "full_lte",
                Self::SoilInverse => "soil_inverse",
                Self::Closure => "closure",
            }
        }
    }

    #[derive(Default, Clone, Copy)]
    struct Totals {
        calls: u64,
        inclusive_wall_ns: u128,
    }
    #[derive(Default, Clone)]
    struct State {
        totals: [Totals; 13],
        proposal_rejections: u64,
        lte_rejections: u64,
        rejection_classes: BTreeMap<&'static str, u64>,
        accepted_steps: u64,
        min_attempted_support_s: Option<f64>,
        events: u64,
        replays: u64,
        inverse_evaluations: u64,
        root_failure: Option<String>,
        last_rejection: Option<String>,
    }
    thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

    pub(crate) struct Scope {
        category: Category,
        started: Instant,
    }
    impl Scope {
        pub(crate) fn enter(category: Category) -> Self {
            STATE.with(|state| state.borrow_mut().totals[category.index()].calls += 1);
            Self {
                category,
                started: Instant::now(),
            }
        }
    }
    impl Drop for Scope {
        fn drop(&mut self) {
            let elapsed = self.started.elapsed().as_nanos();
            STATE.with(|state| {
                state.borrow_mut().totals[self.category.index()].inclusive_wall_ns += elapsed
            });
        }
    }
    pub(crate) fn reset() {
        STATE.with(|state| *state.borrow_mut() = State::default());
    }
    pub(crate) fn events(count: usize) {
        STATE.with(|state| state.borrow_mut().events += u64::try_from(count).unwrap_or(u64::MAX));
    }
    pub(crate) fn replay() {
        STATE.with(|state| state.borrow_mut().replays += 1);
    }
    pub(crate) fn accepted_step() {
        STATE.with(|state| state.borrow_mut().accepted_steps += 1);
    }
    fn support(state: &mut State, support_s: f64) {
        if support_s.is_finite() && support_s >= 0.0 {
            state.min_attempted_support_s = Some(
                state
                    .min_attempted_support_s
                    .map_or(support_s, |old| old.min(support_s)),
            );
        }
    }
    pub(crate) fn attempted_support(support_s: f64) {
        STATE.with(|state| support(&mut state.borrow_mut(), support_s));
    }
    pub(crate) fn inverse_evaluations(evaluations: u8) {
        STATE.with(|state| state.borrow_mut().inverse_evaluations += u64::from(evaluations));
    }
    pub(crate) fn proposal_rejection(kind: &'static str, support_s: f64) {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.proposal_rejections += 1;
            state.last_rejection = Some(kind.into());
            *state.rejection_classes.entry(kind).or_default() += 1;
            support(&mut state, support_s);
        });
    }
    pub(crate) fn lte_rejection(support_s: f64) {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.lte_rejections += 1;
            state.last_rejection = Some("lte".into());
            *state.rejection_classes.entry("lte").or_default() += 1;
            support(&mut state, support_s);
        });
    }
    pub(crate) fn root_failure(context: &'static str, subtype: &'static str) {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.root_failure.is_none() {
                state.root_failure = Some(format!("{context}:{subtype}"));
            }
        });
    }
    pub(crate) fn snapshot_json() -> serde_json::Value {
        STATE.with(|state| {
            let state = state.borrow();
            let categories = Category::ALL.into_iter().map(|category| {
                let total = state.totals[category.index()];
                serde_json::json!({"name":category.name(),"calls":total.calls,"inclusive_wall_ns":total.inclusive_wall_ns,"exclusive_wall_ns":serde_json::Value::Null})
            }).collect::<Vec<_>>();
            serde_json::json!({
                "timer_semantics":"inclusive_wall_time; nested category times overlap and must not be summed; exclusive time is not measured",
                "categories":categories,
                "proposal_rejections":state.proposal_rejections,
                "lte_rejections":state.lte_rejections,
                "rejection_classes":state.rejection_classes,
                "accepted_steps":state.accepted_steps,
                "minimum_attempted_support_s":state.min_attempted_support_s,
                "events":state.events,
                "replays":state.replays,
                "inverse_evaluations":state.inverse_evaluations,
                "root_failure":state.root_failure,
                "last_rejection":state.last_rejection,
            })
        })
    }
    pub(crate) fn scope_calibration_json(iterations: u32) -> serde_json::Value {
        reset();
        let started = Instant::now();
        for _ in 0..iterations {
            let _outer = Scope::enter(Category::Advance);
            let _inner = Scope::enter(Category::Probe);
        }
        let wall_ns = started.elapsed().as_nanos();
        reset();
        serde_json::json!({"scope_pairs":iterations,"wall_ns":wall_ns,"correction_applied":false})
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn nesting_counts_and_reset_are_observable() {
            reset();
            {
                let _outer = Scope::enter(Category::Advance);
                {
                    let _inner = Scope::enter(Category::Probe);
                }
            }
            let snapshot = snapshot_json();
            let categories = snapshot["categories"].as_array().unwrap();
            let advance = categories.iter().find(|x| x["name"] == "advance").unwrap();
            let probe = categories.iter().find(|x| x["name"] == "probe").unwrap();
            assert_eq!(advance["calls"], 1);
            assert_eq!(probe["calls"], 1);
            assert!(
                advance["inclusive_wall_ns"].as_u64().unwrap()
                    >= probe["inclusive_wall_ns"].as_u64().unwrap()
            );
            reset();
            assert_eq!(snapshot_json()["categories"][0]["calls"], 0);
        }
    }
}

#[cfg(feature = "diagnostics")]
pub(crate) use enabled::*;

#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) enum Category {
    Advance,
    Probe,
    Proposal,
    Project,
    Rhs,
    Cfl,
    DenseDomain,
    PhaseTotals,
    Events,
    Replay,
    FullLte,
    SoilInverse,
    Closure,
}

#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) struct Scope;
#[cfg(not(feature = "diagnostics"))]
impl Scope {
    pub(crate) fn enter(_: Category) -> Self {
        Self
    }
}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn reset() {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn events(_: usize) {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn replay() {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn accepted_step() {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn attempted_support(_: f64) {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn inverse_evaluations(_: u8) {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn proposal_rejection(_: &'static str, _: f64) {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn lte_rejection(_: f64) {}
#[cfg(not(feature = "diagnostics"))]
#[allow(dead_code)]
pub(crate) fn root_failure(_: &'static str, _: &'static str) {}
