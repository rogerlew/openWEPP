# Native ground Radau primitive, residual and estimator proof

## Owner scope and production constraint

Owner's "proceed" adopts the bounded proof from20261209-native-ground-work-budget-
design-001. Entry clean main b73ee41d5 in/workdir/openWEPP-ecohydrology-reset.
Implement and verify the isolated physical forward stage/Jacobian, intended
block algebra and augmented filtered estimator; measure actual primitive CPU.
Single-support nonlinear work is conditional on the measured cost case passing.
No adaptive trajectory engine, production/default activation, alternate method,
post-result tolerance change, branch/worktree switch or push. Scoped local
commit remains authorized. Two failed cycles/60active minutes trigger internal
reassessment, not an owner permission loop; no owner hard time allowance.

Whole-OFE budgets unchanged:500usCPU/550uswall representative,750usCPU frozen,
1500us mixed,2500us transition, including native ET250usCPU. Ground has at most
250us warm/500us frozen BEFORE other OFE work. Ten-OFE-century182.625CPU s/210wall s;
scaling12/2.2; RSS128MiB+16MiB/OFE. Prior ground CPU7218/15138us wet/frozen failed.
New work-count hypothesis480stage evaluations,192coupled factor/solves,
60filter composites(one factor+two solves+passive coupling),48support checks
and48exceptional inversions/day. Conditional unmeasured design236.16/465.44us
left only13.84/34.56us for otherOFE. Component allocations are tradeable; the
complete measured inequality is the acceptance test, not each component alone.

Physical-output acceptance unchanged:0.1K,0.1kg/m2 stores,1kg/m2 separate daily
AND cumulative phase/vapor; U<=0.2B and E+U<=B. Internal inverse/iteration rules
are numerical authority choices, not claimed owner accuracy demands. No
empirical calibration; synthetic inputs DIAGNOSTIC_ONLY/ASSUMED_FOR_EXECUTION.

## Execution envelope

Checkpoint A: author prospective isolated canonical authority and concrete
expected-red contract checks. Independent correctness admission before dependent
implementation. Scope stage primitive includes existing physical fluxes and
separate directional/face rates, forward calorics and exact analytic derivatives
in M_l,H_l,soilT coordinates. Fixed-size forward-mode differentiation is analytic,
not finite differencing; account its actual cost. Exact immutable caches require
identity/invalidation and validation. No approximation, table interpolation,
phase clamping or silent dependency/solver fallback.

Checkpoint B: implement primitive, block algebra and estimator proof with
independent physics/derivative reconstruction, hard guards, format/tests/lint.
One prescribed scalar/coupled/nonnormal/passive estimator matrix and physical
warm/frozen/dry/kink samples; freeze predicates/data/source/executable before
result-bearing evidence. Same reviewers verify corrections. The estimator is a
falsifiable candidate, never a generic error bound or already admitted controller.
Known raw-embedded divergence and double-filter factor8 asymptotic underestimation
must stay visible; no post-result tuning to manufacture a pass.

Checkpoint C: one planned complete primitive benchmark over the frozen matrix,
calibrated repeated batches long enough for schedstat CPU granularity, varying
inputs/consumed outputs, raw empty-loop evidence without subtraction. Count
setup, cached/uncached ownership, factor/solve/filter/receipt work honestly.
Use conservative retained reserves for still-unmeasured admission/extrema/
event/consumer work; report measured subtotal separately. If even the measured
subtotal exceeds the whole generous ground remainder, no reserve can rescue it.
If total cost passes, this permits only the prescribed support proof, never
production qualification. Optimize only an evidenced in-scope implementation
issue; do not silently switch candidate/linear solver or keep elaborating after
scientific/cost evidence establishes no-go.

