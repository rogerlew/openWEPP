# Independent fix verification: r16 reference custody and operands

Review date: 2026-12-17. Scope is limited to the two open findings in
`r15-reference-owner-fix-disposition.md`. No production, contract, package, or
Cargo action was taken.

## Findings

No blocker remains in this bounded reference scope.

## Static verification

- `r16-execution/pre-execution.json` SHA256
  `08efe41cd9e5fcb0def7c9b8b00b51c006cf929642dd1811f1c296bc172d769d`
  records exact absolute argv, cwd, environment overrides, Python executable,
  package versions, prior freeze SHA256
  `55507f2a94f9ab818b14ae1f9cacfaff413ed0dda0244dd870d83acc0df1ea3f`,
  and 62 hashes at the actual imported source/input paths.
- `r16-execution/post-execution.json` SHA256
  `df089df9346dfe888d831ebacbb538544aba473cc2160885048fac660040ece4`
  binds the pre-execution hash, exit 0, no changed source, 38 rows per arm,
  `EXECUTED_48`, 254.9331002709805 s wall and 254.216448 s user CPU. The output
  SHA256 is
  `8f514887d5b94481b9f52dd1ebbb95b4fc3222fd5fa6244ed17d74e30de085d1`.
  The executed custody script is byte-identical to the source frozen in the
  pre-execution set.
- The r16 result differs from r15 only in the three manifest paths
  (`control`, `thermal`, `bare`); `arms_identical` and
  `all_non_manifest_identical` are true in
  `prior-result-comparison.json` SHA256
  `957166eb7137beba73eb7d5eddc44c62c953c01f8d9cedcb70167bd879d03266`.
- `verify_bare_operands_r16.py` SHA256
  `da60c0576bf57b753d83c7229cd0e98475c52cb5f54a480d0e4cd938ffae739c`
  independently reconstructs every owner rate, uncancelled rate magnitude,
  signed residual, and canonical scaled tolerance from raw half-step operands.
  It compares serialized residuals/tolerances exactly, directly checks every
  zero branch and selected vapor margin, calculates producer signed
  debit/credit sums, compares all post owners, and folds durations to 1800 s.
  No literal boolean supplies acceptance.
- The bare verifier includes four alias-separating negative controls: changed
  residual, changed stored tolerance/scale, nonzero branch, and receiver-sign
  mutation. All must reject for PASS.
- `compare_intensive_age_r16.py` SHA256
  `968678ecf87aa43ac39362a7f2a3526de4742b6bc04d16a1fb7af6ff4477b14d`
  derives each independent age as its own extensive age moment divided by its
  own post-endpoint mass, then compares against producer intensive age using
  the canonical `1e-9 day` limit. It does not reuse producer mass.

## Ran verification

- Independently rehashed all 62 actual imported paths from the r16
  pre-execution receipt: zero mismatches.
- Re-executed the frozen bare verifier in an isolated temporary tree. It
  reproduced `r16-bare-operands/result.json` byte-for-byte, SHA256
  `435a8ec308cfb22cdc43ff64fe8a52b69d32ba70ebfaae5ace1f965ea95bd8d5`.
  Both arms have zero breaches, 784 calculated half records, 100 calculated
  signed pairs, ten 1800 s clocks, and all four mutations rejected.
- Re-executed the intensive-age verifier in an isolated temporary tree. It
  reproduced `r16-execution/intensive-age.json` byte-for-byte, SHA256
  `31f76fd7580004fa8b1a665dbcfa386cf6dd229aab51f9aaa92c5bb345d93895`.
  Both 38-row arms have zero breaches; maximum absolute differences are
  `2.831068712794149e-15 day` and `3.858025010572419e-15 day`.
- Independently re-executed the canonical full48 and complete-coordinate
  comparators. They reproduced retained outputs byte-for-byte: SHA256
  `887cd5d062a5682074db03a8b1cd9faf4282ee437756e7b40de944166b24c6a0`
  and `8e05dab647548b4c0c98dfb9085680a559e67345d885f2203deb65cb63da6f3e`.
  Both arms retain zero state/event/integral or complete-coordinate breaches.

## Bounded verdict

The r15 custody and literal signed/scale findings are **CLOSED** by r16. The
canonical bare oracle did not require re-execution. This verdict qualifies the
assigned reference evidence only; terminal Rust, full regression, strict
Clippy, campaign/default, and release disposition remain outside this bounded
verification.
