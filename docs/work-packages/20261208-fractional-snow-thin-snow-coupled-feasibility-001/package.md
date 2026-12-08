# Fractional snow cover and thin-snow coupled feasibility

## Performance boundary

Deployable speed is prerequisite. Retained targets: native ET 250 µs CPU included
in completed-day cost; representative 10+ OFE mean 500 µs CPU / 550 µs wall per
completed OFE-day; strict/mixed/transition cases 750/1500/2500 µs CPU; ten-OFE
century 182.625 CPU s / 210 wall s; T10/T1 <=12, T19/T10 <=2.2;
RSS <=128 MiB +16 MiB/OFE. Earlier 39.961 µs one-OFE baseline is not headroom.
Prior isolated refreeze control median 87.972025 ms wall, candidate 87.700027 ms,
76,765 accepted/33 rejected trials: no material gain. Those are diagnostic
component costs, not completed OFE-day CPU or representative whole-run costs.
Ran: the frozen necessary-component transition-day study measured **79,652.59375
µs CPU / 79,629.36928125 µs internal wall per completed diagnostic day** (five
processes ×32 days). CPU is **31.861× the 2500µs transition ceiling**, a gap of
77,152.59375µs. This is not a completed OFE-day, representative mean, or full-model
qualification. Component execution itself is unaffordable before adding canopy
physics. See [raw timing and summary](artifacts/timing/summary.json).

Disposition: **COMPLETE — negative isolated feasibility study accepted by both
independent reviewers. Joint production authority and cutover remain HOLD.**
The common-node/fractional-cover diagnostic resolves the tested zero-store defect;
the retained first-order integration strategy does not meet the runtime budget.

## Authorization and intent

Owner requested “scaffold and execute work-package to carry out the next
direction,” adopting the preceding recommendation to establish fractional snow
cover and thin-snow coupling to litter/soil, with cost feasibility first.
Source: main at fd901f092 (clean at entry), repository
/workdir/openWEPP-ecohydrology-reset. Prior package is
[the joint authority/cost study](../20261208-joint-ownership-authority-refreeze-feasibility-001/package.md).

Execute primary-backed model selection, explicit composition with the native
litter/soil owners, conservative boundary/representation reconstruction and a
bounded cost-first feasibility experiment. Canonical amendments, if scientifically
supported, precede contract-derived implementation. Isolated diagnostic code may
explore hypotheses without claiming canonical or production authority. No default
activation or production deployment is included; unrelated dependency/lint repair
and deferred ecology are outside scope. No new branch/worktree is requested.

The rejected binary-full-cover/source-first proposal remains withdrawn. A snow
cover formula or arbitrary small-mass threshold alone is not a complete model.
The joined selection must address cover/history, covered/exposed exchange and
optics, unresolved heat storage/phase, litter contact, source sequencing, and
conservative layer creation/removal. No epsilon heat capacity, discarded mass,
proxy physics, clipping, relaxed acceptance, or hidden fallback is admissible.

## Acceptance and internal sequence

1. Recover exact primary equations and select a complete compatible composition,
   identifying source-backed choices versus open scientific obligations.
2. Freeze meaningful experiment source, inputs, protocol and predicates before
   result-bearing measurements. Assess zero-snow continuity, finite thermal
   storage, area basis, independent mass/enthalpy closure, phase and representation
   changes, and forcing chronology. Include a discriminating replay of the prior
   zero-store counterexample. A component study cannot qualify complete-day cost.
3. Execute one declared scientific campaign plus explicitly named correctness
   reproduction/comparison pairs and timing repetitions. Detailed run allowance
   will be recorded with the frozen protocol before measurement. Preserve first
   failures; correct in-scope defects rather than reclassifying them.
4. If the composition is supported, amend owning contracts before deriving tests
   or production paths; scope further work by observed cost feasibility. If a
   constituent fails, execute bounded diagnosis to a concrete supported decision.
5. Obtain two independent reviews (correctness and QA/evidence); same reviewers
   verify fixes. Reconcile terminal diff and checks before disposition.

No explicit owner time/run budget. Two unsuccessful correction cycles or 60 active
minutes trigger internal reassessment, not an automatic owner handoff. Continue
with a supported in-scope action. A completed negative study remains distinct from
joint-authority acceptance and release qualification.

## Validation selection and inherited debt

