//! SC-SNOWCOVER-001 pure CTSM fractional-cover/history proposal boundary.

#![allow(clippy::many_single_char_names)] // CTSM source symbols S, P, A, R, and f are contractual.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnowMassKgM2(f64);
impl SnowMassKgM2 {
    pub fn new(value: f64) -> Result<Self, SnowCoverError> {
        if value.is_finite() && value >= 0.0 {
            Ok(Self(value))
        } else {
            Err(SnowCoverError::InvalidDomain)
        }
    }
    #[must_use]
    pub const fn get(self) -> f64 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnowFraction(f64);
impl SnowFraction {
    pub fn new(value: f64) -> Result<Self, SnowCoverError> {
        if value.is_finite() && (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(SnowCoverError::InvalidDomain)
        }
    }
    #[must_use]
    pub const fn get(self) -> f64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnowRepresentation {
    Absent,
    UnresolvedIce,
    ResolvedIceLiquid,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnowHistoryKind {
    Frost,
    Condensation,
    CoveredRain,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnowCoverSourceRegime {
    SelectedNonlakeNonurban,
    Unsupported,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnowCoverClockIdentity {
    pub tile: u64,
    pub provider: u64,
    pub ordinal: u64,
    pub exact_start_seconds: u64,
    pub exact_end_seconds: u64,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnowReceiptIdentity {
    pub clock: SnowCoverClockIdentity,
    pub receipt_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnowCoverState {
    fraction: SnowFraction,
    history: SnowMassKgM2,
    prior_drainage: SnowMassKgM2,
    shape_exponent: f64,
    site: SnowCoverSiteIdentity,
    next_clock: SnowCoverClockIdentity,
    regime: SnowCoverSourceRegime,
}

/// Closed checkpoint form of committed cover/history custody.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnowCoverCheckpointV1 {
    pub version: u32,
    pub fraction: f64,
    pub history_kg_m2: f64,
    pub prior_drainage_kg_m2: f64,
    pub shape_exponent: f64,
    pub tile: u64,
    pub provider: u64,
    pub sigma_topo_m: f64,
    pub clock_ordinal: u64,
    pub exact_start_seconds: u64,
    pub exact_end_seconds: u64,
    pub regime: String,
}
/// Provenance-qualified site input used to derive the CTSM cover exponent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnowCoverSiteIdentity {
    pub tile: u64,
    pub provider: u64,
    pub sigma_topo_m: f64,
}
impl SnowCoverState {
    pub fn new(
        fraction: SnowFraction,
        history: SnowMassKgM2,
        prior_drainage: SnowMassKgM2,
        site: SnowCoverSiteIdentity,
        next_clock: SnowCoverClockIdentity,
        regime: SnowCoverSourceRegime,
    ) -> Result<Self, SnowCoverError> {
        if !site.sigma_topo_m.is_finite()
            || site.sigma_topo_m < 0.0
            || !valid_clock(&next_clock)
            || site.tile != next_clock.tile
            || site.provider != next_clock.provider
        {
            return Err(SnowCoverError::InvalidDomain);
        }
        let shape_exponent = 200.0 / 10.0_f64.max(site.sigma_topo_m);
        if !shape_exponent.is_finite() || shape_exponent <= 0.0 {
            return Err(SnowCoverError::InvalidDomain);
        }
        Ok(Self {
            fraction,
            history,
            prior_drainage,
            shape_exponent,
            site,
            next_clock,
            regime,
        })
    }
    #[must_use]
    pub const fn fraction(&self) -> SnowFraction {
        self.fraction
    }
    #[must_use]
    pub const fn history(&self) -> SnowMassKgM2 {
        self.history
    }
    #[must_use]
    pub const fn prior_drainage(&self) -> SnowMassKgM2 {
        self.prior_drainage
    }
    #[must_use]
    pub const fn shape_exponent(&self) -> f64 {
        self.shape_exponent
    }
    #[must_use]
    pub const fn next_clock(&self) -> &SnowCoverClockIdentity {
        &self.next_clock
    }
    #[must_use]
    pub const fn site(&self) -> SnowCoverSiteIdentity {
        self.site
    }

    /// Exports complete committed cover custody, never a pending proposal.
    pub fn checkpoint_v1(&self) -> Result<SnowCoverCheckpointV1, SnowCoverError> {
        if self.regime != SnowCoverSourceRegime::SelectedNonlakeNonurban {
            return Err(SnowCoverError::UnsupportedScope);
        }
        Ok(SnowCoverCheckpointV1 {
            version: 1,
            fraction: self.fraction.get(),
            history_kg_m2: self.history.get(),
            prior_drainage_kg_m2: self.prior_drainage.get(),
            shape_exponent: self.shape_exponent,
            tile: self.site.tile,
            provider: self.site.provider,
            sigma_topo_m: self.site.sigma_topo_m,
            clock_ordinal: self.next_clock.ordinal,
            exact_start_seconds: self.next_clock.exact_start_seconds,
            exact_end_seconds: self.next_clock.exact_end_seconds,
            regime: match self.regime {
                SnowCoverSourceRegime::SelectedNonlakeNonurban => "selected",
                SnowCoverSourceRegime::Unsupported => "unsupported",
            }
            .into(),
        })
    }

    /// Restores only a complete committed selected-regime cover state.
    pub fn restore_checkpoint_v1(dto: &SnowCoverCheckpointV1) -> Result<Self, SnowCoverError> {
        let regime = match dto.regime.as_str() {
            "selected" => SnowCoverSourceRegime::SelectedNonlakeNonurban,
            _ => return Err(SnowCoverError::InvalidDomain),
        };
        if dto.version != 1 {
            return Err(SnowCoverError::InvalidDomain);
        }
        let restored = Self::new(
            SnowFraction::new(dto.fraction)?,
            SnowMassKgM2::new(dto.history_kg_m2)?,
            SnowMassKgM2::new(dto.prior_drainage_kg_m2)?,
            SnowCoverSiteIdentity {
                tile: dto.tile,
                provider: dto.provider,
                sigma_topo_m: dto.sigma_topo_m,
            },
            SnowCoverClockIdentity {
                tile: dto.tile,
                provider: dto.provider,
                ordinal: dto.clock_ordinal,
                exact_start_seconds: dto.exact_start_seconds,
                exact_end_seconds: dto.exact_end_seconds,
            },
            regime,
        )?;
        if restored.shape_exponent.to_bits() != dto.shape_exponent.to_bits() {
            return Err(SnowCoverError::InvalidDomain);
        }
        Ok(restored)
    }
}

#[derive(Clone, Debug)]
pub struct SnowCoverStartObservation {
    pub representation: SnowRepresentation,
    pub snow: SnowMassKgM2,
    pub snowfall: SnowMassKgM2,
    pub snowfall_id: SnowReceiptIdentity,
}
/// Placement of the sealed snowfall material within its physical source clock.
/// Ordinary cold control uses `RightEndpoint`; the retained callers preserve
/// their historical start-of-clock semantics through the compatibility wrappers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnowfallTiming {
    StartOfClock,
    RightEndpoint,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SnowHistoryReceipt {
    pub kind: SnowHistoryKind,
    pub amount: SnowMassKgM2,
    pub process_representation: SnowRepresentation,
    pub identity: SnowReceiptIdentity,
}
#[derive(Clone, Debug)]
pub struct SnowCoverMaterialObservation {
    pub proposal_id: u64,
    pub end_representation: SnowRepresentation,
    pub end_snow: SnowMassKgM2,
    pub current_drainage: SnowMassKgM2,
    pub snowfall_id: SnowReceiptIdentity,
    pub snowfall: SnowMassKgM2,
    pub history_receipts: Vec<SnowHistoryReceipt>,
}
#[derive(Clone, Debug)]
pub struct SnowCoverProposal {
    state: SnowCoverState,
    clock: SnowCoverClockIdentity,
    proposal_id: u64,
    snowfall_id: SnowReceiptIdentity,
    snowfall: SnowMassKgM2,
    f_pre_flux: SnowFraction,
    working_history: SnowMassKgM2,
    initial_representation: SnowRepresentation,
    initial_snow: SnowMassKgM2,
    snowfall_timing: SnowfallTiming,
}
impl SnowCoverProposal {
    #[must_use]
    pub(crate) const fn clock(&self) -> &SnowCoverClockIdentity {
        &self.clock
    }
    #[must_use]
    pub const fn f_pre_flux(&self) -> SnowFraction {
        self.f_pre_flux
    }
    #[must_use]
    pub const fn proposal_id(&self) -> u64 {
        self.proposal_id
    }
    #[must_use]
    pub(crate) const fn initial_representation(&self) -> SnowRepresentation {
        self.initial_representation
    }
    #[must_use]
    pub(crate) const fn initial_snow(&self) -> SnowMassKgM2 {
        self.initial_snow
    }
    #[must_use]
    pub(crate) fn matches_live_state(&self, state: &SnowCoverState) -> bool {
        self.state == *state
    }
    #[must_use]
    pub const fn snowfall_timing(&self) -> SnowfallTiming {
        self.snowfall_timing
    }
}
#[derive(Clone, Debug)]
pub struct SnowCoverCandidate {
    pub state: SnowCoverState,
    pub f_end: SnowFraction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnowCoverError {
    InvalidDomain,
    TransactionMismatch,
    UnsupportedScope,
    Arithmetic,
}

fn valid_representation(representation: SnowRepresentation, snow: SnowMassKgM2) -> bool {
    matches!(
        (representation, snow.get() == 0.0),
        (SnowRepresentation::Absent, true)
            | (
                SnowRepresentation::UnresolvedIce | SnowRepresentation::ResolvedIceLiquid,
                false
            )
    )
}
fn valid_receipt(identity: &SnowReceiptIdentity, clock: &SnowCoverClockIdentity) -> bool {
    !identity.receipt_id.is_empty() && &identity.clock == clock
}
fn valid_clock(clock: &SnowCoverClockIdentity) -> bool {
    clock
        .exact_end_seconds
        .checked_sub(clock.exact_start_seconds)
        == Some(1800)
}

/// Starts one exact 1800-s source clock. This does not mutate `pre`.
pub fn begin_cover_clock(
    pre: &SnowCoverState,
    start: SnowCoverStartObservation,
    proposal_id: u64,
) -> Result<SnowCoverProposal, SnowCoverError> {
    begin_cover_clock_with_timing(pre, start, proposal_id, SnowfallTiming::StartOfClock)
}

/// Starts a source clock with an explicit sealed snowfall timing.  This remains
/// pure: callers must atomically commit the returned proposal's completion with
/// their material owner.
pub fn begin_cover_clock_with_timing(
    pre: &SnowCoverState,
    start: SnowCoverStartObservation,
    proposal_id: u64,
    snowfall_timing: SnowfallTiming,
) -> Result<SnowCoverProposal, SnowCoverError> {
    if pre.regime != SnowCoverSourceRegime::SelectedNonlakeNonurban {
        return Err(SnowCoverError::UnsupportedScope);
    }
    if !valid_clock(&pre.next_clock) || !valid_representation(start.representation, start.snow) {
        return Err(SnowCoverError::InvalidDomain);
    }
    if !valid_receipt(&start.snowfall_id, &pre.next_clock) {
        return Err(SnowCoverError::TransactionMismatch);
    }
    let s = start.snow.get();
    let p = start.snowfall.get();
    let mut a = pre.history.get().max(s);
    let mut f = if s == 0.0 { 0.0 } else { pre.fraction.get() };
    if s > 0.0 && pre.prior_drainage.get() > 0.0 {
        let denominator = a.min(2000.0);
        if denominator == 0.0 {
            return Err(SnowCoverError::Arithmetic);
        }
        let r = (s / denominator).min(1.0);
        let argument = (2.0 * r - 1.0).min(1.0);
        f = 1.0 - (argument.acos() / std::f64::consts::PI).powf(pre.shape_exponent);
    }
    if p > 0.0 {
        f = if s > 0.0 {
            1.0 - (1.0 - (0.1 * p).tanh()) * (1.0 - f)
        } else {
            (0.1 * p).tanh()
        };
        let denominator = 0.5
            * ((std::f64::consts::PI * (1.0 - f.max(1e-6)).powf(1.0 / pre.shape_exponent)).cos()
                + 1.0);
        if !denominator.is_finite() || denominator <= 0.0 {
            return Err(SnowCoverError::Arithmetic);
        }
        let inverse = (s + p) / denominator;
        if !inverse.is_finite() {
            return Err(SnowCoverError::Arithmetic);
        }
        a = inverse.min(1e8) + p;
        if !a.is_finite() {
            return Err(SnowCoverError::Arithmetic);
        }
    }
    let f = SnowFraction::new(f)?;
    let a = SnowMassKgM2::new(a)?;
    Ok(SnowCoverProposal {
        state: pre.clone(),
        clock: pre.next_clock.clone(),
        proposal_id,
        snowfall_id: start.snowfall_id,
        snowfall: start.snowfall,
        f_pre_flux: f,
        working_history: a,
        initial_representation: start.representation,
        initial_snow: start.snow,
        snowfall_timing,
    })
}

/// Completes a sealed proposal without mutating it or material state.
#[allow(clippy::needless_pass_by_value)] // Completion owns one sealed observation at this API boundary.
pub fn complete_cover_clock(
    proposal: &SnowCoverProposal,
    observation: SnowCoverMaterialObservation,
) -> Result<SnowCoverCandidate, SnowCoverError> {
    complete_cover_clock_with_timing(proposal, observation, SnowfallTiming::StartOfClock)
}

/// Completes a source clock only when the caller presents the same sealed
/// timing selected at proposal construction.
#[allow(clippy::needless_pass_by_value)]
pub fn complete_cover_clock_with_timing(
    proposal: &SnowCoverProposal,
    observation: SnowCoverMaterialObservation,
    snowfall_timing: SnowfallTiming,
) -> Result<SnowCoverCandidate, SnowCoverError> {
    if !valid_representation(observation.end_representation, observation.end_snow) {
        return Err(SnowCoverError::InvalidDomain);
    }
    if snowfall_timing != proposal.snowfall_timing
        || observation.proposal_id != proposal.proposal_id
        || observation.snowfall != proposal.snowfall
        || observation.snowfall_id != proposal.snowfall_id
    {
        return Err(SnowCoverError::TransactionMismatch);
    }
    let mut a = proposal.working_history.get();
    for receipt in &observation.history_receipts {
        if receipt.process_representation != SnowRepresentation::ResolvedIceLiquid {
            return Err(SnowCoverError::InvalidDomain);
        }
        if !valid_receipt(&receipt.identity, &proposal.clock) {
            return Err(SnowCoverError::TransactionMismatch);
        }
        if receipt.identity.receipt_id == proposal.snowfall_id.receipt_id
            || observation
                .history_receipts
                .iter()
                .filter(|other| other.identity.receipt_id == receipt.identity.receipt_id)
                .count()
                != 1
        {
            return Err(SnowCoverError::TransactionMismatch);
        }
        a += receipt.amount.get();
        if !a.is_finite() {
            return Err(SnowCoverError::Arithmetic);
        }
    }
    let exhausted = observation.end_snow.get() == 0.0;
    let fraction = if exhausted {
        SnowFraction::new(0.0)?
    } else {
        proposal.f_pre_flux
    };
    let history = SnowMassKgM2::new(if exhausted { 0.0 } else { a })?;
    let next = SnowCoverClockIdentity {
        tile: proposal.clock.tile,
        provider: proposal.clock.provider,
        ordinal: proposal
            .clock
            .ordinal
            .checked_add(1)
            .ok_or(SnowCoverError::Arithmetic)?,
        exact_start_seconds: proposal.clock.exact_end_seconds,
        exact_end_seconds: proposal
            .clock
            .exact_end_seconds
            .checked_add(1800)
            .ok_or(SnowCoverError::Arithmetic)?,
    };
    let state = SnowCoverState {
        fraction,
        history,
        prior_drainage: observation.current_drainage,
        shape_exponent: proposal.state.shape_exponent,
        site: proposal.state.site,
        next_clock: next,
        regime: proposal.state.regime,
    };
    Ok(SnowCoverCandidate {
        state,
        f_end: fraction,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::float_cmp)] // Contract vectors intentionally assert exact source branch values.
    use super::*;
    fn mass(v: f64) -> SnowMassKgM2 {
        SnowMassKgM2::new(v).expect("test mass")
    }
    fn frac(v: f64) -> SnowFraction {
        SnowFraction::new(v).expect("test fraction")
    }
    fn clock() -> SnowCoverClockIdentity {
        SnowCoverClockIdentity {
            tile: 1,
            provider: 2,
            ordinal: 3,
            exact_start_seconds: 5_400,
            exact_end_seconds: 7_200,
        }
    }
    fn id(name: &str) -> SnowReceiptIdentity {
        SnowReceiptIdentity {
            clock: clock(),
            receipt_id: name.into(),
        }
    }
    fn state(a: f64, s: f64) -> SnowCoverState {
        SnowCoverState::new(
            frac(0.5),
            mass(a),
            mass(s),
            SnowCoverSiteIdentity {
                tile: 1,
                provider: 2,
                sigma_topo_m: 0.0,
            },
            clock(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("state")
    }
    #[test]
    fn source_vectors_and_completion_receipt() {
        let p = begin_cover_clock(
            &state(12.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(10.0),
                snowfall: mass(2.0),
                snowfall_id: id("p"),
            },
            7,
        )
        .expect("begin");
        assert!((p.f_pre_flux().get() - 0.598_687_660_112_452).abs() < 1e-12);
        let c = complete_cover_clock(
            &p,
            SnowCoverMaterialObservation {
                proposal_id: 7,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(12.0),
                current_drainage: mass(0.0),
                snowfall_id: id("p"),
                snowfall: mass(2.0),
                history_receipts: vec![SnowHistoryReceipt {
                    kind: SnowHistoryKind::Frost,
                    amount: mass(1.2),
                    process_representation: SnowRepresentation::ResolvedIceLiquid,
                    identity: id("f"),
                }],
            },
        )
        .expect("complete");
        assert!((c.state.history().get() - 2_449.486_286_157_477).abs() < 1e-9);
    }
    #[test]
    fn rejects_bad_representation_and_duplicate_receipt() {
        assert!(
            begin_cover_clock(
                &state(0.0, 0.0),
                SnowCoverStartObservation {
                    representation: SnowRepresentation::Absent,
                    snow: mass(1.0),
                    snowfall: mass(0.0),
                    snowfall_id: id("p")
                },
                1
            )
            .is_err()
        );
        let p = begin_cover_clock(
            &state(0.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: mass(0.0),
                snowfall: mass(1.0),
                snowfall_id: id("p"),
            },
            1,
        )
        .expect("begin");
        let r = SnowHistoryReceipt {
            kind: SnowHistoryKind::Frost,
            amount: mass(1.0),
            process_representation: SnowRepresentation::ResolvedIceLiquid,
            identity: id("f"),
        };
        assert!(
            complete_cover_clock(
                &p,
                SnowCoverMaterialObservation {
                    proposal_id: 1,
                    end_representation: SnowRepresentation::ResolvedIceLiquid,
                    end_snow: mass(1.0),
                    current_drainage: mass(0.0),
                    snowfall_id: id("p"),
                    snowfall: mass(1.0),
                    history_receipts: vec![r.clone(), r]
                }
            )
            .is_err()
        );
    }

    #[test]
    fn right_endpoint_timing_mismatch_rejects_without_a_cover_candidate() {
        let pre = state(0.0, 0.0);
        let proposal = begin_cover_clock_with_timing(
            &pre,
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: mass(0.0),
                snowfall: mass(1.0),
                snowfall_id: id("endpoint"),
            },
            19,
            SnowfallTiming::RightEndpoint,
        )
        .expect("right endpoint proposal");
        let result = complete_cover_clock_with_timing(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 19,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(1.0),
                current_drainage: mass(0.0),
                snowfall_id: id("endpoint"),
                snowfall: mass(1.0),
                history_receipts: Vec::new(),
            },
            SnowfallTiming::StartOfClock,
        );
        assert!(matches!(result, Err(SnowCoverError::TransactionMismatch)));
        assert!(proposal.matches_live_state(&pre));
        assert_eq!(pre.next_clock().ordinal, 3);
    }

    #[test]
    fn rejects_overflow_before_cap_or_exhaustion_reset() {
        assert!(
            begin_cover_clock(
                &state(0.0, 0.0),
                SnowCoverStartObservation {
                    representation: SnowRepresentation::ResolvedIceLiquid,
                    snow: mass(f64::MAX),
                    snowfall: mass(f64::MAX),
                    snowfall_id: id("overflow"),
                },
                9,
            )
            .is_err()
        );
        let proposal = begin_cover_clock(
            &state(f64::MAX, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: mass(0.0),
                snowfall: mass(0.0),
                snowfall_id: id("p"),
            },
            10,
        )
        .expect("finite begin");
        assert!(
            complete_cover_clock(
                &proposal,
                SnowCoverMaterialObservation {
                    proposal_id: 10,
                    end_representation: SnowRepresentation::Absent,
                    end_snow: mass(0.0),
                    current_drainage: mass(0.0),
                    snowfall_id: id("p"),
                    snowfall: mass(0.0),
                    history_receipts: vec![SnowHistoryReceipt {
                        kind: SnowHistoryKind::Frost,
                        amount: mass(f64::MAX),
                        process_representation: SnowRepresentation::ResolvedIceLiquid,
                        identity: id("f")
                    }],
                }
            )
            .is_err()
        );
    }

    #[test]
    fn initialization_rejects_a_nonphysical_cover_clock() {
        let malformed_clock = SnowCoverClockIdentity {
            exact_end_seconds: 7_201,
            ..clock()
        };
        assert!(matches!(
            SnowCoverState::new(
                frac(0.5),
                mass(0.0),
                mass(0.0),
                SnowCoverSiteIdentity {
                    tile: 1,
                    provider: 2,
                    sigma_topo_m: 10.0
                },
                malformed_clock,
                SnowCoverSourceRegime::SelectedNonlakeNonurban,
            ),
            Err(SnowCoverError::InvalidDomain)
        ));
    }

    #[test]
    fn site_shape_and_source_history_vectors_match_the_independent_witness() {
        for (sigma, expected_n) in [(0.0, 20.0), (10.0, 20.0), (20.0, 10.0)] {
            assert_eq!(state(0.0, 0.0).shape_exponent(), 20.0);
            let configured = SnowCoverState::new(
                frac(0.5),
                mass(0.0),
                mass(0.0),
                SnowCoverSiteIdentity {
                    tile: 1,
                    provider: 2,
                    sigma_topo_m: sigma,
                },
                clock(),
                SnowCoverSourceRegime::SelectedNonlakeNonurban,
            )
            .expect("finite site");
            assert_eq!(configured.shape_exponent(), expected_n);
        }
        assert!(
            SnowCoverState::new(
                frac(0.5),
                mass(0.0),
                mass(0.0),
                SnowCoverSiteIdentity {
                    tile: 1,
                    provider: 2,
                    sigma_topo_m: f64::NAN
                },
                clock(),
                SnowCoverSourceRegime::SelectedNonlakeNonurban,
            )
            .is_err()
        );

        let drainage = begin_cover_clock(
            &state(3_000.0, 1.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(500.0),
                snowfall: mass(0.0),
                snowfall_id: id("drainage"),
            },
            11,
        )
        .expect("drainage branch");
        assert!((drainage.f_pre_flux().get() - 0.999_699_271_340_178_3).abs() < 1e-15);

        let max_history = begin_cover_clock(
            &state(8.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(12.0),
                snowfall: mass(0.0),
                snowfall_id: id("none"),
            },
            12,
        )
        .expect("no snowfall still updates source history");
        let candidate = complete_cover_clock(
            &max_history,
            SnowCoverMaterialObservation {
                proposal_id: 12,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(12.0),
                current_drainage: mass(0.0),
                snowfall_id: id("none"),
                snowfall: mass(0.0),
                history_receipts: vec![],
            },
        )
        .expect("completion");
        assert_eq!(candidate.state.history().get(), 12.0);
    }

    #[test]
    fn snowfall_branches_preserve_source_order_caps_and_tiny_p_behavior() {
        let existing = begin_cover_clock(
            &state(12.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(10.0),
                snowfall: mass(2.0),
                snowfall_id: id("existing"),
            },
            13,
        )
        .expect("existing snow");
        assert!((existing.f_pre_flux().get() - 0.598_687_660_112_452).abs() < 1e-15);

        let zero = begin_cover_clock(
            &state(0.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: mass(0.0),
                snowfall: mass(2.0),
                snowfall_id: id("zero"),
            },
            14,
        )
        .expect("zero start");
        assert!((zero.f_pre_flux().get() - 0.197_375_320_224_904).abs() < 1e-15);
        let capped = begin_cover_clock(
            &state(0.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: mass(0.0),
                snowfall: mass(1e-6),
                snowfall_id: id("cap"),
            },
            15,
        )
        .expect("source inverse cap");
        let capped_result = complete_cover_clock(
            &capped,
            SnowCoverMaterialObservation {
                proposal_id: 15,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(1e-6),
                current_drainage: mass(0.0),
                snowfall_id: id("cap"),
                snowfall: mass(1e-6),
                history_receipts: vec![],
            },
        )
        .expect("completion");
        assert_eq!(capped_result.state.history().get(), 100_000_000.000_001);

        let tiny_existing = begin_cover_clock(
            &state(12.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(10.0),
                snowfall: mass(1e-10),
                snowfall_id: id("tiny-existing"),
            },
            16,
        )
        .expect("finite tiny existing snowfall");
        let tiny_existing_result = complete_cover_clock(
            &tiny_existing,
            SnowCoverMaterialObservation {
                proposal_id: 16,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(10.0),
                current_drainage: mass(0.0),
                snowfall_id: id("tiny-existing"),
                snowfall: mass(1e-10),
                history_receipts: vec![],
            },
        )
        .expect("completion");
        assert!(tiny_existing_result.state.history().get() > 3_000.0);
    }

    #[test]
    fn completion_is_sealed_process_time_aware_and_restart_continuous() {
        let proposal = begin_cover_clock(
            &state(12.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(12.0),
                snowfall: mass(0.0),
                snowfall_id: id("snow"),
            },
            17,
        )
        .expect("begin");
        let completed = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 17,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(4.0),
                current_drainage: mass(0.5),
                snowfall_id: id("snow"),
                snowfall: mass(0.0),
                history_receipts: vec![
                    SnowHistoryReceipt {
                        kind: SnowHistoryKind::Frost,
                        amount: mass(1.2),
                        process_representation: SnowRepresentation::ResolvedIceLiquid,
                        identity: id("frost"),
                    },
                    SnowHistoryReceipt {
                        kind: SnowHistoryKind::CoveredRain,
                        amount: mass(0.8),
                        process_representation: SnowRepresentation::ResolvedIceLiquid,
                        identity: id("rain"),
                    },
                ],
            },
        )
        .expect("sealed resolved receipts");
        assert_eq!(completed.state.history().get(), 14.0);
        assert_eq!(completed.state.next_clock().ordinal, 4);
        assert_eq!(completed.state.next_clock().exact_start_seconds, 7_200);
        assert_eq!(completed.state.next_clock().exact_end_seconds, 9_000);

        let restarted = begin_cover_clock(
            &completed.state,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(4.0),
                snowfall: mass(0.0),
                snowfall_id: SnowReceiptIdentity {
                    clock: completed.state.next_clock().clone(),
                    receipt_id: "next".into(),
                },
            },
            18,
        )
        .expect("committed restart cursor advances exactly once");
        assert!(restarted.f_pre_flux().get() > completed.f_end.get());

        let unresolved = SnowHistoryReceipt {
            kind: SnowHistoryKind::Condensation,
            amount: mass(1.0),
            process_representation: SnowRepresentation::UnresolvedIce,
            identity: id("unresolved"),
        };
        assert!(
            complete_cover_clock(
                &proposal,
                SnowCoverMaterialObservation {
                    proposal_id: 17,
                    end_representation: SnowRepresentation::ResolvedIceLiquid,
                    end_snow: mass(4.0),
                    current_drainage: mass(0.0),
                    snowfall_id: id("snow"),
                    snowfall: mass(0.0),
                    history_receipts: vec![unresolved],
                },
            )
            .is_err()
        );
    }

    #[test]
    fn exhaustion_and_late_failures_leave_the_immutable_proposal_usable() {
        let proposal = begin_cover_clock(
            &state(5.0, 0.0),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(5.0),
                snowfall: mass(0.0),
                snowfall_id: id("snow"),
            },
            19,
        )
        .expect("begin");
        assert!(
            complete_cover_clock(
                &proposal,
                SnowCoverMaterialObservation {
                    proposal_id: 19,
                    end_representation: SnowRepresentation::Absent,
                    end_snow: mass(1.0),
                    current_drainage: mass(0.0),
                    snowfall_id: id("snow"),
                    snowfall: mass(0.0),
                    history_receipts: vec![],
                },
            )
            .is_err()
        );
        let exhausted = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 19,
                end_representation: SnowRepresentation::Absent,
                end_snow: mass(0.0),
                current_drainage: mass(0.0),
                snowfall_id: id("snow"),
                snowfall: mass(0.0),
                history_receipts: vec![],
            },
        )
        .expect("retry after a late owner failure");
        assert_eq!(exhausted.f_end.get(), 0.0);
        assert_eq!(exhausted.state.history().get(), 0.0);

        let liquid_bearing = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 19,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: mass(0.25),
                current_drainage: mass(0.0),
                snowfall_id: id("snow"),
                snowfall: mass(0.0),
                history_receipts: vec![],
            },
        )
        .expect("positive represented liquid-bearing snow is not exhausted");
        assert_eq!(liquid_bearing.f_end, proposal.f_pre_flux());
    }

    #[test]
    fn checkpoint_round_trip_preserves_committed_cover_custody_and_rejects_regime() {
        let state = state(0.25, 1.0);
        let dto = state.checkpoint_v1().expect("checkpoint");
        let restored = SnowCoverState::restore_checkpoint_v1(&dto).expect("restore");
        assert_eq!(restored, state);
        let mut invalid = dto.clone();
        invalid.regime = "unsupported".into();
        assert!(SnowCoverState::restore_checkpoint_v1(&invalid).is_err());
        let mut invalid_shape = dto;
        invalid_shape.shape_exponent = 1.0;
        assert!(SnowCoverState::restore_checkpoint_v1(&invalid_shape).is_err());
    }
}
