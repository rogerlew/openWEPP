# Integrated native-ground Radau optimization

## Outcome and remaining gap

Final evidence collected 2026-12-10. Implementation equivalence PASS; deployment
cost target FAIL; scientific daily/controller qualification remains NOT_QUALIFIED.
Both independent terminal reviews PASS. Experiment complete with a negative
feasibility result; production readiness is not established. No default activation
or push.

| Complete support CPU, maximum of seven batches | Baseline us | Optimized us | Reduction | Ground/day hypothesis | Allowance |
|---|---:|---:|---:|---:|---:|
| Warm1800 |15.622406|10.252219|34.4%|492.106494us|250us|
| Frozen1800 |15.848836|11.524635|27.3%|553.182478us|500us|

The paired measurement includes preparation, all diagnostics and full checksum,
without subtraction. At48supports/day, warm exceeds its ground allowance by
242.106494us (96.8%); frozen by53.182478us (10.6%). Controller, varying-state,
rejection and event costs remain unmeasured. This is not a completed-day result.
Whole OFE budgets remain500 CPU/550 wall representative,750 frozen,1500 mixed,
2500 transition microseconds, reserving250CPU for ET. Whole-run targets remain
182.625CPU seconds/210wall seconds per ten-OFE-century, scaling12/2.2 and
RSS128MiB+16MiB/OFE. Fixed-support targets are5.208333warm/10.416667frozen us.
See [measured reduction](artifacts/optimization-result.json) and both
[candidate](artifacts/cost-run/summary.json) and
[baseline](artifacts/baseline-cost-run/summary.json) timing summaries.

## Authorized scope and acceptance

Owner requested aggressive integrated optimization with correctness/error
measurement, without serial approval checkpoints. Entry clean main61dd53ada in
/workdir/openWEPP-ecohydrology-reset; no branch switch. Authorized sequence:
implementation, corrective cycles, measurement, dual review, scoped local commit;
no push/default activation. No explicit owner time/run cap. Internal checkpoints
are not stop boundaries; continue while a concrete in-scope optimization remains.

Canonical authority SC-NATIVEGROUND-001 v6 NG-RADAU-OPT-EXP-004 authorizes one
isolated same-method candidate implementing EXP-002/003 equations and guards.
Physical limits remain .1K,.1kg/m2 stores,1kg/m2 separate gross phase/directional
vapor, U<=.2B and E+U<=B. No surrogate physics, approximate transcendental,
changed predictor/controller, loosened convergence or new fallback. Eight Newton
corrections/eight damping candidates, /64residual allocation and factor8filter
remain unchanged. Production authority remains v2. No daily/controller work here.

The endpoint/receipt implementation-equivalence check uses existing dimensional
closure scales (mass1e-9,energy1e-6,relative1e-8); these do not replace the owner's
physical accuracy limits. Reference physics/protocols were frozen before runs.
Reuse13 unchanged support cases and39 independent4/2/1second reference traces
from immutable predecessor, binding raw/source identities. Final timing uses
six smooth-support pools, seven calibrated batches each, >=100ms calibration
and>=50ms measurement CPU, no overhead subtraction.

## Retained implementation and rejected experiments

The retained candidate combines physically sparse tangent blocks, analytic
saturation-humidity derivatives, immutable geometry/forcing caches, shared vapor
mode metadata, one soil-pore projection per trial, fixed receipt/filter storage,
typed receipt indices, shared stage ordering, block-matrix inlining and exact
interval multiplication reorganization. All guards, scientific classifications,
selected-side derivatives and complete diagnostics remain.

Interval multiplication checks all four represented products for nonfiniteness,
then rounds extrema outward once. Canonical prospective equivalence rationale and
12,321 bitwise oracle comparisons preserve signed-zero/subnormal/overflow behavior.
The oracle passed before and after implementation. No certificate relaxation.

The implementer hit its usage limit after26baseline tests and partial scaffolding;
parent disclosed the unavailable route and took over integration. Early compile
failures from partial CLI/vector integration were corrected and retained in logs.
No model/API workaround or hidden fallback was used.

Development v1 showed roughly18% reductions. Attribution measured checksum-only
cost around1.8us and identified stage/algebra/dense costs. Instrumented profile
phases are wall-time diagnostics, not acceptance CPU. Separate bench-core clocks
full solve/materialization and black-boxes the entire output; bench-checksum
solves outside the clock. Neither replaces the full-checksum headline, and no
subtraction is performed. These experiments were declared before measurement.

Compact StageCore v3 passed48tests and44independent physical checks, but three
alternating repeat pairs showed no useful warm gain and slower frozen costs
(11.56–12.63us versus11.22–11.37us for v2). It was discarded. Additional forced
inlining/shared sin_cos v4 also failed to improve cost (10.405/12.113us) and was
discarded. Their source archives, binaries and raw probes remain in artifacts.
Primary review independently verified current source restored byte-for-byte to
v2; no compact/inlining experiment remains reachable. Development probes are not
the final seven-batch campaign and do not substitute for its measured maxima.