Initial write set: this package's record, raw primary/evaluation/probe artifacts,
and active locator. Diagnostic-only work receives source checks, actual workflow
execution, independent numerical reconstruction, custody checks and dual review.
Inspect applicable instructions before new surfaces. Any canonical authority or
production change expands to affected A0/A1/A3, unit/schema/contract and assurance
checks and immediate full correctness regression per testing-and-gate-strategy.
No change to fixtures, required-case bindings, filters or validation policy.

Previous full profile passed 2538/2538; it is unchanged-source evidence, not this
package's new model qualification. Existing debt remains explicit: draft joint
contracts block A0; workspace Clippy has 24 diagnostics in unchanged startup-grid
tests; workspace dependency check has 12 advisories; old isolated probe still has
unsafe-libyaml advisory. Two empirical fixtures remain unqualified outside the
existing full-profile policy. No acceptance waiver or dependency cleanup implied.

## Execution state

Execution and both reviews complete. /root/thin_snow_science supplied design;
/root/thin_snow_impl and /root/thin_snow_repair supplied implementation attempts;
parent integrated corrections and executed the frozen study. Independent reviewers
/root/joint_correctness and /root/joint_qa verified their fixes and final results.
The checkpoints below preserve failures and how they were resolved. Source,
inputs, binary, raw results and reviews remain in this package for local commit;
no remote publication or new environment pin was requested.

### Primary-source resolution in progress

Pinned CTSM source `fdfc03a0abec838ec0b66663a6a2f5e619cd2611` is retained in
[primary-sources/sources.json](artifacts/primary-sources/sources.json). Parent
retrieval independently matched all five adviser hashes. Source layer creation
uses `frac_sno*snow_depth >= 0.01 m` (tile-average depth), not covered-patch depth;
tiny fresh snowfall therefore remains unresolved despite finite covered depth.
The technical note's shorthand must not be read as the opposite branch rule.
Source air-temperature initialization of new layers is not adopted as a
conservative remap. Adviser is deriving an explicit first-law mapping with the
existing litter as upper ground thermal node. This is hypothesis/design work,
not yet canonical acceptance.

Intent is implementation of an isolated feasibility diagnostic and assessment of
science admission; no empirical calibration. All diagnostic fixture inputs are
ASSUMED_FOR_EXECUTION, DIAGNOSTIC_ONLY, not observations or fitted parameters.
Current science_implementation_status=AUTHORITY_MISSING for the complete joined
production model; calibration_evidence_status=NOT_APPLICABLE for this diagnostic
study; identifiability_status=NOT_ASSESSED. No data limitation is used as an
implementation hold.

### Selected diagnostic composition

The adviser selected the common litter/snow thermal node, exact history-consistent
fractional cover, and enthalpy-conserving representation transfers. See
[attributable selection](artifacts/science-selection.txt). Source nonconserving
Tair layer initialization and history fraction floors/caps are explicitly rejected,
not silently ported. The selection is a primary-backed hypothesis with stated
first-law inferences; the current diagnostic is not canonical production authority.

Implementation checkpoint: std-only Rust diagnostic, one finite litter node and
one finite dry-soil receiver, actual paired Napoly conduction, prescribed external
surface heat, actual precipitation enthalpy, and labeled snow/litter phase changes.
Retain first-order step-doubling accuracy (mass 1e-9 kg/m², energy 1e-6 J/m²,
relative 1e-8, max60s), finite storage, and no epsilon state. Test representation
remaps independently; no implicit claim of a complete resolved multilayer model.
Only prescribed boundary heat is used; finite-depth optical closure, vapor cover
history and full canopy/resolved transport remain unqualified. This deliberate
necessary-component screen precedes expensive full-model elaboration.

Prospective allowance: focused edit-loop tests; one frozen scientific campaign,
one independent correctness reproduction, and five timing batches with fixed
amortization count declared before timing. Every timed cost is normalized by
completed 86400s diagnostic days, not transitions or proposals. Keep launch-inclusive
CPU and internal wall distinct. Assign case class before measurement: a transition
day is compared to its 2500µs CPU ceiling; a single transition case does not alone
establish the representative 500µs mean. A fast incomplete component is only a
necessary-condition result. Cost failure triggers bounded diagnosis/reassessment
before further solver elaboration, preserving the owner's speed prerequisite.

Independent correctness reviewer /root/joint_correctness is inspecting selection
and will reconstruct outputs. Adviser /root/thin_snow_science authored design and
cannot accept it. Implementer /root/thin_snow_impl owns diagnostic source.

### Premeasurement review corrections

