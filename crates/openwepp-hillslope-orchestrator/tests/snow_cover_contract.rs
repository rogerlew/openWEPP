use openwepp_hillslope_orchestrator::snow_cover::{
    SnowCoverClockIdentity, SnowCoverError, SnowCoverMaterialObservation, SnowCoverSiteIdentity,
    SnowCoverSourceRegime, SnowCoverStartObservation, SnowCoverState, SnowFraction,
    SnowHistoryKind, SnowHistoryReceipt, SnowMassKgM2, SnowReceiptIdentity, SnowRepresentation,
    begin_cover_clock, complete_cover_clock,
};

fn mass(value: f64) -> SnowMassKgM2 {
    SnowMassKgM2::new(value).expect("test mass")
}
fn clock() -> SnowCoverClockIdentity {
    SnowCoverClockIdentity {
        tile: 4,
        provider: 9,
        ordinal: 2,
        exact_start_seconds: 3_600,
        exact_end_seconds: 5_400,
    }
}
fn receipt(name: &str) -> SnowReceiptIdentity {
    SnowReceiptIdentity {
        clock: clock(),
        receipt_id: name.into(),
    }
}
fn state() -> SnowCoverState {
    SnowCoverState::new(
        SnowFraction::new(0.4).expect("fraction"),
        mass(6.0),
        mass(0.0),
        SnowCoverSiteIdentity {
            tile: 4,
            provider: 9,
            sigma_topo_m: 25.0,
        },
        clock(),
        SnowCoverSourceRegime::SelectedNonlakeNonurban,
    )
    .expect("state")
}

#[test]
fn public_api_preserves_site_provenance_and_restart_cursor() {
    let proposal = begin_cover_clock(
        &state(),
        SnowCoverStartObservation {
            representation: SnowRepresentation::ResolvedIceLiquid,
            snow: mass(6.0),
            snowfall: mass(0.0),
            snowfall_id: receipt("snow"),
        },
        99,
    )
    .expect("begin");
    let candidate = complete_cover_clock(
        &proposal,
        SnowCoverMaterialObservation {
            proposal_id: 99,
            end_representation: SnowRepresentation::ResolvedIceLiquid,
            end_snow: mass(6.0),
            current_drainage: mass(0.0),
            snowfall_id: receipt("snow"),
            snowfall: mass(0.0),
            history_receipts: vec![],
        },
    )
    .expect("complete");
    assert_eq!(
        candidate.state.site(),
        SnowCoverSiteIdentity {
            tile: 4,
            provider: 9,
            sigma_topo_m: 25.0
        }
    );
    assert_eq!(candidate.state.next_clock().exact_start_seconds, 5_400);
    assert_eq!(candidate.state.next_clock().exact_end_seconds, 7_200);
}

#[test]
fn public_api_separates_domain_from_sealed_receipt_failure() {
    let bad_receipt = SnowReceiptIdentity {
        clock: SnowCoverClockIdentity {
            provider: 10,
            ..clock()
        },
        receipt_id: "snow".into(),
    };
    assert_eq!(
        begin_cover_clock(
            &state(),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(6.0),
                snowfall: mass(0.0),
                snowfall_id: bad_receipt,
            },
            100
        )
        .unwrap_err(),
        SnowCoverError::TransactionMismatch
    );
    let proposal = begin_cover_clock(
        &state(),
        SnowCoverStartObservation {
            representation: SnowRepresentation::ResolvedIceLiquid,
            snow: mass(6.0),
            snowfall: mass(0.0),
            snowfall_id: receipt("snow"),
        },
        101,
    )
    .expect("begin");
    assert_eq!(
        complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 101,
                end_representation: SnowRepresentation::Absent,
                end_snow: mass(1.0),
                current_drainage: mass(0.0),
                snowfall_id: receipt("snow"),
                snowfall: mass(0.0),
                history_receipts: vec![],
            }
        )
        .unwrap_err(),
        SnowCoverError::InvalidDomain
    );
}

#[test]
fn public_api_has_typed_errors_and_deterministic_retry() {
    let unsupported = SnowCoverState::new(
        SnowFraction::new(0.4).expect("fraction"),
        mass(6.0),
        mass(0.0),
        SnowCoverSiteIdentity {
            tile: 4,
            provider: 9,
            sigma_topo_m: 25.0,
        },
        clock(),
        SnowCoverSourceRegime::Unsupported,
    )
    .expect("state");
    assert_eq!(
        begin_cover_clock(
            &unsupported,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(6.0),
                snowfall: mass(0.0),
                snowfall_id: receipt("snow"),
            },
            102
        )
        .unwrap_err(),
        SnowCoverError::UnsupportedScope
    );
    assert_eq!(
        begin_cover_clock(
            &state(),
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(f64::MAX),
                snowfall: mass(f64::MAX),
                snowfall_id: receipt("overflow"),
            },
            103
        )
        .unwrap_err(),
        SnowCoverError::Arithmetic
    );
    assert!(
        begin_cover_clock(
            &state(),
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: mass(0.0),
                snowfall: mass(f64::MAX),
                snowfall_id: receipt("large"),
            },
            104
        )
        .is_ok()
    );
    let proposal = begin_cover_clock(
        &state(),
        SnowCoverStartObservation {
            representation: SnowRepresentation::UnresolvedIce,
            snow: mass(6.0),
            snowfall: mass(0.0),
            snowfall_id: receipt("snow"),
        },
        105,
    )
    .expect("begin");
    let observation = SnowCoverMaterialObservation {
        proposal_id: 105,
        end_representation: SnowRepresentation::ResolvedIceLiquid,
        end_snow: mass(6.0),
        current_drainage: mass(0.0),
        snowfall_id: receipt("snow"),
        snowfall: mass(0.0),
        history_receipts: vec![SnowHistoryReceipt {
            kind: SnowHistoryKind::Frost,
            amount: mass(1.0),
            process_representation: SnowRepresentation::ResolvedIceLiquid,
            identity: receipt("frost"),
        }],
    };
    let first = complete_cover_clock(&proposal, observation.clone()).expect("first");
    let retry = complete_cover_clock(&proposal, observation).expect("retry");
    assert_eq!(first.f_end, retry.f_end);
    assert_eq!(first.state.history(), retry.state.history());
    assert_eq!(
        begin_cover_clock(
            &first.state,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: mass(6.0),
                snowfall: mass(0.0),
                snowfall_id: receipt("stale"),
            },
            106
        )
        .unwrap_err(),
        SnowCoverError::TransactionMismatch
    );
}

#[test]
fn public_api_rejects_site_identity_that_does_not_match_its_clock() {
    let mismatched_site = SnowCoverSiteIdentity {
        tile: 5,
        provider: 9,
        sigma_topo_m: 25.0,
    };
    assert!(matches!(
        SnowCoverState::new(
            SnowFraction::new(0.4).expect("fraction"),
            mass(6.0),
            mass(0.0),
            mismatched_site,
            clock(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        ),
        Err(SnowCoverError::InvalidDomain)
    ));
}
