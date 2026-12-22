# Route native hillslope runoff through the watershed runner

## Delivered and reproduced, 2026-12-22 UTC

**Complete for the opt-in liquid watershed case.** Qualified 8984c3567
was merged on main via 9c6351d9c. Both original independent reviewers
cleared the [fresh reproduction](#production-merge-and-fresh-checkout).
The supervised event added 0.235685981 m³ at the public outlet relative
to the control. The qualified two-day jobs took 8.464 and 8.323 seconds
wall time. Runtime is non-blocking here. See the [daily results and cost
limits](#two-day-results-from-the-actual-supervisor) and
[final disposition](#final-disposition). All ten inherited dependency
findings still block adoption and release. Legacy Direct remains the default.

The dated decisions below retain their historical status.

## Source delivery decision, 2026-12-22 05:10 UTC

**Qualified for source delivery. Fresh production reproduction pending.**
[Qualification and daily results](#qualification-of-8984c3567) show
0.235685981 m³ of additional outlet flow in the supplied liquid experiment.
All 3,223 selected tests passed. Legacy defaults and exclusions remain.
All ten inherited dependency findings still block adoption and release.
The earlier decisions below record their original status at the time.

## Principal decision, 2026-12-22 00:52 UTC

**Execution resumed under owner rebudget. Production remains on HOLD.** The prior
7.9826 active hours remain charged. The principal allocates eight additional
active hours for corrections, verification and delivery. This is a planning
estimate with reassessment every hour or two failed cycles. Count concurrent
work once, initially count all elapsed time from 00:52 UTC. No earlier unused
time rolls over. Runtime remains non-blocking. Retain every acceptance item,
the protected control, defaults, exclusions and ten inherited holds.

Resume at local 5b17e899 on unchanged remote a2a4bea2. The completed
[full regression](artifacts/qualification-hold-02/full.log) ran 3,215 tests,
3,201 passed, 14 failed and 42 skipped. The previous budget guard stopped
later checks after doctests. [Correctness](artifacts/correctness/terminal-capsule-review-06.txt)
and [triage](artifacts/correctness/full-regression-triage-07.txt) remain open.
Preserve the prior [stop record](artifacts/terminal-disposition-01/active-stop.json).

Allocate roughly two hours to V4 and terminal transaction integrity, three
to witness, classification, normalization and missing restart/publication
coverage, then three to independent review, correction, qualification and
source delivery. First sole Rust writer is /root/restart_repair for both
V4 failures and two retry findings. Principal owns integration, storage,
evidence and validation coordination. Require focused failure and recovery
runs, existing frozen predicates and controls, all original checks below,
including critical full workspace, an authentic event/control pair and restart
on final source, and one fresh merged-source build and reproduction. Retain
failures, rerun affected checks after corrections and recheck the terminal diff.
Use the original independent reviewers for fixes. Stop publication on any unmet
acceptance. Only the obsolete dispatcher deadline is superseded.

Deliver a reproducible snow-free
two-day native hillslope job whose actual PASS file is accepted by the
watershed supervisor and drives a measurable channel outlet response.
Keep the qualified two-OFE crop path, external canopy boundary, C3 exclusions,
legacy defaults and all ten dependency adoption/release holds. Runtime
remains non-blocking. No general erosion calibration or default cutover.

**Review at 11b747fa3.** The [previous delivery](../20261220-native-connected-hillslope-001/package.md#terminal-closure-and-fresh-checkout-reproduction)
qualified source f52da890e with 3,195 tests passing and 42 skips. Planning
verification rehashed all 20 daily files from each build against the
[comparison](../20261220-native-connected-hillslope-001/artifacts/fresh-versus-qualified.json).
The [independent budget](../20261220-native-connected-hillslope-001/artifacts/fresh-reproduction-01/reconstruction.json)
records 2,851.9527 kg transferred internally, 37.3861 kg lost at depth and
only 2.0613e−7 kg at the hydraulic outlet. Preserve that control unchanged.
It cannot establish a meaningful runoff event. Supplied runs currently
leave output_pass empty. The supervisor rejects a missing inventory.

## Budget and order

Last acceptance checkpoint was 81.5681 active recovery hours plus unobserved
publication time. Proposed ceiling on commissioning is eight additional active
hours, including review and validation. No rollover or automatic extension.
The largest uncertainty is whether the native event can supply every
required hydraulic and sediment field without invented values.

| Active hours | Target |
| --- | --- |
| 0–1 | Freeze the outlet field map and positive event. Reproduce the missing producer or first unsupported operand. |
| 1–4 | Connect the authoritative outlet to the existing PASS writer and run the actual watershed consumer. |
| 4–6 | Verify downstream response, independent balances, restart and negative controls. |
| 6–8 | Reserve for review fixes, regression and source delivery. |

Apply [bounded execution](../../standards/bounded-agent-execution.md).
Record UTC, active increments, waits, assignments, remaining effort, first
failure and next decision here. Count overlaps once. Reassess after two
failed cycles or 60 active minutes. At four hours without an end-to-end
transfer reassess feasibility and change approach. Stop implementation at
eight and preserve recoverable work. Reuse unchanged evidence by identity.

## Begin with the qualified control

Use a clean current origin/main checkout. Preserve unrelated worktrees.
Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Discover
nearest instructions before edits. Record actual base, paths, source and
binary identities, controls, predicates and selected checks before measuring.

```bash
set -eu
git merge-base --is-ancestor 11b747fa3 HEAD
git status --short --branch
old=docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected
(cd "$old" && sha256sum -c <<'SUMS'
1e8e4b21ef18b4274ee69ce41273f73f9a0c52d0c3d324f2a5ea2d29235e8174  case.run
093e08d599656be5e730f5a237eacf31e08e706e83a3536566d128499d25f9d0  input.json
SUMS
)
run=$(mktemp -d)
echo "$run"
cp "$old/"{case.run,input.json} "$run/"
tools/dev/develop bash -eu -c '
  tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill --bin openwepp-cli-watershed
  "$CARGO_TARGET_DIR/release/openwepp-cli-hill" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
' bash "$run"
```

## Implementation and acceptance

1. Trace supplied_native_runfile.rs, hillslope/02_output_and_climate_helpers.rs,
   04_direct_publication.rs, watershed_supervisor.rs and the actual binary
   reader and routing owner. Inspect tests/fixtures/watershed for a supported
   receiving network. Verify format, dates, contributing areas, hillslope
   IDs, required channel inputs and particle metadata before writing code.
   Freeze a separate source-backed liquid event with material lower-OFE
   export and its comparison case. No tuning of the qualified control.
2. Bind SC-NATIVEGROUND-001, SC-NATIVEPARAM-001, SC-RUNOFFPART-001,
   SC-OFEROUTE-001, SC-ROUTE-001 and applicable water balance, sediment and
   binary interface authority. Record field, support, unit, denominator,
   sign, provenance, receiver and authoritative role. Confirm or amend
   contracts, capture failing derived tests, then implement. Preserve the
   [solver standard](../../standards/numerical-solver-architecture.md).
3. Derive surface and subsurface volumes separately. Exclude internal
   runon, deep loss and plant uptake. Derive peak and timing from qualified
   event operands. Never substitute a daily mean for peak flow. Use actual
   particle and sediment producers or an explicitly authorized physical
   no-sediment regime. Reject missing required fields. No fabricated zeros,
   fixture branches, duplicate surface routing, fallback or relaxed limits.
4. Run real CLI and supervised worker through PASS generation, inventory,
   decode, channel routing and public outlet readback. Verify actual process
   entry, source identity and chronology. Independently reconstruct event
   and two-day water volumes, channel storage, losses and outlet response.
   Retain hillslope heat closure without claiming downstream energy transport
   where the interface lacks it. Include wrong area, duplicated internal
   flow, swapped surface/lateral, peak, time and cancellation mutations.
5. Exercise trusted midnight restart, late worker failure, final retry and
   corrupt, truncated, stale, duplicate and foreign PASS files. Require
   preserved committed outputs, no partial accepted inventory or replay,
   and equal uninterrupted/resumed scientific results. Preserve connected,
   wheat, dry and snow controls. Record exact input paths, commands, PASS
   location, daily result table and measured CPU and wall costs.

Critical change. Run [applicable commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with actual base and touched contracts. Include focused producer/consumer
and binary interoperability tests, A0/A1/A3, schema, units, binding,
authority, anti-evasion, auth11, formatting, strict lint, doctests, applicable
security checks and immediate full workspace correctness. Freeze source,
HEAD and index during full runs. Require independent Rust/science and QA
reviews with reviewer verification of fixes. Reconcile the terminal diff.
Push qualified source and reproduce from a fresh checkout. On HOLD preserve
the first failing operand and recoverable work. A parsed file alone cannot
close this package. Update the [roadmap](../../ROADMAP.md#functional-model-recovery).

## Commissioned execution, 2026-12-21

Implementation intent: native outlet-to-PASS-to-channel delivery under the
owner's eight-active-hour ceiling, including independent review, critical
validation, production publication and fresh-checkout reproduction. Runtime
is measured but non-blocking; defaults, C3 exclusions and all ten holds remain.
Start conservatively accounted at 16:37 UTC; no excluded waits yet. Previous
shared effort is 81.5681 active hours plus unobserved historical publication.
Clean fetched base is `a2a4bea2b7953099ca5ee251a5d5237d70862a4e` in
`/workdir/openWEPP-native-watershed-20261221`; unrelated original checkout is
preserved. Source custody belongs to the principal through disposition.

Initial assignment: `/root/implementation` (implementer role) traces the native
outlet, binary writer and receiving watershed, supplies the operand map and
source-backed event before production edits. Parent owns this record, baseline
execution, integration and validation planning. No nested delegation. Initial
reassessment is due within 60 active minutes or two failed correction cycles;
four-hour end-to-end and eight-hour hard boundaries remain binding.

Selected validation: unchanged connected control first; then focused derived
producer/consumer tests and one authentic positive/comparison pair per entry
point; independent water/heat reconstruction; restart, failure/retry and malformed
PASS controls named above; wheat/dry/snow controls; scientific admission,
contract schema/binding/units, A0/A1/A3, anti-evasion/auth11, formatting, strict
workspace Clippy, doctests, placeholder/assurance and applicable security checks;
exact frozen-source full workspace correctness. Two independent complementary
reviewers verify fixes. Qualified source alone may be merged/pushed, followed
by a separate-checkout build and reproduction. An unmet criterion remains HOLD.
Initial paths are the package, runner supplied-native/PASS publication and
watershed consumer surfaces named above; implementation reports exact extensions
and applicable contract sections before edits. No result predicate is relaxed.

Baseline run allowance: one build and unchanged two-day connected CLI run,
with byte-identity comparison to previously qualified daily outputs and explicit
inspection of the missing PASS producer. Use durable `artifacts/baseline-01` and
caller-owned `/workdir/.cache/openwepp/native-watershed-20261221-target`.
Retain binaries and raw evidence until package closure/recovery obligations end.

### Baseline checkpoint, 16:44 UTC

Ran: clean-base release build and unchanged connected CLI succeeded. Both
connected-pair daily JSON hashes match prior qualified/fresh delivery exactly;
no HBP file exists. [Comparison and binary identities](artifacts/baseline-01/comparison.json)
and [execution/timing log](artifacts/baseline-01/retry.log) retain evidence.
Whole two-day execution: 6.10 user + 0.08 system CPU seconds; 6.20 wall seconds.
Build: 2m02s. Source was unchanged throughout; only this narrative was edited.
Initial Nix entry failed before build because `/tmp` was full
([first error](artifacts/baseline-01/execution.log)); the explicit retry used
`TMPDIR=/workdir/.cache/openwepp/native-watershed-20261221-scratch` both outside
and inside `tools/dev/develop`. No files were deleted. `/workdir` had 39 GiB
free at admission. Pinned Python validation dependencies installed in this
checkout's ignored `.venv` ([log](artifacts/python-environment.log)).

Static: successful supplied-native paths return empty `output_pass`;
`watershed_supervisor.rs` requires binary HBP, not the PASS Parquet projection.
SC-INFILE-HBP-001 sections 3a/8 authorize maximum hourly mean peak from actual
hourly volumes, not daily mean. Native terminal WB14+TopSaturation surface and
Lateral exports are distinct; groundwater-reservoir `gwbfv/gwdsv` may not be
filled with native lateral/deep-loss aliases. Existing native V4 has no sediment
or particle producer, while EVENT inventory requires these operands. This is
the first scientific-interface gap; no substitute values were introduced.
`/root/interface_science` is assigned the named sediment-regime/interface
adjudication; it is an adviser, not an acceptance reviewer. Implementer continues
consumer chronology, required-state and positive-event feasibility extraction.

Effort checkpoint: conservative 0.1167 active hours (16:37–16:44 UTC), overlaps
counted once, no excluded pure waits. Remaining package ceiling 7.8833 hours;
shared recovery total 81.6848 active hours plus historical unobserved publication.
All implementation and downstream acceptance remain pending.

### Principal decisions and positive-event protocol, 16:47 UTC

Ran: actual watershed CLI with the unchanged native control and the supported
p102 single-channel wrapper rejects before worker launch:
`CLIWAT-E-044 ... missing string inputs.soil`.
[Negative execution](artifacts/baseline-watershed-01/execution.log) and
[input identities](artifacts/baseline-watershed-01/inputs.json) retain the first
failure. This wrapper is only a negative diagnostic, not an area/date-qualified
receiving network. No source soil placeholder was supplied to bypass admission.

Adopt existing canonical Wave1 sediment integration for feasibility/design;
reject assigning zero sediment merely because no native producer exists.
The science adviser found that zero erodibility is outside existing positive
parameter domains; an actual physical no-sediment route would need rain-free,
zero mobile-sediment and subcritical-shear proof, not a model-off switch.
Implementation will map real operands/carry and estimate the bounded route before
production edits. Profile-specific truthful native HBP snapshots, distinct
lateral transport and ordered two-day consumption are required; legacy profile
validation remains binding. No numerical method or scientific acceptance relaxed.

Freeze a separate hydraulic feasibility pair before measurement: preserve the
prior p4.cli May 9/10 source rainfall and canonical caloric receipts, apply it
independently to both lanes in the positive arm, and initialize both at the
already-qualified sufficient four-cell soil state (theta=.25). Keep unequal
100/250 m2 areas, 10/25 m lengths, .1 slopes, distinct ownership, weather,
external canopy and biology. The matched comparison omits only lower local rain
while retaining that wet initial state. These are explicit modeled execution
assumptions, not site observations or calibrated parameters. Original connected
inputs remain byte-identical. Positive predicate: lower terminal surface export
(WB14 plus TopSaturation, excluding lateral) exceeds 0.001 m3 on at least one
day; positive-minus-comparison surface export must exceed 0.001 m3 on at least
one day, with all unchanged native kg/J closure predicates. One baseline CLI
execution per arm is authorized for feasibility, not sediment/PASS acceptance.
All rain mass/H/T are copied unchanged from the existing canonical external
producer results under the declared spatially uniform forcing assumption;
identity fields remain lane-specific. No result-based input tuning is authorized.

### Hydraulic feasibility and adapter decision, 16:51 UTC

Ran: both frozen water arms complete on baseline binaries, with unchanged
execution identities. Positive whole-job wall/user/system seconds:
10.768833/10.704239/.046298; comparison:6.139075/6.071699/.044548.
Positive day-one terminal surface export is9.96837381107047 m3 versus
comparison .2356890197912482 m3; the prospectively frozen magnitude/difference
predicates pass. This is water feasibility only, not full acceptance.
See [input preparation](artifacts/prepare-event.py), [frozen input identities](artifacts/event-inputs.json),
[positive execution](artifacts/positive-water-01/result.json), and
[comparison execution](artifacts/comparison-water-01/result.json).
The inherited independent reconstruction rejects exact budget equality for
three arm-days solely at `mass_bound_kg`, by 1.0842e-19 to1.6263e-19 kg;
all other reconstructed budget/storage/flux fields agree. Preserve this failure
in [diagnostic differences](artifacts/water-oracle-diagnostic.json).
`/root/qa`, independent of source/design authors, owns cause analysis and any
justified oracle correction with unchanged physical tolerances. No acceptance
was obtained by skipping the comparison.

Static adviser `/root/interface_science` finds existing Wave1 physical equations
sufficient in principle. Adopt the equal-width native alias map, subject to
contract-first integration and independent acceptance:

| Operand | Support/unit/basis | Authority and receiver |
| --- | --- | --- |
| Native surface volume V | each OFE/hour, m3; WB14+TopSaturation mass /1000 times local area | native accepted receipts; Wave1 only; excludes lateral, internal double counting, deep and uptake |
| Width W | m; require A_i/L_i identical across both OFEs | actual supplied area and local slope length; no inferred cumulative area |
| runoff, peakro | m and m/s; V/A, (V/A)/3600 | native hourly uniform support into canonical Wave1; no daily-mean peak |
| efflen/slplen, effdrn | local L_i metres,3600 seconds | explicit native alias binding; qout=V/(3600 W), runoff*efflen=V/W |
| Upstream sediment intake | same-hour surface qout, sediment discharge, class fractions, end coefficients | actual upstream Wave1 result; next OFE only; lateral remains native WB14 ingress, never synthetic sediment inflow |
| Soil/particle/cover/root/roughness | actual source-defined per-OFE and current daily state | reuse canonical seed/adjustment producers, require complete explicit source bundle; no active defaults |
| Erosion carry | per-OFE ordered hours/days | consolidation, disturbance age, frost and rill-width owners; restart must retain custody |
| HBP event | lower-OFE hourly surface, max-hour peak, rectangular duration; chain D/P and terminal sediment | existing binary interface with explicit versioned native profile, truthful snapshots and separate lateral |

The initial implementer estimate is11–18 additional hours for all interface,
state and integration work, exceeding the remaining ceiling. Principal decision:
continue a bounded feasibility/implementation checkpoint using existing source
seed builders and canonical Wave1 functions, seeking actual adapter evidence
within90 active minutes; reassess on a concrete operand/code blocker within20
minutes. Full package acceptance is unchanged. No invented no-sediment profile,
no solver rewrite, no duplicated surface routing and no default cutover.
The adviser is not an independent acceptance reviewer. Two independent reviews,
full validation, production delivery and fresh reproduction remain outstanding.
Effort: conservative .2333 active hours elapsed since16:37;7.7667 hours remain.

### Independent hydraulic QA, 16:53 UTC

Reviewer `/root/qa` (`rust_qa_reviewer` role), independent of source and design
authors, inspected baseline source a2a4bea2b, frozen inputs, original caloric
source artifacts and both actual outputs. [Original response](artifacts/qa/hydraulic-review.txt):
no findings within hydraulic feasibility; whole-package qualification remains
open. The [QA-owned v3 reconstruction](artifacts/qa/connected-water-reconstruction-v3.py)
corrects only the mass-bound operation order: multiply and add the two
area-scaled uncancelled scales before applying the relative term, then add
the combined absolute area term. It retains all independent schema, actual
storage/flux, transfer, per-day and cross-day physical checks and tolerances.
Both [positive](artifacts/qa/positive-reconstruction-v3.json) and
[comparison](artifacts/qa/comparison-reconstruction-v3.json) strict audits PASS.
Parent inspected that sole wrapper arithmetic change and retained the original
failure evidence. QA confirms exact input/output hashes, run identity, source
caloric custody, unequal areas, wet initial state and the response delta
9.73268479127922 m3. No PASS, erosion or watershed acceptance is implied.

### Initial independent correctness findings, 16:59 UTC

Reviewer `/root/correctness` (`rust_code_reviewer` role), independent of authors
and adviser, inspected base a2a4bea2b plus the initial rev28/65 draft and
canonical/legacy sources. [Original static review](artifacts/correctness/contract-review-01.txt)
blocks activation on six findings: true same-hour fractions/coefficient custody;
actual rainfall-dependent daily roughness instead of static rrinit; explicit
staging/atomic composite checkpoint schema; terminal lateral receiver with no
surface/groundwater alias; duplicate INV-SED-018; and ambiguous ratio-only
geometry wording. Principal accepts these obligations. New native hourly
upper-then-lower quantum execution was already planned to address the first;
existing day-aggregate adapter cannot satisfy it. The new ID019 and individual
length/width/area wording are drafted, awaiting same-reviewer verification.
Daily roughness must use pinned `soil.for` and SC-SOIL-001 INV001, not a
static approximation. QA is reviewing complementary testability/compatibility.

The descriptor production scaffold was drafted before its red-derived tests;
this is a sequencing defect, not red-test evidence. Preserve the draft, run
meaningful tests-only against the preimplementation source, then restore and
verify the actual implementation. Parent's earlier allowance for scaffolding
was not a contract-first waiver. No production acceptance is claimed from the
implementer's reported cargo check; retained command/log evidence is requested.

The [fixed qualification commands](artifacts/qualify.sh) are adapted to this
base and include binary/parser/watershed consumers and all three release
executables. Shell syntax passed; qualification itself is NOT RUN. Exact
baseline binaries are additionally retained at
`/workdir/.cache/openwepp/native-watershed-20261221-baseline-binaries` with hashes
identical to baseline evidence; the mutable build target can now be reused.
Short package-owned scratch `/workdir/nwh21` avoids Unix-socket path limits.

Environment custody: package-owned Nix pin `native-watershed-20261221` retains
toolchain `8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`.
Principal owns the pin, source, baseline binaries and raw evidence until final
qualification/reproduction or a documented continuing recovery obligation.
Release only this package pin when its obligation ends; unrelated pins remain.

Independent QA's [initial contract review](artifacts/qa/contract-review-01.txt)
also blocks the incomplete composite/profile/roughness/hourly-custody authority
and discarded descriptor scaffold. It confirms the draft invariant-ID and
individual-geometry wording fixes, but these are not implementation acceptance.
The implementer acknowledged the earlier cargo-check log was not retained;
its reported pass is excluded from package validation evidence.

Ran: the new roughness test target reached compile-red (exit101, unresolved
import `crate::erosion_daily_random_roughness`); no test executed. Original
command was `TMPDIR=/workdir/nwh21 CARGO_TARGET_DIR=/workdir/.cache/openwepp/native-watershed-20261221-target tools/dev/develop bash -lc 'export TMPDIR=/workdir/nwh21; cargo test -p openwepp-hillslope-orchestrator daily_random_roughness_matches_soil_for_decay_floor_and_underflow_branch --lib'`.
[Retained first log](artifacts/roughness-red-01/output.log). This proves the
producer API was absent, not an executed scientific invariant result. Subsequent
checks must use focused Nextest, with target/scratch exported inside the pinned
non-login shell and actual toolchain/command/exit/test-count evidence retained.

Ran: exact baseline roughness producer's focused Nextest executes1 test:
1 PASS,1001 skipped (exit0); [retained green log](artifacts/roughness-green-01/native-watershed-roughness-green-nextest3.log).
Command: `TMPDIR=/workdir/nwh21 tools/dev/develop bash -eu -c 'export TMPDIR=/workdir/nwh21 CARGO_TARGET_DIR=/workdir/.cache/openwepp/native-watershed-20261221-target; cargo nextest run -p openwepp-hillslope-orchestrator -E "test(daily_random_roughness_matches_soil_for_decay_floor_and_underflow_branch)"'`.
The implementation uses pinned `soil.for:513-541` decay/floor/underflow branches,
`scon.for:565-585` source clay/organic decay coefficient, prior cumulative rain,
and actual source-total buried residue. This is focused intermediate evidence;
independent fix verification and integrated state/adapter acceptance remain open.
A [runner cargo-check log](artifacts/roughness-green-01/native-watershed-roughness-check.log)
is now retained (exit0); it is compilation evidence only. Intermediate green
attempt logs are retained in the same directory, without treating them as final
source qualification.

### Bounded physical qualification decisions, 17:20 UTC

Static: [independent correctness](artifacts/correctness/physical-profile-review-01.txt) reviewed the proposed receiver and erosion
selection against pinned `trnlos.for`, `wshirs.for`, `wshchr.for` and the actual
native hour producer. Neither decision is runtime acceptance. The first-hour
checkpoint remains due at17:37 UTC; no full native erosion/PASS result exists.

Select the already-frozen wet lower-rain-excluded arm for native erosion/HBP
qualification: `inputs/handoff-comparison/input.json`, identical to the frozen
comparison hydraulic input. Its measured baseline terminal surface volume is
.2356890197912482 m3 on day1. Preserve the both-rain positive arm as hydraulic
feasibility evidence only. The protected original dry-lower control remains
unchanged; wet-versus-dry is a state-response comparison, not an isolated test
of handoff presence. Handoff acceptance requires direct operand/custody
reconstruction. Freeze the adapter predicate before erosion measurement:
material terminal surface volume greater than .001 m3; exact two-day chronology;
authentic sediment producer and separate lateral delivery; independently closed
water/sediment and real PASS/public-outlet custody. No post-measurement tuning.

The opt-in adapter must reject nonzero lower local rain. Actual WB14 Q provides
legacy excess time support; local rain supplies intensity independently.
TopSaturation contributes surface qout only. Upper/lateral arrivals never become
rain intensity or sediment inflow by alias. Lower interrill intensity/supply
must be zero while incoming sediment rill transport/deposition remains active.
The canonical day event gate and upstream-inflow activation precede hourly
passby-exempt solves; full reinfiltration must retain incoming deposition.
This proof does not establish general simultaneous local rain and runon.

Adopt a new explicit, closed impermeable experimental channel profile, subject
to contract-first implementation and tests. Pinned `trnlos.for:93-133` admits
the physical specialization xks=+0, finite xsm>0, depr=+0, finite nonnegative
duration/runon and positive finite geometry. Require each channel-local p,
plaint, resint, snowmelt and irrigation operand exactly zero, not merely their
net. Then tstar, potinf and transmission loss are algebraically zero for both
positive and zero runon. Publish branch identity/provenance; never infer this
profile from missing operands or clamp a general residual to zero. Natural
channel transmission remains unqualified. Separately bind parsed chnk=0 as
rigid-lining erodibility (s/m), never hydraulic conductivity. Incoming sediment
transport/deposition and two-day channel storage closure remain mandatory.
Independent reviewer requires mutations of every guard and independent chnk/xks.

Source bundles are frozen in [erosion-source-inputs](artifacts/erosion-source-inputs.json):
actual p4 soil text, prescribed per-lane canonical slopes matching native
length/width/area, and descriptor hashes under `inputs/handoff-comparison` and
`inputs/handoff-positive`. No PASS runfiles or accepted inventories yet.
The source soil/native hydraulic parameter combination is explicitly modeled,
not asserted to represent one calibrated site. Preserve original controls and
all adoption holds. Existing direct legacy roughness wiring is unchanged;
the new exact daily producer is scoped to the native adapter.

Static integration checks at17:25 UTC identified depth/volume normalization, day-versus-hour activation, active missing class fractions and native length binding defects in the draft adapter. Implementer is correcting these before a measured sediment claim. The first adapter attempt failed source admission on whole-management versus per-OFE topology, before physics; canonical per-OFE selection is the correction. Full PASS and consumer evidence remains absent.

### Integration reassessment, 17:29 UTC

Conservative elapsed .875/8 active hours,7.125 remain; no excluded waits.
Two corrected source-admission failures and a third deterministic API conflict
trigger the required reassessment. Continue the adapter using canonical per-OFE
selection and explicit raw-inflow assembly, with focused deterministic tests
before further full native-day attempts. [Retained attempts](artifacts/adapter-attempts-01)
are failures, not scientific qualification. The implementer's updated total
estimate puts full delivery within the ceiling at risk; no extension or reduced
acceptance is granted. The next deliverable is a durable actual hourly sediment
result, followed by binary framing/consumer integration. Full validation and
source delivery remain mandatory for completion.

Independent correctness additionally identified whole-hillslope day passby
scope (pinned irs/contin), post-advance disturbance-age consumption, source
fallback promotion, actual snow/ice and ifrost guards, and positive-inflow class
custody. All remain blocking until fixed and verified. The runner reuses the
canonical numerical producers; its distinct native receipt extraction and
same-hour two-OFE orchestration may remain bounded with source-alignment,
parity and mutation tests. No duplicated continuity equation was found. A small
shared carry helper is permitted; unrelated legacy behavior changes are not
required to address these defects. The old day-aggregate intake cannot represent
the required same-hour upstream class/coefficient custody.

[run-bundle.py](artifacts/run-bundle.py) prepares create-only complete input
copies and retains binary/input/output identities plus CPU/wall timing; syntax
check only so far. It does not infer acceptance. Existing protected-control
reproduction driver from the prior connected package remains reusable unchanged.
The package build target currently occupies12GB debug plus744MB release;
/workdir has26GB free and /tmp is full. Preserve package evidence/source and
unrelated caches; manage only owned generated storage if later needed.

### First bridge execution and source-carry correction, 17:35 UTC

Ran: implementer reports run4 and run6 exit0 through ordered native Wave1;
run4 public water/heat outputs and manifest are retained under
`artifacts/adapter-attempts-01/run4`. Parent ran the independent QA v3 audit:
[all final public physical fields verified](artifacts/adapter-attempts-01/run4-water-audit.json).
The first audit invocations had a wrong candidate-directory layout and then
omitted the copied manifest; after supplying the actual complete output bundle,
the unchanged strict audit passed. This is public-operand evidence only: it does
not authenticate the intermediate executable/source cut and provides no sediment
reconstruction. Actual sediment states were still in memory. Run5 correctly
rejected reuse of a completed output directory; retain its negative log.

[Independent live review](artifacts/correctness/live-adapter-review-01.txt)
identified a material initial-state defect: the selected authenticated management
IC supplies175 mm prior rainfall and90 days since disturbance, while the adapter
seeded both as zero. The typed parser already retains these values in
`InitialCroplandData.residue_line[0]` and `base_line[2]`; pinned
`infile.for:766,773,1358-1359,1434` supplies binding and millimetre conversion.
The missing convenience projection is implementation work, not absent science
or permission to hardcode a value. Prior daily roughness execution is therefore
not integrated carry qualification.

Principal reassigned sole source custody to `/root/bridge_fix` (implementer
role) after the previous implementer repeatedly returned before completing the
bounded deliverable. The previous writer is explicitly paused. New deliverable:
source-complete initial carry/active operands, dated no-disturbance proof,
all-hour snow/ice exclusion and ifrost consistency, focused guard/parity tests,
and durable actual erosion-day results from one fresh comparison execution.
`/root/interface_science` is read-only on the named receiver geometry/source
question. Existing independent correctness/QA retain fix-verification ownership.
No extra source writer, acceptance change, budget extension or production merge.

### First-hour checkpoint and receiver freeze, 17:38 UTC

Continue within the original ceiling. Baseline failure, protected control,
material native water and first adapter execution are established; actual
sediment reconstruction, HBP and receiving workflow remain unqualified. The
replacement writer has a concrete source-backed correction path. Remaining
critical validation, publication and fresh reproduction are not deferred.

Prospectively froze [receiver sources/profile](artifacts/receiver-inputs.json)
under `inputs/receiver`: a prescribed rectangular shape2 channel,10m length,
1m bottom width,.02 slope,.04 Manning roughness; chnk=0 rigid lining and
chnedm/chneds=0 surface non-erodible boundary. Bed area10m2 is independent of
hillslope contributing area350m2. Primitive daily atmospheric operands are
individually and identically positive zero, xks=+0, xsm=.1m, depression=+0.
Explicit cbase=0 removes inherited p102 baseflow, which otherwise would add
30.24m3/day at350m2 and dominate the selected .235689m3 event. Retain p102
structure, zero impoundment and actual soil-particle source; original fixtures
are unchanged. These are modeled experimental inputs, not calibrated site data.
Canonical initial Manning/boundary-rate storage and cross-day final storage
must remain in the balance; depth-to-nonerodible parameters are not water depth.

Profile has exact run/descriptor/area/date identity, individual source digests
and two dated primitive boundary records. No prospective HBP digest is required;
bind the actual validated worker inventory after production. Source/profile
parser acceptance and independent geometry/workflow verification are NOT RUN.
No receiver result has been measured and no physical predicate was tuned.

### Phase ownership and durable bridge result

The r11 rejection identified upper hour0 layer1 transport freeze
5.329070518200751e-15 kg/m2 despite canonical owned ice exactly0. This is not
permission for an epsilon: [source advice](artifacts/frost-owner-advice.txt)
and [independent review](artifacts/correctness/frost-owner-review-01.txt)
trace the diagnostic to differently associated projected-minus-raw liquid
subtractions. Preserve every diagnostic/closure operand unchanged. Principal
selected exact accepted-fine-stage warm/zero-ice evidence, including thermal
litter/soil, transport half-step midpoints, event/capacity pieces and manual
root rewrites. Coarse/rejected/localization scratch must not contaminate it.
This observational guard support extends edits to `native_ground.rs` and
`native_ground/hourly_transport.rs`; physical stage arithmetic remains unchanged.
Targeted mutation tests and same-reviewer verification are still required.

[Initial carry review](artifacts/correctness/initial-erosion-carry-review-01.txt)
also established selected temporary-rill IC normalization width0 -> .15m under
pinned initialization; zero helper carry was invalid. Fresh ifrost0 has pinned
`inidat.for:410` provenance, but restart must restore authenticated carry.

Ran: fresh r12 exits0, user6.20s/system.09s/wall6.32s. The full actual run,
manifest, native pairs and 24-hour upper/lower erosion diagnostics are retained
in [run12](artifacts/adapter-attempts-01/run12/retained-files.json). These are
explicit `candidate-diagnostic-not-hbp` results. Readback reports day1 terminal
export6.234661935944886kg, chain detachment11.471931082820369kg and deposition
5.23726914687547kg; day2 sediment totals0; no refused quanta. Independent QA
reconstruction is running, not inferred from this readback. Initial carries
are source rfcum.175m/daydis90/rillwidth.15m; final day2 ages92days, rfcum
.2174m upper/.175m lower, rillwidth.15m both, ifrost0. Water forcing is unchanged.

The actual r12 executable is preserved, SHA256
`20acf3fbaa9d3219f8bfd3ca294fa027c55cb255742d7d04fed02f7276b2a3fa`, at
`/workdir/.cache/openwepp/native-watershed-20261221-baseline-binaries/openwepp-cli-hill-bridge-r12`.
The intermediate source cut was not frozen before its build; this limitation
prevents treating r12 as exact-source production qualification. Required final
checks/reproduction will use frozen source and build custody.

### Native binary contract preparation

[Initial layout advice](artifacts/native-hbp-layout-advice.txt) and
[precise field proposal](artifacts/native-hbp-contract-detail-advice.txt) use an
explicit major1/minor2/profile1 body with actual native metadata/state, separate
f64 SI surface/lateral series, complete day history and preserved legacy0/1.
Major2 stays minor<=1; no external-reader forward compatibility is claimed.
[Independent design review](artifacts/correctness/hbp-profile-design-review-01.txt)
requires exact canonical context/header provenance, units, arithmetic, source
lineage and gate ownership before activation. Canonical amendments/code remain
pending. Under INV-SED-016(g), zero local water/peak retains actual S/D/P with
zero concentrations; the initial adviser's carrier-rejection sentence is
superseded. Numeric groundwater zeros may arise only from an explicit typed
Disabled branch with preserved provenance, never missing-input filling.

Principal's acyclic custody refinements: embedded management source URI is
`#/lanes/0/vegetated/management_utf8` (or lane1); hash its decoded UTF-8 text,
not JSON token bytes. Soil/slope remain descriptor-relative actual files.
Receiver profile stays independently referenced by the hillslope runfile;
never put its hash into the descriptor because receiver already binds the
descriptor digest. Native context binds both. Lane IDs are explicit ordinals
0/1, and each payload identity is the complete canonical ExpectedDay pair,
preserving both distinct DayIdentity objects. No scientific input was retuned.

The [receiver advice](artifacts/receiver-source-advice.txt) and
[independent static QA](artifacts/qa/receiver-source-review-01.txt) confirm
frozen source digests and no current parser/kernel domain blocker for shape2,
zero erodibility/depth-to-nonerodible/baseflow, and active incoming sediment
transport/deposition. Actual receiver/profile workflow remains NOT RUN.

### Frozen bridge evidence and review fixes, 18:28 UTC

Ran: [stable source/build](artifacts/bridge-stable-01/build-record.json)
binds base a2a4bea2b7953099ca5ee251a5d5237d70862a4e and patch
5dd07a6558fcb12ff7274d25a8a79bd4ba51e0f8d2ea4f60e7952db6d19f8e15.
All three release binaries built successfully in 101.58s wall with unchanged
source. The [actual execution](artifacts/bridge-stable-01/execution/result.json)
exited0 in6.2577s wall/6.1443s user/.0845s system with unchanged inputs and
executable. Unchanged QA v3 strict water/heat reconstruction passed in
[the retained result](artifacts/bridge-stable-01/water-heat-reconstruction.json).
This closes the r12 source-custody and relocated-output-layout limitations for
this intermediate cut, not production qualification. Exact binaries are retained
under the package-owned baseline-binaries/bridge-stable-01 cache directory,
with [digests](artifacts/bridge-stable-01/preserved-binaries.json).

Static: [same-reviewer correctness](artifacts/correctness/stable-fix-review-01.txt)
clears the accepted-fine warm/zero-ice witness structure but requires exact
source width capping/finite guards and controller-level negative witness tests.
[QA scalar reconstruction](artifacts/qa/r12-native-erosion-bridge-audit.json)
passes represented sediment fields; actual received fractions/coefficients and
initial carries need direct receipt custody. Full per-class hillslope mass-chain
reconstruction is optional under current SC-SED; scalar closure and actual
fraction/coefficient transfer are mandatory. No new process math is authorized.

[QA authority review](artifacts/qa/bridge-stable-hbp-contract-review-01.md)
requires atomic Binding/DayIdentity fields, embedded-management byte-domain,
independent receiver runfile binding, typed disabled-groundwater mapping and
guard/error propagation before HBP activation. Principal assigned bridge_fix
as sole writer to close these findings, retain derived red tests and implement
actual HBP1.2 producer/complete-history reader. First bounded deliverable is an
authentic two-day H1.hbp from frozen comparison plus independently bound receiver
profile. Composite restart, manifest acceptance and receiver delivery remain
required next steps. Other agents perform read-only review/evidence work.

Ran: frozen bridge protected controls pass. The original connected pair's two
daily JSON files match baseline bytes; both limited/sufficient wheat cases match
their retained qualified two-day outputs. Dry and snow cases complete their
uninterrupted, trusted midnight resume and completed-replay rejection workflows;
all four daily outputs match protected baseline bytes. Evidence:
[connected](artifacts/bridge-stable-01/connected-protected-comparison.json),
[wheat](artifacts/bridge-stable-01/wheat-protected-comparison.json),
[dry/snow workflow](artifacts/bridge-stable-01/control-dry-snow/comparison.json),
[dry/snow protected bytes](artifacts/bridge-stable-01/dry-snow-protected-comparison.json).
These execute preserved binary68f6d69375b48f2fc66baef1070d4d9d8a94e58a1853f37116fc875fa3903e16;
final integrated-source controls and full qualification remain required.

Independent QA confirms [frozen custody/readback](artifacts/qa/bridge-stable-01-custody-readback-review.md)
and reran [scalar sediment reconstruction](artifacts/qa/bridge-stable-01-scalar-sediment-audit.json)
against this exact execution: PASS for represented fields. The missing actual
received fractions/coefficients remain open. Its
[binary oracle/mutation protocol](artifacts/qa/bridge-stable-01-hbp-oracle-mutation-protocol.md)
is gated on atomic authority completion and adds no acceptance predicates.
Refetched origin/main remains a2a4bea2b7953099ca5ee251a5d5237d70862a4e.
The former implementation agent has a bounded read-only receiver integration
extraction assignment; bridge_fix retains sole source-writing custody.

Principal integration decision: added only the sibling
[HBP run descriptor](inputs/hbp-comparison/case.run), referencing frozen
handoff-comparison input/descriptor and the independent receiver profile;
`outputs.pass = "H1.hbp"` uses the existing output key. Exact identities are in
[the metadata record](artifacts/hbp-comparison-runfile-inputs.json). No original
physical input/control/profile bytes changed. Complete input-root copying keeps
descriptor-relative soil/slope paths intact. This is authorized producer wiring,
not a scientific experiment revision. Actual HBP production remains NOT RUN.

### Two-hour implementation reassignment

Bridge_fix corrected width capping/finite guards, added before-day carries and
actual lower inflow custody, amended atomic HBP authority and compiled native
parser/history plus runfile opt-in metadata. It repeatedly returned with writer
integration unfinished, ultimately reporting no completed result. Principal
paused all its source edits and transferred sole writing custody to fresh
`/root/hbp_writer`, with the bounded concrete return condition actual H1.hbp
plus complete-history readback or a specific blocking operand. Existing work
is preserved; no budget renewal or acceptance change. Correctness reviewer
continues same-reviewer bridge fix verification while QA retains HBP/receiver
oracle ownership. Parent owns package/input metadata and qualification.

QA [authority fix verification](artifacts/qa/hbp-authority-fix-verification-02.md)
clears prior atomic schema/custody/kind/consumer-allocation blockers on its
recorded stable hashes. Strict binding/unit commands failed missing index,
variables and alias sections; writer added those sections but same-reviewer
rerun is pending. No lint waiver or HBP workflow acceptance is claimed.

Static: [same-reviewer bridge fix verification](artifacts/correctness/bridge-fix-review-02.txt)
clears finite/capped width arithmetic and exact pre-mutation carries/received
inflow serialization. Three medium requirements remain: transactional negative
warm-witness tests, canonical width normalization reuse or justified parity
coverage, and durable executed carry/receiver-operand reconstruction. Missing
logs are not credited as execution. Prior witness/source findings stay cleared.

[QA lint rerun](artifacts/qa/hbp-authority-lint-rerun-03.md) remains FAIL on
malformed Markdown binding row and required unit-table headers; writer has exact
remediation details. Its independent full binary decoder now covers framing,
CRCs, native payload/state arithmetic and optional raw source digests, but is
not credited until actual HBP execution. No acceptance condition was weakened.

Prepared [build-custody helper](artifacts/build-record.py) and wired its explicit
before/after capture into the existing fixed-command qualification script.
It selects no gates, refuses dirty/untracked build inputs, records source/input
and executable identity, and requires successful release exit plus default
feature evidence. Python compilation and shell syntax passed; actual qualified
build/reproduction remains NOT RUN.

Principal receiver-intake decision: prepared the explicit
[watershed descriptor](inputs/watershed/case.run) with the same independent
`native_watershed_receiver_profile` key and generated hillslope block pointing
to the sibling HBP job. Its native intake must derive and authenticate the six
real receiver source paths from that profile and consume the profile's dated
primitive boundaries. The legacy branch retains its existing required inputs;
no dummy management/climate files are introduced. This is prospective interface
metadata, not an executed parser or workflow result; canonical interface/route
authority and derived checks must precede activation. Frozen physical sources
are unchanged. [Input identities](artifacts/watershed-runfile-inputs.json).

Principal reconciles early advisory context details to the now-written atomic
SC-INFILE-HBP authority before any binary measurement: management `source_uri`
uses the raw JSON pointer `/lanes/{lane_id}/vegetated/management_utf8`, not the
earlier `#` fragment spelling; hash domain remains decoded UTF-8 unchanged.
Receiver retains runfile_key and source_uri in addition to its digest/IDs as
explicitly specified by the canonical schema. Parent corrected its stale
advisory-field message to the writer. No source bytes or physics were retuned.

Early integration review found inherited parser scaffolding insufficient:
opaque/discarded context/header identities, discarded source digests/state,
incomplete public history, and legacy payload-minor confusion. Independent
correctness review is recording precise locations; all are within existing
strict native-history acceptance. Writer must retain and validate actual typed
custody. Parent also required actual persisted creationUTC/profile-derived IDs,
terminal-lane particle metadata, source-based daily class accumulation, signed
enthalpy and exact existing per-width sediment tolerances before emitted-byte
claims. No provisional timestamp/fixture constant may enter production output.

Static: [complete parser review](artifacts/correctness/hbp-parser-static-review-01.txt)
records four HIGH blockers on a stable cut: discarded/opaque context/header
provenance; incomplete history losing digests/state/context/particles and no
expected-prefix rejection; missing physical/tolerance/positive-zero guards;
and legacy schema1.0/1.1 accepting payloadminor2 with wrong error allocation.
Major2 cap, basic native dimensions/profile, legacy API refusal and registry
signed-H/ifrost validation were cleared. Writer owns corrections; no approval.

Ran (intermediate diagnostic): first HBP attempt fails
`supplied_native_v4.native_hbp.operands` at exact chain D-P=S equality.
Writer is correcting to existing TOL-SED-007 on kg/m operands, preserving its
absolute floor, plus actual per-class hourly mass reduction and zero-S handling.
The independent QA oracle is being corrected to the same existing unit basis;
no tolerance is widened. First-attempt logs are retained under
`artifacts/hbp-writer-01`; absence of a frozen source cut is not reconstructed
retrospectively. Actual accepted HBP/receiver workflow remains open.

Actual first binary bytes are retained in
[intermediate03](artifacts/hbp-intermediate-03/retained-files.json): 7023 bytes,
SHA25682d3a15b27e21f155ba1eee5ec7803c2409f394323832458722166f662a0c068.
This is **INVALID provenance / negative evidence**, not accepted native HBP:
writer still used a fixed creationUTC and literal receiver IDs instead of
actual persisted creation custody and authenticated profile extraction.
Principal identified and required correction before another emitted result;
canonical typed context/history checks also remain open. Scientific source-day
receipts may be audited independently, but no format/sourcecustody/worker PASS
is inferred from the file existing. No qualified production output was published.

Independent raw-custody audit found an exact transfer failure in intermediate03:
day1 active h0/h1 lower received qin was independently recomputed from native
surface rather than copied from upper erosion qout, differing in the final bit
(e.g. 3.184046525039662e-5 versus 3.1840465250396626e-5 m2/s).
INV-SED-016(b) requires the actual prior erosion-lineage qout. Principal accepted
QA finding and assigned direct operand transfer correction; no tolerance or
physical input retuning. Inactive erosion qout remains distinct from the native
water series used by HBP. Audit FAIL evidence and final rerun are required.

Two-cycle context correction reassessment: actual attempts04/05 fail writer
readback at canonical context (05 explicitly HBP-E-017). Principal directed the
writer to construct/serialize the shared typed context, replacing parallel manual
JSON assembly; parser canonical checks remain unchanged. Both failures stay
retained under hbp-writer-01. No input protocol or acceptance predicate changes.

Principal review distinguishes audit scope: exact prior-qout and qsout receipt
transfer are mandatory. Lower scalar mass is canonically reconstructed through
receiver normalization/denormalization (`wave1_totals`), governed by existing
TOL-SED-007 rather than a new bitwise equality. Global-passby day2 performs no
lower dispatch; it requires explicit auditable gate/status, not fabricated
received operands. QA is independently reassessing these assertions. Parent
also confirmed the package .venv interpreter works and points to pinned3.12.14;
the reported missing interpreter came from a relative command/cwd mismatch,
whose exact record is being corrected without erasing the initial failure.

[QA reassessment](artifacts/qa/r12-native-erosion-bridge-audit-v2-reassessment-01.md)
withdraws the non-authoritative exact scalar-mass assertion and confirms day2
canonical no-dispatch: runmax2.3522948669476725e-24m and peak
3.4465858856376155e-28m/s are below existing .010m/2.78e-6m/s gates.
Only explicit emitted gate/status evidence is missing for that branch; existing
per-width closure, exact qin/qsout handoff and two-day carry obligations remain.
The original FAIL and corrected-command logs are preserved. This corrects an
audit assertion to pre-existing authority; it changes no frozen experiment,
scientific threshold or acceptance requirement. QA also corrects the interpreter
finding to cwd misuse and confirms repository-local Python3.12.14 works.

### Frozen HBP cut and authentic-custody corrections

[Source cut](artifacts/hbp-stable-01/source.json) binds basea2a4bea2b and
patch7e9b2d2e05009fb41084f0de2e625cb41d70a17260e4cc8a470ad87fef56bf41.
[All-three-binary build](artifacts/hbp-stable-01/build-record.json) exited0,
29.23s wall, source unchanged. Default release excludes test instrumentation.
[Actual CLI run](artifacts/hbp-stable-01/execution/result.json) exited0 with
strict writer readback, wall6.4514s/user6.295553s/system.120943s; source, input
and executable identities remain unchanged. Actual HBP7187bytes has
SHA0b6140d4d271088a5c29a7e6ac15a8a1dc86a943658f29ac12df62581871c767.
This establishes executed reachability, **not authentic handoff acceptance**.
The unchanged v3 strict water/heat audit passes. Frozen binaries are retained
under package baseline-binaries/hbp-stable-01 with recorded digests.

[Same-reviewer correctness](artifacts/correctness/hbp-stable-fix-review-01.txt)
and independent QA agree on blocking source-custody defects: pair digest hashes
body fragments instead of exact durable pair bytes; erosion digests are zero;
header hashes/strings remain discarded; typed context validation lacks required
source/date/geometry joins. Named state typing and elimination of silent zero
identity defaults are also required. Producer-header receipt/executable/receiver
values, canonical typed serialization, complete value retention and physical
closure/minor guards are substantially fixed, but do not waive these blockers.

[Independent field reconstruction](artifacts/qa/hbp-stable-01-raw-field-reconstruction-ltr.json)
passes both days' actual surface/lateral water, S/D/P, class fractions and
concentrations, all eight state/carry arrays under prescribed left-to-right
aggregation. Earlier 1ULP observations were audit aggregation-order differences;
old diagnostics remain retained, no new tolerance is introduced. Magic/footer
negative decoder mutations reject. Exact source byte custody still FAILS.
Authority binding/unit lints still FAIL malformed table pipe and required
headers; no waiver. Protected connected/wheat daily bytes match again in
[the frozen-cut comparison](artifacts/hbp-stable-01/protected-comparison.json).

The new input-contract float_roundtrip feature does not newly affect the runner
(graph already enabled it at base), but it changes standalone landuse-migrate
JSON intake. Principal assigned localized native-context float decoding to avoid
that out-of-scope default change. Hbp_writer resumes as sole writer for the
consolidated digest/header/context/state/lint/dispatch-evidence fix batch, with
actual production plus independent source-bound readback as return condition.
All receiver/composite/failure/restart/full-validation/publication obligations
remain blocking package acceptance. No qualified source has been merged/pushed.

### Receiver comparison and composite preparation, 19:24 UTC

Before any receiver measurement, froze metadata-only handoff of the unchanged
protected dry-lower control: [input identities](artifacts/receiver-control-inputs.json),
[HBP control](inputs/hbp-control/case.run), and
[watershed control](inputs/watershed-control/case.run). The original input bytes
remain093e08d599656be5e730f5a237eacf31e08e706e83a3536566d128499d25f9d0;
receiver physical source files are byte-identical to the event receiver. Only
binding/run IDs, descriptor/profile digests and runfile references differ.
Geometry, management and source rain are preserved; the recorded comparison is
wet-lower versus protected dry-lower state response, not a handoff on/off claim.
Frozen measurable-response predicate: event-minus-control two-day public outlet
water >=.001m3 (1litre), with all canonical conservation/storage/loss/chronology
checks. No positive sediment-output target or new physical tolerance is added.

[Read-only composite extraction](artifacts/composite-integration-extraction.txt)
identifies exact V4 staging/marker-last/candidate restore and no-replay seams,
private namespace constraints and existing interruption/source-mutation hooks.
The explicit opt-in restart guard stays until actual sediment carry and ordered
HBP prefix have authenticated composite custody. Sourcewriter remains singular.

[Read-only witness-test extraction](artifacts/witness-test-extraction.txt)
locates existing fine-half, cold-capacity/H0, rejected-coarse, localization and
rollback fixtures for the remaining negative tests. It adds no production API,
solver math or acceptance claim. Correctness reviewer retains fix-verification
ownership; current positive/helper tests do not close the missing cases.

### Three-hour checkpoint: positive authentic bytes, control diagnostic

Frozen cut02 [source/build](artifacts/hbp-stable-02/build-record.json) binds
patcha371f76d9aa1033b65f0521c43a73ac1cc58d0c567678209c9dda7e784d3e811;
all-three release build exits0 in28.84s with unchanged source. Positive
[actual run](artifacts/hbp-stable-02/execution/result.json) exits0 in6.4626s
wall/6.320887s user/.11145s system, identities unchanged. HBP7030bytes SHA
15a725ba8837efa8d6f37dccb47ea1251ee75783e38784cfc14406efac9858a9.
[Independent byte/source readback](artifacts/hbp-stable-02/independent-byte-readback.json),
[raw physical/state reconstruction](artifacts/hbp-stable-02/independent-raw-reconstruction.json)
and unchanged strict water/heat audit PASS. Frozen binaries/feature evidence are
retained in the cut's recorded package cache. Current authority binding/unit
checks pass in QA evidence; candidate09 negative magic/footer cases reject.

[Same-reviewer fix review02](artifacts/correctness/hbp-stable-fix-review-02.txt)
accepts digest/header/named-state/identity fixes but retains two HIGH parser
requirements: standalone exact f64 JSON decoding after feature removal, and
complete string/time/chronology/date-directory validation with semantic mutation
tests. Existing two package tests are not those derived tests. Remaining phase,
width, dispatch receipt, receiver, composite, qualification and publication
obligations remain open; sourcewriter has the bounded correction assignment.

The unchanged protected control's metadata-only HBP run
[exits1](artifacts/hbp-stable-02/control-execution/result.json) after3.1251s,
`erosion.wave1.flux_closure`. Physical source/control bytes and frozen response
predicate are unchanged. [Scientific advice](artifacts/control-flux-refusal-advice.txt)
confirms named diagnostic refusal authority but not a conserving native chain
transaction; lower-only zeroing is invalid, and existing width planning precedes
refusal. Parent first requires exact failing lane/hour via observational error
context. No refusal amendment, carry rollback, solver fallback, fabricated
sediment, tolerance relaxation or replacement control is authorized by the
advice alone. Native receiver measurement remains NOT RUN.

### Receiver integration decision, 19:47 UTC

Principal authorizes the next bounded implementation increment: authenticate the
frozen receiver profile and complete native history through the actual supervisor,
route both dated days with separate surface and subsurface volume, preserve
canonical initial and carried channel storage, and publish the existing typed
public outputs. Legacy default dispatch remains unchanged. Source custody remains
with `/root/hbp_writer`; the retained integration extraction supplies code seams.
Before activation, amend the affected SC-ROUTE authority narrowly for the explicit
impermeable regime. Pinned `trnlos.for:93–133` gives `tstar=0`, `potinf=0`,
`avwat=0`, hence zero transmission loss when xks and depression storage are +0,
xsm is positive, and every listed atmospheric primitive is independently +0.
This is a source-equation specialization, not a missing-loss fallback. Reject any
profile outside those domains; preserve existing storage, water and class closure
requirements and the frozen outlet-response predicate. Actual receiver execution,
independent reconstruction and both reviews remain required. The separate control
flux failure remains unresolved and does not authorize a new refusal policy.

### Located control refusal and bounded correction, 19:49 UTC

Actual rebuilt control run reports lower lane2, day1, hour1 at the existing
`erosion.wave1.flux_closure` diagnostic; see
[stderr](artifacts/hbp-writer-01/control-10.stderr). No solver/tolerance behavior
changed to obtain this observation. Principal authorizes a contract-first native
application of INV-SED-016(f) limited to that diagnostic from the lower solve:
keep the ordered pair-hour sediment contributions provisional, then refuse both
lanes together if the lower diagnostic fires. Preserve actual hydraulic outputs,
both already-assembled width carries and independently advanced consolidation.
Record exact refused hour/lane/diagnostic/count and attempted operands; carry an
explicit authenticated refusal receipt through HBP to the receiver. Never invent
deposition or mark discarded candidate coefficients accepted. Upper diagnostic
failure stays fail-closed because no legitimate lower solve-final coefficients
exist; TOL-SED-007 and all other errors stay fatal. No blanket state rollback.

This is a bounded conserving integration of existing named diagnostic-refusal
authority, not a tolerance or solver change. Before production implementation,
amend affected canonical contracts/spec, capture derived failing tests, then
verify positive-upper/lower-refusal accounting, carry continuity, fatal other
errors and serialized refusal custody. Both independent reviewers must accept
the implementation. Frozen control bytes and water-response predicate remain.

The pre-integration authentic watershed CLI rejects the native profile runfile
at TOML intake because legacy `pw0_str` is required; see
[execution](artifacts/receiver-before-integration/result.json). It exits1 before
worker launch (0.00154s wall), with unchanged input and binary identities. The
native profile branch must authenticate actual receiver sources; adding dummy
legacy inputs is not authorized.

Independent correctness [design review](artifacts/correctness/receiver-refusal-design-review-01.txt)
finds the narrow receiver and refusal amendments scientifically coherent under
its stated guards, but grants no implementation acceptance. QA has prepared
[receiver reconstruction](artifacts/qa/receiver-reconstruction.py); it is NOT RUN
against a receiver yet. Public `chanwb` Inflow includes initial storage, requiring
an actual routed-state observational receipt to reconstruct physical input,
Manning initial storage, carry and interval class accounting independently.

Qualification capacity inventory: `/workdir` has about22GB available; prior
full-suite scratch executable copies used about47GB. Reserve at least65GB before
full qualification/fresh build. Root and QA are preparing a narrowly reviewed
manifest of idle regular single-link non-executable compiler intermediates only;
no cleanup has occurred. Source, inputs, scientific outputs, logs, executable
and shared-library bytes, hardlinks, pins and current target remain protected.

Fresh mounted-filesystem [inventory](artifacts/storage-before-qualification.json)
resolves that capacity concern without cleanup: `/tmp` is a distinct device and
now has about155GB available (the earlier full condition no longer holds).
Reserve65GB there for disposable full-suite scratch; reserve12GB on `/workdir`
for target growth, fresh release build and durable evidence. Changed only the
not-yet-run qualification driver's short scratch path to `/tmp/owc.*`; scientific
outputs/logs/source/required binaries remain durable under `/workdir`. Recheck
both reserves immediately before launch. QA storage inventory remains read-only;
no deletion occurred or is now planned. Source/evidence recovery never depends
on host temporary retention.

Root inspection treats receiver-reconstruction v1 as a dormant scaffold only:
it does not yet independently join HBP/public Parquet or verify source hashes,
reconstruct Manning S0, require a complete interval grid, or apply the canonical
water/class tolerances. QA owns completing those joins and the frozen control
comparison before any acceptance use. No receiver PASS is inferred from the
presence of the script or its declared output status.

[Same-reviewer parser fix verification03](artifacts/correctness/hbp-parser-fix-review-03.txt)
clears local exact f64 and the enumerated string/UTC/date joins by source
inspection, with5/5 retained focused tests. One HIGH remains: untrusted ordinal
and interval-ID `u64+1` must reject overflow via checked arithmetic. Writer owns
that correction and the named semantic mutation coverage. No broad parser or
whole-package acceptance is inferred.

At 19:59 UTC, principal orders the critical path: complete parser checked arithmetic
and derived mutations, then execute the positive supervised receiver before
expanding refusal-format/carry work. The control remains fail-closed meanwhile;
its bounded refusal amendment is authorized but cannot delay identifying actual
receiver feasibility. This changes implementation order, not acceptance or scope.
Four-hour reassessment remains20:37 UTC.

Receiver evidence clarification before execution: the frozen `chan.inp` uses
600s intervals, hence144 channel intervals/day; the24 HBP hours are projected
onto that grid. A proposed24-interval receipt was corrected before use. Frozen
`ipeak=3` selects kinematic wave: canonical terminal storage is the mean Manning
area across all terminal spatial nodes times reach length, not the MC endpoint
mean. Preserve the actual terminal spatial flow vector observationally for QA;
do not re-solve or infer it from the reported storage. Existing per-interval
`storage_change_m3=(qin+qlat-q1)*dt` is diagnostic-only and cannot replace
canonical daily volume closure. The existing zero-peak storage-retention branch
must remain explicit and conserve even tiny admitted water.

### Receiver source custody change, 20:08 UTC

After two returned checkpoints at the already-known `pw0_str` intake failure,
principal changes approach within the same allowance: `/root/hbp_writer` is
paused from all source writes; `/root/receiver_writer` is the sole implementer
for native profile intake, full-history inventory, chronological dispatch and
actual positive receiver execution. The known missing intake is not a new
scientific failure. New writer receives the existing source, frozen inputs,
authority, raw evidence, exact integration seams and concrete workflow return
condition. No new branch, input retuning, physics fallback or budget reset.
Control refusal and composite restart remain later required increments.

The typed lateral field and its hourly sum landed before the explicit SC-ROUTE
INV023 receiver amendment; the retained pre-integration failure remains red
workflow evidence. The new writer must reconcile all applicable authority and
derived guards/tests before activating the native receiver; no retrospective
contract-first chronology is claimed. Legacy defaults remain unchanged.

Before receiver measurement, root found that QA oracle v2/v3 used the absolute
outlet difference. The frozen predicate is signed event minus control >=.001m3;
absolute difference is invalid. Those drafts remain non-acceptance evidence.
QA owns a straightforward corrected v4, preserving the signed predicate and
explicit positive-only pending status. Both event and control must independently
pass their own profile/HBP/receipt/public reconstruction before final comparison;
a control Parquet by itself does not establish its provenance or conservation.
No measured receiver outcome or acceptance criterion was changed.

Publication preparation preserves the frozen erosion soil source verbatim:
its16 trailing-space lines are source bytes bound by the descriptor digest.
An exact-path `.gitattributes` rule disables text conversion/whitespace rewriting
for that one file; no input bytes changed. Final build custody also records the
attributes file. Git LFS publication hook is present and available; no hook is
bypassed. Qualification/fresh-build drivers are prepared but not executed.

### Native intake advances; generated-job normalization gap, 20:22 UTC

The focused writer has native profile intake and distinct full-history inventory
source in place. [Actual run05](artifacts/receiver-writer-01/positive-run-05/result.json)
passes the former pw0 admission but fails `CLIWAT-E-044` requiring
`inputs.soil`. Root verified no HBP or worker manifest exists: this is before
worker launch, not a model physics failure. Exact source is
`rewrite_hillslope_runfile_inputs`, called by generated-job preparation, which
still requires the four legacy input paths. Writer continues with native-only
normalization of the real supplied JSON, handoff descriptor and receiver profile,
plus native outputs. Generated runfile bytes receive their own actual identity.
Native preparation must not delete previously committed HBP/manifest outputs or
synthesize legacy loss output. Legacy preparation behavior stays unchanged.

A separate custody gap is also explicit: the native producer final manifest
currently binds only connected-pair daily JSON. Native acceptance must also bind
actual HBP and erosion-day bytes, and the supervisor must retain the digest of
the same bytes it parsed, rather than re-reading a potentially different path
for the receiver receipt. Both are interface obligations in the active increment.
No channel transfer or package acceptance is claimed yet.

Root custody audit bounds the receiver writer's run02–05 claims: their copied
build record is the older hbp-stable-02 record, while observed executable hashes
are newer. The argv, input/binary before/after observations and failure stderr
remain diagnostic evidence; these are not exact-source-bound receiver experiments.
The prior run helper is preserved as
[executed historical driver](artifacts/run-bundle.before-build-binding.py).
The maintained driver now rejects executable hashes absent from its supplied
stable-source build record. The next coherent receiver cut must freeze its own
source patch and build all three binaries before source-bound execution. No
historical custody gap is silently relabeled PASS.

### Four-hour reassessment

The20:37 UTC end-to-end channel target is missed; actual transfer is not yet
established. Frozen [receiver cut01 build](artifacts/receiver-stable-01/build-record.json)
binds patch e3e70c79417d539f9d2b0d32c2c036a3aab1990f59a61dccb86ad3b7f7203d3d
with unchanged source, default production features and all three executables.
Build exits0 in98.60s. [Supervised execution](artifacts/receiver-stable-01/execution/result.json)
exits1 in6.4665s wall,6.278291s user/.157533s system: worker completes native
HBP, then inventory fails E021 through its legacy summary probe. This is time
to the failed inventory boundary, not completed watershed performance.

[Independent byte/source readback](artifacts/receiver-stable-01/independent-byte-readback.json)
and [raw physical/state reconstruction](artifacts/receiver-stable-01/independent-raw-reconstruction.json)
PASS for real supervised HBP SHA bba7cb468665d0e05e774286d6776d5711305609c853e6cb2d109c4af2ee9d47.
[Post-execution identity](artifacts/receiver-stable-01/source-after-execution.json)
confirms unchanged source/inputs. This is producer evidence only.

[Same-reviewer receiver review](artifacts/correctness/receiver-stable-01-review.txt)
blocks the frozen cut on inventory dispatch, unbound physical authority,
missing profile/source/HBP joins, GW/baseflow boundary, publication chronology
and negative-zero admission. It clears prior parser overflow/URI and the
separate lateral/state-carry mechanics. The source writer is correcting all
six together; no source qualification or channel acceptance is inferred.

Principal changes the approach from incremental adapter probes to a complete
closed typed receiver boundary plus auditable receipt, followed by one coherent
run. `/root/receiver_writer` retains sole source custody. A named read-only
science clarification resolves the minimal impermeable runtime binding while
the writer completes unambiguous identity/receipt work. Target is actual corrected
receiver execution by21:05, then control/composite work, with remaining time
reserved for full checks and publication/fresh reproduction. This is a management
target, not a new stop boundary or extension. Hard stop remains00:37; acceptance,
physical inputs, signed response predicate and mandatory reviews/checks remain.

[Read-only refusal map](artifacts/control-refusal-implementation-map.txt) locates
real lower-failure operands and carry seams for the subsequent increment.
Unavailable diagnostic residual/scale cannot be fabricated. Refused outcomes
must not masquerade as solved inactive hydraulic/coefficient states.

Principal adopts [runtime-binding advice](artifacts/receiver-runtime-binding-advice.txt):
a private validated dated receiver capsule reaches the active kernel; a named
exact symbolic `trnlos` specialization returns the bound transmission receipt.
Its input is external physical volume, excluding initial channel storage.
Required zeros, xsm domain, geometry, identity and Disabled groundwater are typed
preconditions. V-V yields exact loss0 with TOL-ROUTE-002 closure; no generic
infiltration solver, powers of zero, potinf division, peak-derived duration,
clamp or fallback is introduced. Existing storage/zero-peak behavior remains.
This scientific direction is separate from both independent acceptance reviews.

### Inventory admitted; geometry join correction, 20:58 UTC

[Cut02 build](artifacts/receiver-stable-02/build-record.json) exits0 in94.587s
with unchanged source, empty production orchestrator features and retained
immutable executable copies. [Actual supervised run](artifacts/receiver-stable-02/execution/result.json)
exits1 in6.459942s wall (6.270953s user/.155774s system), identities unchanged.
Native inventory admission succeeds; parsed geometry join fails CLIWAT-E-051.
Writer identifies the wrong operand: final slope-sample coordinate is0, while
the parsed reach length `ofe.slplen` is10m. Correction uses actual reach length;
no frozen input or physical tolerance changes.

[Independent QA](artifacts/qa/receiver-stable-02-hbp-qa-report.txt) passes actual
HBP/source/raw reconstruction and hillslope water/heat, with HBP SHA
cd91cfd1c03a9a32d677b192df90ced296e08fd014a60363ec895ccbf553a037.
There is no receiver receipt or public channel result. Same-reviewer
[cut02 findings](artifacts/correctness/receiver-stable-02-review.txt) clear
prior native inventory, identity, positive-zero and GW findings; remaining
custody, missing-authority, physical-domain, chronology and source-map findings
are accepted. Writer retains sole production source custody through fixes,
meaningful negative tests and contract metadata. Target21:25 is a management
checkpoint, not acceptance or a changed owner ceiling.

Before receiver measurement root found two additional oracle defects: v4's
underlying v2 trusts supplied terminal Manning areas, and incorrectly requires
nonzero-day class normalization on the zero-sediment day. QA is preparing a
standalone v5 that reconstructs areas from actual terminal flow nodes, admits
only canonical zero fractions for zero sediment, and checks each hour's separate
surface/lateral projection. Signed response predicate and tolerances are fixed.

Correctness reviewer confirms SC-SED makes refusal residual/scale private and
nonserialized. Their earlier interim request for those unavailable fields is
superseded: exact typed error, indices/counts, actual attempted inflow/widths
and discarded real upper candidate provide honest custody without claiming
diagnostic reproducibility. No fabricated residual, lower state or fallback is
authorized. Control/refusal and composite requirements remain unchanged.

At21:03 root transfers sole source custody from `/root/receiver_writer` (paused)
to fresh `/root/receiver_close`. Repeated partial compile checkpoints did not
complete the assigned receiver boundary; the fresh assignment owns remaining
symbolic-receipt wiring, actual observation fields, domain joins, contract
metadata and focused negatives as one bounded result. Existing source is
preserved. Root additionally finds and directs correction of the metric-width
join: parsed legacy feet use3.281, so their canonical inverse is division by3.281,
not multiplication by0.3048. No constant or tolerance is changed.

Working-source [authority preflight](artifacts/preflight-authority-01/results.json)
passes units for all four touched contracts and binding for three. SC-SED's
invalid binding classification is corrected to its existing invariant mapping.
Admission still fails draft/in-review HBP authority, correctly remaining pending
independent review and principal approval. This is diagnostic preflight, not
terminal qualification. [Reproduction driver](artifacts/reproduce-watershed.py)
is prepared and syntax-checked only; no experiment or fresh reproduction is
claimed by its existence. It requires separately audited event/control, then
the signed comparison, and does not infer package acceptance from execution.

Principal adopts [composite-prefix advice](artifacts/composite-prefix-advice-02.txt):
retain an actual HBP1.2 packet for the committed prefix, with full-run expected
identities and a distinct checkpoint-only typed parser sharing strict native
validation. Ordinary inventory still requires complete history. Checked direct
f64/state transfer and byte-identical prefix rebuild replace a second scientific
JSON dialect. Composite carries use the existing bounded exact-number parsing
pattern; no global float feature. Marker-last publication and candidate owners
remain mandatory. Named lower diagnostic refusal commits actual water and
carry with explicit zero pair-hour sediment accounting; fatal errors abort.

Same-generation recovery must retain exact creation/source metadata and final
HBP bytes. Independent uninterrupted/resumed experiments compare exact scientific
histories while separately enumerating legitimate creation-time/runfile-byte
provenance differences. This clarifies the existing scientific equivalence
requirement; it does not relax physical, state or same-generation custody.
Same independent correctness reviewer confirms no authority conflict: only the
checkpoint-specific type may accept a leading prefix; every ordinary validation
still applies, and complete consumer history remains exact-N. This is static
design review only; mutation, restart and execution evidence remain outstanding.

Qualification will use the documented exclusive16-thread nextest override on
the observed16-logical-CPU host, retaining8 compilation jobs and all full-profile
membership/tolerances. The prior qualified package used the same scheduling
override. The driver records its environment; source edits and competing heavy
commands are prohibited during qualification. This is a prospective scheduling
choice, not a test reduction. No qualification command has run yet.

Principal adopts the bounded [refusal wire proposal](artifacts/refusal-wire-advice-02.txt)
for the next increment: fixed-size binary actual-operand receipts, tagged JSON
with the real discarded upper candidate and unavailable lower result, and
explicit counts. The unmerged native candidate grammar must be amended before
derived tests and implementation. Historical frozen HBP cuts retain their
original parser/evidence identity. Positive water and accepted-hour sediment
remain unchanged; exact lower diagnostic alone authorizes pair-hour accounting
refusal. The proposal does not waive scalar closure or authorize whole-day zeroing.

### First actual channel execution, 21:13 UTC

[Frozen cut03](artifacts/receiver-stable-03/build-record.json) builds all three
release executables in96.390s with unchanged source and default features.
[Actual supervised run](artifacts/receiver-stable-03/execution/result.json)
exits0 in6.559802s wall,6.378145s user/.145943s system, with unchanged executable
and input identities. Actual worker sidecar bytes are retained and match the
manifest. This is the first completed watershed execution, not qualification.

Public day-one outlet is0.23568598088577514m3, final storage
0.000003124005882123239m3; day two outlet0, final storage
0.000006269910468323406m3. The receipt retains actual symbolic transmission
operands/results, with physical input excluding initial storage. QA HBP/raw
reconstruction passes, but receiver acceptance is blocked: public `Elmt_ID=1`
does not match authenticated structure element2. Frozen inputs remain unchanged.

Root and QA also identify a draft-audit mapping error: local hillslope surface
and subsurface water both enter canonical channel `qlat`; `qin` represents
upstream channels and is zero for this topology. Sediment similarly enters the
channel's lateral class ledger. Routing must not be changed to satisfy the
incorrect oracle. Separate actual pre-merge source observations are required
for the planned swap/duplication audit; merged water alone cannot establish
those labels. QA is preserving first failures and correcting the audit against
canonical topology. The strict water/heat invocation also needs the actual
generated `H1.manifest.json` argument instead of its standalone default path;
the manifest exists, and the prepared reproduction driver is corrected.

[Same-reviewer cut03 review](artifacts/correctness/receiver-stable-03-review.txt)
accepts the actual digest join, geometric conversion, chronology, positive-zero
and groundwater boundaries, and causal retained symbolic receipt. It blocks
public element identity, independently mutable native mode/capsule omission,
incomplete prescribed routing/material controls, separate consumed source
observations, and missing vector-13 negatives. All five findings are accepted;
`/root/receiver_close` resumes sole source custody to correct them together.
Target21:30 is internal; no acceptance or owner-budget extension is implied.

Root takes direct ownership of the real CLI/profile/source admission campaign
before receiver closure. [Prepared negative driver](artifacts/receiver-negative.py)
declares copies of the frozen inputs with one named mutation per case: all seven
atmospheric primitives, profile domain/chronology/IDs, extra/stale source binding,
each prescribed channel material/control selector, ipeak, timestep and parsed
baseflow. Physical source mutations update only their copied profile's source
digest so they reach semantic guards. Expected typed rejection and unchanged
original inputs are mandatory. This does not replace HBP corruption/retry,
kernel omission tests or independent scientific reconstruction. Cut04 freezes
the implementation and focused kernel negatives for these executions.

Cut04 builds in92.388s with unchanged source and completes the supervised run
in6.566174s wall (6.372293s user/.153298s system), identities unchanged.
Same-reviewer [cut04 review](artifacts/correctness/receiver-stable-04-review.txt)
clears element assignment, prescribed controls and retained consumed vectors,
but catches a regression in root's suggested provenance inference: ordinary
canonical hourly contributions can also have24 lateral entries. Array shape
cannot select native authority. Writer removes this inference in favor of
explicit authenticated native admission with private mode/capsule state; a
paired actual-kernel test passes ordinary24-hour routing and rejects explicit
native routing without a capsule. Source review/final regression still apply.

[Admission campaign reconciliation](artifacts/receiver-stable-04/negative-reconciliation.json)
records all38 intended profile/source mutations rejecting with unchanged
executable/input identities and no terminal channel outputs or receiver receipt.
Original negative-01 retains36 expected rejections and two harness failures.
One mislabeled roughness field hit an earlier canonical ordering guard. The
other mislabeled `ipeak` mutation actually changed `chan.inp`'s `ichout` output
selector, which compatibility mode canonically normalized and accepted. It is
not evidence of ipeak rejection or failure. Supplemental negative-02 uses
actual `receiver.chn` ipeak and parser-valid bank roughness; both reject at
native admission. No original result is relabeled or deleted.

Receiver reconstruction remains pending the QA audit's interval-field/ledger
correction: real sediment ingress is inlet plus lateral ingress, and this
topology's HBP sediment enters the latter. First audit failures are preserved.
Root reiterates that internal checkpoints do not stop authorized work; the sole
writer now continues the complete, already-authorized cross-crate lower-refusal
increment. Target22:05 is management guidance, not a budget extension.


### 21:49 UTC — storage recovery and remaining scientific publication gaps

The broad runner libtest attempt is INVALID because its test fixtures copied the
349,936,656-byte test executable repeatedly until `/workdir` filled; this is not
source-attributed failure evidence. All heavy work was stopped. Source patch,
80 changed/source/input files and exact base identity were preserved under
`/home/roger/.cache/openwepp/native-watershed-20261221-recovery-01`. Independent
QA approved exact retirement of51 regular single-link duplicate binaries after
mutation-time checks. [Recovery evidence](artifacts/storage-recovery-01/cleanup-after.json)
records51 retired, unchanged protected inventory and17,848,741,888 bytes free.
The complete pre/post inventory, manifests, no-overwrite restore proof and
fsynced journal are retained alongside it. Three nonmatching/partial copies and
all source/fixtures/logs remain. Root owns the durable source recovery and
canonical test executable in that home-directory recovery root until qualified
publication/fresh reproduction or an explicit recoverable HOLD disposition.
Future test scratch uses short `/tmp` paths on its separate device.

Cut04 independent HBP/raw/water/receiver audits now establish receiver
conservation PASS, with overall PARTIAL_PENDING_COMPARISON. Actual class egress
is5.866873420214889kg. Root's strict public sediment v2 readback verifies aggregate
conversion to0.005866873420214888tonne and real IDs, finite fields, metadata and
row count. Its two-row cut04 evidence does not qualify annual/average table grain.
QA independently checks the strict script and malicious/malformed readback cases.

Primary correctness clears explicit native mode repair but reports a HIGH native
loss-publication defect: daily frames are emitted unchanged into all eight annual
and average loss schemas, producing duplicate entity/year rows with no day key.
Class tables also inherit fabricated single-class diameter/gravity/fraction
metadata. This finding is accepted. [Retained design advice](artifacts/loss-aggregation-advice-01.txt)
requires chronological native reduction over declared years and actual class
operands, while preserving legacy behavior. Same correctness reviewer must
verify fixes; adviser design is not independent acceptance.

The sole source writer `/root/control_refusal` continues targeted refusal tests
and then the native loss-publication correction. QA updates independent decoding
and raw reconstruction for the actual202-byte HBP refusal grammar, preserving
old scripts. Input-contract40 tests and cargo check passed; no claim is made that
those alone establish control behavior. Composite restart and qualification
remain mandatory and cannot be waived to fit the remaining ceiling.


### 21:51 UTC — refusal review and bounded QA reassignment

[Same-reviewer refusal inspection](artifacts/correctness/refusal-01-review.txt)
finds two HIGH defects: the discarded upper candidate still contributes to HBP
D/P aggregation, and full typed refusal operands stop before the final receiver
receipt. Both are accepted, with correction and derived tests assigned to the
sole writer before loss-table work. Cut05 freezes this source for real execution;
its result cannot establish corrected refusal behavior. The clarified wire
contract specifies202 body bytes excluding the u16 length (204 wire bytes), all
24 operands and signed coefficient/domain semantics.

The original QA conversation retained a strict positive sediment readback but
did not execute its assigned decoder update or four negatives after repeated
continuations. Root executed [four negative cases](artifacts/public-sediment-negative-01/results.json);
all reject without a report and preserve input identities. The same correctness
reviewer independently checked this bounded evidence. Refusal-aware independent
decoding/raw reconstruction is still missing, so `/root/qa_refusal` receives
that distinct unfinished QA scope, including the real control comparison. This
is a replacement for unavailable execution coverage, not an automatic second
review wave. Existing QA findings/evidence remain retained; new source still
needs complementary independent QA review.


Cut05 all-three release build passes in108.160s with unchanged source and default
orchestrator features. Immutable binaries and actual generated worker sidecar
are retained. Positive supervised run passes in6.650223s wall,6.353654s user,
.141584s system with unchanged identities. Control fails in3.078656s at
`supplied_native_v4.native_hbp.operands`, with no terminal HBP/receiver output;
[raw worker error](artifacts/receiver-stable-05/control/output/hillslope-jobs/H1/H1.stderr.log)
is retained. This is first actual control evidence for the refusal increment,
not successful refusal validation. Writer corrects accepted accounting/custody
findings and adds derived tests before the next frozen run.


### 21:58 UTC — successful real control, remaining receiver custody defect

Cut06 all-three release build passes109.749s, unchanged source/default features.
The new accounting test is reported1/1PASS; its original12.1s result has only
message custody, so durable rerun evidence remains required. Actual control now
passes6.450326s wall/6.267240s user/.149933s system with unchanged identities.
Positive passes11.363236s wall/7.622583s user/.119062s system while the separate
cache copy runs; this is a contended timing observation, not a performance
regression claim. Both runs retain actualHBP and publicoutputs.

Root inspects actual receiver JSON and finds the second refusal-review HIGH
still unresolved: writer added a flat typed vector to supervisor inventory,
but final `receiver-receipt.json` contains no refusal fields. Flat accumulation
also loses day association. Writer must publish per-day typed custody in the
actual final receipt and test it. No review clearance is inferred from compile
or successful routing. QA independently audits cut06 HBP/raw/water/control
comparison while this correction proceeds.

Build-cache growth would threaten the recovered17GB/workdir reserve. Root
copies the20GB package target under the host-heavy lock to
`/tmp/nwh-target-20261221`, preserving the original target entirely. This is a
disposable cache on the separate filesystem, not durable source/evidence
custody. [Copy record](artifacts/cache-copy-01/result.json) retains command,
exit/time/capacity. Subsequent build/test shells explicitly select this target;
required frozen binaries and raw evidence stay in durable package-owned roots.


### 22:02 UTC — independent signed comparison passes

Replacement independent QA `/root/qa_refusal` completes cut06 HBP/raw/water and
receiver audits. Control has exactly one validated refusal: interval1/hour1,
actual widths[.15,.15,.15,.15], upper discarded/lower unavailable and two discarded
quanta. Independent raw reconstruction excludes both lane D/P contributions,
retains every other hour and checks actual carry. Positive has no refusals.
Both receiver conservation reconstructions pass; positive versus independently
audited control outlet delta is+0.23568598088577514m³, above frozen0.001m³.
[Positive comparison evidence](artifacts/qa/receiver-stable-06-positive-receiver-reconstruction-v6.json)
and companion exact commands, script hashes, raw logs and control reports are
retained. The initial control-oracle command incorrectly used positive run ID
2026122101 and failed to find raw files; its log remains, and corrected control
command uses2026122001. No scientific tolerance changed.

QA independently confirms missing actual receiver-JSON refusal custody remains
BLOCKING. Latest source adds dated `wave1_diagnostic_refusals` including tags,
actual widths/attempted inflow/discarded upper totals; execution verification is
pending. The same correctness reviewer checks this source fix and cut06 D/P
execution while the next writer works on output reduction.

Original `/root/control_refusal` completed its refusal increment but stopped
before loss implementation. Source custody transfers exclusively to
`/root/loss_writer`, implementing SC-ROUTE INV-ROUTE-024 and all eight native
loss-table projections through focused tests. The prior writer is stopped.
Remaining broader refusal mutations/fatal/carry tests, accepted-fine witness
negatives, width parity, composite restart and full qualification remain required.
Development binding/unit checks pass for all four changed contracts; A0 admission
correctly fails draft/in-review status and will be repeated after independent
scientific clearance, not bypassed by changing lifecycle fields prematurely.


### 22:05 UTC — production parser refusal mutations

Root compiles a package-only [functional probe](artifacts/hbp-parser-probe.rs)
against the frozen cut06 production input-contract rlib retained in the old
unchanged target. [Build custody](artifacts/hbp-parser-probe-build-record.json)
records the pinned command and library basis. Initial direct rustc linking
failed because it omitted the release ThinLTO setting; that raw failure remains.
The corrected `-C lto=thin` link succeeds, without changing production source.

[Mutation protocol/results](artifacts/hbp-refusal-mutations-01/results.json)
record24 cases PASS: one real refusal-bearing control accepted,23 malformed
inputs rejected. Semantic cases recompute structural CRCs and require the
production refusal diagnostic; they cover body length, all tags/activity,
count range, operand/fraction domains and sum, positive-zero refused sediment,
duplicate/unsorted hours. Truncation/corruption also reject. Original inputs,
probe/library/oracle/helper identities remain unchanged. Independent QA reviews
this functional campaign. It does not establish producer fatal-error behavior,
supervisor retry or composite restart, which remain separate obligations.


### 22:12 UTC — loss integration corrections and restart preparation

The first loss implementation compiles and its two focused tests pass; root
inspects actual logs, originally written to repository-root
`artifacts/loss-implementation-01`, and copies them into the package with exact
original-path/hash custody. Those tests do not establish complete semantics.
Root finds and accepts further required corrections before freezing: declared
coverage must independently bind every expected date including the last;
hillslope ID/terminal S/L/D/P/export must remain distinct from channel
ID/outlet/D/class egress; hillslope sediment is kg while channel sediment is
tonne; outlet dynamic units must match their actual key; missing required or
nonfinite operands cannot silently become zero. Reduction/admission must occur
before writing daily outputs. `/root/loss_writer` retains sole source custody
through these fixes and derived tests, rather than passing known WIP to restart.

Principal adopts explicit native fixed-schema class semantics before measurement:
five actual particle rows retain diameters; exported fractions use cumulative
class mass/total mass when positive and null when the ratio is undefined at
zero export. This is a native Parquet presentation inference, not a claim that
legacy text emits those rows. Pinned `endchn.for242–245` and
`annchn.for255–260` suppress class text below1kg; positive cumulative ratios
are sourced at their previously recorded fraction calculations. SC-ROUTE
INV-ROUTE-024 must label the inference and retain typed guard/test bindings.

`/root/composite_writer` prepares restart implementation READ-ONLY while loss
remains the sole production writer. It identifies existing V5 staging/marker-last
seams and the strict complete-history parser whose sole prefix difference is
cardinality; no alternate physical solver or replay path is authorized. The
required restart/failure/no-replay tests remain in the package acceptance.

The same correctness reviewer [clears refused-pair D/P by source and cut06](artifacts/correctness/refusal-02-review.txt),
but final receiver custody remains static-only until the next run. QA now has
explicit `receiver-reconstruction-v7.py` with mandatory day-bound HBP-to-JSON
receipt equality. Earlier v6 behavior is retained separately and replayed to
byte-identical output; that replay is not a claim of original script-byte custody.
Final reproduction uses v7 and will retain its exact executed source.
QA also accepts [separately recorded probe relink](artifacts/hbp-parser-probe-relink-01/result.json):
source/library inputs unchanged, exit0, and output byte-identical to the
original parser-campaign probe. This closes the bounded link-evidence gap,
without relabeling the fresh relink as the original build log.


### 22:24 UTC — cut07 integration and remaining review fixes

Cut07 builds all three release executables in93.093s with unchanged source and
default features. Positive runs6.505571s wall/6.325706s user/.145257s system;
control runs6.341242s wall/6.201982s user/.112315s system. Both retain unchanged
identities. Actual dated receiver refusal counts are positive[0,0],control[1,0].
Independent v7 QA compares every receipt tag and all operand binary64 bits to
the corresponding HBP day and passes; conservation and signed delta remain
+0.23568598088577514m³. Exact executed helper copies and before/after hashes are
retained under `artifacts/qa/receiver-stable-07-*`.

[Same-reviewer loss review](artifacts/correctness/loss-01-review.txt) clears the
original annual/average grain, five-class metadata and source/unit mappings,
but finds three HIGH boundary defects: overflow when combining finite annual
totals, conversion overflow from finite diameter metres to millimetres, and
conflation of calendar-year annual groups with the declared simulation-year
average divisor. All are accepted. Sole writer adds pre-publication validation
and separate expected simulation-year identities/divisor; explicit negative
and cross-calendar regression tests and same-reviewer fix checks remain needed.
No package acceptance is inferred from the previously passing10 output tests.

The first eight-table QA audit failed its invented `Type=hillslope` predicate.
Root readback confirms actual hill/annualhill IDs are1, not2 as initially reported;
`Type=watershed` alone triggered the combined guard. The original failed oracle
and logs remain. Root reads accepted ADR-0019, which supersedes the advice's
stale ADR-0005 citation: openWEPP owns its output surface. Principal preserves
the existing `Type=watershed` public run-mode label; dataset path plus IDs
identify hillslope/channel entities, and INV-ROUTE-024 now states this explicitly.
No production Type value, numeric target or frozen input is changed to fit QA.
Preliminary corrected loss readback passes; required Arrow metadata checks and
fraction-to-mass closure remain incomplete and are not accepted yet. Any
arithmetic-association correction must preserve its first failure and use the
canonical boundary rather than silently relaxing a measured predicate.


### 22:27 UTC — source transfer and remaining public-boundary test gaps

Loss writer completes the three private reducer/conversion regression cases
and all10 output tests plus runner check pass in `nextest-08.log`. Root transfers
sole source custody to `/root/composite_writer` at22:24; loss writer is stopped.
Same-reviewer [follow-up](artifacts/correctness/loss-02-review.txt) confirms the
conversion/calendar/finite checks but finds an unvalidated public declared-year
divisor and an ignored validated-total parameter followed by duplicated folding.
These accepted HIGH/MEDIUM fixes and public-entrypoint no-output/cross-year tests
are assigned to the current sole writer. Private reducer tests alone are not
publication workflow evidence, so those obligations remain open.

QA v3 eight-table readback passes both cut07 arms in its stated field-unit,
identity, operand/digest and class-mass scope; exact helper custody is retained.
It does not independently inspect schema-level version/table metadata. Final
reproduction now invokes v7 receiver custody and v3 loss readback alongside
HBP/raw/water/heat and strict aggregate sediment audits.

`/root/witness_tests` receives READ-ONLY preparation for the outstanding
accepted-fine thermal/transport negative paths, width-normalization parity/reuse
and producer fatal-error tests. This preparation does not create a second source
writer. Source transfer for actual test edits will be explicit after composite
work; no acceptance requirement is deferred beyond this package.


### 22:44 UTC — composite progress, independent findings and actual-run limits

Same correctness reviewer statically clears shared complete/prefix parser
validation, positional leading-prefix chronology, direct scientific-value
conversion and IEEE-bit carry serialization/domain/state joins. Two HIGH findings
remain pending reviewer verification: mutable public validated-prefix fields and
missing authenticated header/particle/dimension accessors for same-packet rebuild.
The writer has made those fields private and added immutable accessors; runner
check passes. Mandatory parse/conversion every-f64-family and real same-prefix
rebuild tests, complete-parser rejection and empty/nonleading/extra negatives
remain open. A parser retaining input bytes is not rebuild evidence.

The writer also added current source/context/receiver/runfile/supplied/executable/
creation cross-checks, public erosion digest joins and exact carry-state bit joins.
Actual development stop and resume exited successfully, but independent QA finds
`artifacts/composite-implementation-01/actual-stop-resume-04/` insufficient for
workflow acceptance: logs have no exact argv/timing/exit records, the executable
hash points to a mutable disposable debug path, and the HEAD alone does not bind
the dirty implementation. Its retained HBP, prior HBP, raw days and checkpoint
chain are diagnostic input custody only. This supersedes any implication that
that directory qualifies restart reproduction.

Root prepared `artifacts/compare-native-restart.py` before execution: one frozen
build-bound full run and one stop/fresh-process resume; exact raw hydraulic/
erosion bytes; independent full-HBP decode and IEEE-bit comparison; only actual
creation UTC and its consequent packet digest differ across independent runs.
Input/runfile/source digests are not normalized. The driver explicitly cannot
prove solver no-replay, late-failure behavior or final-only retry. Python compile
passes; execution and independent helper review are pending. The qualification
batch now checks the fixed00:37 UTC ceiling before each new check and records
undispatched checks; an in-flight useful job can be retained at the boundary.

Principal continuation decision: source work remains with the same writer,
now bounded first to continuous every-midnight checkpointing, private composite
namespace and general K restoration plus focused tests. Final-only retry, public
loss guards/tests, scientific witness/fatal/width tests and full qualification
remain required, not deferred or waived. No production publication has occurred.
Conservative elapsed6.12/8 hours; no excluded waits. Durable source/evidence and
existing recovery pin remain principal-owned through qualified publication or an
explicit recoverable HOLD.


### 22:54 UTC — continuous checkpoint fixes and executable negative baseline

Same correctness reviewer clears the immutable prefix API/accessors and private
`native-wave1-composite` namespace. Prior exponent/string/strict-UTC/calendar/
paired-identity/ordinal-overflow evidence is retained and need not be repeated.
General K remains blocked: first-day cardinality and committed-pair validation
were still hardcoded despite computing a committed index. Writer owns those
fixes, ordered prior pair/erosion joins and required four-day derived resume test.
Bit-family conversion, real retained-metadata prefix rebuild, prefix rejection
matrix and instrumented no-replay tests remain unexecuted obligations.

A fresh development continuous run exposed `supplied_native_v4.completed_set`
after adding final-candidate staging. Principal inspected the exact directory
membership guard: the newly retained final candidate must be included in the
validated auxiliary snapshot, not accommodated by loosening directory validation.
Continue the same writer on this concrete correction, general-K restoration and
final retry. Final HBP bytes are now retained create-only before public HBP
publication; consumption/authentication and marker/failure-window coverage remain
under implementation. No compile or partial development execution closes them.

The package `inputs` tree has37 inventoried files, including six earlier produced
HBP/creation/raw-day files already present in the cut07 inventory. Earlier31-input
wording refers to the immutable actual inputs, not all retained files. None were
retuned or removed. The revised restart driver explicitly materializes exactly31
inputs into fresh arms and retains hashes/names of the six excluded prior
products. Independent QA accepts this distinction and withdraws its proposed
absence-of-creation-at-stop requirement: creation UTC is mandatory private custody
allocated before checkpointing. Final public HBP and run manifest must be absent
at stop; creation receipt must remain present and unchanged.

Ran the corrected driver against immutable pre-composite cut07 as a negative
baseline in `artifacts/native-restart-pre-composite-01`: uninterrupted direct CLI
PASS6.408735948s wall,6.271935s user,0.110977s system; explicit stop exits1 at
`supplied_native_v4.watershed_erosion_handoff.restart`. Exact commands, streams,
source patch/build identities, immutable copied executable and input materialization
are retained. This expected pre-change failure is not a composite acceptance run.
Copied executable under that evidence directory is local durable binary custody,
not intended as a large Git source object; principal retains it through disposition.

Independent QA statically accepts revised restart helper bounded scope and the
new16-case production supervisor inventory probe/mutation protocol. Neither final
restart nor inventory campaign has run. The latter covers valid native inventory,
generated freshness, corruption/truncation beyond the manifest-digest guard,
duplicate/foreign identities, second missing entry, missing/invalid custody and
checksum guards; it invokes the actual production inventory API, not routing or
worker execution. Root added exact production-library identities to final build
records and a direct probe linker so these campaigns bind to final source.
Python compilation passes; execution remains pending.

The restart driver additionally supports a prospectively declared actual
final-only retry: retain/remove generated final HBP and manifest, rerun normally,
require exact same-generation HBP/raw/checkpoint bytes and manifest source/output
joins. Instrumented solver no-replay remains separate and required.


### 23:14 UTC — cut08 evidence and adopted terminal-publication correction

Frozen cut08 builds all3 release binaries with unchanged source in107.440072s,
observed default orchestrator features and exact library identities. Durable
binaries remain in `/workdir/.cache/openwepp/native-watershed-20261221-baseline-binaries/receiver-stable-08`.
Actual fresh-process driver reaches successful full/stop/resume and both
independent HBP oracles, raw-pair/erosion byte equality and decoded scientific
IEEE-bit equality. Commands report8.519188s full,3.388146s stop and3.444846s resume;
the full run overlaps probe linking, so timing is potentially contended.
Missing-final-HBP/manifest retry fails `supplied_native_v4.completed_set` and the
driver emits no overall PASS. The retained before-retry HBP/manifest preserve the
successful preceding result; the failed retry leaves the live manifest absent.
Independent QA confirms this bounded disposition in
`artifacts/qa/cut08-restart-inventory-independent-review.json`.

The same frozen production supervisor inventory probe passes16/16 cases. The
production complete parser passes25/25 (real refusal control, semantic/structural
mutations and private-prefix rejection), with actual link/library/source custody.
These are inventory/parser boundary tests, not worker failure or solver no-replay.
Actual supervised event/control reproduction and all independent water/heat,
receiver/refusal, strict public sediment and eight-table loss audits PASS in
`artifacts/receiver-stable-08/reproduction-01`; signed outlet delta remains
+0.23568598088577514m3. Event wall/user/system6.930423/6.639030/.246873s;
control6.755669/6.517421/.202196s. Ordinary protected connected CLI also passes
6.465009s, with both daily pair files byte-identical to the previous qualified
fresh reproduction. This is not the terminal wheat/dry/snow/full campaign.

Loss writer closes the earlier public divisor/total/overflow defects and11/11
output tests pass (`nextest-12.log`). Same correctness reviewer then finds a
remaining ordered-year guard: set equality accepts [2,1] or [1,2,1]. Both need
public no-output rejection, alongside restoring the same-calendar aggregation
positive in addition to the new cross-calendar case. Source custody transferred
back to composite writer; these small remaining loss fixes share that sole writer.

Same correctness reviewer records five structural blockers in
`artifacts/correctness/composite-flow-review-03.txt`: prefix/V5 terminal binding,
all ordered prefix pair/erosion joins, final-day publication before candidate
staging, asymmetric exact-byte output custody and optional/name-only auxiliary
allowances. Source corrections are in progress; no compile-only result closes them.

Named architectural escalation `/root/final_transaction_advisor` inspected the
last-day publication gap read-only. This is design advice, not acceptance and
cannot count as either independent reviewer. Principal adopts a typed terminal
capsule containing actual final pair/erosion/full-HBP bytes and source identity,
staged/strictly validated before final public visibility. Recovery dispatches
before the completed-set gate and before frame/solver construction, authenticates
all prior sources and preflights every existing final target before any repair,
then creates missing exact outputs and installs a final marker last. Final-run
manifest follows. No fabricated successor V5 state is needed. Before capsule
installation the preceding midnight remains the recovery point; after installation
publication repair uses retained actual bytes without solver replay. Required
failure injections cover each publication boundary and later-target conflict
before earlier-target repair. Existing file-sync evidence supports process
interruption only, not power-loss durability.

The remaining canonical private-prefix/capsule custody text is assigned before
this terminal transaction change. Earlier private-prefix implementation relied on
retained package design advice; no retroactive contract-first sequence is claimed.
All required dual review, scientific/witness/fatal/width tests, critical qualification,
production push and fresh reproduction remain binding under the fixed00:37 ceiling.


### 23:18 UTC — implementation reassignment after stalled terminal refactor

The previous composite writer added ordered prefix/V5 joins, normal/external
output custody and an early shared HBP builder, but repeatedly returned compile-only
partial results. Its final report still left the old post-loop builder duplicated
and the terminal capsule/marker transaction unfinished. Principal reassessment:
retain these recoverable changes, stop that writer and transfer sole production
source ownership to `/root/terminal_writer` (fresh implementer role, no nested
agents). This is a concrete implementation reassignment after unresolved cycles,
not a renewed allowance. The adopted terminal design and reviewer findings are
unchanged. Target the coherent transaction and focused failure tests by23:35;
that management target does not extend the00:37 hard stop.

`/root/witness_tests` has completed read-only preparation. Its transport proposal
uses cfg(test)-only tracing at the actual accepted controller commit, not merely
an elementary candidate completion; coarse rejection/localization returning Err
has no public report. Exact first-half and deterministic second-half physical
protocols are retained in conversation for source transfer. Fatal classification
and width tests still require a narrow role-aware classifier and reuse of the
single canonical management width normalizer. None are claimed implemented.

The ordered loss-year guard now checks first1, adjacent0/+1 and final declared
identity, with focused [2,1]/[1,2,1] public no-output tests passing. The additional
same-calendar public positive remains pending. Two required independent reviewers
remain correctness and QA; architectural advice did not satisfy acceptance review.
No source commit, production push or terminal qualification has occurred.


### 23:26 UTC — actual late-worker failure and supervisor preservation

Root froze and ran `artifacts/native-late-worker-failure.py` against cut08 in
`artifacts/late-worker-cut08-01`. The wrapper executes the real immutable native
CLI unchanged, then injects exit97 only after successful completion; it does not
fabricate physics output. The supervisor returns CLIWAT-E-043 before any Parquet
or receiver receipt. The actual HBP digest joins its real producer manifest, and
14 committed native/HBP/manifest/creation files are retained byte-identically.
A second supervisor invocation returns CLIWAT-E-044 for the existing native PASS
without relaunching the child; the external invocation log stays exactly one
entry/completion pair. Protocol, commands, streams, input/build/executable hashes
and protected-byte inventory are retained. Same independent QA confirms PASS
within this refusal/preservation scope. This is not successful final repair,
solver-counter no-replay or power-loss durability evidence.

QA contract-promotion review keeps HBP/SED/ROUTE activation on HOLD: HBP private
capsule prose needs explicit guard/BEI mapping and reconciliation with existing
SC-NATIVEPARAM INV-NATIVEPARAM-026. That V4 invariant already authorizes composite
prefix/carry/empty-pending/marker-last custody; the newly drafted terminal repair
must be mapped consistently rather than treated as package-only authority. The
terminal writer owns this reconciliation and the outstanding process-interruption
transaction. Scientific witness/fatal/width tests, final loss same-calendar test,
critical qualification, production publication and fresh reproduction remain open.


### 23:40 UTC — terminal review and recovery protocol correction

Same correctness reviewer inspected runfile SHA
`2d380cf4e9f643793261ee2fc4a9cc8dc2ab4c2c8d2844c97f0d5aa65b7d8b22`.
Blocking findings: creation receipt allocated before capsule validation; unsafe
`exists()` classification of dangling symlinks; missing current-source/context
join before repair writes; incomplete initial/repair target preflight and acceptance
of a marker with missing targets; incomplete general-K snapshot retention; required
auxiliary digests omitted from exact directory membership; and the exact checkpoint
schema name differing between SC-NATIVEPARAM and production. Sole terminal writer
owns corrections and focused verification. Cleared static portions are actual
candidate/capsule staging before final pair, capsule byte/ordered scientific joins,
marker-last creation when absent, and normal external HBP/erosion digest custody.
Review is static; no passing execution is inferred.

The genuine native terminal test first failed because its fixture omitted the
requested runfile alias; that was fixed. Its next run aborted with stack overflow
before assertions. Raw streams remain under `artifacts/terminal-implementation-01`.
The writer is checking the existing bounded large-stack fixture pattern and will
rerun the actual workflow. Neither this failure nor the earlier cut08 retry failure
is replaced by compilation evidence.

Root corrected the forthcoming restart driver protocol: final-only failure now
removes only the manifest after the terminal marker. A missing HBP beneath a visible
marker is an invalid state and must reject. The separately declared terminal-partial
case removes the marker as well as final pair/erosion/HBP/manifest before retry,
representing interruption before marker publication. Historical cut08 failing
protocol and executed helper copy remain unchanged. These corrected experiments
are not yet run.


### 23:42 UTC — bounded static checks and remaining executed-test gaps

`artifacts/prequalification-static-01/commands.json` records actual commands,
exit codes and before/after production+authority patch hashes during implementation.
Anti-evasion passes, all four touched contract unit checks pass, and NativeParam,
Route and Sed binding checks pass. A0 fails because changed HBP authority remains
in_review/draft; this is expected pending acceptance, not waived. HBP binding check
also fails: its terminal-capsule binding row treats external INV-NATIVEPARAM-026 as
a local HBP ID. Writer owns the proper local binding/external-reference correction.
These are prequalification observations, not terminal qualification.

The native fixture now uses the established 32MiB worker pattern and executes the
real two-day workflow. It fails `supplied_native_v4.completed_set` before terminal
fault setup; raw `frozen-capsule-stack.stderr` is retained. Writer is correcting
snapshot accounting and every pending review finding before rerun.

Same independent QA confirms no retained execution yet closes controller-level
accepted-fine thermal/transport witness negatives, role-aware fatal-error
classification, canonical width-normalization reuse/parity, same-calendar loss
aggregation positive, or general-K/every-f64-family/private-prefix tests. Cut08
bounded evidence remains reusable only for its identified source and scope.


### 23:46 UTC — terminal completion reassignment and actual carry continuity

The terminal writer repeatedly returned after single edits with required fixes
and test reruns pending despite explicit continuation. The membership-only fix
still fails the actual first-run completed-set check. Its last untested patch
recaptures missing public pairs post-loop, which risks replacing retained custody
with a later read. Principal stops that writer and transfers sole production
ownership to `/root/terminal_completion`, a fresh implementer with the complete
seven-finding scope and test completion requirement. No new allowance is created.
The old raw failed streams and source remain recoverable. Dynamic propagation of
the completed-set field through exact-directory snapshot recheck means the failure
is not conclusively localized to cardinality by that field alone; the required-aux
membership omission is also a concrete candidate. Root has directed actual
failure localization and custody-preserving correction, not speculative recapture.

Root ran `artifacts/native-carry-continuity.py` on actual cut08 event and control
outputs. `artifacts/carry-continuity-cut08-01/` retains commands, exit0 logs and
reports with input/helper hashes. For both lanes, day1 carries_after_day equal
day2 carries_before_day by exact f64 bits for rfcum, daydis and rill width, and
exact integer ifrost. Source lineage/runfile/supplied joins and unchanged input
bytes pass. Event has zero refusals; control has one. Same independent QA confirms
this bounded result and helper identity
`444098c36a9c12dd463234b7143a5971ed9bafbac5965cbcaa867e56aaf61851`.
This closes actual adjacent carry continuity only; it does not establish initial
width-normalizer reuse/parity or fatal-error classification. The reproduction
driver now includes this check and guards each dispatch against the fixed ceiling.

Prequalification format check fails on current unformatted source; retained
`prequalification-static-01/format.*` is observational during edits. Writer owns
formatting its final source before terminal review; no lint/whole-workspace
qualification, production push or fresh checkout is claimed.


### 23:52 UTC — native positive recovery and fresh-checkout preparation

`terminal-implementation-02/focused-nextest.log` records the genuine frozen native
terminal repair test PASS in73.373s. It restores actual final pair/erosion/HBP/marker
bytes with actual solver-entry counters zero. This run followed the required-aux
membership fix and removal of unsafe late public-pair recapture. Subsequent capsule
nonregular/marker/source-context hardening has compile evidence only so far; writer
must rerun after all fixes. Creation-receipt ordering, complete initial preflight,
and negative fault coverage are still required, with explicit continued assignment.
The HBP core now cites canonical INV-NATIVEPARAM-026 before its exposure row; its
strict binding check passes. The prior attempted G-HBP-019 binding-only correction
failed because the checker maps INV/OBL authority, not guard IDs; both failed logs
remain retained. No validator was weakened and authority remains draft.

To reserve actual delivery time, root prepared a clean detached baseline worktree
at `/tmp/openwepp-native-watershed-fresh-20261221`, HEAD
`a2a4bea2b7953099ca5ee251a5d5237d70862a4e`, clean status. This is preparation only,
not a final-source checkout/build/reproduction. Its future isolated target is
`/tmp/nwh-fresh-target-20261221`; copied release dependency cache explicitly excludes
all200 matched openWEPP workspace artifacts. Source checkout, elapsed23.516s and
cache-copy exclusions are retained under `artifacts/fresh-checkout-preparation-01`.
Production source must still qualify and be published before the fresh checkout is
advanced to the exact published commit and rebuilt. No production merge has occurred.


### 00:01 UTC — bounded disposition reassessment and final validation priority

The expanded genuine native fixture passes116.590s after initial all-target
preflight and negative marker/malformed/dangling-capsule cases. Its raw compile
failure and corrected run remain in `terminal-implementation-02/focused-nextest-terminal-negatives.log`.
Same correctness reviewer at source8becd9495c42e09a4007ae23671a3c9e04e76647a3ddfaeea24e6ff724f101a3
clears the prior seven findings, but identifies four HIGH custody gaps: nonfinal
and completed-set erosion digests not retained; optional name-only retention still
used for required native auxiliaries; initial candidate AlreadyExists lacking exact
readback; and orphan terminal material without capsule not rejected before solver.
Full attributable static review is `artifacts/correctness/terminal-capsule-review-05.txt`,
SHA1afd0881c4ca8eb52bd575e82af279b61c2fe432230f038e8692790c4b212793.
Current sole writer owns these fixes and their real-fixture negative rerun.

Root's actual strict upstream Clippy diagnostic fails in input-contract with8 lib
and11 lib-test diagnostics; source before/after hashes agree. Evidence, command,
streams and source patches are `prequalification-static-01/upstream-lint.*`.
These are new-candidate diagnostics, not inherited waivers. Exact floating-point
schema checks must not be weakened to tolerances merely to silence lint.

Read-only bridge-author readiness estimates the remaining accepted-fine transport,
thermal, canonical-width and fatal-classifier test implementation beyond the
remaining allowance. Principal reassessment: production disposition is HOLD;
continue authorized work under the same fixed ceiling, prioritizing coherent
custody fixes, broad current-source regression and recoverable local source. No
failed/current required test is retrospectively deferred or waived. Source must
not be published as qualified. A local candidate fresh-checkout experiment may
still supply bounded reproducibility evidence if time remains; it would not be a
production-merged reproduction. Original user checkout remains untouched.


### 00:03 UTC — validation order at the fixed-budget HOLD boundary

Root moves the unchanged full workspace nextest command to the first check after
source identity capture in `artifacts/qualify.sh`. This prioritizes the longest
mandatory critical correctness requirement inside the remaining allowance.
All other selected checks, exact source/HEAD/index freeze checks, raw logging and
00:37 dispatch guards remain; none is waived. The forthcoming clean local checkpoint
will be explicitly WIP/HOLD and will not be pushed to production. Source and required
raw evidence remain under principal custody. Remaining time is not enough for the
estimated unimplemented scientific test work plus all delivery gates; this is a
budget HOLD, not scientific impossibility or a declaration of production readiness.


### 00:08 UTC — local candidate freeze for broad validation

Latest genuine terminal recovery/negative test passes158.055s in
`terminal-implementation-02/focused-nextest-review05.log`. The preceding failure
mutated unused case.run instead of the actual native.run.toml entrypoint; that
fixture error is corrected and its failed run retained. Passing cases include
missing creation receipt repair and later-target conflict/source-change refusal
with zero actual solver entries. Writer reports the four review05 custody fixes
implemented; same-reviewer verification remains required. Shared ordinary V4 paths
retain their original optional auxiliary semantics; strict mandatory digest custody
is limited to native handoff paths. The last ordinary-V4 focused check may still be
running; source will be frozen only after writer relinquishes ownership.

Principal preserves a clean local WIP/HOLD commit for the unchanged selected broad
validation sequence. Its exact identity will be recorded by the validation driver
in `head.before` and source identity artifacts. No further implementation is planned
during the source/HEAD/index freeze. Required scientific tests, initial-width parity,
producer-fatal classification, general-K/prefix-family coverage, same-calendar loss
positive, final strict quality and dual acceptance remain open. A successful broad
regression would not by itself close these gaps or authorize production publication.


### 00:10 UTC — source ownership relinquished and local WIP checkpoint

Writer relinquished all source ownership. Final runner SHA256 is
`053afd7294f8767793ad51f2f9636209015f76a18a5ce9a1023c4327a9cd66a6`;
HBP contract `f7810356b7cc7f7a537836bc0a02fa078bb2185360cea419ae3184d261089fc8`;
NativeParam contract `ca971bd07df360801e3fb94e297c12b3c53e1ddc84636fdd9e3c48dea1411c36`.
`git diff --check` passes. The ordinary V4 focused command was interrupted during
freeze without a result; its log is not passing evidence. The full workspace run
will exercise ordinary V4 on the frozen local candidate. The last native focused
PASS precedes the final branch-preserving legacy optional-custody edit; no broader
source qualification is inferred. Four review05 corrections are implemented per
author; same-reviewer static verification is still pending. Source/HEAD/index are
frozen for the selected validation sequence, and all production HOLDs remain.


### 00:14 UTC — workspace compilation blockers corrected before rerun

Local WIP source checkpoint is d0d65580c2468d1c696ba73e3d436931d0aae298.
`qualification-hold-01` failed full-workspace compilation before any full test ran:
two hillslope-output test receipts lacked the new warm_zero_ice_witness field.
The consumer test compilation also exposed two old W5 contribution fixtures lacking
hourly_lateral_volume_m3. Root stopped the owned validation process tree, retained
its interruption receipt/logs, and explicitly reopened only these small test-fixture
initializers: synthetic receipts use false (no thermodynamic witness), and legacy
surface-only contributions use the existing empty optional lateral representation.
No production math, guard, assertion or test selection changed. Source is recommitted
locally and the same full workspace regression is rerun from the new clean checkpoint.

First attempt also records: whitespace/driver whitespace, Python imports, all four
contract binding/unit checks, anti-evasion, doctests, auth11(3), and A3(17) PASS;
A0 FAIL(draft authority), format FAIL, strict Clippy FAIL, dependency advisories FAIL.
Generation verification was invoked with the package base rather than its required
retained genesis, so its exit4 is an invocation error, not a demonstrated generation
drift. The rerun uses the exact genesis15763d7f6d5d4125333d9b7583424c714f5f5ea4
from assurance/v2/identity.lock.json. No validator or locked authority was changed.
The initial attempted durable bundle used a raw commit endpoint and was refused
as empty; that failure is retained and recovery will use the named HEAD endpoint.

### 00:54 UTC — resumed qualification preparation

The completed run left 134 isolated test executable copies in scratch. Retain
the frozen qualification and fixture files pending file-level recovery review.
The expired one-time owner deadline has been removed from the seven package
drivers so the authorized continuation and later reproductions can run.
No assertion or test selection is changed. Same independent QA reviewer
/root/qa_refusal will check current contract promotion gaps against earlier
findings, followed by /root/correctness. Both own subsequent fix verification.

### 00:55 UTC — leading prefix and storage decisions

Accepted /root/qa_refusal's remaining HBP guard finding. §11 now assigns
G-HBP-020 and a separate private-prefix BEI row under INV-NATIVEPARAM-026.
The terminal and leading-prefix rules have distinct validation paths. No layout,
promotion or physical change. Also identified a second read of a restored
erosion digest during retention, assigned to the restart writer.

The target still needs 65 GB available for the next full run. On the /tmp
device only 38.2 GB remained. The completed qualification left 133 top-level
isolated native-test-binary copies matching the durable canonical copy and
restore proof under /home/roger/.cache/openwepp/native-watershed-20261221-recovery-02.
Propose retiring only these exact 48,082,231,296 allocated bytes under lock,
with fresh user, identity and protected-file checks. Preserve the one nested
copy and all scientific/fixture files. Same QA reviewer checks the proposal.

### 00:57 UTC — storage recovered and independent authority follow-up

/root/qa_refusal verified G-HBP-020 and the separate private-prefix binding
PASS for text only. Strict HBP binding (six rows) and unit checks pass.
The previous deadline checks alone were removed, with Python syntax and
both shell syntax checks passing. Current /root/correctness checks authority
alignment independently. Existing findings remain open until verified.

QA reviewed [duplicate retirement](artifacts/storage-recovery-02). Accepted
quiescence, process identity and protected-file scope conditions. With all
qualification processes ended and the writer paused from heavy work, held
both the original task and host-heavy locks, checked recorded PID/start time
and live users. Ran sudo -n /usr/bin/python3 -I against the retained
retire-duplicates.py, exit 0. Script SHA-256
079a7360cc9df491983ffd76ce1330fe0cb8600f6e0d026e5a57935393ba6453,
manifest 4e0d23967e503882084d1da814775ad3af6acd53ef096d0a581584d67facc858,
journal ecf3384f130533b45bfcefbdd4d98112a726256f9fb89456b9ca2c3ccc0e6c4d.
Retired only the 133 selected duplicate executables. Protected regular-file
bytes match. Free /tmp bytes rose from 38,269,263,872 to 86,351,495,168.
Retain both durable recovery copies under the principal until superseded or
qualification closure. No other files released. The full workspace uses /tmp
for fixtures and build products with 65 GB reserved. The measured package
artifacts including earlier cuts total 1,022 MiB, so reserve 10 GB for evidence
on /workdir (11.69 GB free), with additional binary custody on /home/roger.
Scratch remains assigned to /tmp separately from this evidence reserve.

### 01:01 UTC — authority corrections before further implementation

Accept all four HIGHs and the chronology ambiguity from /root/correctness
on the previous static cut. HBP §3c, §11 and the error table distinguish
public kg from per-width TOL-SED-007 and ExpectedDay chronology from ordinary
history completeness. SC-SED rev65 and SC-NATIVEPARAM rev28 now keep lateral
receipts separate from surface. SC-SED adds the missing native guard and
exposure row. SC-ROUTE rev58 adds the omitted INV-ROUTE-023 rule and bounded
transmission equations from pinned trnlos.for:93–133, plus receiver and
INV-ROUTE-024 publication vectors. Native binding rows require dual review.
Four binding and unit checks passed before the final E022 clarification.
Both original independent reviewers will verify these changes.

The V4 three-day failure exposed a first-midnight restriction in the Direct
vegetated codec. Clarified the opt-in K-day boundary under INV-NATIVEPARAM-026
before extending that codec. Preserve standalone V3, ordinary V4 and plant-free
limits. Prospective four-day engineering control repeats day-two weather
with consecutive identities and re-bound descriptor/profile, never changing
the two-day event/control. Require exact full versus chained restart after
days two and three, real no-replay counters and refusal of prefix, identity
and carry mutations. Also require parser conversion and retained-metadata
byte reconstruction for the actual event and diagnostic refusal.

### 01:03 UTC — receipt and independent review

[Authority disposition](artifacts/disposition.md) records accepted findings
and fixes. Same reviewer cleared the units, HBP chronology and binding
corrections. Accepted subsequent AR06–08 and specified fixed receiver controls,
authenticated simulation-year divisor, per-lane clocks and last-day stop rejection.
Independent authority verification remains pending.

Ran the original QA intermediate r12 receipt helper unchanged against both
retained cut08 arms. [Recheck](artifacts/receipt-recheck-01) failed on event
day two (no dispatch) and control day one (typed unavailable lower result).
Those are distinct authorized branches. Assign /root/qa_refusal an independent
current receipt audit including them. Require both active days' actual upper
fractions, coefficients, slope, qin, qsout and accepted mass joins, zero
dispatch only on authenticated passby and no omitted failed quantum, one
known exact control refusal with discarded upper and unavailable lower,
and mutations. Retain v2 and failed runs. No new physics measurements.

### 01:05 UTC — direct admission coverage

The existing direct A0 input lacks bindings for the native HBP parser,
Wave-1 sources, receiver/kernel and loss writer. Add explicit atomic entries
for affected surfaces to tools/release/authority-policy/impact-map.json
and an exact blocking nextest package definition in gate-definitions.json.
This is direct science admission under that directory's README, independent
of retired planner tooling. Preserve every prior entry, require both JSON
schemas, A0, anti-evasion, auth11, touched A1/A3 and full workspace execution.
Include caller, parser and receiver packages. No external suite posture
changes. Both reviewers will inspect these validation bindings. Local venv
now includes jsonschema 4.26.0 for the two schema checks.

### 01:11 UTC — retry reassessment

At 5b17e899 plus the resumed working delta, the first focused run had empty
TMPDIR, producing relative fixture paths and empty-parent I/O failures. Four
scratch trees were relocated by same-device rename outside the checkout.
[Absolute TMPDIR rerun](artifacts/restart-repair-03/focused-v4-review06-rerun.log)
ran four tests, three passed including both ordinary V4 regressions and the
explicit-resume orphan refusal. The replacement test never reached its intended
mutation. Only day one existed after its broadly injected failure. Continue
the same writer with proven successful resume followed by manifest removal
only, or a path-specific injection with verified stage, then actual ordinary
retry and exact mutation/no-replay checks. Keep the failed runs.

Independent [raw receipt v2](artifacts/qa/raw-receipt-audit-v2.py) matches both
earlier cut08 arms, 24 ordinary transfers for the event versus 23 plus the
hour-index 1 control refusal, then 24 inactive slots each. Bind both audit
versions to reproduction and enforce counts. Direct admission schema checks
pass for all 166 map entries and ten gate definitions with prior rows intact.

### 01:14 UTC — correction evidence and general midnight implementation

[Replacement regression](artifacts/restart-repair-03/focused-replacement-01.log)
passed in 84.822 s. It first proves actual stop/resume success, removes only
the final manifest and checks replacement detection before installation.
The two ordinary cases and four orphan variants passed in the previous run.
Review06 fix verification remains with /root/correctness. Next sole writer
/root/composite_days owns the four-day native integration test, private prefix
roundtrip and mutation coverage, Direct vegetated midnight codec and V4
composite application. Bind SC-NATIVEPARAM rev28, HBP G-HBP-019/020 and
existing native ground custody, preserving ordinary first-midnight limits.
Capture the authentic four-day pre-fix failure before extending the codec.
Remaining work includes scientific witness, classification, canonical width,
HBP parser expectations, public loss positive, formatting, strict lint and
terminal qualification. Conservative additional elapsed 0.37 hours.

### 01:18 UTC — direct custody boundaries

Original /root/correctness verifies c31bedee digest retention and ordinary V4
gating statically. Accept both newly identified terminal bypasses. A final
connected pair without a capsule is also an orphan. A superseded explicit
nonfinal checkpoint must reject when any terminal capsule exists, even if
well-formed. The ordinary retry path alone validates/repairs an existing
terminal generation. Neither case may enter a solver or change files. Test
both using the same real stop and counters. The focused four-day driver has
now [reproduced](artifacts/composite-days-04/pre-fix-four-day-rerun.log)
the pre-fix first-midnight custody failure in actual execution.

Original reviewer clears AR09 and static authority wording. After an initial
policy gap, the direct admission map now includes the native handoff gate
on the affected public roughness exports, material owners and accepted-stage
witness paths, retaining prior obligations. Correctness verified these new
bindings, 176 atomic entries and ten definitions pass schema checks. QA
verified contract text and the earlier admission rows. Production remains held.

### 01:24 UTC — static authority adopted

After both independent verifications, adopt HBP 0.2.8, NATIVEPARAM 28,
ROUTE 58 and SED 65 as static authority. /root/correctness returned GO on
the text and admission fixes. /root/qa_refusal returned PASS including
AR09, the four amendments and policy. The identity clarification was a
file hash, SHA-256 b93747bd0641750fb4b291a157c91f60b96aca8f20537584abbc06e935132ae6.
The [disposition](artifacts/disposition.md) closes the static findings only.
Binding promotion, runtime acceptance and source approval remain separate.
[Admission](artifacts/admission-resume-02/result.log) passes with 48 contracts
and 36 science surfaces, four strict binding checks, four unit checks and
the anti-evasion guard. Rerun all on frozen source.

Plan both terminal builds against the same 37-file protected package inventory,
omitting the six earlier products when staging clean inputs. Capture the
original identities. Run both supervisor arms, real restart, recovery, late
worker refusal and linked parser and inventory probes. Include the previous
connected campaign with wheat, dry and snow on both binaries where applicable,
and explicitly compare connected day bytes to the prior fresh baseline.
Add a parsed negative-zero chnk case with refreshed receiver digest. QA owns
independent comparison of fresh and qualified output. Keep large generated
runs in durable home storage with indexed raw evidence and preserve source,
receipts and scientific results in package custody. Additional elapsed 0.54 h.

### 01:26 UTC — negative-zero regression and build custody

[Receiver mutation](artifacts/chnk-before-01/results.json) on release cut08
demonstrates erroneous successful execution for parsed chnk = −0.0 with
rebound source digest, exit 0 in 6.947 s. Require CLIWAT-E-051 after exact
positive-zero enforcement with no comparison tolerance. Preserve the other
parsed receiver controls. Retain the complete failed workflow at
/home/roger/.cache/openwepp/nwh-20261221-execution/chnk-before.

The codec edit first failed compilation from arguments left in a struct
initializer. The writer removed those expressions, repeated pinned checking
successfully and now runs the four-day test. The bare formatting attempt
lacked Cargo. Use only tools/dev/develop for Rust checks. Continue on the
same scientific scope after those integration failures. The [release workflow](artifacts/verify-release.sh)
now dispatches the declared release checks, authenticates all 37 input files,
retains a durable executable copy and runs the former protected campaign
using its required original binary paths. Its shell and embedded Python
parse. Verify execution after source review. No old release metadata reused.

### 01:33 UTC — K-day restore reassessment

e5e4bfce3 preserves approved authority and review tooling. First four-day
[rerun](artifacts/composite-days-04/four-day-k-rerun1.log) reached the
second checkpoint then searched inside an encoded payload as plain text.
The revised typed V5 decode passed that point. [Rerun 2](artifacts/composite-days-04/four-day-k-rerun2.log)
rejected further restore at supplied_native_v3.checkpoint.terminal_witness.
Retain the precise checkpoint, trace committed count and individual receipt,
state and clock predicates. In particular the runner assembled rain IDs
from one day while the owner accumulates consumed IDs. Continue the same
writer for two further evidence-driven cycles under unchanged acceptance.
Count 0.69 additional active hours, including waits and concurrent QA.
QA comparator v1 rejected a changed erosion day and omitted public loss
table on retained cut08. Principal review found it would reject differing
build paths and sidecars across valid builds. Require v2 to verify each
build, manifest and digest separately with normalized path sets and actual
scientific byte equality. Preserve v1 as a self-check only.

### 01:43 UTC — custody reconciliation

After [rerun 3](artifacts/composite-days-04/four-day-k-rerun3.log) still failed
the terminal witness, independent review identified day-one receiver IDs
inside a later material history. Use the final record and validate history
length. [Rerun 4](artifacts/composite-days-04/four-day-k-rerun4.log) rejected
the first pair because public sink epoch integers and material floating
seconds are distinct JSON number representations. Public day two confirms
matching keys, times 86400 and 172800 seconds. Keep exact day integers,
match epoch values bitwise in the authorized time domain. Reviewer withdrew
the initial concern about field names after checking that actual pair.
[Ordinary restore](artifacts/composite-days-04/ordinary-bad-precipitation.log)
passes in 18.045 s with the temporarily lost precipitation guard restored.
Continue through the new four-day run and fault matrix.

Static /root/correctness on runner 33051b93, publication 2ba58e75, core
c3caa967 confirms both explicit-resume fixes, every prior pair and erosion
join, terminal V5 digest and envelope, cumulative receipts, authenticated
weather/material history and ordinary precipitation. Tests remain open.
The public Direct methods are trusted internal lane operations across crates.
Only the opt-in runner can publish the composite after joining authenticated
source, pairs, erosion and HBP. A standalone Rust caller can construct
lane arguments without those joins and cannot thereby publish a watershed
product. Document that boundary. Duplicating the same proof inside Direct
would not independently authenticate raw source. Extend the existing
NATIVEPARAM publication policy binding to the handoff A1 gate. Both
policy schemas pass. QA [v2 comparator](artifacts/qa/independent-reproduction-comparator-v2.py)
passed self and relocated fixtures, rejected both mutations. Also require
the two real source inventories and all additional inputs to match separately.

### 01:47 UTC — first hourly review under rebudget

Additional 0.93 h charged, 7.07 h of the principal's revised planning
allocation remains, no wait exclusions. Reconfirmed remote a2a4bea2.
Corrected the ordinary V4 gating and admitted the reviewed contracts.
[Rerun 5](artifacts/composite-days-04/four-day-k-rerun5.log) reached the
third midnight and exposed one day of execution before the forbidden
terminal stop failed. Require zero solver entries. Test guard placement
before the loop, then finish explicit orphan and private prefix evidence.
Prioritize these remaining runner edits within the first two hours.
Retain the next three for the ten witness failures, role-specific error
classification, selected-width normalization, positive-zero receiver,
parser and publication fixtures and strict lint. Reserve the final three
for independent review, frozen correctness, both release runs and production.
No change to scientific acceptance, exclusions or time accounting.

### 01:54 UTC — completed-set recheck

[Rerun 6](artifacts/composite-days-04/four-day-k-rerun6.log) passed the
zero-entry terminal stop assertion, then normal resume computed day four.
The writer found the terminal products and no final manifest. Failure at
supplied_native_v4.completed_set is post-solver. Recheck covers a full
namespace, but restore retains auxiliary paths for a single midnight.
Reconcile all earlier validated six-file checkpoint groups, preserve exact
replacement and foreign-file refusal, and exercise a normal completed-set
retry after removing just the four-day manifest. Continue same writer for
two corrections and evaluate retained evidence.

### 02:08 UTC — four days and further fault coverage

[Rerun 7](artifacts/composite-days-04/four-day-k-rerun7.log) passed in
298.771 seconds. Resume now retains all earlier checkpoint groups through
K. The ordinary composite retry branch already enumerates each nonfinal
day. [Extended test](artifacts/composite-days-04/four-day-retry-and-orphan.log)
passed the orphan case, then failed to locate the terminal manifest from a
reconstructed path. Use the actual report path. Principal dispatched
[focused 08](artifacts/composite-days-04/focused-08.command) including
the initial nested payload/carry mutations, exact three-file hashes captured
before compilation. /root/composite_days delivered this correction and
compiled tests but returned before the remaining faults and execution.
New sole writer /root/k_faults owns additional integrated K mutations and
specific guard evidence after test binaries have launched. One heavy build
at a time. Separate parser roundtrip tests remain with the future HBP writer.
Additional elapsed 1.28 h. Remaining planning allowance 6.72 h.

### 02:14 UTC — four-day retry verified

[Focused 08](artifacts/composite-days-04/focused-08.log) completed both
tests, exit 0. The extended chain took 337.082 s, orphan refusal 28.297 s.
The test binary used the three [source files](artifacts/composite-days-04/focused-08-source.sha256)
now in local f83e0a53a, rehashed unchanged on preservation. The executable
had already started before that local commit and subsequent test-only edits.
This is focused evidence, not the source freeze for qualification.
The chain verified three successive midnights, carry joins, zero actual
entries on mutated wrappers, terminal stop and manifest retry, and eight
daily files plus HBP equality with a shared creation-time receipt. Added
fixture mutations in progress will distinguish a stale outer digest from
a semantic failure inside authenticated data.

### 02:27 UTC — scoped review and mutation isolation

Static plus retained execution review by /root/correctness at f83e0a53a
clears review06 and the general midnight implementation for this scope.
Reviewer verified the three committed hashes against focused 08 and the
zero-entry orphan and retry evidence. Older, non-operative auxiliary files
are captured and rechecked for replacement during final retry. Their full
semantics are checked on actual resume. The final retry itself authenticates
the operative capsule and public scientific history independently.

[Focused 09](artifacts/composite-days-05/focused-09.log) exposed an invalid
test envelope after generic JSON serialization. Use typed rebinding instead.
[Focused 10](artifacts/composite-days-05/focused-10.log) failed to compile
after moving rebound bytes. Compute the digest before transfer. Continue
under the same fault criteria. [Focused 11](artifacts/composite-days-05/focused-11.log)
reached the inner checks but a preceding test mutation left sibling digests
stale for the precipitation case. Restore the full transaction between
mutations. Require the exact failing phase and actual zero-entry checks.

### 02:38 UTC — phase witness assignment

[Focused 12](artifacts/composite-days-05/focused-12.log) observed the
source-backed precipitation rejection at pair_lane_body before the HBP
digest join. [Focused 13](artifacts/composite-days-05/focused-13.log)
rejected a shortened HBP at the terminal erosion digest. To isolate the
length mismatch, keep the HBP, erosion and carries together from the actual
second checkpoint against third-midnight V5. Continue with this corrected
fixture, same exact guards. The captured focused-14 source has launched.

Transfer sole source ownership to /root/phase_witness for native_ground.rs
and hourly_transport.rs. Test-only tracing and receipt equality corrections
under the [frozen protocol](artifacts/witness-test-protocol-02.txt).
Recover the first false accepted endpoint, inspect exact phase and ice,
exercise both accepted halves, coarse rejection and localization/rollback.
No numerical or guard changes. Run ten failures, focused witness tests,
rollback and event vectors, then independent fix verification. Keep new
logs in artifacts/phase-witness-06. Time 1.77 h additional, 6.23 h planned.

### 02:44 UTC — authentic history mutations passed

[Focused 14](artifacts/composite-days-05/focused-14.log) ran the two
[specified tests](artifacts/composite-days-05/focused-09.command) in
404.530 s, both passed. [Runner hash](artifacts/composite-days-05/source-before-focused-14.sha256)
b9968ce9. The third checkpoint refused the coherent shorter second-day
prefix, corrupt prefix, changed terminal erosion, carry, V5 committed
identity and digest, real day-one precipitation and earlier erosion.
Exact typed guards and no-replay counters precede positive continuation,
ordinary manifest retry and daily file and HBP equivalence.

### 02:47 UTC — accepted fine-stage evidence and HBP implementation

The first run found a second direct raw-observer equality in the rounding
test. Preserve the complete receipt and state comparison, recompute only
the raw helper placeholder observer. [Rerun](artifacts/phase-witness-06/focused-nextest-rerun.log)
passed 18 tests including the ten earlier failures. Accepted piece 2 at
447.872841749336885 s for 165.640671764176346 s began ice free and ended
with litter ice 2.22044604925031308e-16 kg/m² (bits 3cb0000000000000).
Both endpoint temperatures were 273.15 K, soil ice zero. Strict zero
correctly rejects that transient. No threshold or solver change. First
second-half witness transition at k=41 is true to false, five accepted
steps. Retain test-only traces and [evidence](artifacts/phase-witness-06/evidence.txt).

Next sole writer /root/parser_matrix owns HBP parser taxonomy tests,
private prefix roundtrip and f64 bitwise matrix with actual refusal bytes,
strict HBP lint corrections and their focused reruns. No further changes
to validated four-day tests. Preserve exact comparisons and error codes.
Use artifacts/parser-matrix-07. At 1.92 h added elapsed, stay with the
adopted corrections and the remaining 6.08 h planning allowance. The two
parser tests are the last known failures from the prior broad run. Other
coverage, lint, qualification and publication obligations remain open.

### 02:50 UTC — second hourly review

Independent /root/correctness verified 247d06850 against the captured
focused-14 hash and 4516c1211 against the recorded 18 passing focused tests
and actual cold endpoint. Both accepted transport halves, excluded rejected
and localized paths, trace-off parity and rollback are covered. The phase
run did not capture prebuild per-file digests, so use it as focused evidence
only. Retain the same filters with source hashes during frozen qualification.
No unobserved wait exclusions. Added elapsed 1.98 h, planning remainder
6.02 h. Keep planned scope and three-hour qualification reserve. HBP writer
is active. Follow with classification and shared selected-IC normalization,
parsed negative zero, public same-year loss, strict lint and exact review.

### 02:56 UTC — parser focused results and remaining edges

Use principal [raw verification](artifacts/parser-matrix-07/raw-run.sh)
under the [recorded environment](artifacts/parser-matrix-07/commands.txt).
The initial wrong integration target and intermediate signature mismatch are
worker-reported only. [HBP integration](artifacts/parser-matrix-07/hbp-integration.raw)
passed 26/26 including both former failures, [conversion](artifacts/parser-matrix-07/conversion.raw)
passed the real cut08 refusal file roundtrip, strict input Clippy passed.
The new native day variant is boxed. Intentional exact comparisons remain.
[Workspace lint](artifacts/parser-matrix-07/clippy-workspace.raw) remains
blocked at hillside and watershed orchestrator diagnostics. Fix casts with
checked bounds, preserve physical closure and run strict lint to completion.

Next sole writer /root/wave1_edges owns the shared checked selected-IC
width routine in runtime_inputs/01_management.rs and actual runner use
with day-one and day-two evidence, upper/lower error classification and
tests, chnk positive-zero enforcement and public two-day same-calendar
loss readback in the watershed writer. Add the SED and NATIVEPARAM
bindings to management alongside the existing PLANT coverage. 178 entries
and ten gate definitions validate. Keep the original 37-file fixture and
actual release receiver mutation in verification. Capture source identities
and typed focused results in artifacts/wave1-edges-08. No default changes.

### 03:06 UTC — prefix taxonomy and width controls

Original correctness reviewer verified e0a32fb5d source hashes, 26 integration
and one real conversion PASS, exact geometry and arithmetic lint retention.
Accept the boxed new HbpDayRecord native variant. It did not exist in base
a2a4bea2 and does not alter wire bytes. Accept both medium test findings.
An empty directory and non-increasing entries are structural violations at
layout_parser.rs before native history admission. Require exact E010 for
that stage, E022 for valid framing with semantic chronology/cardinality
violations, E021 on the actual latest-only entry. Preserve writer refusal.
Add a structurally valid ordered third day against two declared identities
as a separate semantic case. No parser relaxation.

Initial focused width and classifier tests and the same-year loss readback
passed. Require independently accessed selected raw IC fields in the actual
two-day test, preserve cross-year coverage and run the release chnk mutation.
Remote main still a2a4bea2. Admission dry run passes 48 contracts and
38 science surfaces with management included.

### 03:14 UTC — producer, management and loss integration

All five [source digests](artifacts/wave1-edges-08/source-after-current-source.sha256)
match the final working copy. [Focused final runner](artifacts/wave1-edges-08/runner-final-current-source.log)
2/2 passed. The 155.221 s two-day terminal recovery workflow compares
both lanes' selected thaw, spacing and rill type inputs through the shared
normalizer to actual day-one initial and adjacent-day carry bits.
[Other runner cases](artifacts/wave1-edges-08/runner-final-after-classifier.log)
and [public writer](artifacts/wave1-edges-08/loss-final-after-classifier.log)
passed, including one-year and cross-year reads. Preserve intermediate
hashes as superseded where affected by later fixture/classifier edits.
Require independent review and exact release receiver refusal checks.
Next /root/parser_matrix owns only additional rejection tests under
artifacts/parser-boundaries-09, then /root/strict_lint owns scoped
corrections in affected package Rust paths, with a clean-source replay of
the selected guards after final lint edits.

### 03:18 UTC — negative input precedence

Accept /root/correctness HIGH and associated MEDIUM on ee6ef3045.
The instruction to retain upstream nonnegative validation was too broad.
SC-NATIVEPARAM-001 lines 1379–1386 and pinned infile.for lines 1381–1424
at dac3c950 require explicit normalization of finite nonpositive geometry.
Preserve signed raw source values in MaterialGenesisV5, reject nonfinite
geometry and unsupported ridge types, normalize nonpositive spacing to 1 m
and negative width to zero, apply the selected continuous default (temporary
0.15 m or permanent spacing) and cap at spacing. Never put negative values
in operational aliases or apply continuous temporary defaults to single
storms. Test both real management projection and runner against independently
specified pinned expected values. Correct the old negative-width expectation.
Reviewer otherwise verified classification, positive zero and same-year
and cross-year public mapping. Keep full CLI receiver test scheduled.

The new empty-directory matrix initially failed to compile for lack of a
generic Debug bound, then an expected E010 got E008. Inspect the actual
year-table operands and earlier structure guards before choosing the
appropriate assertions. Do not alter production parsing.

### 03:22 UTC — exact parser refusal codes

[Boundary matrix](artifacts/parser-boundaries-09/runner-focused-rerun3.log)
passes. Empty directory gives E010. Duplicating or reversing days also
invalidates the writer-derived Julian bounds, so those packets hit E008
before directory order. A separately ordered third day against two declared
identities reaches E022. Nonleading or incomplete public history gives E022,
latest-only native parsing E021. [Guard order](artifacts/parser-boundaries-09/guard-precedence.txt)
and all final source digests checked. Rerun complete coverage at freeze.

Release /root/wave1_edges as sole writer to correct the two width findings
using actual selected management and finite signed operands. Test the
independent pinned defaults and raw custody before and after correction,
existing supported aliases and real day boundary carry. Preserve storm
behavior and forest-inert modes. Logs in artifacts/width-10.

### 03:26 UTC — release verification custody

Accept QA findings on protected execution paths and command custody.
Previously, restart itself excluded the six output files and the earlier
driver verified the original release binaries. All native workflows now
consume the same staged 31-file tree. Use a path-relocated execution record
with byte-verified durable copies of all three binaries for the protected
driver and all native jobs. Keep the unmodified compiler record, original
paths and SHA, and revalidate the copies, record and inputs after execution.

Bind 54 current scripts and probes, the earlier driver and its seven
transitive helpers in the before/after build inventory. Include the protected
fixture trees and prior connected byte baseline. Independently rehashed
the seven helpers and 62 fixtures against the previous fresh identity with
no drift. Require match of the actual protected run's helper and fixture
inventories against the compiler-bound files. /root/qa_refusal verified all
three corrections statically. Pinned ShellCheck passed the three shell
drivers. Actual execution remains required.

### 03:35 UTC — signed geometry and strict validation

/root/correctness cleared the parser matrix at 64af28cd1. Corrected the
[whitespace claim](artifacts/parser-boundaries-09/commands.txt) to distinguish
raw failed logs from the checked source diff. Preserve the log bytes.

The [negative case](artifacts/width-10/red-before.log) reproduced rejection
of signed inputs. Cropland now keeps raw values, normalizes finite signed
geometry once for mode-independent aliases and adds the temporary 0.15 m
default only on the continuous native path. The selected parsed management
test and [actual two-day terminal recovery](artifacts/width-10/runner-pinned-final.log)
passed, the latter in 153.931 s with both lanes checked against literal raw
geometry, temporary type and continuous width. Require the original reviewer's
recheck of the HIGH and MEDIUM findings.

Release /root/strict_lint as sole Rust writer after this checkpoint.
Close strict workspace failures in changed Rust, including diagnostics
previously hidden by dependency compilation. Keep source identities, exact
guard comparisons, conversions, ledger terms, test coverage and every
tolerance. Retain commands, exit codes and raw diagnostics under
artifacts/strict-lint-11. Rerun admission and entire qualification at freeze.

### 03:39 UTC — geometry review and handoff

Static review by /root/correctness cleared HIGH and MEDIUM at cf8064471
with both final source hashes verified. Generic temporary width remains
zero, permanent defaults to spacing and continuous native temporary width
defaults to the lesser of 0.15 m and spacing. The signed projection case
mutates the selected data after parsing. Extend it through strict parsing
using the same signed numbers in the two source records before parsing.
Keep all geometry assertions. /root/strict_lint owns this test extension
alongside strict lint in the same module. No new count bound in V3.

Capture on clean cf8064471 succeeded with 9,841 primary source records,
123 additional records and 62 helpers. All local file links in the nine
changed documents resolved. /root/qa_refusal reviews outstanding test
coverage at that commit while lint corrections proceed.

### 03:42 UTC — negative coverage and lint reassessment

The first workspace lint diagnostic at cf8064471 reported 12 issues
excluding Cargo summaries. Cycle two identifies an omitted peak parameter
in extracted code, an unnecessary Result and the still-long capacity test.
Continue with the same writer. Preserve the original routed peak, avoid new
error branches in the count conversion and extract test diagnostics without
losing phase evidence. /root/qa_refusal keeps lint and strict signed text
coverage open and corrected the initial provenance objection after comparing
SHA-256 of file contents instead of Git object names.

Principal found a gap in item 4. Prior corruption, inventory and refusal
checks do not establish the sensitivity of independent scientific checks
to each named mutation. Before any new measurement assign /root/qa_refusal
the separate verification artifact for an original event positive, wrong
area, repeated internal contribution, exchanged surface and lateral with
sum preserved, incorrect peak, incorrect time and cancelling perturbations.
Require operand-specific failures under unchanged independent checks.
A checksum-only failure cannot establish any of these. Confirm untouched
originals after execution. Run first on retained cut08 then on qualified
and freshly built supervisor products. Add the QA command to the release
driver, bind it by source digest and assign /root/correctness independent
review of the added QA artifact. No production paths or thresholds change.

### 03:47 UTC — third hourly review and downstream diagnostics

Conservative resumed time 2.9167 h, 5.0833 h remain in this allocation.
No exclusions. At cf8064471 the [signed width review](artifacts/reviews-12/signed-width-correctness.txt)
cleared both geometry findings. [Interim QA](artifacts/reviews-12/interim-qa.txt)
keeps lint and textual parsing open. Strict cycles three to five reached
the watershed writer, corrected its final needless borrow then exposed
33 distinct runner diagnostics (the 26 library findings recur in the test
count). Keep the same writer for 50 minutes to address these and remaining
downstream findings, protect exact comparisons with narrow reasons, retain
the existing i16 simulation-year check and compute peak discharge once.
Rerun exact strict lint, formatting and the signed text test before freeze.

QA's first supplemental attempt failed its own authentic-event baseline.
No case ran. Discard the proposed self-derived guard approach. Use the
existing independent reconstruction immediately on the actual original
and on isolated mutations, with sound framing and no altered tolerance.
Protect all original bytes. Keep the unsuccessful attempt as historical
evidence. The extra release-driver command passes pinned ShellCheck with
the two other drivers. Reassess before the next hour or two failed cycles.
Production remains on hold pending qualification and both reviews.

The QA verifier preserved the failed attempt but returned without an
executed replacement. Reassigned the supplemental evidence script to
/root/science_mutations as a bounded implementer task without any Rust
write access. Use unmodified raw reconstruction on wrong area, duplicated
internal volume, exchanged terminal components and cancelling hourly
changes, and the independent HBP decoder on checksum-repaired wrong peak
and duration. Keep the positive, mutated field identities and originals
separate. No change to scientific acceptance or reviewer assignments.

### 03:56 UTC — science mutations and strict corrections

The first [raw reconstruction replay](artifacts/qa/science-mutations-12/replay-01/report.json)
hit the hourly sum before the peak/duration check. The two offsets pointed
to surface and lateral. Decode the preceding identity and two digests and
skip the first two scalars. Cycle two passed with those offsets fixed.
Cycle three strengthens the swap to exchange the whole WB14 plus saturation
surface and lateral values. The unchanged raw reconstruction detects a
250 to 500 m² area error, an extra 1.132718089752 m³ of real upstream
transfer, the swapped hour and a lateral hours 10/11 exchange that preserves
their sum. Repaired checksums let the independent decoder reject the changed
peak and duration at the intended semantic check.

Retained the [cycle three script](artifacts/qa/science-mutations-12/replay-01/cycle-03/driver.executed.py).
Principal bound the command to supervisor/event, checked the last exception
line for the specific decoder error and formatted the new evidence script
with isolated Ruff 0.13.2. No runtime dependency added. Pinned ShellCheck
passed all three drivers. Ran in tools/dev/develop with the existing .venv
and PYTHONDONTWRITEBYTECODE=1 against receiver-stable-08/reproduction-01/event.
[Final preliminary replay](artifacts/qa/science-mutations-12/replay-02/report.json)
passed all six challenges and the unchanged original. Require replay on both
release builds. The superseded QA baseline's 11 duplicate files were moved
to durable scratch and all bytes rechecked against the retained event.

### 03:57 UTC — candidate freeze

The final runner round exposed CLI ownership and lexical import issues.
Corrected the five borrows and import placement. An intermediate double
reference failed compilation and two later redundant borrows failed lint.
The author's last raw name was reused across corrections. The [intermediate
borrow diagnostic](artifacts/reviews-12/cli-borrow-intermediate.raw) survives.
No complete separate log for the double reference. Verified the 13 final
[source hashes](artifacts/strict-lint-11/source-sha256.txt) and reran
[format, strict workspace lint and strict signed parser](artifacts/reviews-12/lint-signed-final.log)
with exit 0. The actual negative values now enter in management text.
Preserve ordered transaction and fixture tests with function-specific lint
reasons. The ifrost join compares exact floating bits after widening the
byte. Transmission remains zero under the explicit impermeable authority.
Peak uses the original single reduction. A0 admits 48 contracts and 38
surfaces. Schema validation passes 178 impact entries and 10 definitions.

Freeze source, index, HEAD, workflows and fixtures for [qualification and
release commands](artifacts/reviews-12/principal-checks.txt). /root/correctness
and /root/qa_refusal own complementary final review and rechecks. Review
read-only during execution. Keep the 42 historical profile exclusions
under their original snow/population scope and compare the actual count.
No new exclusion, tolerance, retry or budget exception is selected.

### 04:34 UTC — first resumed workspace result and correction

At 44164aecca7f04c6004df0c17a637a0d76d99f51 the [full run](artifacts/qualification-03/full.log)
passed 3,221, failed two and skipped 42. All 14 former failures resolved.
The two new failures are precise catalog assertions in
tests/integration/advisory_linter_authority_contract.rs, lines 233 and 280.
[Source review](artifacts/reviews-13/correctness-44164ae.txt) found no
production or authority defect. [QA](artifacts/reviews-13/qa-44164ae.txt)
retracted the scratch path finding after inspection of tools/dev/openwepp-env
and the clean-shell test. Code, index, helper identities and source stayed
fixed through qualification. Remaining checks passed except for
[the same ten dependency findings](artifacts/reviews-13/dependencies-03.json).

Decision after these two failures. Keep every admission and exact set
assertion. Apply only the [reviewed test correction](artifacts/reviews-13/authority-13-v2.patch)
prepared by /root/strict_lint outside the frozen checkout. The initial
proposal would have changed the unrelated runner expectation too. Reject
that draft. Keep separate five-entry Direct and four-entry runner sets.
Require SED on Direct frames and executor and the new handoff ID in the
exact catalog. Move existing README checks intact to a helper. Frozen
planner machinery remains untouched. Rerun this target, anti-evasion,
auth11, A0, lint, formatting and full qualification. No source change
until both candidate qualification and release verification ended.

Ran the [declared commands](artifacts/reviews-12/principal-checks.txt).
Qualification exit 1. Exploratory release verification exit 0 including
the [supervised outlet response](artifacts/reviews-13/preliminary/signed-comparison.json)
and [six scientific negatives](artifacts/reviews-13/preliminary/report.json).
Full preliminary outputs live under
/home/roger/.cache/openwepp/nwh-20261221-execution/qualified-03, with
sibling qualified-03-inventory.json (3,952 hashes, SHA-256
d08ce45091ce52153461645f01a3691677267951e1a50f8a44be09ffc112150a).
Ran compare-protected.py there against the previous delivery. [All 20
daily files](artifacts/reviews-13/protected-03.json) and the reconstructed
balance and downstream response agree. Repeat on the corrected freeze.

### 04:35 UTC — storage, fourth effort review and corrected freeze

Charged 3.72 h since the renewal. The principal has 4.28 h of the
additional allocation left, with all waiting included and overlaps counted
once. Continue to final review and delivery. Remote main still a2a4bea2
at the last inspection. No release approval or default switch.

[Reviewer conditions](artifacts/reviews-13/storage-qa.txt) met.
Ran .venv/bin/python prepare.py /tmp/owc.Qq5Pfp against qualification-03
and verified SHA-256 of the fresh manifest, reviewed script, retained
canonical executable and independent restored copy. After qualification
and release jobs ended, ran sudo -n /usr/bin/python3 -I retire-duplicates.py
under both locks, exit 0. [Inventory and journal](artifacts/storage-recovery-03)
cover exactly 138 duplicate executables and 49,985,925,120 bytes. Journal
SHA-256 c5c45c39aaefac64ce66a6da87048a3c5c628a070eaa23b54a070d10638f8cc8.
Protected files match. Keep the live target and two retained copies under
/home/roger/.cache/openwepp/native-watershed-20261221-recovery-03 until
qualification closure. No other removal.

The v2 test patch passed [focused checks](artifacts/reviews-13/focused.log)
including 7 authority and 3 auth11 tests, A0, anti-evasion, formatting and
strict workspace lint. Only the test changed outside this package since
44164ae. Freeze again for all [selected checks](artifacts/reviews-13/commands.txt).
No waivers or shortened full command. Reuse static verdicts for unaffected
production code. Both reviewers verify changed claims and executed results.

## Qualification of 8984c3567

At [the fourth hour](artifacts/reviews-14/midpoint-04.txt), the earlier
release build had already completed the real transfer. Continue under the
renewed plan. The qualifying commit is
`8984c3567d3ebdc9df89f9b3d2dd94095cbc0d1e`. Its [full workspace result](artifacts/qualification-04/full.log)
is 3,223 passed, zero failures, 42 skipped in 1,588.074 s. The unchanged
full profile omits 28 offline snow/population cases in five binaries. The
remaining 14 are ignored by the repository tests. The prior failed run
stands. Among 9,841 source files, the only change since 44164ae was the
authority test. All 123 additional and 63 workflow files matched. The
three release binaries matched the earlier release hashes.

The [53 paths outside the package](artifacts/reviews-14/source-delta.txt)
comprise the native execution, phase witness, state, erosion, output and
management changes, HBP parser and validation, CLI and worker, watershed
kernel and loss tables, corresponding tests, four contracts with index
and file specification, two direct admission registries, the input crate
manifest and lock, frozen soil attributes and two status documents. The
package adds only the retained inputs, review, execution and reproduction
evidence and this record. The lock change binds existing serde, serde_json
and sha2 packages to the parser. No package version changed. No planner
code or default cutover. The qualified profile
retains exactly two crop elements, liquid forcing, supplied canopy, no
groundwater, a single impermeable channel, and the declared network inputs.
All wider cover, C3 and adoption exclusions remain.

Executed [the selected commands](artifacts/reviews-13/commands.txt).
33 checks passed including format, strict all-target lint, doctests,
[admission](artifacts/qualification-04/admission.log) of 48 contracts
and 38 science surfaces, exposure and units on four contracts, anti-evasion,
three auth11 tests, 18 [phase witnesses](artifacts/qualification-04/phase-witness.log),
17 constitutive tests, 78 consumer tests and assurance generation verification.
The full workspace includes the touched A1 packages. The unchanged A3 and
applicable broader suite evidence stays scoped to the tested processes.
No uncommitted build inputs or source, staging, driver or HEAD drift.
Default [release build](artifacts/qualification-04/final-build-record.json)
used the lock and no hillslope test features. The qualification driver
returned 1 because cargo deny failed. [All ten diagnostics](artifacts/qualification-04/hold-comparison.json)
agree by kind, title, package version and advisory with the protected
delivery. Retain all adoption and release holds. No exception to the
dependency checks or promotion to a default or distributable release.

### Two-day results from the actual supervisor

The event uses [watershed/case.run](inputs/watershed/case.run) with
[handoff-comparison](inputs/handoff-comparison/handoff.json) and the
[receiver](inputs/receiver/receiver.json). The control uses
[watershed-control/case.run](inputs/watershed-control/case.run) with
[handoff-control](inputs/handoff-control/handoff.json) and its
[receiver](inputs/control-receiver/receiver.json). Stage 31 files and
exclude all six old products from the 37-file input inventory. For each
arm the real hillslope child writes `output/hillslope-jobs/H1/H1.hbp`.
The routed public table is `output/interchange/chanwb.parquet`.
Read the [event transfer](artifacts/production-04/supervisor/event/output/hillslope-jobs/H1/H1.hbp),
[control transfer](artifacts/production-04/supervisor/control/output/hillslope-jobs/H1/H1.hbp)
and [signed public comparison](artifacts/production-04/supervisor/signed-comparison.json).
Reported water volumes are m³. Peak is the HBP surface peak in m³/s,
duration is in seconds. Values below are rounded. Loss and baseflow are
zero on this explicitly admitted channel.

| Case and date | Surface | Lateral | Peak | Duration | Start storage | End storage | Outlet |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Event 1990-05-09 | 0.235689020 | 8.510041e-8 | 6.546917e-5 | 3600.000003 | 0 | 3.124006e-6 | 0.235685981 |
| Event 1990-05-10 | 5.880737e-22 | 3.145905e-6 | 8.616465e-26 | 6825 | 3.124006e-6 | 6.269910e-6 | 0 |
| Control 1990-05-09 | 2.061284e-10 | 0 | 5.725748e-14 | 3600.024959 | 0 | 2.061284e-10 | 0 |
| Control 1990-05-10 | 5.880737e-22 | 0 | 8.616465e-26 | 6825 | 2.061284e-10 | 2.061284e-10 | 0 |

The independent [event budget](artifacts/production-04/supervisor/event-water-heat.json)
attributes 2,851.952723 kg to internal transfer, 103.206562 kg to deep
loss and 235.692251 kg to hydraulic export. Water residual magnitude
6.83e-11 kg is within 0.00107359 kg. Heat residual magnitude 1.094e-4 J
is within 554.17 J. [Control](artifacts/production-04/supervisor/control-water-heat.json)
water and heat residual magnitudes are 6.87e-11 kg and 1.112e-4 J.
Heat closure ends at the hillslope. The HBP supplies no downstream
energy ledger. Event HBP sediment sums to 6.234662 kg on day one.
The control's day-one zero-based hour 1 carries one explicit diagnostic
refusal. The event has none. Both second days bypass erosion for 24 hours.
No general erosion calibration follows from this test.

Measured whole-job [event](artifacts/production-04/supervisor/event/result.json)
wall/user/system seconds are 8.464/8.017/0.339 and
[control](artifacts/production-04/supervisor/control/result.json)
8.323/7.930/0.287. These two-day supervisor costs include child execution
and publication. They establish no per-proposal or wider deployment budget.
Runtime is non-blocking in this package.

### 05:10 UTC — independent decision before production publication

The [correctness reviewer](artifacts/reviews-14/correctness.txt) and
[QA reviewer](artifacts/reviews-14/qa.txt) independently cleared this source
for the authorized fast-forward after verifying fixes. The named
[protected comparison](artifacts/reviews-14/protected-04.json) is retained,
byte-checked against the original in reviews-14 under the execution root.
Its single-build invocation tests 20 earlier files, whole-run reconstruction
and lower response. Cross-build input equality awaits the fresh run.
The [skip inventory](artifacts/reviews-14/skips.json) records all 42 reasons.

Release verification returned 0. [Originals and six scientific challenges](artifacts/production-04/scientific-mutations/report.json)
passed. [Restart](artifacts/production-04/restart/comparison.json) preserves
raw scientific bytes, HBP scientific bits, creation and prefix through
midnight, missing final manifest and partial terminal repair. The separate
instrumented four-day and terminal tests in the full suite observe solver
entry. [Late failure](artifacts/production-04/late/result.json) refused
routing after real child success and rejected retry without relaunch.
[39 receiver refusals](artifacts/production-04/receiver/results.json),
[16 inventory cases](artifacts/production-04/inventory/summary.json) and
[25 parser cases](artifacts/production-04/parser/results.json) passed.
Full [execution inventory](artifacts/production-04/inventory-of-execution.json)
records 3,952 files and points to the durable root, with 368 retained here.
Principal retains the release archives and complete run trees for independent
replay. Verify preservation before any later disposal.

After workflows ended, applied [the second scoped cleanup](artifacts/storage-recovery-04)
under [reviewed conditions](artifacts/reviews-14/storage.txt), using the
same commands with recovery-04, qualification-04 and /tmp/owc.Nukt0A.
All nonselected files matched. Removed 138 redundant test binaries only,
49,985,921,024 allocated bytes, journal SHA-256
bbcede1c3f23d7444126c81d35e4fa9b19db83ad1c79a588444d5a990b9d614a.
Retain durable copies as in recovery-03. 4.30 h since renewal. Proceed
to scoped source delivery with the ten existing release holds intact.

## Production merge and fresh checkout

[Published](artifacts/reproduction-05/publication-04.log) by normal
fast-forward from a2a4bea2b to
`9c6351d9c030ad6a5eb524038cc747a8bc007b86`. The 582 paths since
8984c3567 are confined to this record and its qualification, production,
review and recovery evidence. Fetched main, created a separate detached
[worktree](artifacts/reproduction-05/fresh-checkout-04.log) and checked
[HEAD](artifacts/reproduction-05/fresh-head-04) and
[clean status](artifacts/reproduction-05/fresh-status-04). Used the same
untracked Python environment copied locally. No target or binary copied
into either fresh build. Read the [command sequence](artifacts/reproduction-05/commands.txt)
together with [qualification commands](artifacts/reviews-13/commands.txt).

### Two failed comparisons and the correction

The [first fresh build](artifacts/reproduction-05/fresh-build-04/final-build-record.json)
took 157 seconds. All 14 [verification steps](artifacts/reproduction-05/fresh-04.console)
passed. At independent execution paths the original v2 comparator
[failed](artifacts/reproduction-05/supervisor-check-04/reproduction.log)
on four erosion files and both binary transfers. The actual generated
runfiles contain absolute paths. The [diagnosis](artifacts/reproduction-05/supervisor-check-04/diagnostic.json)
confirmed that each erosion result binds its own runfile SHA-256 and
only those digest bytes differ. Keep that binding exact.

After this failure, repeated both runs serially at the same physical path.
Runfiles and daily scientific bytes agreed. [The second comparison](artifacts/reproduction-05/common-04/same-path-check.log)
still failed for both HBP files. The [table diagnostic](artifacts/reproduction-05/comparison-04/red-recheck.log)
also stopped at HBP equality. The old normalizer left
[different producer digests and CRCs](artifacts/reproduction-05/common-04/offset.log).
The Nix shell contributes an absolute output library directory to
[ELF RUNPATH](artifacts/reproduction-05/common-04/linker-paths.log).
The first fresh build used its own shell path. Its genuine hill digest
differs from the original. In addition the v1 helper underlying v2 clears
the footer count, leaving the whole-file CRC, which depends on creation time.
These results remain failures.

At the second failure the principal froze the [reproduction protocol](artifacts/reproduction-05/common-05/protocol.txt).
The supplemental [archive check](artifacts/reproduction-05/same-path-check.py)
and [structural comparison](artifacts/reproduction-05/same-path-check-v3.py)
were prepared separately by /root/common_path_verification. The original
reviewers checked the results. No change to Rust, v1, v2, the production
reader, the independent decoder, any scientific test or acceptance limit.

### Matched builds and scientific comparison

Opened the [pinned shell](artifacts/reproduction-05/toolchain-path-05.log)
in the original working directory, then changed to the clean worktree
of fetched main before building with a second empty target. The output
library directory was absent before and after. The [128-second rebuild](artifacts/reproduction-05/fresh-build-05/final-build-record.json)
matched the hill, runner and watershed executables by
[SHA-256](artifacts/reproduction-05/fresh-build-05.console) and direct byte
comparison. The [complete verification](artifacts/reproduction-05/fresh-05.console)
passed again. The fresh supervisor event took 6.895 wall, 6.551 user and
0.250 system seconds. The control took 6.734, 6.414 and 0.228 seconds
respectively. Both jobs cover two days. [Checkout status](artifacts/reproduction-05/fresh-status-after-05)
remained clean.

For direct replay, keep the qualified-04 verification tree from 8984c3567.
Use a new experiment directory and the recorded production commit. Copy
the supplemental scripts there from [reproduction-05](artifacts/reproduction-05).
Use the same shell launch directory for both builds and separate empty
targets. Follow the recorded commands with the new experiment path
through fresh-05. The [serial wrapper](artifacts/reproduction-05/run-common-05.sh)
runs from 9c6351d9c for each build. It checks the 31 original inputs,
build record, actual binaries and source before and after execution,
verifies live manifest paths using v2, then renames the complete job
directory on the same filesystem. Both full inventories contain 203
files. Only absolute output checksum keys under the exact original
H1 job directory are resolved against their own archive, with matching
relative paths and hashes. No evidence file was rewritten.

- [Cross-build PASS](artifacts/reproduction-05/common-05/comparison.json)
  covers both original runfiles, copied inputs, eight daily scientific
  files and four raw HBP files. Each HBP was independently decoded before
  comparison. Both producer fields match the actual executable. After
  checking the original integrity fields, exclude only the two matching
  creation UTC values and their dependent context SHA, header CRC and
  file CRC. The 20-byte footer places the latter at `[-16:-12]`.
  Keep the count at `[-12:-8]`. All other bytes match per arm.
- [Nine negative checks](artifacts/reproduction-05/common-05/challenges.json)
  rejected the real alternate producer, changed count, checksum, payload
  and header, and missing, mismatched, escaping or foreign archive paths.
  On the matched builds only the four whole-file CRC bytes remained
  different after the old mask in each arm.
- [All seven execution pairs](artifacts/reproduction-05/common-05/tables.json)
  agree in all 13 public tables per arm, including schemas, metadata,
  row order, values and nulls. The Parquet encodings differ. Every pair
  gives the same signed event minus control outlet volume,
  [0.23568598088577514 m³](artifacts/reproduction-05/common-05/fresh/signed-comparison.json).
- [Protected comparison](artifacts/reproduction-05/common-05/protected.json)
  matches all 20 daily files, whole-run reconstruction and lower response
  against the earlier accepted control for all three builds. The 9,841
  source, 123 additional and 63 workflow inputs and capture driver agree.

Full [first](artifacts/fresh-04/inventory-of-execution.json) and
[second](artifacts/fresh-05/inventory-of-execution.json) fresh verification
inventories each cover 3,952 files, of which 368 are included per run.
The [qualified](artifacts/reproduction-05/common-05/qualified.sha256.json)
and [fresh](artifacts/reproduction-05/common-05/fresh.sha256.json) matched
archives retain original hashes. Principal retains complete execution
trees, binaries and receipts in
`/home/roger/.cache/openwepp/nwh-20261221-execution` for independent
replay until verified replacement or explicit retirement. No cleanup of
these archives or prior recovery copies during disposition.

## Final disposition

At 05:33 UTC the original [science and correctness reviewer](artifacts/reproduction-05/review-correctness.txt)
and [QA reviewer](artifacts/reproduction-05/review-qa.txt) independently
confirmed the fresh production evidence and the corrected comparison.
Their read-only checks used primary files and receipts. The principal
ran both builds and workflows. The independent reviewers authored neither
the production changes nor the supplemental comparison. No open
correctness or QA finding for this bounded delivery. Retain both original
failed comparisons, the corrected proof and the reviewers' conditions.

The terminal evidence update adds the two fresh verification records and
comparison evidence, updates this package, the roadmap and active locator.
The [outside-package path inventory](artifacts/reviews-14/source-delta.txt)
still matches the full change from a2a4bea2b. No executable, authority,
test or qualification input changed since 8984c3567. Reuse unchanged
[qualification evidence](#qualification-of-8984c3567) under
[testing strategy §10](../../standards/testing-and-gate-strategy.md#10-evidence-and-reuse).
Rehashed the 368 retained files in each of three verification inventories
and 67 selected files per matched archive. Checked local document links
and authored diffs. The 28 raw fresh command records retain the driver's
trailing spaces to preserve their recorded hashes. Released the package's
[environment pin](artifacts/reproduction-05/pin-release.txt) only. The
shared environment remains pinned separately. No garbage collection.

At this acceptance checkpoint the additional charge is 4 h 41 min from
00:52 UTC, counting all elapsed time once, including concurrent checks and
waits. That leaves 3 h 19 min of the principal's renewed planning allowance.
Including 7.982636 h before the owner's rebudget gives 12.6660 h for this
package and 94.2341 h shared recovery work plus unobserved older
publication time. Final evidence publication follows this checkpoint.

Source delivery is complete within the named domain. Keep the ten
dependency findings with the adoption and release work, retain the
documented exclusions and require separate qualification before any
default change. No broader calibration or deployment claim.
