# QA review — frozen SC47/48 implementation and test surface

Scope/identity: independent secondary QA review of source-freeze-2, the preserved new `native_energy_v4` modules, and the completed frozen R6 SC48 audit. This covers regression/test adequacy, public API/custody ergonomics, reader/writer/Direct failure posture, and V1--V3 preservation. I did not run Cargo or modify source/package/staged files.

## Findings

### Required evidence pending — full regressions and V4 checkpoint/fault qualification

Focused frozen evidence and R6 are now positive, but they do not replace the outstanding physical cases, full regression batch, or V4 checkpoint/fault behavior. Those remain package completion gates. This review makes no CLI/restart or final-acceptance claim while their results are pending.

### No implementation/test-quality blocker found in the frozen SC47/48 cut

**Static:** The reader’s version dispatch keeps V1--V3 byte-only and requires the admitted parameter context only for V4. V4 validates non-common cold clocks before selecting common records, then recomputes raw owner accounting and rejects any advertised-accounting mismatch. Public `EnergyAccountingV4` therefore cannot override reader admission.

**Static:** Direct precommit uses the private typed adapter and shared fallible raw arithmetic. The writer demands exact parity with Direct’s retained accounting before serializing. Full common-receipt aliases, faces, contact, soil arrays, sensible components, and absent transfer-side grammar are fail-closed; the reducer API itself cannot mutate Direct state.

**Ran (inspected evidence):** source-freeze-2’s nine tracked hashes match the live frozen files. The frozen focused selection records 48/48 passed; strict three-crate `--all-targets -D warnings` and fmt passed. Retained RED/setup failures are recorded in `sc48-exits.json`, with later frozen correction evidence rather than erased history.

**Ran (fresh QA verification):** `production-comparison/r6-sc48-v1/summary.json` is PASS: 96 clocks, two independent arms, 45/45 actual-wire poisons rejected. Both arms report 21,521 coordinates, zero numerical failures, zero missing values and zero schema failures. I recomputed all 10 source plus nine input hashes in its premeasurement manifest; all 19 match the current immutable inputs. The R6 candidate capture’s source-freeze gate exited 0. This establishes the completed SC48 actual audit, not pending restart/CLI or broader regression evidence.

## Non-blocking debt / follow-up

- `native_energy_v4` deliberately has a raw `serde_json::Value` public entry point and a minimal public error type. If used outside reader/evidence boundaries, give it a typed input API and `Display`/`Error` implementation in a separately scoped API change.
- Retain focused tests as edit-loop evidence only; report the full regression and V4 checkpoint/restart/fault results independently.

## Bounded QA verdict

QA PASS for the frozen SC47/48 implementation and completed R6 SC48 audit. V1--V3 dispatch remains isolated from V4, custody is fail-closed, and the actual two-arm/45-poison audit is positive. Overall package acceptance remains HOLD on the named uncompleted physical, full-regression, V4 checkpoint/fault, and CLI/restart evidence.