Correctness reviewer found four actionable prefreeze issues: stale 500µs rejection
wording in experiment mechanics; missing cover reconciliation after immediate
source-driven melt; unspecified S-only cover/volume identity; and incomplete
cross-package primary-source custody. All accepted. Parent clarified chronology,
S-only cover and fixed diagnostic density in science-selection, and added exact
committed PDF/HTML paths and hashes to the primary manifest. Implementer owns
protocol correction and executable sequencing tests; reviewer verification pending.

Parent inspection additionally rejected initial test claims based only on total-H
self-consistency, a nominal unequal-temperature test using a common temperature,
and an inadmissible initial mixed liquid/ice state below freezing. These are edit-loop
findings; neither the initial 5-test pass nor unimplemented comparisons establish
scientific acceptance. Require actual different-temperature remap, entropy/poison,
trajectory convergence, and separate owner/phase error operands. Preserve edit-loop
failures before result-bearing freeze.

### Internal reassessment

The implementer returned two incomplete checkpoints with only 5 then 4 focused
tests and no day controller. Parent rejected these as completion boundaries and
explicitly resumed the full assigned deliverable. Evidence shows concrete work
remaining, not a scientific impossibility: complete prescribed-heat diagnostic,
actual Napoly series resistance, cover update sequencing, phase-wise error control,
86400s day workflow, independent unequal-T remap/entropy and refinement tests.
No budget/owner stop was supplied. Continue this supported in-scope action.

Reviewer also found inverse-history floating loss for an overbroad N>0 draft
domain. Accepted correction binds source N=200/min(10,sigma_topo), hence N>=20,
and diagnostic N20 ASSUMED_FOR_EXECUTION. Preserve first failing exploratory
scan; rerun within the primary domain and verify guards. No result-bearing
protocol has been frozen or timed yet.

Second internal reassessment: original implementer again stopped on a routine
float-literal compile error, delivering a shortened replacement with forbidden
clamping, mixed-unit error norm, missing source enthalpy, and incorrect forcing
chronology. Parent rejected it, preserved its exact bytes in
artifacts/failed-attempts/incomplete-probe.rs.txt, and reassigned complete repair to
/root/thin_snow_repair. There is a supported selected-model implementation path;
these implementation failures do not justify a science HOLD or an owner handoff.

### Complete executable checkpoint

Repair delivered the full day workflow but returned before all declared
representation/zero-store tests. Parent took integration ownership, added the
missing cold remap/expansion roundtrip on both sides of V=0.01m, partial immediate
source-melt reconciliation, and continuous r=1/melt-opportunity=1.2 zero-store
refinement against the prior binary-cover poison. Source uses continuous native
solid receipts with donor ci2106 and recipient cs2100, finite litter capacity
2600.1 J/m²/K from explicit geometry/material inputs, and actual Napoly resistance.
Scenario matrix now distinguishes correctness cases from the timed transition day.

Ran: pinned warnings-denied optimized Rust test workflow passed 9/9, raw
validation/focused-1.stdout and stderr retained. Zero-store covered exposure
converged to zero (n512 and n1024 exactly zero in this fixture), while the rejected
binary support stays5/6s. A separately built executable completed86400s and printed
phase, cover/history, exact source and surface ledgers, and all proposals; output
validation/diagnostic-check.stdout is functional feedback, not the timing campaign.
Build log and rustc identity are retained. Earlier worker compile/test claims
without raw files are not acceptance evidence; these parent runs replace them.

Prepared experiment-custody.json binds12 source/build/input/binary artifacts and
exact commands before timing. First preparation tried an incorrect Nix path and
failed before producing custody; corrected to tools/dev/nix-toolchain. Both original
reviewers are checking this substantive source/output/protocol cut. No canonical,
production, dependency, test-inventory or validation-policy files were changed.

### Reviewer-owned controller correction before measurement

Correctness review blocked timing: f and Wmax are persistent flux-controlling
state, but the initial error norm omitted them; it also omitted the separately
covered heat ledger. Reviewer's independent replay changed work by35.5% and final
external energy by0.858J/m². Accepted and repaired before any timing campaign.
The corrected norm includes f with abs K*mass_tol=1e-10 (dimensionless fresh-cover
sensitivity), Wmax with the existing mass tolerance, and covered heat with the
existing energy tolerance, all retaining relative1e-8. Negative/nonfinite source
rates now fail instead of silently becoming zero. Dormant zero-rate source
 temperature is explicitly not evaluated. Updated protocol/scenarios/custody
record this stronger, complete-state admission; no tolerance was relaxed.

