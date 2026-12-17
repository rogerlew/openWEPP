# Native B RK4 temporal-support diagnostic — primary correctness review R3

**Static:** reviewed the frozen diagnostic harness and postprocessor. **Supplied evidence:** inspected `native-b-rk4-postprocess-repair-r2.log`; I did not rerun Cargo, the ignored diagnostic, or any trajectory.

Reviewed hashes:

- `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`: `f1fe08b4c115eb495bdc90af8f1c5b5ef7686fde731d110c6f26efdec7290496`
- `native_b_rk4_temporal_postprocess.py`: `18d57833d68c9af008c081cce9fd78ac1b2d404c8011d56ba0b640271a85ed9d`
- `native_b_rk4_temporal_postprocess_test.py`: `16e2d19f332e4605542eec1b10738358dfccb4934ab66ffe425655dfa673f6d4`
- supplied evidence log: `0a24f26b4a13c9e381aa08a3bf291b12a5c3f0ec5593bf8cf45f4ebf2b41a43d`

## Findings

### HIGH — cumulative mass arithmetic is internally inconsistent and the reference quantity is mislabeled

`native_b_rk4_temporal_postprocess.py:153-156` builds per-clock changes with `math.fsum` and publishes their `math.fsum`, but evaluates the required cumulative residual with built-in `sum(changes)`. The pass/fail predicate therefore does not test the scalar that the report publishes and can diverge at binary64 roundoff. Compute the ordered/compensated total once and use that same value in both the residual and report.

The field named `reference_final_minus_initial_kg_m2` does not contain a reference final-minus-initial change. Its expression is `(producer final - reference final) - (producer initial - reference initial)`, i.e. a producer-minus-reference **change delta**. The diagnostic needs both quantities stated without ambiguity: each reference's own `ref[15].mass - ref[9].mass`, and the producer cumulative change minus that reference cumulative change. Otherwise the result can be interpreted as reference mass conservation when it is not.

### HIGH — inverse-history applicability checks only the producer cap branch

`native_b_rk4_temporal_postprocess.py:137-140` reconstructs producer and reference denominators, but declares the inverse comparison applicable solely from the producer pre-cap quotient. The same inverse relation is invalid when the corresponding reference arm reaches the canonical history cap. Evaluate the canonical pre-cap quotient for both producer and each reference, using their respective pre-mass and denominator with the same positive endpoint, and mark the comparison inapplicable if either arm caps. Retain both reconstructed quotients/denominators in the diagnostic so the disposition is auditable.

### MEDIUM — the claimed 11-corruption matrix does not exercise the two repaired gates

`native_b_rk4_temporal_postprocess_test.py:64-90` has no corruption that preserves every per-clock reconstruction/chain while corrupting the cumulative predicate, so it cannot detect the `sum`/`fsum` split or validate the corrected producer/reference cumulative quantities. It also tests a missing reference path, not a present-but-byte-mutated frozen reference (or another pinned custody input); thus it does not demonstrate that the SHA custody mismatch path rejects changed bytes. Add targeted tests with exact expected failures for (1) a cumulative-only inconsistency and (2) a real pinned-file hash mismatch. The cap test must also cover a reference-only cap case after the HIGH fix above.

## Verified closed from R2

- The frozen solver SHA is correctly pinned by the reporter.
- The clock-10 seed reconstructs the occupied snow/cover state and preserves binding, predecessor identity, endpoint lineage and replay sets; the supplied focused seed test passed.
- Raw rows now carry pre/post drainage, shape exponent and sigma, and the baseline/chain checks cover them.
- The baseline arm is compared against the frozen original output, and the reporter reconstructs each clock's mass balance from the prior mass, endpoint, frost and sublimation.
- The supplied log records strict Clippy PASS and the focused seed PASS. It explicitly states that the ignored three-arm diagnostic was not run.

## Residual risk and disposition

The Rust diagnostic hook remains test-only and I found no new production selector or physics path in this bounded delta. However, the reporter is not yet scientifically safe for interpreting the first three-arm batch because its cumulative and cap predicates can misclassify results, and the stated negative evidence does not protect those repairs.

**HOLD for the bounded pre-run protocol.** No trajectory, full-B qualification, performance qualification, or default-adoption claim is made.
