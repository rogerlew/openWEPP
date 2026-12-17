# Native B oracle barycentric determinism repair — primary correctness review R1

**Static:** reviewed the exact oracle diff, retained pre-repair oracle, repeatability test, old/fixed proof logs, SciPy 1.16.3 constructor mechanism, and carried-reference wrapper hash update. I did not run an integration, producer, oracle trajectory, Cargo, or source edit.

Reviewed hashes:

- corrected `native_b_oracle.py`: `255b769c29a6f9e031b8082464cd17c541c7828da7910751a801fdc3e2e3bbc2`
- retained pre-repair oracle: `0f59765781771830a6820c1669daed48076dbc1bbc7754bcb921ca65a6236891`
- repeatability test: `87b92834bf431d839c70507ebb5c71ff432db6f22748a1dabaf845e594882960`
- deterministic carried-reference wrapper: `9f2114105bb32ca29c4e6d226e6bcd351467736e0d7752efa096b36a2f6dfa86`

## Findings

No blocking findings in the bounded checker repair.

The oracle diff consists of exactly two additions: `rng=0` on the mass and temperature `BarycentricInterpolator` constructors in `RawThermalBasis.load`. In pinned SciPy 1.16.3, an omitted RNG is passed through `check_random_state(None)` and the constructor obtains `rng.permutation(n)` before multiplying the scaled node differences used for each barycentric weight. The permutation changes binary64 multiplication order. It therefore can change `wi` bits and interior evaluations despite identical nodes and tabulated values; this is a real checker-reproducibility defect, not producer evidence.

An explicit integer seed constructs the same local RNG state for each interpolator invocation and removes dependence on ambient/global NumPy RNG consumption. It does not change the node grids, `yi`, Planck/raw integrals, interpolation family, oracle RHS, refinement method, admission predicates, tolerances, input, or immutable producer result. Seed zero is a prospectively fixed reproducibility choice; the review evidence shows no seed search or result-based selection.

The paired proof is discriminating. On the retained old oracle, `xi` and `yi` bytes remain fixed while both mass and temperature `wi` and the interior material/sky evaluations differ after perturbing global RNG consumption. On the corrected oracle, all eight arrays retain identical dtype, shape and bytes across the same perturbation. The test binds Python 3.12.14, NumPy 2.5.2, SciPy 1.16.3, thermal asset, oracle and its own hash.

The new carried-reference wrapper differs from its predecessor only in the expected oracle hash. Its integration, seed, two-arm, predicate and tolerance logic is unchanged.

## Residual risk and disposition

Determinism does not establish numerical accuracy or imply that the corrected full oracle will pass. The original two oracle failures, immutable producer result, and saved reference results remain evidence and must not be relabeled. The fixed full oracle and independent carried 10/3 references must run once under the pinned environment and be judged on their original predicates and limits; no producer rerun or tolerance change is authorized by this review.

**PASS for the bounded reproducibility repair and for running the one fixed full-oracle plus paired carried-reference protocol against the immutable producer result.** No trajectory result, performance, full-B or default-adoption acceptance is granted.
