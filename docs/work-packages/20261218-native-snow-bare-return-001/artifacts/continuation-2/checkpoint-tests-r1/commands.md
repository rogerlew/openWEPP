# SC49 authentic checkpoint test evidence

Working directory: `/workdir/openWEPP-ecohydrology-reset`  
Toolchain wrapper: `OPENWEPP_TASK_ID=bare-return-build-r2 tools/dev/develop tools/dev/heavy`

- `cargo nextest run -p openwepp-runner authentic_r8_v4 --no-fail-fast`
  — exit 0; 4 passed. Log: `focused-authentic-r8.log`.
- `cargo fmt --check` — exit 0. Log: `fmt-final.log`.
- `cargo clippy --all-targets -- -D warnings` — exit 0; affected
  orchestrator, output, and runner crates checked. Log: `clippy-first.log`.

The initial terminal-witness experiment is retained as
`terminal-final-precedence-first.log`; it recorded the canonical-wrapper
binding guard reached by a noncanonical reconstructed consumer payload. The
passing rerun uses an in-place consumer-byte poison and therefore reaches the
intended `supplied_native_v2.checkpoint.v4_terminal` guard.

## Phase B rerun

- `cargo nextest run -p openwepp-runner authentic_r8_v4 --no-fail-fast`
  — exit 0; 10 passed. Log: `focused-phase-b-final.log`.
- `cargo fmt --check` — exit 0. Log: `fmt-phase-b-final.log`.
- `cargo clippy --all-targets -- -D warnings` — exit 0; affected
  orchestrator/output/runner build graph checked. Log: `clippy-phase-b-final.log`.

The Phase B inventory adds canonical V1 downgrade, unknown-version and missing
V2-field dispatch, duplicate ID/nonzero historical snow metadata rejection,
terminal cover and snow custody, present-snow final-only precedence, staged and
committed recovery, an actual subprocess-abort recovery at the checkpoint
boundary, and successor-chain late-final-publication retry. `process-loss-first.log`
records the corrected recovery target (the child had already minted B, so the
fresh process must resume B rather than attempt to mint B again from A);
`process-loss-rerun.log` is the passing actual abort/recovery evidence.

## Closed version-dispatch correction

`00_core_frames.rs` now selects only the declared schema and wrapper versions
1/2 before full DTO parsing; unsupported versions have the stable typed field
`supplied_native_v2.checkpoint.version`.  The final focused evidence is
`focused-phase-b-dispatch-final.log` (10 tests:9 substantive parents plus the env-gated abort child), supplemented by
`missing-params-rerun.log` (actual V4 reader parameter boundary) and
`existing-dispatch-rerun.log` (the existing canonical schema poison updated to
the new `checkpoint.schema` precedence). Formatter and strict all-target lint
passed in `fmt-dispatch-final.log` and `clippy-dispatch-final.log`.

## Final current source rerun

- `cargo nextest run -p openwepp-runner authentic_r8_v4 --no-fail-fast`
  — exit 0; 10 tests (9 substantive parents plus the env-gated abort child)
  passed. `focused-final-r3.log`.
- `cargo nextest run -p openwepp-runner actual_r8_v4_sink_ --no-fail-fast`
  — exit 0; 2 actual-reader tests passed: missing fresh parameters and absent
  `retire_joint`. `reader-final-r3.log`.
- Existing version/schema precedence regression — exit 0; 1 passed.
  `existing-final-r3.log`.
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` — exit
  0. `fmt-final-r3.log`, `clippy-final-r3.log`.

Checkpoint-source hashes captured by root at writer handoff are in `handoff-identities-r3.json`; final full regression remains required.