## Final evidence

- [Focused tests](artifacts/focused-final.log):48PASS debug and48PASS release,
  including independent selected-side derivative fixtures and typed guards.
- [Physical checker](artifacts/physical-run.log):44PASS values/smooth derivatives;
  selected-side Rust tests provide the required complementary boundary evidence.
- [Candidate raw run](artifacts/candidate-run/summary.json):13executed/converged;
  8physically admitted,2phase-transition unsupported,2soil rejected,1vapor unresolved.
- [Independent audit](artifacts/independent-audit.log):13PASS; conservation,
  residuals, directional ledgers, dense bounds and attempted work reconstructed.
- [Reference comparison](artifacts/comparison.json): protected1800warm/frozen and
  forcing-chain outputs PASS; shorter900/450 protected failures unchanged.
  All13 classifications and endpoint/receipt equivalence PASS; maximum normalized
  implementation discrepancy1.02913e-6 of the canonical equivalence allowance.
- Local estimator failure remains: warm1800FALSE_REJECTION eta12.0135 versus
  actual~.12035; frozen1800TRUE_REJECTION eta12.3520 versus actual~1.05504.
  Zero false admissions. Daily/controller suitability is not established.
- [Clippy](artifacts/clippy-final.log), [format](artifacts/format-final.log),
  [dependency audits](artifacts/cargo-deny.log) for both manifests,
  [A0](artifacts/authority-final.log), [affected unit lint](artifacts/units-final.log),
  [14 authority tests](artifacts/authority-contract-tests-final.log), and
  [positive/negative harness controls](artifacts/controls-final.log):PASS.
- A broader unit-lint invocation found43inherited findings outside the changed
  contract. [Failed log](artifacts/units-broad-inherited.log) retained;
  [baseline source comparison](artifacts/inherited-unit-source-identity.json)
  verifies every finding source, checker and registry unchanged at61dd53ada.
  No unrelated lint debt was repaired or silently waived.

Final diff is isolated prototype, harness/evidence, canonical experimental
amendment and navigation. No production dependency, external-authority fixture
or required-case binding changes; no production full-workspace qualification
claim. Tests were selected directly, without frozen TESTGATE/planner machinery.

## Independent review and custody

Primary /root/regime_correctness and QA /root/radau_evidence_qa are distinct,
independent of design/implementation, and reused through fixes. Primary initially
identified nonfinite soil saturation being treated as a retryable pore excursion,
duplicated receipt/order authorities and cache ownership/validation gaps. Fixes
preserve hard nonfinite errors, use one receipt registry and ORDER, bind all cache
inputs and validate branch-local derived conductivity. Same reviewer verifiedPASS.
It also verified exact interval equivalence, discarded compact-stage correctness
and final v2 source restoration. No source blocker remains.

QA reviewed prospective source/reference/raw/argv custody and required exact
comparison reproduction and workload binding; all accepted fixes were verified.
Its final instrumentation finding is fixed: candidate headline rows must carry
six exact integer-zero profile counters; nonzero, wrong shape and bool controls
reject. Release build explicitly disables optional features. Same reviewerPASS.
Terminal primary [review](artifacts/primary-terminal-review.txt) independently
reduced the raw/reference/cost data:13/13 equivalence and classification checks
reproduced, forcing chronology exact, residual reconstruction discrepancy zero,
largest observed normalized endpoint closure0.00281847<1. It approves closure as
a correctly executed negative experiment, preserving NOT_QUALIFIED/NOT_MEASURED.
Terminal QA [review](artifacts/qa-terminal-review.txt) independently reproduced
custody, calibration, maxima, profile-zero and cost reductions. It caught stale
package prose during concurrent update; the same reviewer verified the rewritten
record and cleared that blocker. Both final verdictsPASS, no unresolved review
finding. Cost acceptance remainsFAIL; review approval does not turn it intoPASS.

Full freeze135files SHA78f8af5cb5c70236e0ca952d150c3ee719060e422aa0091e8f460d5ff12aa07b
binds source, inputs, required check logs and exact final binary. Historical
reference freeze18files SHA0d1ce9189814fec39c53c56c2cac96a943f6e0457153752db6cfc0e48594e234
is unchanged;39reference trajectories are reused, not claimed rerun. Prior source
and comparator remain recoverable at61dd53ada. No historical package was edited.
All new source, raw results and required binaries are durable in this package;
included in the scoped local commit. Retention owner is package executor.
Remote publication is not performed.
Nix pinradau-optimization-20261209/toolchain8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49
was released after both terminal reviews and durable custody verification on
2026-12-10 (`tools/dev/nix-lifecycle release`, exit0). No cache cleanup performed.

The supported next direction is estimator/controller and numerical-method cost
work under prospective science authority, informed by these errors and profiles.
Further algebraic rewrites alone are not assumed to close the remaining warm gap.
