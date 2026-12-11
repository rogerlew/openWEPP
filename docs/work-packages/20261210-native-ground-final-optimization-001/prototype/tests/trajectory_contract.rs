//! EXP-005 controller obligations. This test is intentionally introduced
//! before the adaptive driver exists, so its first run is expected-red.

use native_ground_radau_support::{evaluate_trajectory, TrajectoryError, TrajectoryInput};

#[test]
fn lineage_is_prevalidated_before_any_support_attempt() {
    let controls: serde_json::Value = serde_json::from_str(include_str!(
        "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
    ))
    .unwrap();
    let row = &controls["cases"].as_array().unwrap()[0];
    let forcing: native_ground_radau_support::ForcingInput =
        serde_json::from_value(row["forcing"].clone()).unwrap();
    let mut malformed_later = forcing.clone();
    malformed_later.start_s += malformed_later.duration_s;
    malformed_later.interval_id += 1;
    malformed_later.provider_id.clear();
    let input = TrajectoryInput {
        case_id: "lineage_prevalidation".into(),
        geometry: serde_json::from_value(row["geometry"].clone()).unwrap(),
        z0: serde_json::from_value(row["z0"].clone()).unwrap(),
        forcing: vec![forcing, malformed_later],
        trace: false,
    };
    assert!(matches!(
        evaluate_trajectory(&input),
        Err(TrajectoryError::InvalidInput {
            field: "forcing_lineage_or_chronology"
        })
    ));
}

#[test]
fn unrepresentable_forcing_advance_is_rejected_before_any_support_attempt() {
    let controls: serde_json::Value = serde_json::from_str(include_str!(
        "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
    ))
    .unwrap();
    let row = &controls["cases"].as_array().unwrap()[0];
    let mut first: native_ground_radau_support::ForcingInput =
        serde_json::from_value(row["forcing"].clone()).unwrap();
    first.duration_s = 9_007_199_254_740_992.;
    let mut stuck = first.clone();
    stuck.start_s = first.duration_s;
    stuck.duration_s = 1.;
    stuck.interval_id += 1;
    let input = TrajectoryInput {
        case_id: "unrepresentable_forcing_advance".into(),
        geometry: serde_json::from_value(row["geometry"].clone()).unwrap(),
        z0: serde_json::from_value(row["z0"].clone()).unwrap(),
        forcing: vec![first, stuck],
        trace: false,
    };
    assert!(matches!(
        evaluate_trajectory(&input),
        Err(TrajectoryError::InvalidInput {
            field: "forcing_lineage_or_chronology"
        })
    ));
}

#[test]
#[ignore = "reserved seven-day trajectory evaluation"]
fn trajectory_api_owns_fine_only_commit_and_all_controller_fields() {
    let input: TrajectoryInput =
        serde_json::from_str(include_str!("../../inputs/dry_warm-trajectory.json")).unwrap();
    let output = evaluate_trajectory(&input).unwrap();
    assert_eq!(output.completed_days, 7);
    assert!(output.work.accepted_macro_supports + output.work.rejected_macro_supports > 0);
    assert!(output
        .daily
        .iter()
        .all(|day| day.controller_indications.len() == 30));
    assert_eq!(output.hourly.len(), 168);
    assert!(output.accepted_supports.is_none());
}

#[test]
fn phase_crossing_is_freshly_replayed_and_committed_once() {
    let controls: serde_json::Value = serde_json::from_str(include_str!(
        "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
    ))
    .unwrap();
    let row = controls["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["case_id"] == "litter_phase_crossing")
        .unwrap();
    let input = TrajectoryInput {
        case_id: "fixed13_litter_phase_crossing".into(),
        geometry: serde_json::from_value(row["geometry"].clone()).unwrap(),
        z0: serde_json::from_value(row["z0"].clone()).unwrap(),
        forcing: vec![serde_json::from_value(row["forcing"].clone()).unwrap()],
        trace: true,
    };
    let output = evaluate_trajectory(&input).expect("phase bridge must complete");
    assert!(
        output.work.event_brackets > 0,
        "event localization is observable"
    );
    let replay = output
        .accepted_supports
        .as_ref()
        .unwrap()
        .iter()
        .find_map(|support| support.event_replay.as_ref())
        .expect("event replay witness is retained");
    assert!(!replay.selected_members.is_empty());
    for member in &replay.selected_members {
        assert!(member.ordinal >= 1);
        assert!(member.lo_s <= member.hi_s);
        assert!(member.lo_s >= replay.start_s);
        assert!(member.hi_s <= replay.selected_from_end_s);
    }
    assert!(!output.rollback);
}
