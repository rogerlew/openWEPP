# Independent numerical correctness review

Reviewer: `/root/regime_correctness`
Scope: NG-JM-EXP-001 authority, isolated helper and joint candidate, controller/event
admission, and the frozen correctness/timing outcome. This is not production
qualification and does not authorize a default or kernel change.

## Evidence class

Static: reviewed the admitted experimental authority, final helper and candidate
sources, retained source-identity/freeze records, terminal records, raw failure
boundaries, independent-checker traceback, protected comparison, and timing
summary. Inspected retained prefreeze test, lint, format, and release-build logs.

Ran: read-only extraction and arithmetic inspection only. I did not run a
candidate trajectory or timing campaign. The retained executor evidence reports
helper 9 tests, candidate 37 library plus 1 harness test, all-target lint, format,
and release build passing before the frozen campaigns.

## Final findings

1. **No blocker to closing this as a negative feasibility experiment.**
   `wet_warm` and `frozen_ground` completed 168 hours, while `dry_warm` failed
   atomically at hour 68 and `freeze_thaw` failed atomically at hour 8. Both
   failures preserved rollback equality and trace-on/off equivalence. The two
   completed cases alone exceed the generous post-ET ground budgets by roughly
   29--30 times, so the candidate is decisively nondeployable without relying on
   a favorable interpretation of either failure.

2. **Medium, diagnostic taxonomy limitation; nonblocking for this NO-GO.**
   In `source/candidate/joint.rs`, `joint nonadvancing support` is emitted for
   either `h < 1e-9 s` or loss of floating-point time progress, and the failed
   interval does not retain internal rejected proposals. At an interval-local
   elapsed time below 3600 s, the retained message establishes that the proposed
   support fell below the 1 ns minimum, but it cannot identify which soft support
   or LTE predicate drove the reductions. This is a legitimate canonical typed
   failure and therefore negative feasibility, not evidence of a physical-state
   defect. A successor diagnostic should retain the last rejection class and
   attempted `h`; no post-result tolerance or method change is justified here.

3. **Medium, dense-root subtype loss; nonblocking for this NO-GO.**
   `Cubic::roots` maps every `dense_cubic_roots` error to the single message
   `dense root arithmetic`. The freeze--thaw terminal therefore establishes a
   hard root-admission failure, but the retained evidence cannot distinguish
   `RootAmbiguity` from a nonfinite intermediate. The physical-scale inputs make
   the ambiguity guard the plausible cause, but that is not proven by the frozen
   record and must not be reported as exact. A future experiment should preserve
   the helper error subtype and the root-use context; no retry, normalization, or
   tolerance change is admissible after this result.

4. **Independent reconstruction remains failed, not partially promoted.**
   The checker stopped at `wet_warm` interval 16 step 5 because independently
   expanded directional liquid-out dense derivative arithmetic produced
   `-1.18329e-30`, while the producer evaluation yielded exact zero. This is
   negligible physically but material to the predeclared exact nonnegativity
   predicate. The protected hourly comparison for the two complete cells is
   useful bounded evidence only; it does not replace per-step reconstruction or
   qualify the candidate scientifically.

## Residual risk and verdict

The exact internal predicate behind each failed terminal is unresolved because
the frozen diagnostic taxonomy is coarser than the helper/controller branches.
Dry and transition accuracy, subsequent per-step reconstruction, whole-run cost,
and production behavior are unqualified. No retained evidence demonstrates a
production physics regression because the candidate is isolated and no default
changed.

**Verdict: ACCEPT the package only as a complete negative feasibility study and
NO-GO disposition. Do not accept the joint candidate as scientifically qualified,
deployable, or suitable for further solver elaboration on this evidence.**