Ran: corrected source 9/9 tests and warnings-denied test Clippy passed in
validation/controller-fixed.*; updated one-day functional output is retained.
The initial missing-controller output stays available as failed premeasurement
evidence. A preceding test Clippy failure on a constant assertion was repaired
with a compile-time assertion, retaining the check; its raw failure is preserved.
All source changes precede the result-bearing freeze and remain under same-
reviewer verification. No formal five-process timing has run yet.


## Final results, disposition and next direction

Ran: all five frozen processes completed 32 full 86400 s diagnostic days with empty
stderr, identical non-clock output and unchanged 12-file custody. CPU samples
79,652.594 /79,607.813 /80,745.656 /79,418.031 /79,702.219µs/day give median
79,652.59375µs/day. Each day has 391,650 carrier evaluations, 65,512 accepted and
65,038 rejected trials; carrier=3*(accepted+rejected). No run was discarded or
retuned. Internal wall is separate from launch-inclusive CPU/process wall. Peak
child RSS 20,296 KiB is an isolated-process observation, not full-model qualification.

[Cost diagnosis](artifacts/cost-diagnosis.json) identifies 49.82% rejected trials.
Equal-cost-per-carrier arithmetic would still estimate 39.97ms/day after removing
all rejected trials. That is explicitly an illustration, not a measured
optimization or rigorous lower bound. A payload or rejection-only cleanup cannot
be claimed to close the gap. There is no speedup comparison with the previous
~88ms refreeze fixture: its inputs, scope and denominator differ.

Independent reconstruction passes: mass residual 5.98e-13kg/m²; joint energy
residual -3.62e-7J/m²; actual native-source enthalpy, paired soil transfer, endpoint
cover/history and volume reconstruct. The continuous-zero test's weighted snow
exposure tends to0 instead of retaining binary-cover 5/6 s. Nine focused tests,
standalone runtime/test warnings-denied Clippy and formatting pass. Reviewer
rebuilt the exact binary and reproduced outputs. See
[correctness review](artifacts/correctness-review.md),
[QA review](artifacts/qa-review.md), and
[validation record](artifacts/validation/checks.json).

**Current first-order candidate is not deployable.** Next direction is a bounded
numerical-cost study that reduces required coupled integration work while
retaining the conservative common-node model, all phase/cover/history/cumulative
flux error operands, and existing accuracy. Compare a scientifically justified
higher-order/conservative integration strategy against independently solvable
limits before adding costly canopy/optical detail. This is a recommendation for
owner adoption, not a new production method, fallback chain, or successor execution.

Full finite-depth optical closure, vapor-driven cover history, resolved snow
geometry/transport, coupled canopy chronology, representative parameter provenance,
canonical admission, full-model empirical/cost qualification and atomic default
cutover remain unfinished. This package does not clear A0 or either whole-release
milestone. Production/defaults and canonical science contracts are unchanged.
The diagnostic is implemented; complete-model science_implementation_status remains
AUTHORITY_MISSING, calibration_evidence_status=NOT_APPLICABLE for this diagnostic
study, identifiability_status=NOT_ASSESSED. No empirical calibration is claimed.

Terminal diff consists only of this isolated package plus active/history navigation.
No production/contract, Cargo manifest/lock, dependency/toolchain, test inventory,
required authority fixture, generated assurance or validation-policy changes.
Therefore full-workspace regression, dependency audit and assurance regeneration
are not new increment requirements for this bounded diagnostic. Existing global
lint/dependency/empirical failures remain qualification debt; no waiver is created.

Retention owner is this package until a successor accepts custody. Frozen source,
inputs, primary evidence, binary, toolchain/build identity, failed attempts and
reviews are durable here; exact base is in experiment-custody.json. Source can be
rebuilt from that base plus the scoped commit without a mutable /tmp tree. Temporary
PDF renderings and generated Python cache were removed; /tmp test binaries and
metadata are disposable. No package-specific Nix GC root or long-lived build cache
was created; versioned Nix inputs and the measured binary are retained. Local
commit only; no push or remote-recoverability claim.


Final custody check: all 12 frozen hashes remained unchanged, package/locator links
resolve, and no generated Python cache remains. The full staged whitespace check
reports 483 diagnostics, all in exact pinned external Fortran bytes or verbatim raw
compiler/test output. Those bytes are intentionally preserved; authored-source
and documentation whitespace checks pass. Both results are recorded in checks.json;
no source hash, raw result or global validation policy was altered to suppress them.
