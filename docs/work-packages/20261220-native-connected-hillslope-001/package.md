# Run two connected native overland flow elements

## Principal decision, 2026-12-20 Pacific

**COMPLETE — bounded functional delivery merged and reproduced.**
Qualified source `f52da890ea9959f8ba30f2241103f4e7329629e0` passed all3,195
full-workspace tests (42 existing skips), strict lint and applicable authority
gates. Delivery `e3aad2baf8f8d874dcca0c7cd8e5635a564aa7fa` was fast-forwarded
to origin/main and rebuilt in a fresh detached checkout with a separate Cargo
target. Actual CLI/worker, connected fresh-process restart, independent water/
heat reconstruction and protected wheat/dry/snow controls pass in both builds;
20 daily files reproduce byte-for-byte. The same primary and QA reviewers
clear source, final execution and fresh reproduction. Final evidence/publication
changes preserve all9,841 source/build/input files and relevant helpers/fixtures.
The ten inherited dependency findings remain FAIL (unchanged) under the explicit
functional exception; native default adoption and wider-domain qualification
remain open. The eight-hour ceiling ends2026-12-21 12:52 UTC; no waits were
excluded. Runtime remains non-blocking for this package.


Deliver one reproducible, snow-free, two-day hillslope
job with two unequal-area overland flow elements (OFEs). Water leaving
the upper element must change the lower element's water balance through
an actual transfer with matching heat. Publish per-element results and
a hillslope outlet balance. Require uninterrupted and fresh-process
restart equivalence through the real runner. Two independent columns
cannot establish this milestone.

