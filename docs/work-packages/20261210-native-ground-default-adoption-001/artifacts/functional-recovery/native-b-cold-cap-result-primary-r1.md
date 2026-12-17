# Native B ordinary cold-cap executed result — primary correctness review R1

**Static:** inspected the immutable producer/full-oracle and independently carried-reference result logs and execution records against the package's frozen acceptance. I did not rerun any command, edit source, or design a correction.

Evidence identities:

- immutable producer output: `b984bfe3f74e14fe489f34354a20d4add22dd368817effc86d334450eb685422`
- fixed deterministic oracle: `255b769c29a6f9e031b8082464cd17c541c7828da7910751a801fdc3e2e3bbc2`
- full-oracle log: `e76c7d4815fbdb6a0fb9759e6194f9a952562bd1ed7e9cd31e5d5ec6ecbc70fb`
- carried-reference log: `1ccc35274b1f5778d6d54a96cd6bd7449307b49c7d6d6534cca615eb35439000`
- full-oracle execution record: `e3b592caa09e16de1d184b97294e9d7ef4a5f33da6b6c41002180167010a45d5`
- carried-reference execution record: `53d1a4b2fc95d2b1e365b0ebfb63c76a0a4ec26af1bd68a7a3b8b28d1ac21509`

## Finding

### HIGH — the independent reference-quality criterion failed

The independently carried 10-s and 3-s references disagree in cover history beyond the frozen `1e-9 kg m^-2` refinement limit at clocks 15, 16, 23, 24, 25 and 26. The first failure is clock 15 at `-1.0477378964424133e-9 kg m^-2`; the worst is clock 25 at `-1.6298145055770874e-9 kg m^-2`. The paired mass differences are only about `1.39e-17` to `5.55e-17 kg m^-2`, but that observation does not satisfy or replace the declared cover-history predicate.

The carried wrapper records `history_refinement_result:"FAIL"` and exits 1. Its top-level `qualification_result:"NOT_ASSESSED"` describes the auxiliary diagnostic scope; it is not permission to ignore an explicitly evaluated frozen predicate. The package required the unchanged full oracle and both independently carried references to establish reference quality before scientific qualification. A pair that fails its own refinement test cannot currently serve as a qualified accuracy bound, even though the producer lies within the individual comparison limits of each member.

Do not relabel this failure, widen the `1e-9` limit, select one reference, or infer a corrected reference formulation without separately reviewed prospective authority and evidence. The adviser’s roundoff/coordinate diagnosis may explain the result, but explanation is not acceptance and the adviser is not an independent acceptance reviewer.

## Verified positive evidence and limits

- The fixed-RNG full oracle reports no failed predicates and exits 0 against the immutable producer result.
- The carried wrapper reports `producer_comparison_result:"PASS"` with no failures separately for the 10-s and 3-s arms.
- Initial seed and soil-mass custody are reported unchanged; no producer rerun or source mutation is involved in this assessment.
- The reported full-workspace 2936 PASS/40 skip, formatting, workspace Clippy, doctest, auth11, A0, exposure, units and anti-evasion results establish broad regression/quality posture, but cannot cure a failed scientific reference-quality predicate.

## Disposition

**HOLD the qualified ordinary-cold milestone and default-adoption consequence.** The evidence does not presently prove that the production cap is scientifically wrong, so this review does not request a source revert or invent a replacement method. It requires the failed independent-reference criterion to be resolved prospectively and same-review verified before qualification. Full-B, performance and default adoption remain unaccepted.