Conditional checkpoint D: after cost and prerequisite authority admission,
solve prescribed single supports (1800s smooth warm/frozen, forcing jump,
phase transition) with the one bounded Newton method. Retain actual iterations,
line searches, residual/closure, error and phase/event eligibility. Derive and
review nonlinear/globalization, donor/path and endpoint rules before those
supports; unresolved rules block this checkpoint, not authorization for a
surrogate. No adaptive/day trajectory engine in this package. A correctly
executed negative primitive/estimator proof may close this study without D.

## Verification, ownership and custody

Parent orchestrates; initial authority/scaffold and implementation were
delegated, with parent integration recovery recorded below. Separate /root/ground_work_budget_design advises
named estimator/Newton proof choices and cannot review own design. Two distinct
independent reviewers cover numerical authority/correctness and QA/evidence.
At most2active children; no nested spawning. Parent owns protocol/independent
reconstruction, result launches, disposition and commit; one writer per surface.

Selected checks: affected authority A0/unit lint and named affected contract tests;
contract-derived red then green tests; independent values and derivatives;
typed invalid/nonfinite/singular/capacity/branch tests; exact source/dependency
binding, format, warnings-denied Clippy, isolated dependency audit; genuine
primitive CPU workflow and independent reduction. No authority-suite cohort
changes. Production v2 clauses stay intact; any production behavior/reachability
change triggers critical full regression and is outside intended write scope.
No full-workspace run needed for an unreachable isolated primitive proof.

All source/inputs/checks/frozen executables/raw failures and successful evidence
live in this package. New prototype is not linked from workspace/production.
Use tools/dev/develop and package-owned target; pin environment during work and
release after durable source/binary/evidence custody. No temporary-only source.

## State and disposition

Ran: COMPLETE as a correctly executed negative primitive-cost study. Checkpoints
A–C are complete. Conditional checkpoint D is NOT RUN because the measured cost
prerequisite failed. Production readiness is NOT_ESTABLISHED; no default or
production path was activated. This is a candidate-specific result, not evidence
that Radau or the architecture cannot meet the budget.

science_implementation_status: VERIFIED_ISOLATED_PRIMITIVES.
calibration_evidence_status: NOT_APPLICABLE (numerical diagnostics, no fit).
identifiability_status: NOT_APPLICABLE.

## Measured cost and remaining gap

The frozen daily work hypothesis is 480 stages, 192 residual assemblies,
192 block factor/solves, 60 filter composites and 24 preparations. Support,
exceptional inversion, admission, extrema, event and consumer work remains in
unmeasured reserves. These are actual primitive CPU measurements multiplied by
hypothetical daily counts, **not completed OFE-day or whole-run timings**.

| CPU cost (microseconds) | Warm | Frozen |
| --- | ---: | ---: |
| Measured primitive subtotal | 484.697364 | 504.789635 |
| Unmeasured reserve | 82.8 | 136.4 |
| Conditional total | 567.497364 | 641.189635 |
| Generous ground remainder after ET | 250 | 500 |
| Conditional deficit | 317.497364 | 141.189635 |
| Disposition | FAIL_MEASURED_SUBTOTAL | FAIL_MEASURED_SUBTOTAL |

Maximum per-call CPU over seven repetitions:

| Primitive (microseconds) | Warm | Frozen |
| --- | ---: | ---: |
| Empty control | 0.001214 | 0.001452 |
| Prepare | 0.143043 | 0.140574 |
| Stage | 0.751414 | 0.793397 |
| Residual assembly | 0.221235 | 0.219327 |
| Block factor and solve | 0.310862 | 0.312771 |
| Filter, conversion, one factor and two solves, passive coupling | 0.307049 | 0.307035 |

The complete campaign retains 243 raw rows, doubling calibrations from 256 to
at least 100 ms CPU, seven repetitions per operation/regime, balanced varied
16-input pools and measurement batches of at least 50 ms CPU. All outputs are
consumed through full checksums. This conservative checksum overhead remains
included; neither empty-control nor other overhead is subtracted. Possible
preparation/reserve overlap is at most 3.433/3.374 microseconds and does not alter
the failed disposition. Manual derivative baseline: NOT_MEASURED. No comparison
against an unmeasured manual implementation or generic method-infeasibility
claim follows. Stage evaluation dominates this candidate's measured ledger.

