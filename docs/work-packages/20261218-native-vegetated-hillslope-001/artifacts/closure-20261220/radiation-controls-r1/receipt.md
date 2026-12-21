# Radiation controls r1 receipt

Source frozen at `823d7442ced6ee59328038b9a86593a600109a6f` with uncommitted
scoped changes only in:

- `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs`
  `69e11c1664e42c01a473d6605cd0ae8900c85732e02dcb5b8050df504d39485f`
- `crates/openwepp-runner/src/hillslope/supplied_native_publication.rs`
  `d6861f4457320994f9de0c1e6e5f1157371685c0873af46551660e327dd6707c`

All commands ran from `/workdir/openWEPP-ecohydrology-reset` with outer
`TMPDIR=/workdir/tmp-c1` and inner `TMPDIR=/workdir/tmp-c1`,
`CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery`,
through `tools/dev/develop env ... tools/dev/heavy`.

| Command tail | Exit | Result |
| --- | --- | --- |
| `cargo nextest run -p openwepp-runner r3_v3_final_manifest_faults_preserve_days_and_install_once_on_retry --success-output immediate` | 0 | 1 passed, 65.11 s; V2 day-one and day-two mutation/no-write controls. |
| `cargo nextest run -p openwepp-runner supplied_v3_ordinary_final_retry_rejects_downgrade_and_replacement_without_entries --success-output immediate` | 0 | 1 passed, 61.62 s; full-map V3 downgrade/replacement no-write controls. |
| `cargo nextest run -p openwepp-runner v5_json_bits_eq_distinguishes_positive_and_negative_zero --success-output immediate` | 0 | 1 passed. |
| `cargo nextest run -p openwepp-runner supplied_v3_ordinary_final_process_loss_recovers_in_fresh_plain_process --success-output immediate` | 0 | 1 passed; abort entries 48/0/48, retry entries 0/0/0. |
| `cargo fmt --check` | 0 | pass after formatting. |
| `cargo clippy -p openwepp-runner -p openwepp-hillslope-orchestrator -p openwepp-hillslope-output --all-targets -- -D warnings` | 0 | pass, 5.77 s. |

`git diff --check --` for the two scoped files passed. The focused log retains
the first construction failures (compile scope, V2 shape, and semantic-detail
assertions) before the final controls; they are not acceptance failures.
