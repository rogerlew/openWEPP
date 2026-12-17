# QA review — oracle interpolation determinism

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** deterministic construction of the two `RawThermalBasis`
`BarycentricInterpolator` instances, retained old/fixed repeatability evidence,
and the SHA-only carried-history wrapper update. No Rust, integration, or
trajectory behavior was reviewed.

## Findings

No blocking findings.

**Static:** `native_b_oracle.py` SHA-256 is
`255b769c29a6f9e031b8082464cd17c541c7828da7910751a801fdc3e2e3bbc2`.
Its sole delta from retained
`native_b_oracle_pre_determinism.py` SHA-256
`0f59765781771830a6820c1669daed48076dbc1bbc7754bcb921ca65a6236891`
is `rng=0` on each of the two interpolator constructors: the 33-node mass
interpolator and the 25-node material-integral interpolator. The correction
therefore supplies local reproducibility at the nondeterministic construction
points; it neither changes raw data, nodes, integration, acceptance predicates,
nor any tolerance.

**Ran (supplied raw JSON, not rerun by this reviewer):**
`native-b-oracle-determinism-r2-old.log` retains the expected nonrepeatable
case under Python 3.12.14, NumPy 2.5.2, and SciPy 1.16.3. It shows changed
`mass_wi`, `temperature_wi`, and both non-node interior evaluations after
global RNG consumption. `native-b-oracle-determinism-r2-fixed.log`, with the
same pinned library environment and thermal input SHA-256, records equality of
dtype, shape, and C-order bytes for `xi`, `yi`, and `wi` from both
interpolators, plus the material and sky interior results. This is a meaningful
bit-level regression rather than an assertion on construction metadata.

**Static:** `native_b_oracle_repeatability_test.py` SHA-256
`87b92834bf431d839c70507ebb5c71ff432db6f22748a1dabaf845e594882960`
perturbs the process-global RNG between independent basis loads. It only
compares snapshots; it contains no fixed numerical target from which a seed
could be selected to fit an outcome. The fixed seed is an explicit constructor
parameter at both random-weight generation sites.

**Static:** `native_b_history_carried_deterministic_r1.py` SHA-256
`9f2114105bb32ca29c4e6d226e6bcd351467736e0d7752efa096b36a2f6dfa86`
differs from the prior carried-history wrapper only by its expected oracle SHA.
Its independent 10-s/3-s arms and their frozen predicates/tolerances are
otherwise unchanged.

## Non-blocking debt and evidence limits

- The repeatability exercise establishes deterministic oracle preparation only.
  It does not rerun an occupied sequence, validate a numerical trajectory, or
  qualify the corrected oracle for production/default use.
- The wrapper has not yet been executed against the corrected oracle; its
  source custody is sufficient for this pre-integration review, not for any
  history-result claim.

## Bounded disposition

**PASS — deterministic-oracle checker correction only.** The two explicit RNG
arguments and the retained before/after evidence adequately close the
repeatability defect without relaxing predicates or choosing a result-bearing
seed. Broader oracle, integration, trajectory, and default qualification remain
open.
