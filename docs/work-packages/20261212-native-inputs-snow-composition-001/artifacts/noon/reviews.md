# Independent reviews of the May noon prefix

## /root/noonqa initial response

Static QA: no blocking implementation finding identified.

Evidence reviewed: focused tests and real CLI/worker trial pass; selector/input guards and no-replay hour-six composition appear coherent.

Pending before QA disposition: terminal gate logs, full correctness, final inventories/source identity, package results, and final-diff recheck.

## /root/noonreview balance recheck

Rechecked pinned `artifacts/noon/source.sha256` (all hashes PASS), including new `validate_occupied_hour` and `validate_prefix`. No blocking concern: occupied-hour reconstruction correctly treats snow contact/faces as internal, subtracts optional hour-six deposit once, uses gross F/L for mass, and closes each soil layer/whole hour; prefix reconstruction starts from arrival initial ground, subtracts both dry deposit H/M and all bare/snow/litter external heat, uses directional vapor in-out, adds final ground deltas, and enforces 1e-9 kg/m2 / 1e-6 J/m2. This closes the earlier runtime whole-prefix evidence gap. Independent oracle/audit still PASS on pinned output (max 2.29e-16 kg, 1.08e-8 J, 5.8e-15 d; 12 corruptions rejected). Only terminal validation/package-record evidence remains pending, not a code finding.

## /root/noonreview final response

No blocking findings.

Static: `/root/noonreview` reviewed the `da69fbba8` diff pinned by `artifacts/noon/source.sha256`, including SC-NATIVEGROUND-001 rev32, solver integration, donor reversal, gross frost/sublimation, age, cover history, `validate_occupied_hour`, `validate_prefix`, Direct hydraulic custody, and runner serialization. Source and input inventories verified. No material duplicated Rust physics logic found.

Ran: independent oracle and JSON audit passed. Maximum differences were `2.29e-16 kg m⁻²`, `1.08e-8 J m⁻²`, and `5.8e-15 days`; twelve-hour residuals were `1.09e-18 kg m⁻²` and `1.61e-8 J m⁻²`. All 12 mutations were rejected.

Inspected evidence: 31 gates passed, including focused 18/18, A1 1161/1161, CLI/worker, prior-byte continuity, anti-evasion, thermal, Stage 0, assurance generation, checkpoint, inventory comparison, and late retry.

Residual risk: exact-inventory full-workspace frozen regression remains pending executor completion; QA owns that evidence check. No same-reviewer fix recheck was required.

Verdict: correctness/science review PASS with no blocker, conditional only on the required full regression completing successfully.

## /root/noonqa final response

Static/Ran — `/root/noonqa`, independent QA/evidence review of staged `da69fbba8` diff.

Findings: none.

Non-blocking follow-up: continue the explicitly scoped May daylight/hour-13 work separately; this noon result remains default-off and does not qualify snow restart, C3, daily completion, or nonzero snow-covered hydraulics.

QA PASS. `validate_occupied_hour` and `validate_prefix` now provide readable, cohesive per-hour and whole-prefix reconstruction guards. Selector/input custody, prior-byte preservation, runner publication/rollback, and evidence provenance are consistent. Reviewed terminal evidence: 31 gates passed; fmt and `clippy -D warnings` passed; A1 passed 1161 tests; full workspace passed 2822 tests (39 existing skips); frozen source/input inventories and Git index verified before/after.
