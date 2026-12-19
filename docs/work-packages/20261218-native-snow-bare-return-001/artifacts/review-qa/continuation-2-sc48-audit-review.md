# QA review — SC48 actual-audit readiness

Scope/identity: independent QA review of canonical `SC-NATIVEGROUND-001` revision 48 and the new prospective actual-wire wrapper `production-comparison/run_sc48_v1.py` with its SC48 modules and readiness records. This is readiness review only; it neither reads nor changes production Rust, runs Cargo, executes R6, nor qualifies the package. SC47-v3 closure and the accepted V5 reconstruction are reused only where unchanged.

## Findings

### Required evidence pending — actual R6 is not yet an acceptance result

`production-comparison/SC48-READY-v1.md`, `sc48-ready-v1.json`, and the fresh replay all explicitly retain `actual_R6: NOT RUN` and `actual_wire_poisons: NOT RUN`. The planned 45 actual-wire cases (17 inherited plus 28 SC48) are correctly baseline-gated in [run_sc48_v1.py](../continuation-2/production-comparison/run_sc48_v1.py):19-23 and run only through the same full raw/audit/two-arm validator at lines 45-59. Therefore no actual R6 comparison, poison-rejection, production admission, or package-acceptance claim is supported until that command completes against a newly frozen R6 directory.

This is not a readiness implementation defect and does not block starting the stated R6 audit; it remains a hard completion gate.

### No static readiness blocker found

**Static:** Revision 48’s required signed receiver identity and scale rule are implemented without a tolerance or residual change. [aliases_sc48_v1.py](../continuation-2/production-comparison/aliases_sc48_v1.py):31-37 verifies `total = snow + litter` at `1e-6 + 1e-8 * sum(abs(total), abs(snow), abs(litter))`, maps `ledger.sensible_j_m2` exactly to negative litter sensible, preserves no snow-to-litter alias, and rejects a nonzero common contact. [audit_sc48_v1.py](../continuation-2/production-comparison/audit_sc48_v1.py):92-95 retains the total exactly once in the joint residual while substituting the two absolute receiver operands only in the scale terms; its leaf, owner, system, hour/day and two-day folds carry those supplied scale terms. This matches revision 48, including the prohibition on netting or double-counting scale contributions.

**Static:** The literal common-receipt table is complete and fail-closed: 12 direct aliases, five required-zero fields, two vapor-energy aggregates and two top-face aliases are closed by exact key-set and exact-value checks. The added poison generator exercises all 19 ledger entries, both faces, required contact, each missing/nonfinite receiver, aggregate conflict, and an equal-opposition/stale-scale case; together this is 28 additions and 45 planned actual cases. It changes the relevant common, whole-clock, hourly and available root/diagnostic descendants so an alias-only validator cannot pass a coordinated mutation.

**Static:** `run_sc48_v1.py` freezes before reading measurement data: the wrapper, all imported/dynamic-import modules, both inherited protocols, the new protocol, both immutable V5 arms, raw/event/input/authority inputs, actual day files, and canonical contract are all hashed at [run_sc48_v1.py](../continuation-2/production-comparison/run_sc48_v1.py):16-18. No production Rust source, current production binary, cache, or result seed appears in the dependency graph. Direct hash recomputation matched all 11 declared source hashes in `sc48-ready-v1.json`.

**Ran:** Fresh reviewer replay of `check_sc48_algebra_v1.py` wrote `review-qa/sc48-algebra-replay-qa/` and passed: syntax passed; all 19 synthetic alias changes rejected; both netted and double-counted opposing-component scale assertions rejected; and the result remains explicitly development-only with actual R6/poisons `NOT RUN`. I also syntax-parsed all named SC48 runner/dependency modules and recomputed the readiness source hashes (11/11 match). No trajectory or actual-wire job was run.

## Non-blocking debt / follow-up

- The wrapper docstring still calls itself an “SC47 baseline” despite importing SC48 validators. Rename it to SC48 in a later mechanical cleanup; it does not affect the frozen dependency identity or behavior.
- The individual `audit_sc48_v1.py` and `compare_sc48_v1.py` CLIs have narrower standalone manifests than the authoritative wrapper. Keep `run_sc48_v1.py` as the required invocation; if standalone use is intended, give those CLIs equivalent SC48 source/protocol custody in a later version.

## Bounded QA verdict

QA PASS for prospective SC48 audit readiness. The frozen wrapper has complete static custody, preserves the Revision 48 signed-component accounting and unchanged numerical bounds, and has a credible same-validator mutation plan. This is not final acceptance: actual R6 baseline, both independent-arm comparisons, and all 45 actual-wire poison outcomes are required next evidence.