Primary evidence: [raw cost](artifacts/cost-raw.jsonl),
[launch and identity receipt](artifacts/cost-run.json),
[cost reduction](artifacts/cost-summary.json). CPU and wall observations remain
separate in the raw/reduced evidence. Mixed/transition costs, real ET integration,
whole-run scaling, wall budgets and RSS remain unqualified.

## Numerical and validation results

- PASS: 17 focused Rust tests (16 integration, one forced intra-block swap and
  two-RHS factor reuse unit test), [final log](artifacts/focused-final.log).
  Includes exact branch tags, full independent selected-side derivative matrices,
  dry-origin nondifferentiability, invalid/nonfinite/capacity/singular guards.
- PASS: 44/44 physical cases, status PASS_VALUES_AND_SMOOTH_DERIVATIVES:
  32 smooth cases have independent full-coordinate derivatives and 12 boundary/
  mixed cases have independent values. The complementary Rust tests above check
  all 12 boundary derivative fixtures; the physical checker alone does not.
  Maximum normalized value discrepancy is 8.6885508e-6 of threshold; smooth
  derivative discrepancy 3.4237311e-5. Mass-rate residual is zero; maximum
  energy-rate residual is 4.5474735e-13 W/m².
  [Summary](artifacts/physical-run/summary.json), [raw](artifacts/physical-run/raw.jsonl).
- PASS: 187/187 linear witnesses, zero false admissions, FINITE_WITNESS_PASS.
  Maximum normalized algebra discrepancy 0.377268160; maximum scaled reference
  uncertainty 1.6458340e-87. This finite witness set does not establish a universal
  estimator bound, nonlinear support behavior or controller qualification.
  [Summary](artifacts/linear-run/summary.json), [raw](artifacts/linear-run/raw.jsonl).
- PASS: 14 affected root authority tests in
  `joint_native_enthalpy_authority_contract` and
  `land_surface_energy_balance_authority_contract`, nextest run
  `765936b3-0f8c-4216-805d-bcb26524d683`,
  [log](artifacts/authority-contract-tests-final.log). The inherited count of 32
  was not reproducibly identified and is superseded by these named actual 14.
- PASS: [A0](artifacts/authority-final.log),
  [affected unit lint](artifacts/units-final.log), format,
  [warnings-denied Clippy](artifacts/clippy-final.log),
  [release build](artifacts/release-build.log),
  [dependency audit](artifacts/cargo-deny.log).

Independent physical reconstruction binds previously committed Python physics
at the entry commit. Smooth differences use coordinate scales [1,1e5,10,10,10]
and step 1e-5 scaled, normalized tolerance abs 1e-7 + rel 2e-5; values use
abs 1e-8 + rel 2e-11. Closure thresholds 1e-12 kg/m²/s and 1e-8 W/m² are
algebraic verification, not tighter owner output requirements. Full boundary
matrices use independent selected-side three-point differences with scaled
steps 1e-6 and half-step; maximum refinement difference is 0.006752 of threshold,
observational stability evidence rather than a rigorous uncertainty bound.
Independent Decimal affine exponentials use Taylor scaling/squaring at 80/120
digits plus a separate dense Radau/filter reconstruction. Algebra tolerance is
abs 1e-10 + rel 2e-10. No post-result predicate or protocol tuning occurred.

Full-workspace regression: NOT RUN under the predeclared isolated-proof scope.
The detached prototype is unreachable from production; root Cargo manifests and
lock are unchanged. Canonical authority adds experimental NG-RADAU-EXP-002;
production v2 clauses remain intact. No authority-suite cohorts or required-case
bindings changed. The selected checks above cover the actual terminal diff. Terminal whitespace
checking reports only verbatim retained tool-log trailing whitespace/blank EOF
lines; those raw artifacts are preserved unchanged. Source and narrative
whitespace checks pass.

