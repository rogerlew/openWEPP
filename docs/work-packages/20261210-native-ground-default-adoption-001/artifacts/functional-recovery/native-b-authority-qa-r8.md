# B authority — secondary QA r8 fix verification

**Static review only.** This is a narrow verification of the two findings in
`native-b-authority-qa-r7.md`; accepted r6/r7 authority remains reused. No
Rust build, trajectory, or implementation test was run by this reviewer.

## Findings

No blocking finding in the r8 correction scope.

- The TOML rule now preserves existing legacy/default selection when neither
  pointer is present, requires exactly one matching pointer only when the
  supplied-native path is selected, and rejects both pointers before owner
  construction/mutation. This restores V1's default-off compatibility.
- The revision-16 change-log entry now accurately calls this bounded static
  authority adopted after dual review and preserves the numerical,
  implementation, full-B, and default HOLDs. It agrees with the active,
  unpromoted-binding BEI disposition.
- The added complete V2 all-days `n==10` preflight retains V1's `n>=1` grammar.
  The explicit V1-to-SinkV1 and DayV2-to-SinkV2 mapping preserves run/day,
  raw-basis digest, ordered 48-clock and endpoint-receipt custody, with atomic
  rollback and no cross-version downgrade.

**Evidence inspected (author-provided):** r8 NativeParam exposure/unit,
admission/A0, and diff-check logs report PASS. `git diff --check` was clean in
this review.

## Verdict

**Affected-scope QA PASS.** This closes the r7 QA findings and retains the r6
consolidation/r5 bounded disposition. It does not accept Rust implementation,
a trajectory, numerical qualification, security, full B, or default adoption.
