# Historical regression-case inventory

Status: compact source/evidence preservation. These are **not active tests,
expected truth, replay commands, or authority**. They are intentionally kept
outside `crates/` and `tests/`; a future authorized package may inspect them,
then choose current contracts, inputs, and independent acceptance.

All copied bytes came from archived `main` commit
`dfd0926b53a5479cbd4a4def42b41d53f3b14b5a` and are hash-bound below.

| Concern | Preserved local item | Archived source | Bytes / SHA-256 | Historical use and evidence limit |
| --- | --- | --- | --- | --- |
| Restart phase transition | `historical-source/snow_stage3_v11_restart_tests.rs` | `crates/openwepp-hillslope-orchestrator/src/snow_stage3_v11_restart_tests.rs` | 3,113 / `9a8b443bd38bdf9fecaff6a77d0dc521e42026d19a53e995dd6a0c4c8c3f85b0` | Shows old adaptive-grid count/cursor and terminal-receiver posture poison coverage. It does not preserve a runnable harness or validate the reset state model. |
| Conservation rollback | `historical-source/land_surface_energy_v3_rollback.rs` | `crates/openwepp-hillslope-orchestrator/src/land_surface_energy_shadow/v3_rollback.rs` | 2,781 / `c75a59f0f89eafa06bf13e21249e37577d730c987ecafa54ad7128dbb4cc6081` | Shows an old snapshot/byte-equality rollback approach. It is architecture evidence, not the selected reset representation. |
| Phase-transition input | `historical-fixtures/snow_stage3_v11_owner_seed_two_day.json` | `crates/openwepp-runner/tests/fixtures/snow_stage3_v11_owner_seed_two_day.json` | 35,619 / `e1d9d6164d4fe47a31e29266de12ca3908e3ecd8972efb0b45d1bbf56b890a4b` | Small structured two-day seed retained for field discovery only. It must not be admitted as a trajectory, fixture, or expected output without new authority. |
| Rollback | `historical-evidence/vegetation-real-hydrology-rollback-evidence.md` | `docs/work-packages/20260814-vegetation-real-hydrology-arbitration-shadow-001/artifacts/rollback-evidence.md` | 1,348 / `8e538883ffc6f1cd2928ab4abf42d1f6f2dd60855e16d65b78e906a9690e24f5` | Records historical focused Child-2 PASS but explicitly says the exhaustive Child-4 matrix was pending. |
| Restart / receiving owner | `historical-evidence/c3-woody-v11-restart-and-rollback-evidence.md` | `docs/work-packages/20260820-c3-woody-v11-segmented-support-001/artifacts/restart-and-rollback-evidence.md` | 1,709 / `a4916ceb8560f76d7eff1fede09ee77e2c8cc4429ea94db849b88aefb89184c9` | Records an old V2/V3 checkpoint continuation and poison set. It remains gated historical evidence, not a wire format or result oracle. |

The inventory deliberately excludes historical executables, target caches,
bulk binary outputs, and generated logs. The complete historical performance
budget is retained separately because its full protocol and terminal HOLD
context cannot be safely compressed.
