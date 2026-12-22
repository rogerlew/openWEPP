# Wave-1 edge implementation checks

Source base: `e0a32fb5d591f5684fac7cde25ff24ffc9a46073`.

All commands used `OPENWEPP_TASK_ID=nwh-edge08`, `TMPDIR=/home/roger/owe8`,
`CARGO_TARGET_DIR=/tmp/nwh-target-20261221`, and `tools/dev/develop`.

- `cargo check -p openwepp-runner -p openwepp-hillslope-orchestrator -p openwepp-watershed-output` — PASS.
- `cargo nextest run -p openwepp-runner native_wave1_initial_rill_width_uses_selected_ic_normalization native_wave1_only_lower_flux_closure_is_refusable simple_boundaries_are_characterized --status-level pass` — PASS (3 tests); raw final focused log: `runner-final-after-classifier.log`.
- `cargo nextest run -p openwepp-watershed-output native_loss_writer_reduces_same_calendar_two_days_to_public_annual_and_average_rows native_loss_reducer_uses_declared_years_not_observed_days_and_rejects_duplicates --status-level pass` — PASS (2 tests); raw final log: `loss-final-after-classifier.log`.
- `cargo nextest run -p openwepp-runner native_wave1_only_lower_flux_closure_is_refusable frozen_native_hbp_terminal_capsule_recovers_missing_final_targets_without_solver_replay --status-level pass` — PASS (2 tests; real two-day native workflow 155.221 s); raw final log: `runner-final-current-source.log`.
- `cargo fmt --check` initially reported formatting-only diffs, corrected with `cargo fmt`; subsequent focused commands and `git diff --check` pass.

`source-before.sha256` preserves pre-edit identity. `source-after-current-source.sha256`
preserves the post-check source identity. Earlier raw runs are retained because they
precede the final classifier binding correction and are not final evidence.
