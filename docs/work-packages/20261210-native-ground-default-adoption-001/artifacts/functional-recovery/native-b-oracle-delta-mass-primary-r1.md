# Native B delta-mass reference correction — primary correctness review R1

**Static:** reviewed the frozen delta-mass oracle, archived fixed-RNG absolute-mass oracle, focused RHS-equivalence test, carried-reference wrapper and gross-fold test before any corrected trajectory. I did not execute an integration or edit source.

Reviewed hashes:

- delta-mass `native_b_oracle.py`: `f3b5d205725aeccbcfc5c8d9a9a93e10972115d45b7ec6d36c9d8a8e566afc94`
- archived absolute-mass fixed-RNG oracle: `255b769c29a6f9e031b8082464cd17c541c7828da7910751a801fdc3e2e3bbc2`
- carried delta-mass wrapper: `6ae9e527446c6e26d0b41d472a9b46e5a066de9d8e66372d16823b61a8b58869`
- RHS-equivalence test: `a6aa55dd4058d6747c652907260a05e1f5b33be9e62044233d9d0b2e7f31c421`

## Finding

### HIGH — a carried-pair-only execution omits a changed checker predicate

`native_b_history_carried_delta_mass_r1.py:72-87` deliberately returns the selected arm's cached result for the oracle's second requested step, and labels each arm `within_clock_refinement_check:"NOT_EVALUATED_IN_THIS_ARM"` at line 133. This is valid for constructing two separately carried 10-s and 3-s trajectories, but it does not execute the current oracle's ordinary within-clock 10/3 refinement comparison.

The retained full-oracle PASS was produced by the archived absolute-mass checker (`255b769...`). The delta-mass coordinate intentionally changes SciPy's adaptive error scale and may change both 10-s and 3-s time grids. Therefore the old full-oracle result cannot establish the changed checker's within-clock refinement predicate or all result-bearing diagnostics.

Before qualification, run **both** exactly once against the immutable producer/manifest under the pinned environment: (1) the current `f3b5d205...` full oracle with every frozen predicate, including within-clock refinement, and (2) the reviewed independently carried 10-s/3-s pair. Preserve first failures and require both to pass without tolerance, seed, cap, input or producer changes. A pair-only run is insufficient.

## Verified correction

The coordinate transformation itself has no blocking correctness finding:

- Each clock saves its own finite positive `M0`, initializes the solver coordinate to `z=0`, reconstructs physical mass as `M=M0+z` at every RHS evaluation, and converts once back to absolute mass after successful integration.
- All other 32 state/ledger coordinates, physical RHS equations, raw basis, fixed RNG, DOP853, `rtol=3e-13`, `atol=1e-14`, 10/3-s ceilings, endpoint credit and cover law are unchanged. No producer or gross-balance value replaces the solved state.
- The focused test compares all 33 translated derivatives bit-for-bit with the archived physical RHS at three nonzero mass increments, including a nonzero age moment; it also checks reconstructed nonpositive-mass rejection and input immutability. The supplied focused log passes.
- The changed error norm is stated truthfully. Diagnostics retain accepted steps and `nfev`, actual RHS-evaluation bounds for delta/physical mass, and the corresponding scalar `atol+rtol*abs(coordinate)` values; they do not claim an identical time grid or universal tightening.
- The carried wrapper lets each arm carry its own returned state. Endpoint P/H is applied once. Frost/sublimation are terminal-minus-initial gross integrals. Per-clock mass is independently reconstructed from initial mass plus P/F/-L, while cumulative mass uses one `math.fsum` from the first occupied mass and every chronological P/F/-L operand, never resetting from a later solved or producer state. The wrapper exits nonzero for either producer-predicate or history-refinement failure and preserves oracle/manifest bytes.

## Residual risk and disposition

The correction is prospective and does not retroactively alter the retained absolute-mass failure. It changes reference numerical error scaling, not production physics or acceptance thresholds, and may still fail either required run.

**PASS for the delta-mass checker implementation, but HOLD the proposed pair-only execution protocol.** Authorize one current full-oracle run plus one carried-pair run, not the carried pair alone. No numerical result, qualification, full-B, performance or default-adoption acceptance is granted.

## Same-review protocol correction

The principal prospectively corrected the execution protocol without changing source: run the current `f3b5d205...` full oracle exactly once and the reviewed carried 10-s/3-s pair exactly once, both against immutable producer output `b984bfe3...` and comparison manifest `973f21a6...`, with every frozen predicate and limit unchanged. Both must pass; preserve either first failure, and do not rerun the producer, relax a threshold, or select another seed/cap/reference.

This closes the HIGH protocol finding. **PASS to execute the corrected two-run protocol after complementary QA acceptance.** The implementation verdict and all qualification limits above remain unchanged; execution is not itself a result PASS.
