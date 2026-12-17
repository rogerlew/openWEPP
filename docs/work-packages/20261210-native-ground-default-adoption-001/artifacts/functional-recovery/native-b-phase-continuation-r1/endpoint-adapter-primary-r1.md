# Phase-reference endpoint adapter primary review R1

**Evidence class: Static + focused run.** I reviewed `native_b_phase_oracle.py` SHA-256 `3abe72c8703804219990d1f7cf1cabc450da1f90179382b6c318368ed4c30011`, self-check `2e1ff65f16ac76af5508bff635fb8a33b3f4713f2da52efd968d6eb73177802a`, the accepted package protocol, and the prior QA findings. I ran only the current focused self-check with the repository Python environment; it reported `PASS`, 35 coordinates, endpoint iterations `[2,2]`, six negative controls, and `trajectory:"NOT_RUN"`. I did not run a physical RHS or trajectory.

## Findings

1. **HIGH — a boundary retry halves the physical cap, not the actual failed DOP853 attempt.** In `native_b_phase_oracle.py:113-135`, `support` is the external cap, while an already accepted solver may have `solver.h_abs < support`. The code correctly limits `solver.h_abs` before `step()`, but on `ColdBoundaryTrial` it sets `retry=support*.5`. That can be larger than the attempted step which actually raised, violating the accepted protocol's “half the previous attempted support” rule and potentially repeating or enlarging the failed internal-stage excursion. Capture the exact `attempted_h=min(solver.h_abs,support)` immediately before `step()`, record it, and restart the fresh solver with `first_step=attempted_h/2` subject to the physical/clock cap. Add a retained-solver negative where adaptive `h_abs` is strictly below the external cap and prove the retry is exactly half that actual attempt.

2. **HIGH — independent receiver/column closure is optional and silently replaced by success.** `endpoint_corrector` and both public entrypoints default `closure=None`; lines 173-178 then synthesize empty residual/tolerance arrays and `closure_scale=0`. The frozen protocol requires independently evaluated receiver/column closure for every endpoint candidate. The current self-check uses this bypass for both candidates. Make the physical adapter require a closure callback (or a closed schema-owned closure implementation), reject its absence, and exercise both a valid nonempty closure and a corrupted closure residual. An empty synthetic closure is not evidence of conservation.

3. **MEDIUM — current retained evidence and self-check reporting overclaim cap coverage.** The retained rerun log belongs to the rejected five-coordinate implementation (`"dimensions":5`), not these hashes. The current self-check passes when run, but every integration call uses `max_step=.1`; its printed `"separate_caps":[10,3]` is a literal not supported by executed 10-s and 3-s cases. Remove that field or actually exercise both caps through the guarded adapter. Preserve a current hash-bound raw log after the two HIGH fixes.

## Verified corrections and residual scope

The adapter now has a closed 35-coordinate name/tolerance schema, retains the H trapezoidal energy residual separately from the fixed-point time residual, checks endpoint clock containment, retains both endpoint candidates and diagnostics, compares all state/gross coordinates, propagates unrelated exceptions, and uses a shared low-level accepted-state path for main and closer prefixes. The closer prefix begins from the original immutable tail state and only the second endpoint is designated for handoff. Those prior QA defects are closed statically.

The focused self-check is synthetic and does not establish the physical RHS, optical/receiver domains, phase remainder, once-only V3 posting, 10-s/3-s reference agreement, or a trajectory. Those remain explicitly unreviewed.

## Verdict

**HOLD before physical reference authoring or result-bearing measurement.** Correct the actual-attempt retry calculation and mandatory closure seam, then provide discriminating current-hash self-check evidence. No production physics, authority, input, tolerance, full-B, or default conclusion is made.

## Same-review fix verification R2

**Evidence class: Static + supplied current-hash run.** I inspected adapter SHA-256 `75f4dbfa3ae945ee382b5de2dbb8f8537da3481be182fe22cba27e5d743a03b0`, self-check `1d76f898108b42478a2945ee298b4fa9713f64ba7c886bc3b4300e909e1a9754`, and hash-bound log `a1ae93b8b16c16ce2800626f6288806d8c13eb696ab738f89b1d6b6a5955bd00`. The retained run reports exit 0, 35 coordinates, nine negative controls, and explicit 10-s/3-s executions; I did not run a physical RHS or trajectory.

Both blocking findings and the evidence finding are closed:

- `guarded_advance` captures `attempted_h` from the actual retained solver proposal after the physical cap, records that value on the named boundary exception, destroys the failed solver, and restarts at exactly `attempted_h/2`. The discriminating control supplies adaptive `h_abs=.025 s` under an external `.1 s` cap and verifies the new first step is `.0125 s`, not `.05 s`.
- Closure is a required public argument, must be callable, and must return a finite nonempty residual/tolerance vector with positive tolerances. Both endpoint candidates apply it; missing and deliberately corrupted closures reject.
- The current self-check actually executes both 10-s and 3-s caps and its raw log is bound to the reviewed hashes and command, replacing the stale five-coordinate evidence for this claim.

**PASS for this bounded endpoint-adapter component and prospective physical-reference integration.** This is not a physical RHS, phase remainder, V3 posting, 10-s/3-s trajectory agreement, numerical phase acceptance, production implementation, full-B, or default claim. Those require the separately declared integration and result-bearing reviews.
