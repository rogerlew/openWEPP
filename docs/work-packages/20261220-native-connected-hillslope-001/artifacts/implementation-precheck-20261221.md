# Connected-native implementation prechecks — 2026-12-21 UTC

Source identity: detached `bb88f816e0547616330b2ec268adba570b897d88` before
implementation edits.  All commands used
`TMPDIR=/workdir/.cache/openwepp/connected-20261220-scratch` and
`CARGO_TARGET_DIR=/workdir/.cache/openwepp/connected-20261220-implementation`.
The `tools/dev/develop` wrapper nevertheless printed a nonfatal `/tmp` scratch
mkdir/chmod ENOSPC warning before entering the Nix shell; compilation proceeded
in the explicit target directory.

## Contract-derived red proof (Ran: FAIL as intended)

Command:

```text
TMPDIR=/workdir/.cache/openwepp/connected-20261220-scratch tools/dev/develop env TMPDIR=/workdir/.cache/openwepp/connected-20261220-scratch CARGO_TARGET_DIR=/workdir/.cache/openwepp/connected-20261220-implementation tools/dev/heavy cargo test -p openwepp-runner supplied_native::tests::v4_admits_only_the_closed_ordered_two_ofe_topology --no-run
```

First relevant failure after dependency compilation:

```text
error[E0432]: unresolved imports `super::decode_v4`, `super::validate_v4_header`
 --> crates/openwepp-runner/src/hillslope/supplied_native.rs:2941:76
```

This was the frozen pre-production proof that the ordinary supplied-native
reader had no V4 decoder/topology admission API.

## Current focused checks (Ran)

After the V4 DTO/header and indexed candidate seam were added:

```text
cargo check -p openwepp-hillslope-orchestrator -p openwepp-runner
PASS, exit 0, 18.23 s

cargo test -p openwepp-runner v4_admits_only_the_closed_ordered_two_ofe_topology --lib
PASS, 1 passed, 0 failed, 381 filtered, 0.01 s

cargo test -p openwepp-runner indexed_vegetated_candidate_rejects_foreign_lane_before_packet_mutation --lib
PASS, 1 passed, 0 failed, 381 filtered, 0.03 s
```

The `cargo check` emitted six known dead-code warnings for the not-yet-runfile-
wired V4 DTO and decoder.  This is not an accepted lint disposition; full V4
execution/publication/restart wiring remains required.