**Static review.** [Vegetation closure](../20261218-native-vegetated-hillslope-001/package.md#current-closure-disposition-2026-12-21-utc)
resolved all four prior findings. All 33 source hashes in the
[fresh-checkout record](../20261218-native-vegetated-hillslope-001/artifacts/closure-20261220/fresh-reproduction-r1/verification.json)
match d051a609b. Qualified source f254e8134 passed 3,168 tests with 42
skips. Prior two-day wheat runs took 0.49 and 0.77 s wall. Runtime remains
non-blocking. Keep the ten dependency findings open for adoption/release.
No default switch, C3 expansion, snow study, erosion or watershed PASS
qualification in this increment.

## Effort and order

Prior ledger reached 73.8022 active hours plus unobserved publication
time. Proposed ceiling on commissioning is eight additional active hours,
including corrections and review. No rollover or automatic renewal.
This is a bounded attempt. Main uncertainty is joining the upstream
transfer to the existing native hydraulic and publication transactions.

| Active hours | Target |
| --- | --- |
| 0–1 | Freeze an eligible supplied case and the transfer equations. Demonstrate the current single-lane restriction. |
| 1–4 | Implement the native transfer. Prove nonzero downstream response in the real runner. |
| 4–6 | Complete public balances, restart, fault injection and independent reconstruction. |
| 6–8 | Reserve for review fixes, full regression and source delivery. |

Use [bounded execution](../../standards/bounded-agent-execution.md).
Track UTC, active time, waits, delegated work, cumulative effort, remaining
hours and results here. Count overlaps once. Reassess at 60 active minutes
or two failed cycles. At four hours without an end-to-end transfer record
the failure and change approach. At eight stop implementation and preserve
recoverable work. Keep raw evidence compact and reference unchanged inputs
by identity. Start independent reconstruction early.

## Entry point

Use a clean checkout of current origin/main containing d051a609b. The
older reset worktree was behind main with staged and unstaged changes at
planning time. Preserve it. Do not reapply any vegetation recovery patch.
Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Check
nearest instructions before edits. Record actual base, paths, sources,
protocol and pre-edit gates here.

From the clean repository root verify the qualified source and run a
single-OFE control in a disposable directory.

```bash
set -eu
git merge-base --is-ancestor d051a609b HEAD
git status --short --branch
v=docs/work-packages/20261218-native-vegetated-hillslope-001
.venv/bin/python - "$v/artifacts/closure-20261220/fresh-reproduction-r1/verification.json" <<'PY'
import hashlib, json, pathlib, sys
r = json.loads(pathlib.Path(sys.argv[1]).read_text())
for path, digest in r['source_files'].items():
    assert hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest() == digest, path
PY
run=$(mktemp -d)
echo "$run"
cp "$v/inputs/limited/"{case.run,input.json} "$run/"
tools/dev/develop bash -eu -c '
  tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
  bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
  sha256sum "$bin"
  "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
' bash "$run"
```

The hash check applies to the unchanged starting source. Inspect and
reconcile legitimate later changes against the qualified commit. Use a
new directory and the connected inputs for each result arm. Permit one
baseline and one run per distinct correction plus the required controls,
restart, failure and refinement arms. Record causes before repeating.

## Implementation and exit tests

1. **Freeze the experiment.** Use the qualified native crop route with
   dated management and explicit external canopy forcing. Select a
   source-supported liquid event with positive upper export and a lower
   element capable of receiving water. Predeclare areas, slope order,
   layer profiles, event timing, heat basis, bindings and an isolated
   lower-element comparison with identical local inputs. Require a
   measurable downstream response. Do not prescribe the upstream output.
2. **Choose one transfer path.** Trace SC-RUNOFFPART-001 invariants
   028–031, SC-OFEROUTE-001 invariant 009, SC-WATBAL-001, SC-SUBHYD-001,
   SC-NATIVEGROUND-001 and SC-NATIVEPARAM-001. Target the ordinary
   hourly carry and WB14 runon path with active surface routing off.
   Inspect direct_runtime/runoff.rs, laned_active.rs, subsurface.rs,
   03_executor.rs and supplied_native.rs. Establish applicability and
   amend canonical contracts for native receipt timing, heat, reader and
   restart before implementation. Never combine routed surface supply
   with daily runon. Reject unsupported combinations. Preserve the
   [solver standard](../../standards/numerical-solver-architecture.md).
   Add derived failing tests and capture pre-implementation evidence.
3. **Implement actual connected flow.** Replace singleton assumptions
   only on a closed, validated connected input. Validate all days and
   topology before mutation. Execute upstream to downstream with distinct
   per-OFE biology, soil, litter, stress and receipt histories. Preserve
   all 24 hourly slots, separate surface and lateral components, donor
   liquid enthalpy and source/recipient identities. Convert per-area
   quantities exactly once using donor area divided by receiver area.
   Respect WB14 eligibility and the no-local-rain case. Reject stale,
   cyclic, duplicate, missing, nonfinite and cross-bound transfers.
4. **Prove closure independently.** Before edits freeze the table of
   fields, units, signs, supports, areas, normalization, source authority
   and diagnostic roles. Reconstruct donor export and receiver import
   separately in kg and J. Cancel only matched internal transfers in the
   full hillslope budget. Account for initial and final storage, external
   inputs, vapor, plant export, deep losses, routed storage if applicable
   and outlet fluxes. Verify daily and whole-run totals, physical
   magnitudes and existing tolerances. Distinguish mixed surface/lateral
   carry, reversed area ratios, duplicate rain, lost heat, wrong time
   slots, compensation and internal export miscounted as outlet runoff.
5. **Deliver one recoverable job.** Reuse the shared publication and
   trusted restart protocol. Version incompatible records. Bind topology,
   all OFE states, outstanding transfers and committed outputs. Verify
   library Direct, standalone CLI and supervised worker with public
   readback. Require fresh-process day-two resume with identical daily
   bytes and no replay. Inject downstream and final-publication faults,
   prove no partially accepted hillslope day or orphan, and retry once.
   Reject altered topology and foreign receipts before advancement.
   Preserve both wheat cases and protected dry and snowy workflows.

## Qualification and handoff

Treat this as critical. Run [applicable commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with the actual base and contracts. Include focused transfer and consumer
suites, A0/A1/A3, units, binding, schema, assurance, anti-evasion, auth11,
formatting, strict lint, doctests, applicable security checks and immediate
full workspace correctness. Freeze source, HEAD and index during full runs.
Require independent Rust/science and QA reviews with reviewer verification
of fixes. Reconcile the terminal diff and report all unmet requirements.
No clipping, fallback, tolerance relaxation or calibration claim.

Deliver inputs, command lines, restart procedure, output paths and a short
table showing upstream export, downstream receipt and outlet totals with
units. Report CPU and wall costs separately. Commit and push qualified
source and verify fresh-checkout reproduction. On HOLD preserve the first
failure and recoverable source. Update the [roadmap](../../ROADMAP.md#functional-model-recovery).

## Execution — 2026-12-21 UTC

Commissioned by the owner for implementation, independent review, validation,
production merge and fresh-checkout reproduction with eight additional active
hours. Start conservatively recorded as 04:52 UTC; initial reading and checkout
setup count as active. Prior cumulative effort is 73.8022 hours plus previously
unobserved publication time. Overlaps count once; pure waits will be recorded.
Runtime remains non-blocking for this package; report CPU and wall separately.

Clean detached worktree: `/workdir/openWEPP-connected-20261220`, base
`bb88f816e0547616330b2ec268adba570b897d88` fetched from origin/main.
The dirty `/workdir/openWEPP` checkout is preserved. `git merge-base --is-ancestor
d051a609b HEAD` passed, tracked status was clean, and all 33 qualified starting
source hashes matched. Local `.venv` created with the existing pinned Python.
Available workdir capacity at entry: 172 GiB.

Intent: implementation, critical consequence. Preserve all exclusions and the
five implementation/exit requirements above. Initial paths are native supplied
input, direct-runtime runon/hydrology, orchestrator state/publication/restart,
runner consumers, affected canonical contracts and derived/integration tests.
Exact paths and the transfer operand map will be frozen after source tracing and
before production edits. The existing scientific protocol and qualification
commands above are selected without narrowing: focused contract/consumer tests,
A0/A1/A3, strict bindings/units/schema, assurance and anti-evasion/auth11,
formatting, strict workspace Clippy, doctests, immediate full correctness and
applicable security checks. One baseline control, one connected result per
correction, isolated recipient, entry-point controls, restart/failure/retry and
required refinement/reproduction arms are authorized as specified above.

Detailed source work is assigned to `implementation` (implementer role).
Parent owns integration, this record, baseline execution, qualification and
publication. Independent correctness and QA reviews will be assigned to distinct
non-authors; independent reconstruction starts before result measurement.
Checkpoints remain 60 active minutes or two failed correction cycles, four
hours without end-to-end transfer, and a hard eight-hour implementation stop.
Baseline logs and run inputs live in `artifacts/baseline/`; target is
`/workdir/.cache/openwepp/connected-20261220-baseline`, retained until replacement
source and reproduction are recoverable. No source edits during baseline build.

### Pre-production trace and operand freeze

Static: supplied-native V3 is singleton (`supplied_native.rs`, `from_topology(0,1,...)`
and `validate_header`); runfile recognizes V1/V2/V3. Initial intended changes:
SC-NATIVEPARAM-001 versioned connected grammar/identity/restart;
SC-NATIVEGROUND-001 receipt timing and heat; SC-WATBAL-001 input/balances;
SC-RUNOFFPART-001 only if native reader/receipt semantics require amendment;
runner `supplied_native.rs`, `supplied_native_runfile.rs`,
`supplied_native_publication.rs`, orchestrator seams and associated tests.
SC-RUNOFFPART-001 invariants 028–031 establish explicit upstream/downstream
lane sequencing, separate 24-slot surface/lateral carry and runon eligibility;
SC-OFEROUTE-001 invariant 009 excludes simultaneous active surface routing and
surface re-infiltration. Native receipt and restart grammar requires canonical
amendment before implementation.

| Operand | Units / support | Area / sign | Source / role |
| --- | --- | --- | --- |
| Donor surface: WB14 partition runoff + `ui_SCrunf`/TopSaturation; lateral: `ui_LfCrf`/Lateral | m, each of 24 hourly slots | donor OFE, export | SC-RUNOFFPART-001 028–031 and native edge receipts; authoritative separated transfer |
| Receiver `ui_SUrunf`, `ui_LfUrf` | m, same dated slots | donor/receiver area applied exactly once, import | explicit prior-lane transfer, authoritative WB14 input |
| Donor liquid enthalpy | J m^-2 with matching water support | donor export, receiver import after same area conversion | authentic liquid state/temperature receipt under SC-NATIVEGROUND; no aggregate-Q synthesis |
| Transfer water and heat totals | kg and J | multiply each side by its own OFE area | independently reconstruct donor and receiver before cancellation |
| Hillslope outlet | kg and J, day and full run | only unpaired external export | internal transfers cancel only with matched identities/support |
| Initial/final stores and other external fluxes | kg and J | each OFE's own area and physical sign | native storage, rainfall, vapor, plant export and deep losses; authoritative public source lineage to be inspected |

Independent correctness reviewer `correctness` is preparing a separate audit
against primary authority and outputs without designing the implementation.

Infrastructure evidence: baseline attempt exited 1 before compilation because
`/tmp` is full. First retry supplied external TMPDIR, but the Nix shell hook
reassigned TMPDIR to `/tmp`, causing linker temporary-file failures (exit 101).
Reassessed both failures: use workdir scratch both outside and inside
`tools/dev/develop`. No source correction cycle or scientific result has run.
Logs preserve both failures and the corrected build command. No unrelated
storage was deleted.

### Entry control result

Ran: baseline release build passed after correcting both TMPDIR layers.
The unchanged two-day limited-wheat CLI control passed at 04:59:33 UTC:
0.5021 s wall, 0.4068 s user CPU, 0.0830 s system CPU.
Exact argv, binary/input identities and source are in
[baseline/control.json](artifacts/baseline/control.json); logs and public outputs
are retained alongside it. The source build freeze was released only after the
binary completed; contract amendments do not affect that frozen executable.

Independent correctness preparation (`/root/correctness`, Static) identified
separate public producer operands: `wb14_partitions[h].runoff_{kg_m2,j_m2}`
plus `hourly[h].edges` external `TopSaturation` for surface export, and
external `Lateral` edges for lateral export. Aggregate external totals cannot
prove this seam. The audit will compare each side in absolute kg/J by its own
area, verify component/hour identity and specific enthalpy, distinguish rain
from imported runon, check only terminal exports as outlet, reconstruct isolated
recipient response, and compare restart bytes. This independent protocol is
frozen before connected measurements; detailed evidence waits for the public
schema implementation.

### Early independent authority findings

Static, `/root/correctness`: the first Revision 27 draft defined surface transfer
as `ui_SCrunf` only, omitting WB14 partition runoff (Direct `runoff.rs:746`,
`03_executor.rs:4290–4307`; baseline `watbal_hourly.for:342–367,843–902`
distinguishes Hortonian and saturation terms). Accepted as blocking before
production. Correct surface mass and heat to the sum of the two authentic
producer operands. The first table above is corrected prospectively, before
connected measurement. The reviewer also found that combined-only enthalpy
could not detect swapping surface/lateral energy; accepted the requirement for
component-specific mass and heat custody. Implementer is correcting the
canonical grammar; same-reviewer verification is pending.

Ran: a baseline negative control changed only V3 `lane.lane_id` from 0 to 1;
the real CLI rejected before simulation with `CLIHILL-E-020`,
`supplied_native_v3.header`, exit 1. See
[baseline/singleton-rejection/result.json](artifacts/baseline/singleton-rejection/result.json).
This demonstrates the existing restriction without pretending two singleton
runs establish connectivity.

Same reviewer `/root/correctness` verified the component-lineage fixes and
follow-up frontmatter/version/scope and closed-JSON-fixture fixes on the
pre-production cut. Scientific findings are resolved for that static scope;
production and actual-output acceptance remain open. Implementer captured the
expected preimplementation compile failure for missing V4 decoder/header APIs;
this is API-absence evidence, complemented by the actual singleton rejection.

### Adopted execution seam and prospective wet case

Principal decision: extract the existing V3 native lane-day candidate routine
with explicit lane identity; keep V3's singleton wrapper. V4 clones the complete
frame, advances upstream, derives authentic component receipts, binds those to
downstream WB14, and validates/publishes the pair before accepting the whole
candidate. Water-only generic transfer or two independently committed V3 jobs
cannot meet this requirement. This expands the intended write set explicitly to
`direct_runtime/03_executor.rs` and its native owner/binding joins.

The baseline wheat pair is dry. This is an input-selection issue, not missing
science authority: retained `p4.cli` supplies a warm 40.4-mm event on 1990-05-09
and 2.0 mm on 05-10. Principal adopted the prospective
[wet-event-selection.json](artifacts/wet-event-selection.json), reproducible by
[select-wet-event.py](artifacts/select-wet-event.py). It pins source rows/hash,
all 24 rain mass/rate/enthalpy values, boundary arithmetic, areas 100/250 m²,
lengths 10/25 m at common width 10 m and slope 0.1, initial liquid theta
0.25/0.06, and a rain-excluded lower OFE. The rectangular event onset/shape,
generic soil/wetness and external canopy boundary are explicitly
ASSUMED_FOR_EXECUTION; source totals/durations are preserved by hourly
integration but original CLIGEN peak shape is not claimed. No observations,
calibration or donor runoff are inferred. Positive actual hydraulic export
and lower response greater than 1e-6 kg m^-2 on at least one daily
storage/loss/outlet support are required, with unchanged closure tolerances.
The isolated lower comparison uses identical local inputs. Independent input
review is assigned before result measurement.

`/root/qa` interim review correctly retains public V4 admission, full downstream
and all-day preflight, all negative receipt cases, public readback, restart,
atomic fault/retry and source-bound output evidence as unmet requirements.
Header-only tests and the V3 baseline do not satisfy those requirements.
Both original independent reviewers remain available for stable-cut review and
verification of fixes. No production qualification is claimed.

### Input review corrections before measurement

`/root/correctness` found two high input defects and one provenance defect:
positive request rain duplicated the separately owned receipt; air temperature
was being used directly as rain temperature/enthalpy without an external
producer; vegetation cold-start prose still named May 5. Accepted all three.
No affected trajectory was run. Rejected recipes/selection/hashes are retained
as `artifacts/rejected-*`. Request rain is now exactly zero; cold-start prose
names May 9. The existing external HP producer under SC-PRECIPCALORIC-001
supplies all positive-hour rain T/H using source air temperature and explicit
external PMET dewpoint-to-vapor-pressure provenance. Native receiver validates
and credits those supplied values unchanged. This replaces the earlier
prospective rain-heat prescription; no contract tolerance or measured predicate
changed.

Ran: [rain-producer.rs](artifacts/rain-producer.rs) against frozen baseline
meteorology/unit libraries produced five positive-hour receipts; exact inputs,
outputs and source/binary identities are in
[rain-producer-results.json](artifacts/rain-producer-results.json).
Rain temperatures are 279.4130231146612 K on May 9 and 277.59910268233494 K on
May 10, independently of the daily air temperature. Zero receipts retain inert
280 K and zero H. Preparation initially used incorrect unit constructor names;
the corrected harness then required the release library's thin-LTO link flag.
Both failed builds and successful corrected build are retained. Reassessment
identified these as bounded harness/environment corrections, not scientific
nonconvergence. Revised input hashes are in
[input-generation.json](artifacts/input-generation.json); same-reviewer input
verification is pending before any wet/connected result.

Principal adopted a bounded V4 eligibility condition: the complete per-day
biological weather and PMET source are identical across lanes and checked
before frame creation; material/soil/litter/biology/stress/rain receipts remain
independent. Unequal biological weather is explicitly unsupported and rejected.
This reuses the existing immutable common-weather custody without silently
sharing mutable lane state. Canonical amendment and a derived negative test
are required; no default or domain expansion is implied.

Environment custody: package-owned Nix pin `connected-hillslope-20261220`
retains toolchain `8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`.
Owner: this package's principal. Release after qualified fresh reproduction and
binary/source recovery, or retain explicitly at a budget pause. Current targets
are baseline (732 MiB observed), implementation (7.6 GiB), and input preparation
under `/workdir/.cache/openwepp/connected-20261220-*`; no cleanup is authorized
until required evidence/source/binary custody has been verified.

### First wet control failure and principal response — 05:23 UTC

Same-reviewer input clearance: `/root/correctness` verified all four input
findings resolved, all five canonical producer calls replay byte-identically,
full receipt custody/hash joins, exact zero request rain, rate/mass/H arithmetic,
May9–10 chronology, geometry, soil support and normalized controls. Inputs are
cleared; connected/physical acceptance is not implied.

Ran: the one wet upstream eligibility control on the frozen baseline binary
failed at lane1/day1 with `NG-E-003 warm wet active vapor` (exit1, 0.0347s wall,
0.0314s user and 0.0030s system CPU). Exact source/input/binary/argv and failure:
[wet-upper-control/result.json](artifacts/wet-upper-control/result.json).
This is the explicit existing SC-NATIVEGROUND Revision45 unsupported warm-wet,
active-vapor regime (`native_ground.rs::wet_thermal_step_limit`), not a rain
input defect. The first failure is preserved; no result-bearing retry occurred.

Principal decision: preserve the frozen experiment and resolve this required
scientific dependency within the same eight-hour allowance. `warm_vapor_advice`
is assigned a bounded read-only scientific feasibility/derivation task for the
same canonical Euler/full-two-half controller, without new physics, solver
fallback, clipping, tolerance change or forcing adjustment. The implementer
continues actual connected receipt/runner work. The adviser cannot supply
independent acceptance; original correctness and QA reviewers retain that role.
Any support extension requires canonical amendment, derived red tests, independent
review, real control correction and the already-required critical regression.
No authority or feasibility claim is made from this assignment alone.

Parent integration finding on the in-progress cut: combining incoming runon
with `NativeGroundHourlyRainReceipt` before native litter physics would feed
carry through the precipitation/litter path and violate the adopted separate
WB14 runon and public-rain lineage. Rejected before any result run. Implementer
must remove that mechanism and admit matched M/H at the WB14 caloric pool with
separate import custody. The existing accepted transport edge mapping already
provides actual outgoing component H; no heat proxy or new producer is needed.

Principal numerical decision: adopt `warm_vapor_advice`'s concrete local
Jacobian-resolution and changing-mass prefix proposal for the demonstrated
warm-free, all-liquid, no-rain/no-drainage regime only. The same canonical
Euler/full-two-half controller and physical rates remain. Warm outgoing selection
uses `g=H-Lf*M` and `gdot=hdot-Lf*mdot`; the fractional-linear temperature along
an Euler prefix supplies endpoint bounds while mass changes. Analytic local
Murphy–Koop/vapor/conduction derivative bounds give `h*L<=0.5` in the declared
scaled norm; this is resolution control, not a claim of nonlinear contraction.
The immutable-start and full warm-prefix certificate refresh on coarse, both
fine and localization steps. Existing LTE, event ownership, conservation,
withdrawal/capacity/domain guards and rejection budgets remain mandatory.

The adviser supplies exact formulas, provenance, derivative reference values,
required evaporation/condensation/deadband/moving-Tf tests, refinement/perturbation
obligations and a preliminary 0.284s thermal ceiling estimate. This estimate is
not measured runtime. The sole writer preserves the original advice artifact.
Independent review of the amendment and implementation is required; the adviser
is explicitly ineligible for acceptance review. Runtime remains non-blocking,
but completed OFE-day CPU/wall measurements will be collected as soon as the
frozen wet case runs. Wider rain/cold/snow support is not adopted by this decision.

Two-correction reassessment: the expanded coordinator test reached two concrete
inherited assumptions in succession: private initial helpers re-entered the V3
lane-zero header, then the frame biology binder required global management OFE
index `lane+1`. V4 owns separately qualified per-lane management documents and
selects each document's own OFE index. Continue with lane-specific private
helpers and an explicit qualified V4 binding route; preserve original generic/V3
guards, original source management and true lane identities. This is progress
through real initialization, not fixture relaxation. Next timed reassessment
remains 05:52 UTC; the eight-hour ceiling does not renew.

Independent numerical review (`/root/correctness`, Static + executed independent
arithmetic): no blocker in the adopted derivative/matrix/prefix derivation.
The reviewer reproduced all three Murphy–Koop reference rows, checked 10,000
random warm boxes and 5,000 coupled Jacobian boxes as supporting evidence, and
verified the analytic signs/decompositions and changing-mass/Tf direction.
It explicitly accepts resolution control only, not contraction or trajectory
qualification. Source implementation may proceed after the exact canonical
amendment and red tests, under all narrow-scope, refresh, hard-guard, event and
unchanged-tolerance conditions in the advisory artifact. Primary calculation
evidence is assigned to `artifacts/independent-correctness/`. Numerical code and
actual runs remain independently unreviewed.

V4 setup milestone: after correcting separately qualified management and
residue-seed lane custody, the focused frozen four-cell coordinator test reaches
actual upper-lane thermal execution and reproduces the same warm-vapor frontier.
The earlier engineering fixture's unsupported upper-20-cm discretization was
not made admissible by weakening material guards; the test now uses the frozen
admitted four-cell input. This proves initialization progress only. No positive
connected transfer, public pair, restart or production qualification exists yet.

The sole implementation writer is explicitly authorized to author the adopted
next canonical numerical revision (after connected revision53), then capture
derived expected-red tests and implement that exact amendment. Existing
revision45/46 zero-vapor restrictions are superseded only in the adopted bounded
regime. This is already-authorized scientific dependency work, not a new owner
approval boundary; the same budget and independent review requirements apply.

Supporting independent arithmetic is retained at
[the primary audit](artifacts/independent-correctness/warm-vapor-bound-audit.txt)
with deterministic seed `0x5741524d`, script and source/advice identities.
The 10,000 MK boxes and 5,000 coupled boxes are supporting samples, not an
analytic proof or simulation validation. The reviewer independently checked the
analytic derivation; required source/refinement/trajectory checks remain open.

Independent static operand mapping is retained in
[v5-operand-map.md](artifacts/independent-correctness/v5-operand-map.md), bound to
the inspected native daily sink source. Existing V5 singleton admission and
missing component/area ingress custody cannot qualify V4; source/publication
work must address them explicitly. Multiply each side by its own area and
cancel only matched WB14-runoff, TopSaturation and Lateral transfers; preserve
plant, deep, tile, vapor and non-transfer energy operands without double counts.

Accepted primary authority finding: Revision27's initial wording conflated
paired-day publication with final run-manifest publication. Clarify before
implementation: downstream/day-pair failure commits neither lane nor transfer
for that day. A later final-manifest failure may retain complete authenticated
paired-day commits only; retry requalifies them and installs the missing final
manifest without solver replay. No partial pair or orphan is permitted. This
matches the owner's atomic-day requirement and existing shared V3/NG-revision44
transaction semantics, rather than weakening an observed failed result.

Parent review of initial Revision54 draft found that referring to advisory
formulas without incorporating them delegated canonical math to a package
artifact. Accepted as blocking before production. The sole writer is adding
the exact scalar/row bounds, definitions, units, proof conditions and binding
exposure directly to canonical authority. Independent advice acceptance does
not itself close this canonical amendment or source review.

Implementation custody change: the first writer was interrupted after repeated
partial checkpoints and incomplete canonical transcription. Its source remains
preserved. Fresh-context `implementation_next` now holds the sole source-writing
assignment: finish the exact canonical amendment, derived red tests and working
numerical correction as one bounded deliverable. There are no simultaneous
production writers and no budget reset. Parent retains integration and both
original reviewers retain independence/fix verification.

QA execution preparation (Static, `/root/qa`): existing wheat restart/public
readback drivers are V3/single-lane-specific and cannot certify V4 unchanged.
The public `open_wepp_runner run-hillslope --hillslope-binary ...` interface
covers supervised uninterrupted consumption; its lack of supplied-native resume
flags means fresh-process restart must be proved through standalone CLI.
Protected dry/snow CLI matrix and both wheat input pairs are available for
unchanged regression. No new workflow result is implied by this preparation.

### One-active-hour reassessment — 05:52 UTC

Elapsed conservative active time: 1.0000h; concurrent delegated time counts once,
no pure waits excluded. Prior recovery total plus this commissioning hour:
74.8022 active h plus previously unobserved publication time. Remaining ceiling:
7.0000h; hard stop remains 12:52UTC. Runtime remains non-blocking.

Entry control/singleton rejection, source-supported frozen input, independent
input qualification and real two-lane initialization are established. No actual
connected transfer or public/restart qualification is established. The frozen
wet event exposed a bounded inherited warm-vapor support restriction. Preserve
that first failure and input; prioritize the independently derived same-method
numerical correction before more publication scaffolding. Implementation context
was reset after repeated incomplete checkpoints; the replacement writer owns a
complete numerical source/test deliverable. Then prove actual transfer before
four-active-hour reassessment (08:52UTC), followed by public pair/closure/restart,
independent review, critical full regression and authorized production delivery.
This decision changes execution order, not scientific predicates or budget.

Primary canonical review of the observed draft remains BLOCKED; findings and
source hashes are retained in
[rev54-contract-review-1.txt](artifacts/independent-correctness/rev54-contract-review-1.txt).
Accepted corrections distinguish actual derivatives from their bounds, define
separate phase/conductance symbols and full elementary support, retain all
one-layer omissions, complete units/proof/metadata, and requalify the full set of
committed paired days on final-manifest recovery. Same reviewer owns fixes.

Process deviation: replacement writer authored draft numerical functions before
capturing derived failing-test evidence. The draft is unqualified. Preserve it,
replay newly derived expected-admission vectors against the old implementation
to demonstrate the support failure, then test the corrected implementation;
label that sequence as recovery of a draft, never as original pre-edit evidence.
The authentic baseline wet failure already exists, but does not replace the
required local numerical vectors. No test or acceptance requirement is waived.

Same primary review checkpoint: SC-NATIVEPARAM final-manifest semantics are
cleared (complete authenticated set of paired days, no replay/partial pair).
Targeted numerical inspection finds the adopted branch/bound rows, full-support
check, coarse/fine/localization refresh, old ceilings, gdot direction and
physical guards aligned on the observed draft. The warm fixed-water soil
conductivity is temperature-independent, so its lower-temperature evaluation
covers that box. This is static scope only; tests and trajectory remain open.

Remaining accepted primary blockers: replace contradictory signed-J equations
with actual derivatives rather than adding a qualifier to bound-valued equations;
centralize the duplicated canonical liquid Murphy–Koop expression between qsat
and the support certificate without arithmetic drift; complete dimensional units
and binding/history metadata. Corrections and full new vectors remain assigned
to the sole writer; independent review is not yet complete.

The preceding primary static clearance/blockers bind these observed SHA-256
identities: SC-NATIVEGROUND `5916a39f5cadfd0161eaf86f7464459909688bb369394cec9755fab67544fdab`,
SC-NATIVEPARAM `1a03cdc367bfef734907d725ee177c9f54bf4e87d0ba9dd62cfd298ab5f4edaa`,
and native_ground.rs `a2b30f1dadc31deb3c9a8192a3ba90213d800053bd14eaf137d849995134dce0`.
They do not qualify subsequent edits or unrun trajectories. Writer reports
orchestrator compilation and the limited warm-vapor/warm-wet subsets passing;
full prescribed vectors and independently reviewed source remain incomplete.

Ran preliminary draft checks: A0 admission and SC-NATIVEGROUND unit lint PASS;
strict binding exposure FAIL because Revision54 was appended after the Binding
Exposure Index and its invariant was outside the canonical core scanned by the
existing checker. Logs: `artifacts/{admission,binding,units}-warm-draft.log`.
Move the complete normative amendment into core next to Revision53; do not
change the checker or add a token-only binding workaround.

Same primary reviewer cleared the four mathematical notation/shared primitive/
units/metadata-presence fixes at SC-NG `fc18826a768587f4eb8e6300f822c440b2f8574d736b9b2b10e397faa29c5361`
and native_ground.rs `6c9cffa5a94b433d762010d5e1e83b941a782416b09dac411c964c2629b48aa6`.
The independently observed core-placement checker failure and required vector,
trajectory and production qualification remain open.

Principal execution-order adjustment: after compilation, targeted warm-vapor
vectors and primary static core/fix clearance, run one exploratory corrected
frozen upper control to expose real trajectory/feasibility blockers early.
This is not numerical or production acceptance. Freeze source through the
release build, retain an immutable binary and exact source evidence, then
release the writer to finish the still-mandatory full vector/red-recovery suite
while the parent runs the unchanged input. No physical predicate, tolerance,
review requirement or final regression is narrowed. This uses the authorized
one-control-per-distinct-correction allowance and preserves the initial failure.

### Corrected wet-control probe — 06:18 UTC

Ran: release build on frozen native source
`84b6c195a98c9b2730aa5774e53c6a2997d20afc619552f229c237f4b7b4e7d7`
passed in 1m49s with source stable; unfinished V4 dead-code warnings remain
unaccepted. Immutable executable is retained at
`/workdir/.cache/openwepp/connected-20261220-numerical-probe-01/openwepp-cli-hill`
(SHA-256 `8942ad783391a90d14b4620ee17efb73d8f97dcecb5a577fa826396786ec87a5`).
Exact build/source identity: `artifacts/numerical-validation/release-probe-01/`.

The one unchanged upstream correction arm advanced beyond the numerical support
failure and rejected at V5 native-accounting publication readback. Exit1,
2.7574s wall, 2.7542s user CPU and 0.0020s system CPU; no public outputs were
created. These are failed-attempt costs, not accepted OFE-day or whole-run costs.
Evidence: [result.json](artifacts/wet-upper-correction-01/result.json) and
[stderr](artifacts/wet-upper-correction-01/stderr). No trajectory acceptance or
connected transfer is claimed. Capture the failing candidate and localize the
exact producer/reader mismatch before a correction/retry; preserve all guards,
inputs and tolerances. Remaining numerical vectors/red-recovery and independent
review remain required alongside that functional correction.

Captured failed candidate: `artifacts/numerical-validation/wet-v5-candidate-capture-01/candidate-sink.json`
(SHA-256 `52149a431a1b88307e5337bfd340fb8d0f3ce41e2435368680d13340bf5fe297`).
The first rejection is hourly integrated-rain versus sealed-receipt exact M/H
custody: hour0 differs by -1.4211e-14 kg/m² and -4.5821e-7 J/m²; hour1 by
+2.5580e-13 kg/m² and +5.8208e-7 J/m². Exact values/bits are retained in
`rain-ledger-differences.json` beside the capture. The temporary diagnostic hook
was removed; it is not part of intended production behavior.

Primary independent authority interpretation accepted: the exact reader join is
canonical, not an accidental overconstraint. SC-NATIVEPARAM non-lossy source
envelope and SC-NATIVEGROUND Revision13 require supplied rain M/H copied
unchanged. Adaptive quadrature scratch and NG005 physical closure are separate
obligations. Keep the reader fail-closed and all tolerances unchanged; correct
producer receipt custody at the proper full/partial-clock boundary with
independent physical checks. Require the non-dyadic adaptive positive-rain
renderer→reader regression, which prior convenient/zero-rain coverage missed.

Numerical evidence recovery now includes an expected-admission behavioral test
on detached baseline `/workdir/openWEPP-warm-red` (FAIL exit100) and the identical
corrected test (PASS), retained as `warm-vapor-baseline-red-07` and
`warm-vapor-corrected-green-08`. This is explicitly post-draft recovery, not
retroactively claimed pre-edit evidence. Raw focused suite09 reports12 passes;
QA is independently checking whether the complete prescribed vector matrix is
actually covered. Full qualification remains open.

### Wet controls complete — 06:35 UTC

Primary reviewer cleared the producer source and the real non-dyadic V5/V6
roundtrip14, including executed exact ordered aggregate and public residual/
scale reconstruction plus unchanged raw thermal closure. Release probe02 built
with source stable in1m25s; immutable binary SHA-256
`186af7bf5c5a8c5934547769f0e3a969339417444d0de61fec7d7ecfc725706e`, retained at
`/workdir/.cache/openwepp/connected-20261220-numerical-probe-02/openwepp-cli-hill`.
Build/source identity: `artifacts/numerical-validation/release-probe-02/`.

Ran: unchanged upper two-day control PASS, 5.5112s wall, 5.4145s user CPU,
0.0748s system CPU. Unchanged isolated lower two-day control PASS, 0.5247s wall,
0.4744s user CPU and0.0385s system CPU. Exact commands/input hashes/public-output
hashes: [upper result](artifacts/wet-upper-correction-02/result.json) and
[isolated result](artifacts/isolated-lower-control-01/result.json).
These are completed single-OFE two-day run costs, not connected-job costs.

Parent raw-output inspection (independent audit assigned) observes upper day1
WB14 runoff2.3296912569381876kg/m² with845406.0964815083J/m²,
TopSaturation26.189769629075855kg/m² with9553061.646590529J/m², and
Lateral1.5954491220752827e-6kg/m² with0.5919640867484433J/m².
Day2 Lateral is6.474721890898711e-5kg/m² with23.969667559687686J/m².
Actual positive donor supply is established without prescribing its output.
No receiver transfer or connected acceptance is yet established.

Writer released to complete the V4 actual runfile, sealed receipt and public-pair
route, then shared restart/fault recovery. Four numerical QA coverage gaps
(two-layer/bottom branch, near-dry typed posture, explicit second-fine/localizer
refresh, all three MK reference intervals through production bounds) remain
mandatory before qualification. Functional integration proceeds on the reviewed
experimental cut; this does not defer those requirements beyond this package.

Independent actual-control reconstruction (`/root/correctness`, Ran arithmetic
on retained outputs, no duplicate simulator runs) found no blocker in donor and
isolated reference scope. Script/results:
`artifacts/independent-correctness/output-reconstruction.{py,json}`.
It rebuilds ordered ledger/edge operands, exact rain custody, WB14 partition,
component mass/actual heat, residuals/scales/bounds, hashes, and cross-day
state/parameters/biology/stress/material handoff independently; all checks pass.

Upper whole-run absolute exports: WB14 runoff232.96912569381877kg /
84540609.64815083J; TopSaturation2618.9769629075854kg /
955306164.6590528J; Lateral0.006634266803106239kg /2456.163164643613J.
Whole reconstructed residuals are6.9189e-11kg and5.8580e-5J, within existing
conservative summed bounds4.1171e-4kg and198.9706J. Lower isolated rain and
all three transfer components are exactly zero; its residuals2.3332e-13kg and
-6.7061e-5J are within1.2046e-4kg and152.6199J. Both cross-day handoffs are
bit-exact. These controls do not establish connected receiver matching.

### Two-active-hour reassessment — 06:52 UTC

Conservative active time2.0000h; overlap counted once, no excluded pure waits.
Cumulative recovery75.8022h plus previously unobserved publication time.
Remaining6.0000h, hard stop12:52UTC unchanged. Runtime remains non-blocking.

Both standalone frozen controls and their independent mass/heat/handoff audit
pass. The actual two-lane library day now passes (`v4-wb14-runon-green-17`),
including local floor drainage plus runon closure; fixed V4 frame-capability
checks also pass (`v4-closed-capability-green-19`). This is progress through the
real lower calculation, not yet a public connected job. Formal donor/receiver
sealing, V4 ordinary runfile/public pair, shared restart/fault recovery and full
qualification remain open. Existing numerical coverage obligations remain open.

Two successive integration guards (lower V3 lane binding, then runon-aware
inventory floor closure) were localized and corrected without removing guards
or changing physical inputs. Continue the fixed two-OFE functional route, not a
generic routing framework. Independent QA is inspecting all-day/two-lane
preflight and closed capability while the writer completes sealing/publication.
Four-hour no-public-transfer reassessment remains08:52UTC; source delivery and
full regression reserve remain part of this same allowance.

### Ordinary-route prototype and admission review — 07:02 UTC

Ran: `v4-connected-runfile-green-22` completes both frozen days through the
ordinary V4 runfile executor in a focused test. Its current pair file contains
identity and transfer metadata only: it is not yet the required public scientific
result or accepted connected delivery. The first harness attempt21 overflowed its
test-thread stack;22 uses a32MiB test worker. Actual standalone release stack
behavior remains untested. Transfer sealing additions compile in23.

Static, independent QA `/root/qa` found two blocking admission defects at
supplied_native source`c33fd4a…`, core`434eda1c…`, executor`b226095c…`:
the public unchecked V4 constructor mints the private capability, and lane0-only
weather custody defers unequal lane soil-depth rejection until lane1 execution.
Principal accepted both findings. Implement per-lane qualified weather custody
and a checked typed V4 constructor enforcing its complete semantic invariants;
do not narrow independent lane soil to equal depths. Same reviewer verifies fixes.

Parent also identified that provisional pair receiver fields recompute
`donor*area_from/area_to`, which is not necessarily bit-identical to the canonical
single ratio multiplication. Final public credits must derive from actual sealed
receiver receipts. Full per-lane stores, hourly operands, strict public readback,
atomic shared acceptance, restart and fault recovery remain mandatory.

### Transfer-boundary review and correction direction

Static, primary `/root/correctness`, supplied_native SHA
`2fa7ecfd119e191f7629fc7372d80ab05fe5f5a2bf08df0803ac70c965025a7c`:
three accepted blockers. The public executor consumes generic receipts without
the private transfer capability; the seal omits full binding/day/hour/depth
custody. TopSaturation/Lateral extraction does not verify exact transport kind,
donor layer, sink/lineages and absent receiver credit against gross edges.
Canonical depths, including WB14 runoff depth/mass identity, are not retained.
Missing named rejection vectors remain acceptance gaps.

The reviewer separately clears the actual WB14 arithmetic in this cut: one
local-floor-plus-runon pool, no rain/litter duplication, one area conversion,
and unchanged mass/heat bounds with the correct runoff-minus-runon residual.
Principal directs one orchestrator-owned opaque capability, consumed by the
public V4 executor, full canonical identities/depths and exact edge joins before
continuing full public bodies. Runner-only sealing is not accepted as closure.

Ran: two-day focused ordinary-route test28 passes after receiver insertion
custody and pair-metadata readback. Constructor failures26/27 remain preserved;
QA is checking the revised admission. No full public scientific pair, shared
restart, standalone connected run, production merge or fresh reproduction yet.
Raw compile23 was moved from the accidentally created sibling work-package
path into `artifacts/numerical-validation/v4-connected-runfile-compile-23`;
its original command and captured evidence are unchanged.

Parent prepared `artifacts/compare-connected-restart.py` and added optional
supervised-worker execution to `artifacts/run-case.py`; syntax checked only.
Restart comparison explicitly does not infer solver no-replay from identical
bytes or elapsed time; separate instrumented transaction evidence is required.

### Bounded transfer ownership handoff — 07:14 UTC

Source ownership moves from `/root/implementation_next` (stopped) to fresh
`/root/transfer_completion`. The former repeatedly returned without finishing
the accepted bounded correction or naming a concrete blocker. Its source and
raw evidence remain intact. New writer receives the exact primary transfer
findings, QA all-day weather and duplicate-binding findings, existing canonical
contracts and environment. Same independent reviewers retain fix verification;
no review reset or new acceptance standard. Parent retains integration and
package/evidence ownership. No concurrent source writers or nested delegation.

Elapsed2h22m, remaining5h38m under the unchanged12:52UTC hard stop; no excluded
waits. First deliverable is complete orchestrator transfer admission and named
negative vectors, then full public bodies and shared restart/atomic recovery.
Runtime remains non-blocking; functional acceptance is not yet established.

### Transfer production joins reviewed — 07:49 UTC

Static, same primary `/root/correctness`, runner SHA
`40317b734ac54e9223dd7b9e345ee8def73ec64dcdd2e60c2f46a9b2cc831457`,
publication`c95bced10880a1b625248ce8c1d1867054aff9a75841a654ec1d4f5f1e3dea8e`,
executor`b62cca2600a29448771cf125a0107280788ba94feb848918cfa96deebee38615`:
no remaining production blocker in the accepted transfer joins. Capability
matches the current upper binding, area, final state and complete inventory;
all24×3 receipts stage before one assignment; V3 rejects receipts or capability;
reporting uses the capability view and accepted lower execution bit-checks all
72 component mass/heat and lineage values. Dead commented extraction must still
be physically removed before terminal source acceptance.

Canonical schema/day/hour/interval/depth custody and exact source-edge checks
also cleared in the prior bounded review. WB14 depth is retained from actual
`wb14_hour.runoff`, not reconstructed from mass. First failure36 preserved the
noncanonical FMA expression; corrected multiplication37 passes. Focused suite39
passes20 tests, and adversarial test41 passes stale/cross-bound/missing/duplicate/
lineage/component-order/hour/ratio checks with pre-mutation frame equality.
These are focused results, not full connected acceptance.

QA statically clears full two-lane weather/PMET semantic validation and distinct
provider/tile/area guards. Explicit V3-as-V4 decode rejection is tested. QA found
that remaining constructor negatives stop at runner header validation; direct
typed-factory future-date, nonfinite weather/PMET and duplicate-binding vectors
remain required. Negative wind/radiation is not claimed as nonfinite coverage.
Dedicated replay/nonfinite/source-edge transfer coverage and all four numerical
vectors remain open. Ordering decision: implement full public bodies/readback
now, close remaining pure coverage gaps before qualification. No requirement is
waived or deferred beyond this package. Existing public V5/V6 bytes/grammar stay
fixed; the connected lane body receives a distinct version and true lane IDs.

### Three-hour reassessment — 07:54:04 UTC

Elapsed3.0344 active hours; cumulative76.8366h plus unobserved older publication
time; remaining4.9656h. No excluded waits, overlap counted once, hard stop12:52UTC
unchanged. Runtime remains non-blocking.

The complete two-day focused runfile test44 passes in39.053s (debug test), with
both full V6-derived lane bodies under distinct `openwepp.native-connected-lane`
version1. This is not an actual release CLI cost. Current pair readback compares
to authenticated fresh renderings; independent semantic readback without solver
re-execution is still required for restart/public recovery. The parent removed
the dead commented extraction block and a trailing contract blank line with the
writer stopped, then froze source for `release-connected-probe-01` build. Next:
actual standalone connected run and independent public operand reconstruction;
writer then completes semantic reader/shared CheckpointV5 and atomic faults.
Four-hour no-public-transfer reassessment remains08:52UTC. Remaining test gaps
and full validation/delivery remain within this same ceiling.

### Actual connected CLI and worker — 07:56 UTC

Ran: immutable connected probe01 builds in1m29s with source stable. Exact base
and patch/build identities are in
`artifacts/numerical-validation/release-connected-probe-01/build-record.json`.
CLI SHA`0ac9da95c98a543b144a8ee2be5e069270e8010c0c82af2c205ec117a4ecb40a`;
worker SHA`3b3e7f0ff32433e186c60b8b1a62f707b2c82dfb6f9d68e6a5ed4f179f0b1056`.
Both are retained read-only in
`/workdir/.cache/openwepp/connected-20261220-connected-probe-01/`.

| Entry point | Result | Whole two-day wall s | User CPU s | System CPU s |
| --- | --- | ---: | ---: | ---: |
| Standalone CLI | exit0, both paired days | 6.0118 | 5.9135 | 0.0730 |
| Supervised worker | exit0, both paired days | 5.9404 | 5.8785 | 0.0441 |

These are completed two-lane two-day costs (four completed OFE-days), not proposal
costs or future scale projections. Runtime remains non-blocking. The actual
standalone executable succeeds with its normal stack; the earlier32MiB debug-test
worker adjustment is not needed by this release run.

Commands, frozen inputs and public hashes: `artifacts/connected-cli-01/result.json`
and `artifacts/connected-worker-01/result.json`. Public pairs are under each
arm's `native-days/2026122001/connected-pair/day-{1,2}.json`; `lane_bodies` carries
true lane0/1 complete connected-v1 bodies. Both daily files are byte-identical
between entry points (`artifacts/connected-entrypoint-comparison-01.json`).
Primary independent reconstruction is assigned on these retained outputs.

No qualification claim follows from exit0. Solver-free semantic readback,
canonical public transfer identities/depths, explicit actual receiver-component
operands, public outlet/budget summary, CheckpointV5/shared atomic recovery,
remaining vectors, full regression, production merge and fresh-checkout
reproduction remain open. Writer resumes those implementation obligations on
current source; the measured probe binaries stay immutable.

### Independent connected reconstruction and reader handoff — 08:09:05 UTC

Ran, independent primary `/root/correctness`: all raw lane accounting, rain,
edge/WB14, component/hour/ratio, absolute transfer, source/input/manifest and
cross-day state/parameter/biology/stress/date checks pass on connected probe01.
Upper physics matches the frozen standalone control exactly. Lower local inputs
and day1 initial support match the isolated control. Parent separately confirms
upper public field equality excluding only the new schema/version in
`artifacts/connected-upper-control-comparison-01.json`.

| Independent physical quantity | Result |
| --- | ---: |
| Day1 donor export | 2851.9462481463174kg; 1039846833.5036123J |
| Day2 donor export | 0.006474721890898711kg; 2396.9667559687687J |
| Lower connected-minus-isolated final storage, day1/day2 | +11.053139777855078 / +10.527043273373383kg/m² |
| Whole-hillslope water residual / bound | 6.871725410917406e-11 / 6.494640225518915e-4kg |
| Whole-hillslope heat residual / bound | 1.1122470421898178e-4 / 395.7875334369016J |
| Derived terminal hydraulic outlet | 2.0612837025305236e-7kg; 0.07617937983269112J |
| Plant export, separate from hydraulic outlet | 224.96030966402026kg; 83536166.1277369J |

Independent artifacts:
`artifacts/independent-correctness/connected-output-reconstruction.py`
(SHA`ac3dae8d0c9507bad65de1737c97ea63a8c580caf0cd8266c5c6442b17bcc992`)
and `.json` (SHA`df66fda92049089df0fc2c8593c18ce8394ecdcd2e1092af1a46822ae838f08c`).
The source/schema finding remains explicit: producer pair lacks an outer outlet
aggregate; it must publish and validate the source-derived total. Numerical
connected behavior is cleared for this measured cut, not full delivery.

Parent rejected an intermediate semantic-reader adapter that rewrote lane1 to
lane0 and supplied fabricated digest placeholders. Writer removed it; neither
successful immutable probe includes that adapter. Proper private lane-qualified
V5/V6 helpers are now present, and new connected-only actual packet receipts
are serialized. Current focused readback correctly rejects because connected
imports are not yet threaded through V5 numeric/V6 hydraulic reconstruction.
No guard relaxation is authorized. Root assigns that exact unfinished plumbing
to fresh sole writer `/root/publication_completion`; `/root/transfer_completion`
is stopped after repeated partial returns. Same reviewers remain independent.
Next: passing semantic reader, shared CheckpointV5/atomic faults, remaining
coverage, full regression and source delivery/reproduction.

Elapsed3.2847h; cumulative77.0869h plus unobserved older publication time;
remaining4.7153h. No excluded waits or allowance reset. Hard stop12:52UTC.

### Four-hour boundary reassessment — 08:51:20 UTC

Ran: actual end-to-end connected transfer was demonstrated before this boundary
by the standalone CLI and supervised worker, with independent donor/receiver,
downstream response and whole-hillslope closure reconstruction. The four-hour
no-transfer condition is not triggered. Continue the selected implementation;
no experiment, physics, acceptance or allowance is changed.

The connected reader now uses true lane identity, all prior lane bodies and a
shared ordered WB14 receipt builder. A source-only outer reader reconstructs
the donor/import joins. Canonical public `hydraulic_outlet` and
`whole_hillslope_budget` summaries derive from raw per-lane operands and are
recomputed by readback. Focused two-day workflow passes (40.291s); same primary
reviewer is verifying these changes. Dedicated summary tamper tests and
CheckpointV5/shared atomic recovery are assigned to the sole writer.

Ran: immutable connected probe01 preserves both protected wheat controls,
with all four daily files byte-identical to the prior qualified fresh checkout
(`artifacts/protected-wheat-comparison-01.json`). Protected dry/snow
uninterrupted, stop, fresh-process resume and completed-replay rejection pass;
committed prefixes remain unchanged. All four dry/snow daily files match the
prior qualified bytes (`artifacts/protected-dry-snow-comparison-01.json` and
`artifacts/protected-dry-snow-01/comparison.json`). These are probe01 results,
not final-source qualification.

Required outstanding evidence remains explicit: four warm-vapor QA vectors
(actual two-layer/bottom row, near-zero/zero mass, second-fine/localizer refresh,
all three production Murphy–Koop intervals); direct typed-constructor future
date/nonfinite/duplicate binding vectors; dedicated transfer replay/nonfinite/
source-edge vectors; three-day prefix, lane-sensitive and exact semantic poison
assertions; connected restart/fault/no-replay proofs; final dual review, full
qualification, source delivery and fresh-checkout reproduction. None is waived.

Elapsed 3.9890 active hours; cumulative 77.7912h plus unobserved older
publication time; remaining 4.0110h. No excluded waits, overlap counted once.
Hard stop remains 12:52 UTC. Reserve the final two hours for qualification,
review fixes and delivery; reassess implementation progress by 10:52 UTC.

### Publication review and recovery implementation handoff — 08:55 UTC

Static, independent primary `/root/correctness`, latest reviewed source:
`supplied_native_publication.rs` SHA
`7b366e74f1cdaa719be134f4a38eb58958ec3d8a4810d96a71999cefa07e9be8`;
`supplied_native_runfile.rs`
`31ed1acc262de30a85e8de20ac3f95084e1fb1e43d4fa82ad7f7bd9dd44703fa`;
`03_executor.rs`
`d6eb5a7cc9588e44b3d3e4056e47abaa88c3bf2dd447f95ca1e91b0dee68b737`;
`native_daily_sink.rs`
`a720ee04ca4e6c2027af4eba08da9cf14cedbae6c3743ef22824eed9494bac3f`.

Verified prior fixes: all-prior prefix with ordinal-indexed recursive readback;
true lane in hydraulic readback; shared ordered WB14 receipt builder. Outlet
selection correctly uses only outlet-lane WB14 runoff/TopSaturation/Lateral.
The review remains BLOCKED on four accepted source findings:

- High: outer transfer grammar dropped interval and donor/receiver depths
  retained by the capability; reader did not join these identities.
- High: public whole-hillslope budget omitted initial/final storage and deep
  loss; recomputation of the same incomplete object cannot detect omission.
- High: ordinary JSON parse collapsed duplicate keys before inner readback,
  and outer objects lacked closed exact-key predicates.
- Medium: finite source operands could overflow on summation/area scaling;
  JSON null conversion and recomputation could self-accept invalid values.

Reviewer supplied the existing audit's authoritative storage/deep operand map,
not a new numerical method. Additional required evidence: three-day prefix,
duplicate/extra keys, wrong/swapped interval/depth, storage/deep poisoning,
positive deep-loss fixture and aggregate overflow rejection. Reviewer initially described measured deep loss as zero; the per-lane
correction below supersedes that overbroad statement.

Ran: early A0 admission, strict binding exposure and unit checks pass for both
changed contracts (`artifacts/early-a0`, `early-binding-*`, `early-units-*`).
Early workspace Clippy FAILS on added warnings in the warm-vapor/transfer
source (`artifacts/early-workspace-clippy/output.log`). This diagnostic run had
source drift and is not frozen qualification. Fixes must preserve exact
comparisons and scientific behavior; no tolerance substitution.

The budget-only poisoning test now rejects with exact
`supplied_native_v4.pair_budget` and focused two-day execution passes. Partial
interval/depth field additions remain unvalidated. After repeated partial
returns, `/root/publication_completion` is stopped; fresh sole writer
`/root/recovery_completion` owns completion of the four accepted findings,
shared CheckpointV5, atomic fault/retry and remaining vectors. No simultaneous
source writer, new allowance or acceptance change. Independent QA is checking
retained controls and validation drivers; original primary retains fix review.

### Independent QA protected controls and drivers — 08:56 UTC

Static plus actual rehash, independent `/root/qa`: all four wheat and all four
dry/snow daily file hashes match retained qualified controls. Inspected raw
dry/snow command results show uninterrupted/stop/fresh resume success and
completed-replay rejection, with byte/prefix comparison success. QA did not
rerun those workflows. No additional defect found in these preserved controls.

QA verifies `compare-connected-restart.py` is fit for its stated fresh-process
byte/prefix evidence and explicitly does not establish solver no-replay.
`qualify.sh` is only a source/gate/build driver and cannot substitute for real
CLI/worker/restart/fault runs. Its clean-source requirement is not yet met.
Reviewed artifact identities:
- `compare-connected-restart.py`: SHA `f1131adfab3eb3d4d1f414079b4ce0b51246ec99fdf4c6bfc80fefa912b55024`.
- `qualify.sh`: SHA `73847761f05ca184ebcd99c7d5f8405239eae442c41115ded68f04ab17b8ee4c`.
- `protected-wheat-comparison-01.json`: SHA `a40b9e102bb998fb7650800eee4fd3ae8d307a164b29f9856009c247e84195bd`.
- `protected-dry-snow-comparison-01.json`: SHA `4a8ff2ec8ea18af60f01c4ec2e839a5ef23ffeaee74813c757dbc02012364792`.

Original QA retains fix verification of the four warm numerical vectors,
direct typed factory and transfer negatives, connected recovery/no-replay,
full qualification and fresh reproduction. No requirement is waived.

### Public reader fix verification and audit clarification — 09:07 UTC

Static, original primary: duplicate-safe closed grammar, storage/deep operand
selection and full interval/depth/M/H publication are verified. Exact source
depth custody and complete finite arithmetic remain blocking. Forward
`depth * 1000 == mass` alone is insufficient: adjacent floating-point depths
can map to the same mass; compare against actual solver-free reconstructed
WB14/gross-edge depths as well. Composite vapor sums must reject overflow
before JSON null conversion. A passing two-day focused run establishes only
the current positive workflow, not those missing negative guarantees.

Primary correction: positive deep loss already exists in the frozen upper
lane. BottomPercolation is 3.981397425211512kg / 1471169.9967182493J on day1
and 33.404700332199575kg / 12345364.428546326J on day2. Whole-hillslope deep
loss is 37.386097757411086kg / 13816534.425264575J. Upper TileDrain and both
lower deep components are zero. The previously quoted terminal hydraulic
outlet is unchanged. The rebuilt frozen job can establish positive deep
aggregation; no additional physical fixture is needed. TileDrain inclusion,
other-sink exclusion and poisoning still require bounded coverage.

Primary confirms the Rev27 convenience budget summary does not promise a
standalone energy RHS. Package exit4 remains satisfied only by independent
full closure reconstruction using the complete lane heat-flux operands. No
cosmetic schema expansion is required. A new parameterized independent audit
is being prepared; original probe01 script/result identities stay intact.

### Reader/budget bounded clearance — 09:12:13 UTC

Static, original primary `/root/correctness`: all four accepted reader/budget
source defects are fixed, including exact authentic reconstructed depth and
all composite arithmetic finiteness before JSON serialization. Closed grammar,
interval/depth publication, storage/deep operands, true lane, all-prefix history
and shared WB14 builder remain verified. Reviewed hashes:

- `supplied_native_runfile.rs`: `d05d237f66cc9b7c20c0ee592c0cdd7a453a20ef798dd6c93cd2abacf8f528cc`.
- `supplied_native_publication.rs`: `5aae85fca3a10870ce32e641e90fb9f021516db0dd4b4a4ac25b1ed02744889f`.
- `supplied_native.rs`: `ab07bfb856b01d25bd3f4accf5ee66b03545be1c3a12e742c94a84aa18ce678a`.

Ran, writer: exact-depth/finite-composite focused connected workflow passes
(1 passed, 386 filtered, 40.77s); cargo check and formatting pass. This focused
libtest result does not replace final nextest/full-workspace execution.

Independent final driver is ready:
`artifacts/independent-correctness/connected-final-reconstruction.py`
SHA `8ed69e8816dd44942712aa05a15853613cfce14e610b9589aaa7828fe61c8843`.
Compatibility self-check SHA
`1f26fef32dfe6273385b6811d4ddb0445e7740a0d8be3d2bc0d7c5e7466ce132`
passes with original probe01 results unchanged. Strict mode requires numeric
daily filenames, explicit two-day inventory and final manifest; it verifies
actual component/depth/import custody, all published budget operands, controls,
response, cross-day state and full-run closure. Strict final audit is NOT RUN
until rebuilt outputs exist. Source/input/binary custody additionally requires
the parent-owned build/run records.

This clearance is bounded to reader/budget source. CheckpointV5 and atomic
recovery are now in implementation. Required negative/branch vectors, full
qualification and production/fresh-checkout delivery remain open.

Static test-design assistance from material adviser `/root/warm_vapor_advice`
is retained in `artifacts/warm-vapor-test-advice.txt`. It identifies actual
production-component observation and existing fine/localizer paths for the
four open numerical QA vectors. No source edits, execution or acceptance review
were performed by the adviser. Original independent QA must verify the tests.

### Checkpoint implementation and independent findings — 09:26:34 UTC

Ran, writer terminal evidence only: the new stop-prefix test passes (1 test,
387 filtered), writing version5 checkpoint and day1 pair with neither day2 nor
final manifest. The writer did not retain a package raw log for that precursor
test; it is not qualification evidence. Subsequent resume fails at
`MissingDirectUpstream { upstream: "fresh supplied native v3 weather" }`.
Root traced this to selecting the singleton weather array with a lane-index
fallback instead of the installed V4 per-lane batch. Assigned explicit V3/V4
selection, no fallback, preservation of the authenticated public prefix,
pre-index day-count guard, and nonvacuous solver counters. Resume remains open.

Static, original primary `/root/correctness`, runfile SHA
`178614bddbab6e364c0f84b03e18492c65864da1883754262986d5944ed6cd4a`:

- High: stop publishes the visible pair before checkpoint construction and
  bypasses shared staged restart. Later failure can leave a pair without
  recoverable checkpoint custody.
- High: checkpoint create-only result ignores `AlreadyExists`, accepting
  stale/conflicting bytes without exact validation.
- High: concrete closed canonical V5 grammar omitted the source's explicit
  `pending_transfer` field; authority/schema must agree.
- High: saved management and sidecar digests are not requalified on restore.

All are accepted blockers. Both-lane execution and both-lane restore use a
cloned frame; lower-lane failure cannot partly replace the caller's owners.
The publication/custody findings remain separate from that verified staging.
After repeated unapplied/partial patches, root narrowed source tasks to a
passing stopped-prefix step, then a passing resume step, then the shared
transaction/fault corrections. No acceptance is inferred from scaffolding or
happy-path tests. Mid-task steering is batched at bounded writer completions
to avoid repeated incomplete handoffs. The original reviewer owns fix review.

### Shared-transaction reassessment — 09:31:14 UTC

The weather correction reaches day2, but final publication still rejects.
Root static inspection identifies unregistered restart auxiliary files as the
likely final-output snapshot conflict; strict unexpected-file rejection must
remain. The initial resume test also compared the legacy lane-000 directory.
Root's source-stable nextest capture
`artifacts/numerical-validation/v4-resume-publication-failure-01` fails with
SIGABRT stack overflow before publication. Writer corrected the test to use
the existing 32MiB connected-test thread pattern and actual connected-pair
filenames, then reports the remaining final-publication failure in terminal
evidence. No passing resume or atomic-transaction claim exists.

After repeated partial returns and two failed correction cycles without the
required shared-protocol integration, root stopped `/root/recovery_completion`.
Fresh sole writer `/root/transaction_completion` owns only shared V5 staged
stop/restore integration and a passing focused resume workflow, including the
four accepted primary findings. Warm physics and cleared reader/budget scope
are preserved. Original primary remains the independent fix reviewer.
No new source writer overlaps, no owner allowance resets, and no production
merge occurs while these defects remain.

Root corrected the Rev27 concrete V5 grammar to include mandatory
`pending_transfer:[]`, explicitly binding fully consumed same-day transfer at
committed midnight and rejecting missing/nonempty arrays before mutation. This
resolves the previously recorded authority/schema defect; the original pending
custody obligation is unchanged. Sequencing deviation remains explicit: the
prior writer had added the source field without completing its concrete grammar
amendment. The final writer deferred the document correction to root under the
assigned document ownership; root completed it before closure review.

### Shared V5 happy-path proof and residual review — 09:43:23 UTC

Ran: `artifacts/transaction-v5-stop-resume-02` and `-03` pass the focused
nextest stop/resume workflow with source-stable captures (80.719s and81.450s).
Original primary inspected both logs. A03 ran after the canonical pending-array
clarification. Positive counters are nonvacuous: stop executes day0 once,
resume executes only day1 once; connected daily bytes match uninterrupted.
No fresh-process CLI claim yet. Formatting and whitespace checks pass.

Static, original primary, runfile SHA
`41ee37ef0b891c5b73f4287c0ac982ae33613b3e7e29bca401d3a74b92e9ded7`:
verified staging before visibility, exact existing staged bytes, saved
management/sidecar hashes, and canonical empty pending-transfer representation.
Clearance remains BLOCKED on four accepted findings:

- High: markerless recovery after visible-pair linkage is absent.
- High: transaction/marker context is only mutually consistent, not joined
  to fresh source/checkpoint identity.
- High: actual visible prefix is authenticated after live owner replacement.
- Medium: the two-day guard incorrectly rejects ordinary one-day V4 jobs.

The same writer now owns these fixes and focused interruption/stale/context/
one-day vectors. Ordinary final-manifest-only recovery and downstream/pair/final
fault retries remain open. Original primary retains same-reviewer fix ownership.

Read-only `/root/restart_map` extracted typed constructor/receipt test seams in
`artifacts/typed-negative-test-map.txt`; no source edits, execution or acceptance
review. These are the already-required direct typed boundary vectors, not new
physics or additional workflow scope.

### Five-hour boundary reassessment — 09:51:34 UTC

Elapsed 4.9928 active hours; cumulative 78.7950h plus unobserved older
publication time; remaining 3.0072h. No excluded waits; overlaps counted
once. Hard stop remains 12:52 UTC, with no renewed allowance.

Ran: `artifacts/transaction-v5-verification-02` passes three tests, 474 skipped,
83.672s, source-stable: stop/resume, markerless/context-negative and ordinary
one-day behavior. The first batch's one-day stack-overflow failure is retained
in `transaction-v5-verification-01`; the harness now uses the established
32MiB debug test thread. Actual release probe02 build is running on a paused
source cut for CLI/worker, fresh-process restart and strict independent audit.

Static, original primary, runfile SHA
`9fb9beedd47cd1af492aae6d914972d14bb0e005fe4d46f697de033373c1b2a0`:
fresh source context joins, visible prefix before owner replacement, option-only
successor guard and nonvacuous markerless positive counters are verified.
Checkpoint clearance still BLOCKED: missing-marker recovery writes its marker
before semantic opaque-state restoration and fresh source snapshot recheck.
The context-negative test changes only transaction bytes, so it exercises
old envelope mismatch rather than the new fresh-source join. Assign marker
ordering and self-consistent poison/no-marker-mutation tests before acceptance.

Prioritize finishing canonical recovery and required vectors within the next
hour, then frozen qualification, dual-review fixes, production delivery and
fresh-checkout reproduction. Remaining source work includes ordinary final-only
zero-replay recovery, downstream/pair/final fault retry, numerical/typed/reader
coverage and strict lint corrections. Runtime remains non-blocking. The actual
connected physics milestone and protected probes remain demonstrated; no full
package, merge or reproduction claim follows from focused tests.

### Actual connected restart probe02 — 09:53:57 UTC

Ran: source-stable release build in1m31s with no orchestrator test features.
Build record `artifacts/numerical-validation/release-connected-probe-02/build-record.json`
binds base bb88f816e0547616330b2ec268adba570b897d88 and patch SHA
`f154979daedefbaa45fbacac6f4f6fd0bff294e4a2a8d9cfa52841e348ca7f3e`.
Immutable executables retained read-only under
`/workdir/.cache/openwepp/connected-20261220-connected-probe-02/`:
CLI SHA `7401fb7c31d3c6b391de637d326ef5269e2600974a4d487f2a7d1895e8b46897`;
worker SHA `57e892fd7317a80e3a7130da762ac9cb9b1813dc696ec038d7971eaaf0c7e0db`.

| Entry point | Result | Whole-run wall s | User CPU s | System CPU s |
| --- | --- | ---: | ---: | ---: |
| CLI | Both two-lane days, exit0 | 6.133489 | 6.031677 | 0.077110 |
| Supervised worker | Both two-lane days, exit0 | 6.060673 | 5.996147 | 0.046374 |

Run records: `artifacts/connected-cli-02/result.json` and
`artifacts/connected-worker-02/result.json`; input/binary identities unchanged.
These are four completed OFE-days per whole job, not proposal costs.
`artifacts/connected-probe02-comparison.json` confirms both paired files are
byte-identical between entrypoints; all preexisting lane-body fields are also
bit-identical to independently audited probe01. Only the new actual
`inter_ofe_liquid_receipts` field is added to the lane bodies.

Ran: `artifacts/connected-restart-02/comparison.json` proves actual separate
CLI-process stop/resume, exact daily pair bytes, preserved committed prefix,
normalized final-manifest equality and completed-replay rejection without file
mutation. Instrumented tests separately supply no-day0-replay evidence; runtime
and byte equality alone are not that proof.

Strict independent audit of the new public summary stops at day2 whole-hillslope
budget comparison (`artifacts/independent-correctness/connected-final-probe02.log`).
Original reviewer is localizing leaf operands and adjudicating implementation
versus audit-order cause. Preserve the failed log and script identity; no
tolerance change or pass claim. Markerless semantic-validation ordering and
ordinary final-only/fault recovery are still being corrected on later source.
Probe02 therefore remains execution evidence, not package qualification.

### Probe02 independent audit disposition and controls — 09:58:01 UTC

Ran, original independent primary: strict audit v2 PASS. The sole v1 failure
was an auditor operation-order error in day2 final storage: published
11761.642776224951kg (bits0x40c6f8d2467dc868), grouped-soil auditor
11761.642776224953kg (bits0x40c6f8d2467dc869). The new wrapper changes only
public storage accumulation to litter then ordered layers. No production
code/output or tolerance changes. Original script and failed log are retained.

- Diagnosis: `artifacts/independent-correctness/connected-final-probe02-budget-diagnosis.md`, SHA `493b00c52cc86a2522e2172ea8ce3c6e51467b49c61c4602bb13875ff84d5b55`.
- Driver: `artifacts/independent-correctness/connected-final-reconstruction-v2.py`, SHA `ca621a96db606a095634625483c598b55f395318306d30903df27436f5ed0b75`.
- Strict result: `artifacts/independent-correctness/connected-final-probe02-v2.json`, SHA `d2db60f4de67356fe6adca5fca665a731857ac59c48d6d7a3500533f959c8510`.

Both public budgets, actual transfer identities/depth/M/H/imports, controls,
state carry, manifest and whole-run closure verify. Original physical response
and closure results are unchanged. Whole transfer donor is2851.952722868208kg /
1039849230.4703683J; receiver2851.9527228682073kg /1039849230.4703684J, with
canonical bounded area-roundoff differences. Deep loss and hydraulic outlet
remain separate at the values recorded above.

Static plus actual rehash, original independent QA `/root/qa`: immutable build
records/default features and binary hashes match; real CLI/worker/restart records
and pair comparisons are internally consistent. QA verifies the new audit
wrapper changes only storage accumulation order, retaining the v1 failure and
using no production/tolerance change. QA did not rerun executions. This is
probe02 review, not evolving final-source qualification.

Ran, parent: protected dry/snow02 uninterrupted/stop/fresh resume/completed
replay workflow passes (`artifacts/protected-dry-snow-02/comparison.json`).
`artifacts/protected-dry-snow-comparison-02.json` verifies all four daily bytes
against qualified controls. Both wheat02 arms pass with unchanged identities;
`artifacts/protected-wheat-comparison-02.json` verifies all four prior qualified
fresh-checkout daily files exactly. These controls completed after the bounded
QA response; final QA will reconcile them with terminal source/evidence.

### Final-only fault localization — 10:02:39 UTC

Writer added source-only complete-pair ordinary recovery and corrected
markerless semantic-validation ordering. Final-only acceptance is NOT PASSED.
`artifacts/transaction-v5-final-only-01` and `-02` preserve failed provisional
tests. Root inspected the exact hook: `atomic_create_only` applies the old
`set_test_final_manifest_failure` flags to every atomic path. V4 now uses this
helper for paired-day publication too, so the supposed final-manifest fault
fires on the first pair write, leaving no complete pair set. A subsequent
solver retry is not a final-only counterexample under those preconditions.

The writer removed that provisional test after diagnosing its invalid trigger;
root requires restoring the same acceptance intent with an exact target-path
test-only hook. Existing legacy hook behavior remains available, production
paths/tolerances are unchanged, and strict zero-replay/preserved-pairs assertions
remain mandatory after an actual late final-stage/install failure. Downstream
and pair-publication rollback/retry and meaningful markerless poison vectors
remain in the assigned source task. No failed requirement is waived.

### Recovery integration and validation environment — 10:12 UTC

Ran, source writer: the scoped final-manifest hook and ordinary final-only
recovery pass in `artifacts/transaction-v5-final-only-03` (three tests, 475
skipped, 85.211 s; stable source). Primary review then found that an ordinary
retry after stop/resume would reject the six retained restart assets. The
writer now admits only the exact pair set or that set plus the exact six
reauthenticated assets, without decoding owners or dispatching a solver.
`supplied_v4_stopped_resume_late_final_fault_then_ordinary_retry_is_zero_replay`
passes (one test, 478 skipped, 47.371 s), preserving pair bytes and counting zero
retry solver calls. Same-reviewer verification is assigned. Downstream/pair
faults and self-consistent poison vectors remain in progress.

Ran, parent: synced the existing pinned validation lock into the ignored local
venv (`artifacts/validation-python-sync.log`). Import outside Nix failed on
libstdc++; import inside Nix failed on libz. Both failures are retained. Adding
only `/nix/store/483x61iy35irm4wr2b7dwzihljhp6da2-zlib-1.3.2/lib`, already in the
pinned Python closure, makes NumPy 2.5.2, pandas 3.0.5 and PyArrow 22.0.0 imports
pass (`artifacts/validation-python-imports-zlib.log`). The qualification driver
now derives and records this exact closure dependency and fails if ambiguous;
no toolchain, Python package pin or production dependency changed.

Primary reviewer `/root/correctness` found an additional HIGH on source
`aa813cc90d62ad48db09b8c824a2c3be93612b1511ec2bbca2f28b04ae0d622d`:
final-only bundle validation omitted the committed-pair digest and both saved
lane binding/hydraulics/management/sidecar joins to fresh source. The writer has
added these read-only checks; same-reviewer verification is in progress. The
strengthened context/opaque poison test reportedly passed directly (one test,
478 skipped, 76.323 s); captured current-source execution remains outstanding.
This direct result is not substituted for the retained qualification evidence.

Original QA now rehashed all eight protected probe02 wheat/dry/snow daily files
and confirms exact prior-qualified bytes plus recorded dry/snow restart/prefix/
replay behavior. This closes the earlier probe02 evidence-reconciliation gap,
not terminal-source acceptance.

Parent prepared `artifacts/reproduce.py` for both the final candidate and clean
fresh checkout. It invokes the existing create-only drivers for connected CLI,
worker, upper/isolated controls, fresh-process restart, independent v2 audit,
both wheat arms and protected dry/snow workflows; it checks source/binary
identity before and after and exact protected/entrypoint daily bytes. Python
syntax passes; actual execution awaits the source freeze. Qualification driver
shellcheck initially flagged intentional child-shell expansion (SC2016); the
local explanatory annotation fixes that diagnostic without command changes.
The first log is retained; the second shellcheck run passes. Origin/main still
resolves to `bb88f816e0547616330b2ec268adba570b897d88` after fetching at this boundary.

### Captured recovery fault set — 10:18 UTC

Ran: `artifacts/transaction-v5-faults-01` retains four passing tests, 476 skipped,
83.893 s test time, exit 0 and stable source (10:15:36–10:17:12 UTC including
build). It covers coherent context/opaque poisons, both final-only paths, and
pair create failure after real connected candidate computation with no visible
pair followed by a successful retry. A distinct failure after upper completion
at the downstream boundary is still assigned; pair-publication failure does not
substitute for it.

Primary independently clears the final-only wrapper/source joins on runfile
SHA `e07acbf6aa4e972889b34b9395c573f89ff26245d29796de334552e504afed0d`:
committed-pair digest and both lanes' binding/hydraulics/management/sidecar now
join fresh source, without owner restore or solver execution. Primary also
confirms the strengthened poison vectors reach their intended guards. The
captured later test source will be reconciled in final review.

### Transaction handoff and remaining coverage — 10:25 UTC

Ran: `artifacts/transaction-v5-faults-02` passes five tests (476 skipped,
88.130 s, stable source). The stronger downstream test initially failed to
compile because a test edit referenced `pair_dir` in the wrong scope; this is
retained in `transaction-v5-faults-03` (exit 101, stable source), then corrected.
`transaction-v5-faults-04` passes the distinct downstream-after-upper test
(one test, 480 skipped, 95.127 s, stable source). It observes one real upper
completion, the intended fault field, no public pairs/final manifest, successful
retry and exact retry pairs against an uninterrupted run. Full caller-frame
nonmutation currently rests on the private candidate/last assignment source
argument; the test does not directly compare the whole caller frame. This
remaining evidence distinction is explicitly assigned for reconciliation.

Source writer `/root/transaction_completion` has stopped edits. Fresh sole
writer `/root/coverage_completion` owns the remaining four warm-vapor vectors,
direct typed-factory/transfer negatives, pair-reader guards and strict lint,
using the retained advice maps. Root retains integration and delivery; original
correctness reviewer verifies transaction fixes and original QA retains final
evidence/coverage review. No nested agents, concurrent source writers, renewed
budget or changed scientific acceptance. Target source freeze is approximately
10:55 UTC, with the absolute 12:52 UTC ceiling unchanged.

Original QA verifies the new reproduction driver fixes at SHA
`8bfe39c8204c45cd4c156c941fe56f99d2fe1ac9ef50b091132526a5d508d469`:
build record commit/source inventory/stability/default features and both binary
paths/digests are checked before execution; all invoked/imported helper scripts
and relevant input/control roots are frozen before/after. Earlier provenance
gaps are closed statically; actual driver execution remains pending. The new
strict build-record schema does not rewrite historical probe records.

### Numerical coverage and lint checkpoint — 10:35 UTC

Ran: `artifacts/warm-vapor-coverage-01` passes nine focused tests on stable
native-ground SHA `680af053a84e6226dfbb29c1c67cec3e6b10f4b823d537effb12ea2006374614`.
QA cleared actual production Murphy–Koop component coverage but found that
bottom-row, near-zero, actual fine-step and localizer assertions remained
incomplete. These were sent back to the sole writer without changing physics.
`warm-vapor-coverage-02` preserves the failed localizer mass-distinction
assertion. `warm-vapor-coverage-03` then passes 14 warm tests (0.038 s, stable
source); reviewer verification of the precise active-vapor localizer obligation
remains pending, so this passing count is not declared four-gap closure.

Ran: `artifacts/strict-clippy-coverage-04` passes workspace/all-targets Clippy
with warnings denied (19.03 s, stable source). Earlier failures are retained:
`-01` source warnings, `-02` a WB14 test initializer missing new fields, and
`-03` runner warnings. Corrections use checked conversions, borrowing, complete
test fields and local explanatory lint annotations; exact numerical semantics
and tolerances remain unchanged. Remaining typed-input and pair-reader guard
vectors are explicitly still assigned. The writer's intermediate handoff did
not end this work or make the internal source-freeze target an owner stop.

### Guard coverage correction and scheduling — 10:44 UTC

The passing warm set did not close active-vapor localization: the old localizer
fixture used the evaporation deadband. The new explicit humidity-zero variant
passes individually in `artifacts/negative-coverage-02`; that capture remains
FAIL overall because two runner assertions failed. QA confirms active vapor,
in-support localization, a positive liquid-out receipt and immutable caller,
but still requires a changed replay-start mass and direct event-journal
assertion. These precise remaining assertions are assigned; no production
solver or frozen physical-job input is changed.

The first new reader loop cloned a pair already poisoned by an earlier test,
so it exercised the wrong rejection. The writer now snapshots the authentic
pair before poisoning; `negative-coverage-05` passes two tests (42.392 s),
covering the corrected reader loop and active-vapor localizer. Direct typed
factory coverage also cannot be replaced by mutating a decoded DTO and calling
`initial_frame_v4`, because that entry runs header checks first. A bounded
private operand-preparation refactor is assigned to expose the actual typed
factory boundary to the tests while preserving production validation order.
Remaining reader/transfer obligations are not waived by these partial passes.

Principal moved the internal source-freeze target to 11:10 UTC to complete
these concrete findings, retaining about 100 minutes for final validation,
review fixes and delivery. Absolute owner stop remains 12:52 UTC, with no
renewed allowance. Runtime remains non-blocking and functional evidence stays
separate from uncompleted package qualification.

### Six-hour boundary reassessment — 10:51:59 UTC

Elapsed 5.9997 active hours; cumulative 79.8019h plus unobserved older
publication time; remaining 2.0003h. No waits excluded; overlaps count once.
Hard stop remains 12:52 UTC. Runtime remains non-blocking. Source freeze is
still an internal target, not a renewed allowance or reason to stop partial
work. No commits, production push or fresh-checkout reproduction yet.

Original QA closes the four numerical coverage findings at native-ground SHA
`73fdc7e13456c6c00ed14be845b2b45695efe70b0327745df022ce2f0067eddc`:
active localizer now proves journal event, liquid receipt, immutable caller,
varied supports and a changed replay-start mass. It also verifies the actual
post-preparation typed-factory nonfinite seam and stable strict Clippy pass.

Ran: `typed-factory-03` passes the expanded actual factory vectors (one test,
0.233 s, stable source): nonfinite weather, future calendar date, nonfinite
PMET kcb and duplicate typed lane identity. Observed routing is weather_batch
for the first three and typed InvalidLaneTopology for the duplicate. This
routing is recorded rather than replacing the factory with earlier header
rejections. Duplicate provider/tile/area bindings and broader transfer cases
remain subject to final reviewer reconciliation.

Ran: `typed-transfer-01` passes (one test, 15.897 s, stable source). Using the
real connected capability, it materializes once, rejects rematerialization
with exact transfer_capability and preserves the complete lower input. Mint
rejects a NaN receiver area through its actual public seam. A private matcher
extraction and equal-mass wrong-source-edge vector are assigned next; remaining
reader cases follow. The owner budget is not renewed by these bounded
subtasks. Full clean-source validation, final actual runs, two-reviewer terminal
disposition, production delivery and fresh reproduction remain mandatory.

### Source freeze for qualification — 11:06 UTC

Sole writer has stopped edits. Terminal scope reconciles to 12 Rust paths:
Direct frames/publication/executor and crate exports; native-ground warm
support; native public-packet/output fixtures; runner supplied input, public
readback, runfile/recovery and affected legacy test fixtures. Canonical changes
remain SC-NATIVEGROUND-001 Rev54 and SC-NATIVEPARAM-001 Rev27 plus registry.
Navigation/ledger changes are this package, the common effort ledger, active
index and roadmap. New package inputs and raw evidence/scripts are retained.
No dependency, default-activation, erosion, watershed or broader forcing scope
was added. Frozen input hashes still exactly match the initial three arms.

Same original primary reviewer clears the private edge matcher extraction,
component-specific used-edge bookkeeping, exact mass/enthalpy/source joins,
and cfg(test) seams. `typed-transfer-02` passes two tests (15.739 s, stable),
including real capability replay and finite area-ratio overflow without input
mutation; `typed-edge-01` retains the earlier positive/equal-mass wrong-source
predicate proof. `strict-clippy-coverage-06` preserves two test lint failures;
`-07` fixes them and passes (7.38 s, stable).

`reader-three-day-03` passes (60.163 s, stable): genuine engineered third day,
both authentic predecessors, then rejection when only day1 is poisoned.
`-01` retains a test borrow-check failure and `-02` an invalid retagged fixture
schema before correction. `reader-final-02` passes (42.891 s, stable): isolated
actual lane identity, coherent adjacent-depth preimage despite unchanged mass
bits, storage/deep summary poisons, positive upper BottomPercolation-to-TileDrain
classification and finite aggregate overflow. `reader-final-01` remains as its
predecessor diagnostic. `strict-clippy-coverage-08` passes (6.47 s, stable).
Final reviewer reconciliation remains required, including the distinction that
direct typed duplicate lane identity was tested while provider/tile/area
negative tests still enter through the header. No claim is made that all three
were injected independently after preparation.

Run the declared critical commands in `artifacts/qualify.sh` on a clean local
commit: A0, changed-contract strict binding/units, anti-evasion/auth11, formatting,
workspace strict lint/doctests, A3 constitutive, CLI consumers, full workspace
nextest, dependency review, assurance, placeholders and default release build.
Freeze HEAD/index/tracked source throughout. Original reviewers inspect final
source/evidence while the parent executes validation; no fresh reviewer wave.
No production push before disposition. Actual final CLI/worker/restart/audit and
protected controls, followed by fresh-checkout reproduction, remain required.

Read-only pre-qualification storage inventory is retained in
`artifacts/storage-before-qualification`: /workdir has93,330,558,976 available
bytes; current implementation target is18G, /tmp is full. The /tmp du result is
partial (permission-denied service directories, exit1); filesystem free-space
measurement is complete. No deletion or OS policy change is proposed. Retain
all frozen executables/source/evidence and the package Nix pin through delivery.
Use short /workdir scratch for qualification; monitor capacity after building.
Dry-run push succeeded with main unchanged (`artifacts/push-access-dry-run.log`).

The local candidate commit is `67cd905a5636622f40642004e9b1de2ae481614c`.
Staged whitespace diagnostics flagged preserved raw compiler output and patch
context, not authored source. The original raw bytes are retained; the complete
diagnostic and path classification are in `raw-evidence-whitespace-diagnostic.*`.
The authored-source check excluding raw artifacts passes. Qualification now
checks all other source/docs/inputs plus every authored artifact Python/shell
path explicitly, while workspace formatting and strict lint remain unchanged.
This corrects the recording driver's scope without normalizing historical
receipts or waiving a source-format failure. Full qualification has not yet run.


## Full qualification correction, 2026-12-21 11:37 UTC

Ran: `artifacts/qualification-01` at clean commit
`71c059a984f170cec99017981ca4ddf4d62fc1a4` completed all freeze checks without
source/index/HEAD/driver changes. Full workspace correctness ran 3,195 tests in
1,414.609 s: 3,188 passed, seven failed, 42 existing skips. This cut is NOT
qualified. Admission, binding/units, anti-evasion, formatting, strict Clippy,
doctests, auth11, constitutive, CLI consumers, assurance, placeholders, release
build and default-feature checks passed. Cargo deny failed with precisely the
same ten inherited findings; QA independently compared IDs, versions and
categories and confirmed Cargo.lock/Cargo.toml/deny.toml unchanged from base.
This remains FAIL (inherited, unchanged), under the already recorded package
exception; it does not close adoption/release holds.

Static: the original primary reviewer adjudicated the seven failures against
Rev54. The full-day mixed rain/dry active-vapor expectation is superseded and
must become a positive closure/custody regression with unchanged forcing.
Frozen litter/cold soil remains NotApplicable, warm litter/cold soil Rejected.
An obsolete thin warm localizer rejection is superseded by dedicated positive
active-vapor localizer coverage. Snow exhaustion/contact/June melt invoke the
ordinary bare remainder only after snow is proven absent; their old warm-vapor
Unsupported expectations are superseded at that ownership boundary. Case12
exhaustion now reports exact Numerical("fine thermal support exhaustion") and
must retain full rollback. Other snow outcomes must first be captured and then
asserted exactly, with complete closure/custody on success or full rollback on
typed failure. No permissive either/or assertion or forcing alteration is
accepted. The same reviewers will verify these corrections.

At 11:37 UTC, 6.75 of the eight hours are consumed (no excluded waits;
cumulative 80.5522 h plus previously unobserved publication time), leaving
1.25 h. The hard stop remains 12:52 UTC. The sole implementer is correcting
three test files; production physics, inputs and tolerances remain frozen.
A clean full regression rerun, actual final reproduction, production push and
fresh-checkout reproduction remain required.

Storage pressure came from 133 redundant test-executable copies in the
qualification scratch, about 47.15 GB. The exact failed-run executable is
retained outside scratch at
`/workdir/.cache/openwepp/connected-20261220-qualification-01-retained/native-test-binary`,
SHA256 `74e72205a5dafb721a06f1d9a1473b0e3774fdc5d3cd91b52858c0fae72faef4`.
Package ownership and retention are recorded beside it. Only byte-verified
single-link copies are proposed for independently reviewed manifest-bound
release after all run processes exit; source, outputs, fixtures and logs remain
protected. No removal has occurred at this record point.


Ran: the reviewed scratch-copy release completed at 11:44 UTC. Manifest
`artifacts/qualification-copy-release-01/manifest.json` SHA256
`395a9e548e3fa17f56279da550f7afb2b0cd022fac671de57dded5f46c55f60c`
binds all 133 exact paths/stat identities and 4,500 protected entries. QA
independently cleared that manifest. Execution held both host-heavy locks and
the implementation target Cargo lock, checked all process cwd/exe/fd inode
users with read-only privileged inspection before each cohort (no hits/errors),
re-statted and rehashed every copy before individual unlink, and fsynced the
journal and affected directories. No recursive removal or deduplication ran.
All 4,500 protected entries and the retained exact executable passed after
verification. The deletion journal SHA256 is
`7c8cf9c497fa21d54b3d39a033161cb4f8afffae95b6586e16d0b7f8d31a4c33`.
Available bytes rose from 21,684,142,080 at inventory to 68,836,192,256 after
release. All test outputs, source, fixtures, logs and retained binaries remain.
The retained failed-run executable remains package-owned through final
correction-evidence review/disposition; the recorded exact copy is its recovery
route. Focused correction validation may now resume.


### Seven-hour reassessment, 11:52:01 UTC

Elapsed 7.0003 h, excluded waits 0, cumulative 80.8025 h plus unobserved older
publication time; remaining 0.9997 h. Hard stop remains 12:52 UTC. Functional
probe02 evidence is unchanged. Full qualification found seven stale expectation
failures, so production delivery is still NOT QUALIFIED. Captured correction
attempt01 failed test compilation; attempt02 compiled and passed the full-day,
frozen-route and localizer tests but failed two hidden-outcome assertions.
An intervening direct run was not captured and is diagnostic only, not acceptance.
Attempt03 exposed original .1 exhaustion/contact success but stopped at obsolete
rollback assertions. Attempt04's temporary control flow passed but hid success
output; it is diagnostic only. Attempt05 captured all outcomes with success
output and stable source: .1/.06 exhaustion, default contact and practical June
melt succeed; constrained June returns Numerical("nonadvancing support").
Temporary diagnostic control flow is not acceptance and must be removed.

The original writer stopped before applying the final assertion patch. An
existing implementer now has sole source ownership for these three test files;
the original primary reviewer continues independent verification. No production
physics, fixture forcing or tolerance change is authorized by these corrections.
A reverted accidental continuous-rain helper edit did not survive into the
captured accepted fixture; the final diff must verify that helper unchanged.
The remaining hour prioritizes complete final assertions, focused validation,
clean full regression, actual final execution, production merge and a fresh
checkout. No gate is waived and no time allowance is renewed.


### Corrected regression cut, 12:00 UTC

Ran: `qualification-corrections-06` passes all seven corrected tests (six
orchestrator and one June runner), exit0, source stable. The original primary
reviewer cleared the final three-file correction. Original snow exhaustion .1
and .06, default contact and practical June success now retain independent
kg/J closure and custody, cover/cursor/request and committed-state assertions.
Constrained June asserts exact Numerical("nonadvancing support") with rollback;
snow-exhaustion case12 asserts exact Numerical("fine thermal support exhaustion")
with rollback. Direct full-day execution verifies the unchanged two-hour rain
pulse, dry-hour active vapor, reconstructed directional totals and exact frame
commit. The obsolete negative name became a positive commit name. Frozen/cold
support dispatch and the localizer correction preserve their remaining vectors.
No production code, numerical tolerances, forcing fixtures or continuous-rain
helper changed. All temporary diagnostic early exits/prints are removed.

The inherited writer incorrectly stopped at an internal target; a fresh sole
implementer completed the assertions, with the same independent primary reviewer.
QA reconciliation, strict lint and retained focused rollback controls precede
clean source freeze. Next full qualification uses the documented exclusive
16-thread override on this 16-logical-CPU host; membership, inputs and tolerances
are unchanged. This is scheduling, not reduced validation. Compare the full
3,195-test/42-skip inventory. Hard stop remains 12:52 UTC.


Final corrected-cut captures are nested under `qualification-corrections-06`:
`focused7-final` passes7/7 and `strict-workspace-clippy-final` passes strict
workspace/all-target lint, both source-stable. Initial strict lint failed on
new test float/cast comparisons and test length; retained diagnostics show the
correction to exact bit comparisons, checked integer conversion and a scoped
existing-test length rationale. The terminal diff is three test-only Rust paths.
Unchanged late-failure/localizer controls retain first full-run coverage and
will run again in full qualification; no additional focused control run is
claimed. Source writer is stopped. Original primary/QA reviewers reconcile the
terminal lint-only changes while the parent freezes the local commit.


## Qualified candidate and production delivery, 12:30 UTC

Ran: `artifacts/qualification-02` freezes clean f52da890e and passes all source,
HEAD/index/driver/untracked-input identity checks. Full workspace:3,195 passed,
42 existing skips,1,295.872s with the documented16-thread scheduling override.
All26 recorded requirements except dependencies exit0. Dependency checking is
FAIL inherited/unchanged: the ten explicit adoption/release holds remain; no
new waiver or claim of all-dependency PASS is made. Default release features
are `[[]]`; release build1m45s. Same primary and QA reviewers clear the exact
three-file correction and its final focused/lint captures.

`qualification-02/final-build-record.json` binds the complete source-file map,
release evidence and immutable executables at
`/workdir/.cache/openwepp/connected-20261220-final-candidate`:
CLI SHA256 `b4f78bec1f9556f356c2b77232dc5011e060b6078799df3c319be2710bccf2b5`,
worker `d178607b12b443dac8c606090acd8d7f764a466608093d5719eb8cb1122e380f`.
`artifacts/final-reproduction-01/verification.json` passes with unchanged source,
helper, fixture, build-record and binary identities. All10 commands succeed:
connected CLI/worker bytes match, separate-process restart/prefix/final-manifest
comparison passes, completed replay rejects without mutation, independent audit
passes, and protected wheat and dry/snow daily bytes remain unchanged.
CLI wall6.231626585s/user6.134744s/system0.076824s; worker wall6.144641631s/
user6.076885s/system0.045402s. These are execution observations, not a new
performance qualification; the budget remains non-blocking for this package.

Primary independent final audit confirms absolute donor/receiver transfers
2,851.952722868kg and1,039,849,230.470J, lower response+11.053139778 and
+10.527043273kg/m² on days1/2, independent whole-run water residual6.87e-11kg
(bound6.49e-4kg) and heat residual1.11e-4J (bound395.8J). Public component,
hourly source/depth, outlet/deep/plant classification and cross-day owner joins
are verified. This establishes the frozen supplied job, not broad forcing,
empirical calibration, erosion, watershed PASS or native default adoption.

The second reviewed copy release removed only133 redundant executable copies
from `/workdir/owc.5ke1sz`. Manifest SHA256
`df0b36ba19e57673dd68a664f48ceab8bdedac3ca862a1246b510e43707ba771`;
fsynced deletion journal SHA256
`1d637c510e80359f39770af37dd521298b8d53d0fec12bfc2fd6899324f8a329`.
Execution held both heavy locks and the target lock, checked process inode users,
re-statted/rehashed each selected file, and verified all4,500 protected entries
plus the retained exact reference afterward. Available space65,811,881,984bytes.
The exact second-run test executable remains at
`/workdir/.cache/openwepp/connected-20261220-qualification-02-retained/native-test-binary`,
SHA256 `6ec9ef72ff0355de1ce13f033bb27b87b1468994375d9391089f103a05636b70`.
No source/output/fixture/log or pinned binary was removed.

Push the qualified source and these records by fast-forward to origin/main,
then build a separate target in a fresh detached checkout of that remote head.
Fresh reproduction must use its own source-bound build record and repeat the
same functional/protected experiment. Final evidence/publication-only commits
may reuse unchanged executable evidence under testing strategy section10,
with explicit source/input/helper identity comparison and bounded review.


## Terminal closure and fresh-checkout reproduction

Ran: production fast-forward `bb88f816e..e3aad2baf` succeeded. The fresh
checkout `/workdir/openWEPP-connected-fresh-20261220` was created from fetched
origin/main at e3aad2baf with clean tracked state. Its isolated target is
`/workdir/.cache/openwepp/connected-20261220-fresh-reproduction`; the pinned
Nix toolchain and locked Python validation dependencies were used.
`artifacts/fresh-build-01` records release exit0/source-stable=yes,1m55s,
default orchestrator features `[[]]`, and before/after source maps equal to
all9,841 qualified f52 files. The source-bound fresh build record names immutable
binaries under `/workdir/.cache/openwepp/connected-20261220-fresh-binaries`:
CLI SHA256 `96ea0260beb8613a015a3259ed08806dd983f837689742ad16d304460a5b2319`,
worker `827c1251aac547b7605278a6b7874ff378643fcd1738400808aefad21a4ae0aa`.
This is functional reproduction from a separate build, with each binary's own
recorded identity.

`artifacts/fresh-reproduction-01/verification.json` passes all10 workflow
commands with unchanged source/executable/helper/fixture identity. Independent
primary review confirms identical scientific reconstruction, daily and whole-run
closure, component/hour/source/depth custody, lower response, restart and
protected control results. QA independently confirms fresh build provenance,
default features, binary digests and source/input equality.
`artifacts/fresh-versus-qualified.json` verifies20 scientific daily files
byte-for-byte across both connected entrypoints, upper/isolated controls, wheat,
and dry/snow arms; source-file, helper-file and fixture-file maps are identical,
as are the complete whole-run reconstruction and lower-response values.
Connected daily SHA256 values remain
`48654876f8a995c0d00dc293ab953ee375f8a521c24805772a389b25b00cef4c`
and `2e884663dc80da77b221530cac0eade73bb52e999d76d60675b5aef4fc094112`.

**Independent closure:** the original primary correctness reviewer and QA
reviewer both report CLEAR for the delivered source, full qualification, final
candidate execution and fresh-checkout reproduction. They inspected the final
three-test-file correction, independently reconstructed physical operands and
checked custody/identity evidence. The separate mathematical adviser was not
used as independent acceptance reviewer. No fresh verifier wave or substitute
gate authority was introduced. Final publication changes are records/locators
and evidence only; executable evidence is reused under testing strategy section10
with the source/helper/fixture identity proof above. Full regression was run on
f52; no second fresh-workspace full regression is claimed.

**Effort at acceptance checkpoint 2026-12-21T12:37:57Z:**
7.7659 active hours of8;0 excluded waits; overlaps counted once;
cumulative81.5681h plus unobserved older publication time;
0.2341h remains before the unchanged12:52 UTC ceiling. All requested
functional acceptance is complete; final record publication is the remaining
closeout action. No allowance was renewed.

**Retention and remaining boundaries:** original dirty `/workdir/openWEPP`
was preserved. Both delivery and fresh worktrees, exact committed source,
inputs/raw logs/failed attempts and named immutable CLI/worker/test executables
remain durable outside `/tmp`. This package's `connected-hillslope-20261220`
Nix pin was released after successful fresh reproduction. Toolchain identity
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`
remains protected by the existing `native-default-adoption-20261210` pin;
that package's retention boundary is unchanged. Retained binaries/build records
are the exact recovery route; generated Cargo targets may be considered for
later manifest-reviewed cache disposal and are not substitutes for evidence.
No broad cleanup or host policy change occurred. The10 inherited dependency
holds, native default activation, broader forcing/cover/refreeze qualification,
erosion and watershed PASS remain open. This package establishes the frozen
snow-free unequal-area two-OFE/two-day functional job only.