## Independent review and corrections

Two distinct reviewers, independent of author/design and each other, inspected
primary source and evidence: `/root/regime_correctness` (numerical correctness)
and `/root/radau_evidence_qa` (QA, custody and independent cost reduction).

Checkpoint A was admitted only after same-reviewer correction of conserved
filter coordinates, input validation, equality branches, passive coupling,
shared block layouts, frozen pivot scales and complete-component admission.
The admitted expected-red scaffold is retained in
[preimplementation archive](artifacts/preimplementation.tar.gz), SHA256
`9823b0dd1713bb94ac33f054d3a3781bed85236779592b403b6c291e5bdca2cb`, with
[gate receipt](artifacts/preimplementation-gate.json). Failed scaffold attempts
remain logs, not acceptance evidence.

After delegated algebra violated admitted band/scale requirements, the parent
retained [rejected source](artifacts/rejected-algebra-increment.rs) and took
implementation integration ownership. Independent reviewers remained separate.
Corrected shared banded factors, reusable solves, canopy provenance, neutral
geometry and latent-bound overflow guards were verified by the same primary
reviewer. The zero-phase vapor derivative/donor rule was clarified in authority
before implementing that stage; physical value equations were preserved. QA's
cardinality, passive ordering, source binding and complete checksum findings
were fixed before the executed freeze. No source defect remains in terminal
reviews. Both reviewers independently reproduced the cost subtotal and agreed
that D must not proceed. Their only terminal finding was the stale premeasurement
package narrative; this record replaces it. Same-reviewer terminal record verification: PASS from both reviewers; no
remaining correctness or QA finding.

Primary review response, verbatim:
> This is an accepted candidate-specific negative primitive proof. It does not
> establish Newton/support behavior, trajectory or production qualification,
> generic estimator reliability, or architectural infeasibility; the manual
> derivative baseline remains unmeasured. No rerun is needed.

QA response, verbatim:
> Terminal QA: evidence is valid, but package.md must record the actual negative
> cost disposition before closure.

## Source, dependency and environment custody

Entry source is clean main `b73ee41d59c1495194550c7610a44cb5d94622aa` plus the
scoped committed package/authority/navigation diff. The executed
[freeze](inputs/freeze.json) binds 45 source, input, test, authority and evidence
files, SHA256 `ef1c5a179d7a47d02fbd8879d86b77f5b8e3eda5b603045e69fdd589b343a215`.
It verified unchanged before/after campaigns and in both reviews. The exact
[executable](artifacts/native-ground-radau-proof), raw evidence and protocols
are durable package artifacts owned by this repository; retain them with the
study. Narrative/navigation updates are outside the scientific freeze.

Before any candidate campaign, an initial unexecuted freeze was superseded
because root-locked serde_json 1.0.150 failed RustSec 2026-0649/0650/0659.
The isolated crate pins 1.0.157; all other registry dependencies match root.
[Dependency identity](artifacts/dependency-identity.json), rejected lock,
first audit failure and unexecuted freeze are retained. Rebuild, focused tests,
lint and audit passed before the executed replacement freeze. Existing root
dependency exposure remains outside this isolated package and is not repaired;
repository dependency maintenance owns that remaining obligation.

Nix pin `native-ground-radau-proof-20261209` retains toolchain
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49` through
terminal review and custody verification. The package pin was released with
`tools/dev/nix-lifecycle release native-ground-radau-proof-20261209` (exit 0)
after durable custody verification; no continuing pin obligation remains.
Generated target `/workdir/.cache/openwepp/native-ground-radau-proof-20261209`
is disposable cache, not required source custody. No broad cache cleanup.
Scoped local commit only; no push or branch/worktree switch.

Next direction must address practical cost before nonlinear elaboration.
A bounded manual-derivative comparison is an unmeasured option, not an adopted
implementation or established solution. Production admission still requires
nonlinear/support and trajectory evidence, actual completed-run costs and all
release obligations. This completed experiment grants none of those claims.
