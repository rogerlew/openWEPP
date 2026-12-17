# QA review — delta-mass independent reference, pre-pair

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** the independent Python reference coordinate correction and its
pre-measurement protocol only. No production Rust, CLI trajectory, numerical
qualification, or default claim is reviewed.

## Findings

No blocking QA finding before the one authorized 10-s/3-s carried-pair run.

**Static:** current oracle SHA-256 is
`f3b5d205725aeccbcfc5c8d9a9a93e10972115d45b7ec6d36c9d8a8e566afc94`.
Its retained fixed-RNG absolute-mass predecessor is
`255b769c29a6f9e031b8082464cd17c541c7828da7910751a801fdc3e2e3bbc2`.
The delta is bounded to the mass coordinate: each clock captures `M0`, passes
`z = M - M0` to DOP853, reconstructs `M0 + z` at every RHS evaluation, rejects
nonpositive reconstructed mass, and adds `M0` back only to the terminal result.
The raw basis, fixed `rng=0`, DOP853 method, 10-s/3-s caps, numeric
`rtol=3e-13`/`atol=1e-14`, endpoint credit, cover update, frozen tolerance map,
and producer comparison predicates are unchanged.

**Static:** diagnostics capture min/max translated and physical mass, plus their
corresponding `atol + rtol * abs(value)` scales during RHS evaluation before the
terminal coordinate conversion. These are observed-RHS scale bounds, not an
assertion that SciPy's endpoint `max(abs(old), abs(new))` scale or adaptive grid
is identical to the archived absolute-coordinate run; the source makes no such
claim.

**Static:** wrapper SHA-256
`6ae9e527446c6e26d0b41d472a9b46e5a066de9d8e66372d16823b61a8b58869`
loads separate module instances for the 10-s and 3-s arms. It holds each arm's
state/cover/cache locally, binds oracle and manifest bytes before and after, and
exits nonzero on either frozen history failure or nonempty producer failures.
Its gross fold starts at the first occupied mass and accumulates every endpoint
P, thermal frost, and negative sublimation without resetting from a later solved
state; per-clock and cumulative solved-minus-fold values are retained.

**Ran (supplied focused evidence, not rerun by this reviewer):**
`native-b-oracle-coordinate-focused-r1.log` reports all 33 translated RHS
derivatives exactly equal to the archived physical RHS at three nonzero deltas,
with nonzero age, reconstructed-domain rejection, and input immutability.
`native-b-oracle-delta-fold-focused-r1.log` demonstrates a deliberately nonzero
solved-minus-fold discrepancy remains observable rather than being silently
reset. `native-b-oracle-repeatability-r3.log` preserves byte-identical two-load
interpolation arrays and interior values under the previously accepted RNG test.

**Static custody:** the wrapper pins the current oracle SHA and preserves the
frozen comparison manifest SHA
`973f21a6765c8545d07a3f4039d1dce5744d0ecd066592d2d39ce4f2103e333f` and
producer-output SHA
`b984bfe3f74e14fe489f34354a20d4add22dd368817effc86d334450eb685422`.

## Non-blocking debt and evidence limits

- No result-bearing delta-mass pair has run. Actual accepted-step counts,
  observed scale bounds, gross-fold deltas, producer predicates, and frozen
  history outcome must be taken from that one run rather than inferred here.
- The focused fold check is a deliberately synthetic observability guard; it is
  not conservation evidence for a physical trajectory. The run must retain the
  real per-clock/cumulative values.
- This reference correction changes the adaptive coordinate/error scale by
  design. It is not evidence of an unchanged grid, a universal improvement, or
  production/default qualification.

## Bounded disposition

**PASS — one frozen-input independently carried 10-s/3-s pair may proceed.**
The pre-run correction and guards are adequately constrained. Preserve a failure
unchanged and reassess before any further reference/production adjustment.
