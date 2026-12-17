# Native B oracle scale QA R1

**Static plus inspected Ran evidence.** Reviewed only `artifacts/functional-recovery/native_b_oracle.py` at SHA-256 `0f59765781771830a6820c1669daed48076dbc1bbc7754bcb921ca65a6236891` and `native-b-oracle-scale-selfcheck-r4.log`. I did not run Python, a trajectory retry, or Cargo. Rust, producer, frozen input, raw basis, tolerances, and source physics are outside this checker-only review and were not changed here.

## Findings

No blocker found in the bounded oracle arithmetic correction.

## Verification

- `fold_published_v2` now keeps two independent folds from the same raw clock operands. `math.fsum` remains the scientific closure map; the new ordered binary64 fold, with the Rust endpoint grouping, is used only to compare published snow residual/scale fields bit-for-bit.
- The combined publication remains a direct addition of published ground and published snow values, while combined scientific closure uses compensated reconstructed maps and the unchanged `1e-9` mass / `1e-6` energy limits. No tolerance, raw operand, physical formula, or acceptance predicate was broadened.
- The frozen original output demonstrates the diagnosed distinction: published/ordered energy scale `10466.53694092743` (`0x1.47144ba7af599p+13`) differs from compensated `math.fsum` `10466.536940927426` by two ULPs. Treating the compensated value as the published field is now rejected.
- The supplied R4 selfcheck also rejects mutation of an active occupied-clock LW operand; its retained R3 absent-clock mistake is not used as positive evidence.

## Evidence boundary

This is an oracle/checker repair only. It does not establish a successful numerical trajectory comparison, raw-reference qualification, full B, performance, security, or default adoption.

## Disposition

**PASS for the bounded ordered-publication versus compensated-science oracle correction.** Trajectory retry may proceed without changing frozen inputs or tolerances.
