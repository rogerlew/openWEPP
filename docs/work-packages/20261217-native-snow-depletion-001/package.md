# Carry ordinary snow through depletion and publish the unchanged May day

## Principal decision, 2026-12-17 Pacific

**COMPLETE — bounded unchanged-May delivery qualified.** The owner authorized autonomous
implementation, independent review, correction, validation, scoped commit and push
under eight additional active hours on 2026-12-17 Pacific. The first user-visible target is the unchanged
May 1 supplied job completing all 48 clocks through real Direct and the
ordinary CLI with a conserved, readable daily result. Prove the trajectory
independently. Retain the actual first failure if a further regime is
unsupported. Advancing a clock alone cannot close this package.

### Final bounded disposition

**PASS: unchanged May completes through Direct, the ordinary CLI, V3 publication,
public readback and exact retry, with independent scientific acceptance.**
The final r9 release run costs16.749396 s wall /16.705309 s user CPU for one
completed OFE-day. Runtime is non-blocking in this package. It commits48 clocks
(34 cold,14 phase), ending with0.029421908169882743 kg/m² snow and
−1.465084826560739 J/m² enthalpy. Complete disappearance is not reached;
no new depletion handler was introduced or forced.

The corrected terminal full regression passes3012 tests, zero failures,41
profile skips. Format, strict workspace/all-target Clippy, doctests and all nine
metadata checks pass. Source, HEAD and index were frozen throughout validation.
Both independent reviewers issue PASS with no blocking findings. R9→terminal
source differs only by the reviewed test assertion; production behavior and the
byte-identical independently audited day are unchanged. The earlier full-r1
3011PASS/1FAIL remains historical FAIL, corrected and verified by full-r2.

Qualification is bounded to the authorized response/forcing envelope, including
0<f<=.1. Independent full48 state/event/component/age, transport refinement,
operand reconstruction, actual controls, failures and retries pass. Legacy
Direct remains default. General disappearance/refreeze/exact-end, full-cover,
full-B, ordinary snowy-midnight restart, connected watershed and release/adoption
qualification remain open. Ten inherited dependency advisories remain unwaived
adoption/release holds. This is numerical/workflow acceptance, not empirical
calibration or a general native-default readiness claim.

At 06:13:45 UTC, conservative package charge is5.0794 h of8 h;
cumulative project35.6768 h, remaining2.9206 h. All concurrent work
and waits are charged once from01:09. Qualified implementation/evidence commit
`023a64b1e9bc29d375a819aa16d178fde9575af8` is pushed to `origin/main` and its
remote SHA is verified. The hard ceiling09:09 UTC was respected. This final
publication-record update changes documentation only.

### Review and choice of scope

**Static review of retained runs at c4a8681fd.** The
[previous package](../20261217-native-phase-publication-001/package.md#terminal-executed-result-and-bounded-disposition)
ended on HOLD. Three mixed controls publish V3, including recooling.
The R3 day 2 residuals were −1.82e−14 kg/m² and 9.85e−8 J/m².
The [full run](../20261217-native-phase-publication-001/artifacts/validation-terminal-r11/full-workspace.log)
passed 3,002 with 41 skips. Preserve this working reader and transaction.
The [May CLI](../20261217-native-phase-publication-001/artifacts/may-terminal-r11/cli.log)
exits with NG-E-003 and publishes nothing. The earlier
[debugger observation](../20261217-native-phase-publication-001/package.md#endpoint-localization-and-separate-control-authority-decision)
at ordinal 35 gives (0.045769227138582863 + 0.03456) / 0.027676284124843353
= 2.902457092008103 kg/m² of covered area. These are producer operands.
Independently check them before deciding whether the cause is incorrect
state evolution, a genuine domain exit, or both.

**Checked during planning.** The twelve Rust files match the retained
candidate. The two thermal mass arrays have 33 nodes each spanning 1–3
and 4–11 kg/m². Neither covers the open 3–4 interval. The 1–3 experiment
was qualified for a narrower draining case. Reusing it for ordinary cold
snow without new evidence would violate the current contract. The highest
value work is to resolve that gap and follow the same job through depletion.
No new prescribed success case, general optics campaign or random search
for a binary64 exact-end event.

## Effort and decisions

The [prior ledger](../20261217-native-phase-publication-001/package.md#final-independent-qa-and-publication-ledger)
last reports 6.6168 h in that package and 30.5974 h cumulative at 01:06 UTC.
Preserve any subsequent recorded time. Retire the old interval without
transferring its remaining 1.3832 h. Proposed ceiling on execution is
**eight additional active hours**, including review, fixes and checks.
This is a bounded attempt with uncertain completion, especially for the
independent bare-ground solve. No dollar estimate or automatic renewal.

| Active time | Decision or deliverable |
| --- | --- |
| 0–1 h | Verify candidate, reproduce rejection, trace operands and independently check cover chronology. Assess reference feasibility. |
| 1–3 h | Correct proven lineage defects. If support is genuinely missing, qualify the continuous material response and freeze its authority. |
| 3–6 h | Integrate and run unchanged May early. Complete independent state propagation, event handling and publication checks. |
| 6–8 h | Reserve for regression, review fixes, final readback and disposition. |

Start independent reference work in the first interval. Assign one bounded
writer per surface. Start review when the first complete change is ready.
Apply [delegated authority and time accounting](../../standards/bounded-agent-execution.md).
Log UTC, work, active delta, waits, concurrent assignments, cumulative effort,
remaining hours and evidence here. Count concurrent wall time once. Reassess
after two failed cycles or 60 active minutes. At four active hours without a
new end-to-end result record feasibility, first failing operation and changed
approach. At eight stop implementation and preserve evidence. Dates grant
no extra time. Runtime remains non-blocking.

## Recover the exact source

Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Check nearest
instructions with tools/agents/find-agents before edits. Preserve unrelated work.

```bash
cd /workdir/openWEPP-ecohydrology-reset
git status --short --branch --untracked-files=no
git rev-parse HEAD
old=docs/work-packages/20261217-native-phase-publication-001/artifacts
.venv/bin/python - "$old" <<'PY'
import hashlib, json, pathlib, sys
root = pathlib.Path(sys.argv[1])
def sha(p):
    return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
m = json.loads((root/'recovery/source.json').read_text())
assert sha(root/'recovery/source.patch') == m['patch_sha256'] == 'ac94e18dd7eec25c458c176456a08feb8b3e0b3db36a510b9903d14a114ce9a9'
assert len(m['files_sha256']) == 12
for path, expected in m['files_sha256'].items():
    assert sha(path) == expected, path
may = root/'may-terminal-r11'
for name, expected in json.loads((may/'result.json').read_text())['input_sha256'].items():
    assert sha(may/'run'/name) == expected, name
PY
```

On a match leave the files in place. On a clean checkout with the candidate
absent verify those paths match c3c55c615, then use
`git apply --check "$old/recovery/source.patch"` and apply that patch once.
Repeat verification. Never stack the older eleven-file patch. Reconcile
divergent files manually. On resume use the latest recorded successor hashes.
Retain the seven compile-time fixtures and the
[environment pin](../20261217-native-phase-publication-001/package.md#reproduction-and-source-recovery).
Use the recorded numerical environment for NumPy and SciPy. The bare local
venv lacked libstdc++.so.6 during planning. Verify loaded dependencies.

Record base, candidate diff, intended surfaces, inputs, environment, binary
identity and scientific protocol before measurements. From the same shell
run the following for baseline and each distinct corrected candidate.

```bash
(
  set -eu
  run=$(mktemp -d)
  echo "$run"
  cp "$old/may-terminal-r11/run/"{case.run,full-may-control-v2.json} "$run/"
  tools/dev/develop bash -eu -c '
    tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
    bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
    sha256sum "$bin"
    "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
  ' bash "$run" >"$run/cli.log" 2>&1
)
```

Record exit, log, output inventory and manifests. Preserve the first
failure. Allow required refinement, compatibility, mutation and rollback
runs. Repeat an unchanged run only for a documented evidence defect.

## Engineering decisions and acceptance

1. **Test the denominator and survivor first.** Trace the resolved owner
   in `native_ground/resolved.rs`, its solver, `snow_cover.rs` and the
   hydraulic receiver. Reconstruct each cover begin and completion from
   SC-SNOWCOVER-001 revisions 2–3. Check elapsed fraction versus next
   geometry, endpoint receipt, history cap, process frost/condensation,
   previous drainage and mass/enthalpy exactly once. Keep tile and covered
   units distinct. Exercise unequal fractions and nonzero drainage. Treat
   a replay with producer values only as localization. If a corrected
   trajectory lies inside existing support, omit unnecessary basis work.
2. **Extend only proven missing support.** For a real exit, authorize bounded
   source-backed development of one continuous resolved dry response for
   1 < S/f <= 11 kg/m² with a one-sided limit at 1. Use the existing
   methods and sources in the [resolved](../20261212-native-inputs-snow-composition-001/artifacts/resolved/)
   and [carry](../20261212-native-inputs-snow-composition-001/artifacts/carry/)
   experiments. Generate missing response from underlying transport.
   Independently verify angular, spectral, interpolation and omitted-series
   bounds, passivity, reciprocal exchange, actual forcing and both sides of
   1, 3, 4 and 11. Preserve qualified 4–11 behavior. No extrapolation,
   nearest-node substitution or guard-only fix. Amend SC-NATIVEGROUND-001
   revisions 36–40 and SC-NATIVEPARAM-001 revisions 16–20 as needed before
   production edits. Preserve the frozen V1 digest in the supplied input.
   Bind any additional engine asset separately by version, provenance, hash
   and layout. Reject missing, foreign or corrupt data atomically. Audit
   `resolved/raw_optics.rs`, stage, endpoint, readback and reader guards.
3. **Follow the actual physical transition.** If reached, derive ordinary
   suspension, common-node contact and bare remainder from SC-SNOWENERGY-001,
   SC-LANDSURFACEENERGY-001 and SC-NATIVEGROUND-001 revisions 19, 23–24
   and 40. The June special transaction carries no general permission.
   Amend applicable cover, phase, receiver and publication contracts first.
   Test first arrival, cold and melting approaches, exact threshold, interior
   exhaustion, right-end receipt, recooling, insufficient heat and capacity.
   Never force complete melt. Account for remaining mass, phase, energy and
   elapsed time exactly once. Support the physically justified case needed
   by May. Reject unresolved states without state loss. Preserve the issued
   V1/V2/V3 grammars. Version any necessary incompatible publication change.
4. **Independent result.** Start from supplied inputs, reproduce the ten
   bare clocks including the first endpoint, then independently propagate
   hydraulic state, ground heat, snow and cover through all 48 clocks.
   Extend the [independent audit](../20261217-native-phase-publication-001/artifacts/independent-audit/)
   in a new working copy. No producer state seeds, shared solver, replayed
   totals or diagnostic-as-authority. Carry independent coarse/fine solutions.
   Check event timing to 1e−6 s and existing 1e−9 kg/m² and 1e−6 J/m²
   limits on their specified supports plus every canonical scale predicate.
   Publish the worst discrepancies and actual time, mass and heat budgets.
5. **Workflow.** Require the frozen May input to complete through Direct,
   CLI and public reader with one committed day and no duplicate receipts.
   Independently reconstruct daily water and energy from produced operands.
   Verify R3, two-phase, recooling, late failure, V1 day 2 and both V2 golden
   controls. Inject invalid chronology, wrong area, double-counted contact,
   altered scales, late write and retry. Verify unchanged prior state and
   no orphan. Give reproducible input, command, output paths and readback.

Before each increment freeze the operand table with field, units, support,
sign, area, source, receiver and diagnostic role. Require alias-separating
and two-sided magnitude tests. Confirm or amend canonical authority, write
derived tests, capture pre-edit failures, then implement. Apply the
[solver standard](../../standards/numerical-solver-architecture.md) and
ADR-0042. Preserve C3 exclusions and typed rejection. No fallback chains,
snapping, clipping, input tuning, date selectors or tolerance changes.
No new empirical claims, dependency migration, watershed or default switch.

## Validation and handoff

Treat changes as critical. Use the [check commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
on the actual source. Require A0/A1/A3, binding, unit, schema, fixture and
anti-evasion checks, auth11, focused affected crates, fmt, strict workspace
Clippy, doctests and immediate full workspace correctness. Run applicable
cargo-deny checks. Keep HEAD, index and source frozen throughout each full
run. Fix touched lint without suppressions. Report inherited 46 lint findings,
ten dependency failures and the unresolved exact-end case separately.
Preserve all three adoption holds until verified resolved. No repeat of
the failed exact-end search. Include exact-end negative and boundary tests.

Assign independent Rust/science and QA reviewers. Require review of the
authority, numerical evidence, independent reconstruction, real workflow
and terminal diff including recovered code. Return findings to their
reviewers for fix verification. Record authors, reviewers, commands,
identities, results and dispositions here. No PASS with missing required
evidence. Distinguish a supported response, completed workflow and scientific
acceptance. Preserve unqualified source as a verified recoverable patch
with fixtures and environment. Commit and push scoped evidence and only
qualified production changes. Leave legacy default intact.

**No execution action remains in this package.** Further model recovery must
address the remaining physical and multi-day boundaries without treating this
bounded May result as default or release qualification.
Update the [roadmap](../../ROADMAP.md#functional-model-recovery) from the
first verified remaining boundary and remaining effort.


## Execution ledger and current decision

### Commission and source custody — 2026-12-18 01:09 UTC

Intent: implementation plus independent numerical validation; no empirical
calibration claim. Critical impact retains the complete validation protocol above.
Base HEAD is `a38384255d825295a3778b6e24a69c7f882cd520` on existing `main`.
The twelve inherited modified Rust files remain in place pending hash verification;
unrelated untracked historical evidence is excluded from this work and publication.
No branch changes. The owner explicitly authorized scoped commit and push of
qualified work; unqualified production remains recoverable evidence only.

Charge all elapsed wall time from 01:09 UTC conservatively, including parallel
assignments and waits, unless a later ledger expressly excludes a pure wait.
Hard conservative ceiling is 09:09 UTC. Starting project carry is 30.5974 h;
no later active charge is recorded in the prior package. Its unused allowance
is retired. Runtime is non-blocking under the recorded native recovery direction;
no performance campaign is selected.

Assignments: `/root/implementation` owns the baseline reproduction, production
Rust/tests and necessary contract-first authority amendments. `/root/reference`
owns only new independent-audit artifacts, starting from supplied inputs and
assessing bare-clock/cover reconstruction immediately. Both use the prescribed
implementer role, with no nested delegation. Root owns this record, integration,
validation coordination, final reviews and publication. They are authors, not
acceptance reviewers. Independent correctness and QA reviewers will be assigned
when a complete change is available.

Initial write envelope is the retained twelve Rust files and their directly
required tests, the affected native ground/parameter, snow cover/energy, receiver
and publication authority, and this package's evidence. Any expansion will follow
the same authority and instruction-discovery requirements. The first decision
remains cover chronology versus a genuine response-support exit; required
baseline, corrected May runs, coarse/fine reference and named compatibility and
negative controls are prospectively authorized. Acceptance and tolerances above
are unchanged. Do not edit source during a frozen full regression.

| UTC | Active delta | Package / project total | Remaining | Evidence / decision |
| --- | ---: | ---: | ---: | --- |
| 01:09 | 0 h | 0 / 30.5974 h | 8 h | Start; recover source and independently check chronology before extending support. |

### Baseline reproduced — 01:14 UTC

**Ran:** implementation author verified all twelve retained source hashes and
both frozen May input hashes at the recorded HEAD. The ordinary release CLI
reproduces `NG-E-003 generic endpoint snow support`, exit 1, no output files.
[Baseline command/build/CLI log](artifacts/may-baseline-r1/cli.log) identifies
binary `79ad6bd0fd84c0c1f6511810f9a06d507e5544f1be389f0fdc8c36358b6948a9`,
identical to the prior terminal candidate. This is a real workflow rejection,
not a build failure. Required full regression awaits a corrected frozen source.

**Static:** root inspected the ordinary owner's carried fraction, endpoint mix
and cover completion against SC-SNOWCOVER-001 revisions 2–3 and
SC-NATIVEGROUND-001 revisions 36–40. The endpoint mix divides survivor plus
receipt by the proposal fraction, while elapsed exchange uses carried fraction.
The retained ordinal-35 operand replay remains localization only until independent
state propagation verifies it. No guard relaxation or production edit yet.

Independent author derives from input alone: clocks 0–8 have no snow; clock 9
is bare during exchange and receives 0.0036 kg/m² and −17.540609330314524 J/m²
at its right endpoint. Source cover gives fraction 0.0003599999844480008 and
history 720279.3009522165 kg/m². The large history is source bookkeeping, not
snow storage. The independent ground solve is still being developed; the prior
producer-seeded first occupied state is not acceptance evidence. The raw
constitutive asset is available at the input-bound engine asset path and may be
used as constitutive data after digest verification.

Environment `8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`
is retained by package pin `native-snow-depletion-20261217`; principal owns
retention until source and numerical evidence are independently reproduced or
superseded. Existing pins remain intact. Validation batches are recorded in
[validate_candidate.py](artifacts/validate_candidate.py); invocation freezes
source/HEAD/index and records commands, exits and source drift. Scientific
input/refinement evidence is separately owned by the reference assignment.

| UTC | Active delta | Package / project total | Remaining | Evidence / decision |
| --- | ---: | ---: | ---: | --- |
| 01:14 | 0.0833 h | 0.0833 / 30.6807 h | 7.9167 h | Baseline reproduced; independent input chronology underway; both authors active, waits charged. |

### Prospective material-support increment — 01:17 UTC

Principal authorizes bounded generation/qualification of the missing continuous
response in parallel with independent trajectory propagation. This decision is
based on the authentic rejection plus the explicit revision-36 cold-domain gap;
it is not a claim that the producer trajectory is independently accepted. Stop
and correct lineage first if reference evidence reveals an evolution defect.
Generate underlying transport response, qualify interpolation rather than bridge
unqualified old nodes, preserve the V1 input digest and qualified 4–11 behavior,
and bind any additional asset separately. No endpoint guard-only change.

| Production regime | Canonical path | Current boundary / change |
| --- | --- | --- |
| Bare | existing `consume_staged` | unchanged ground solve |
| Resolved cold, Hs<0 | `generic_cold_clock`, RK4 step doubling | current covered mass 4–11; extend only after response qualification and authority amendment |
| Warming to Hs=0 / carried Hs=0 | existing Warming coordinate + isothermal drain | unchanged NG40 equations and event authority until a proven transition needs extension |
| Right-endpoint deposit | material join, not another solver | admit survivor+point receipt using post-endpoint geometry; no double credit |

No superseded solver is introduced or retained by this response extension.
CLI → supplied-native → Direct → generic resolved clock → ground/hydraulic
transaction → native daily sink/public reader remains the real consumer path.
Existing tolerances, RK budgets, CFL, rejection limits and typed failures remain.

| Operand | Units/support/area | Sign and authority | Receiver / role |
| --- | --- | --- | --- |
| Survivor I,Hs | kg/m², J/m²; accepted interval end, tile | material owner NG36/40 | endpoint mix; authoritative store |
| P,Hp | kg/m², J/m²; right-endpoint point, tile | nonnegative mass/signed caloric input, NP20 receipt | material exactly once; authoritative external input |
| carried f | dimensionless; elapsed clock, covered/tile ratio | SC-SNOWCOVER carried state | rate area weighting only |
| proposed f | dimensionless; post-endpoint geometry | SC-SNOWCOVER begin map | final material S/f admission; not elapsed weighting |
| D_current | kg/m²; accepted clock, tile | gross snow drainage NG40 | litter once; next cover D_prev only |
| frost/condensation | kg/m²; accepted resolved process, tile | gross directional receipts NG40 | physical owner and cover history once, no extra f |
| A | kg/m² source history, not storage | SC-SNOWCOVER capped inverse/addition map | cover only; excluded from mass balance |

The independently unverified localization values remain I=0.045769227138582863,
P=0.03456, proposed f=0.027676284124843353, final S/f=2.902457092008103.
Alias-separating tests must distinguish carried and proposed fractions and include
nonzero prior/current drainage. The reference author must start from input and
compare these values only after propagation. Frozen scientific predicates are
those in acceptance items 1–5, not values selected to match this localization.

### Independent prefix and transport feasibility — 01:20 UTC

The reference author now carries separate 10-s/3-s DOP853 bare trajectories
from supplied initial state through clock 9, with no producer state seed.
Reported maximum carried refinement discrepancy is 1.601874828338623e−7 J/m²;
column-energy residual is 9.487848728895187e−8 J/m². These are **diagnostic**
results pending rerun in the recorded numerical environment, complete hydraulic
zero-flow proof, raw-result retention and independent review. Root caught and
requested correction of initial shared-fine-start refinement and dry-litter
zero-vapor assumptions before qualification. Occupied propagation continues.

**Ran:** [transport timing/dependency evidence](artifacts/transport-feasibility-r1/sample.log)
uses exact NumPy 2.2.6 / SciPy 1.15.3 / miepython 3.0.2 / mpmath 1.3.0 in
`/workdir/.cache/openwepp/reference-python/native-snow-depletion-20261217-py312`.
Eight representative wavelengths took 5.189797 s serial. Linear serial estimate
is 2,812.87 s; eight-worker ideal floor is 351.61 s, not a measured full-generation
cost. Principal selects one bounded eight-worker generation of the missing 1–4
response, retaining original 4–11 asset and exact boundary join qualification.
The estimated practical generation cost is 7–10 min; interpolation, spectral,
angular, omitted-series and independent verification remain separate work.
[Pre-edit protocol](artifacts/implementation-preedit-plan.md) is a frozen prospective
artifact, not a second maintained status record or authority substitute.

### Reference edit-loop correction — 01:24 UTC

The exact-environment bare rerun retains the reported refinement/closure values
in [raw results](artifacts/independent-audit/bare-prefix-20261217-exact-env.json).
An initial occupied-night driver reached clock 23, but root inspection found
unqualified reference bookkeeping: it passed cumulative frost rather than the
clock increment to history, shared cover between refinement arms, seeded both
arms from the fine bare endpoint, and used a mixed-unit maximum. Those night
numbers are **not accepted trajectory evidence**. The reference author must fix
these before comparison, preserve each arm's own cover/state, enforce separate
mass/energy predicates and retain executed outputs. Daylight assembly must use
input SW allocation and site/epoch geometry, never producer-published radiation
custody. This is an audit-adapter implementation task, not missing physics or a
reason to stop. Root has returned the bounded correction/execution assignment.

### Feasibility correction and reference reassignment — 01:26 UTC

The first eight-wavelength sample underpredicted transport generation cost.
At 4.1 min, the ordered capture had reached row 300/4336; naive wall projection
is now 50–60 min. This is a projection, not completed cost. Workers remain active;
principal continues the one authorized capture within the unchanged eight-hour
ceiling and will inspect the next interval rate (early high-degree wavelengths
may dominate). The original 7–10 min estimate is not met. Preparation of
qualification and contract-derived checks proceeds concurrently; production
admission awaits qualified data.

The first reference author `/root/reference` stopped before completing the
occupied/daylight adapter correction. `/root/reference_recovery` was assigned
the named numerical-reference blocker using the science-adviser role; its
higher-priority role is read-only, so it is providing a precise correction
packet, not writing source or serving as an acceptance reviewer. Root will
assign the packet to a fresh implementer. No concurrent audit writers exist.
The existing phase reference already supplies the physical integration/cover
completion; the missing input-only radiation adapter is an engineering task,
not a scientific impossibility or authorization gap.

Adviser `/root/reference_recovery` returned **Static only**, no numerical run
or acceptance review. Root adopted its bounded correction packet: use prior
`Carry`/`cold_or_phase_factory`/`phase_cover_complete`, independently construct
NOAA/SW custody from input rather than read produced radiation, preserve separate
bare endpoints and cover trajectories, and distinguish absolute snow mass from
phase delta-mass coordinates and wet-cold from phase schemas. The adviser found
an additional copied-reference defect: `_cold_receiver_closure` omits litter SW
coordinate 34, requiring correction of the copied adapter before daylight
acceptance. It also identified all low-mass solar guards and explicit NG40
exhaustion rejection, neither waived by a low thermal asset.

The hydraulic proof must reconstruct NG13 anchored scratch/FC using physical
liquid and residual storage, not equate total physical water with legacy theta.
Conditional no-flow follows PERC INV-001 and SUBHYD INV-017 only while no ingress,
no floor drainage, zero ice, pore slack and zero root withdrawal are independently
verified each support. `/root/reference_impl` now owns the sole audit write
surface and this executed adapter deliverable. Prior `/root/reference` and the
read-only adviser are not writing. Both advisory/reference authors remain
ineligible as independent acceptance reviewers of this work.

### First execution checkpoint — 01:30 UTC

| UTC | Active delta since 01:14 | Package / project total | Remaining | Evidence / decision |
| --- | ---: | ---: | ---: | --- |
| 01:30 | 0.2667 h | 0.3500 / 30.9474 h | 7.6500 h | Baseline reproduced; input-only bare reference diagnostic retained; corrected occupied adapter assigned; low-response generation running. All waits/concurrent work charged once. |

Capture reached 1,500/4,336 rows at 8.9 min, revising its linear wall projection
to about 26 min. The early expensive spectral front explains improving rate;
completion/qualification is still pending. No production/authority changes yet.
The unchanged-May endpoint rejection remains the first verified workflow boundary.
The roadmap now records the owner's explicit ceiling authorization; no functional
milestone or adoption hold has been changed.

### Material data generated; reference adapter reassessed — 01:36 UTC

**Ran:** [full transport capture](artifacts/transport-low-v2/capture.log)
completed 4,336×2×33×4 finite/passive entries in 586.52 s wall, 4,676.70 s
user CPU and 13.42 s system CPU (eight workers). Output
`thermal-low-v2.npz` SHA256
`80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb`.
Intermediate linear projections were pessimistic; actual generation fell
within the original rough 7–10 min range. This is generated material evidence,
not numerical qualification or whole-run runtime evidence. The independently
required order-8 spectral refinement is now running.

Reference attempts remain unqualified: r1 endpoint-corrector nonconvergence
lacked clock localization and still used the defective litter-SW closure;
r2 rejects at clock 10 on adapter cardinality, with zero accepted occupied
prefix; r3 exposes a missing input-derived radiation identity. Root found and
returned the longitude radians/degrees error and shared fine-bare seed before
acceptance. These are reference defects, not physical boundaries. After the
two-failed-cycle checkpoint, principal chooses one exact adapter correction
and a single-clock-10 execution before the full suffix; another mechanical
failure returns traceback/source for direct join diagnosis. No tolerance or
acceptance relaxation. Frozen failure artifacts remain separate from later runs.

### Independent reference candidate: support exit and accuracy — 01:44 UTC

**Ran:** `/root/reference_impl`'s corrected input-only r5 executes clocks 10–35
for both independently seeded/carrying 10-s and 3-s arms; each first rejects
clock 36 at the existing thermal material/cover domain. The
[raw result](artifacts/independent-audit/may-independent-reference-r5.json)
retains each accepted prefix. Fine clock-36 prestate is mass
0.08032922465195183 kg/m², cover 0.027676283793260148, enthalpy
−139.651009103701 J/m², giving covered mass 2.9024570369347766 kg/m².
This confirms missing lower response support independently of producer seeds.
It does **not** qualify the producer trajectory: retained producer endpoint-35
mass 0.08032922713858286 differs by approximately 2.48663103e−9 kg/m²,
above the frozen 1e−9 limit. Cover differs by approximately 3.31583205e−10.
Per-support mass/heat/history/scale and event-time comparisons remain pending;
principal returned that acceptance work to the reference author. A required
bounded method refinement or lineage correction must preserve existing tolerance
and contract-first sequencing. No 48-clock or scientific agreement claim.

**Ran, author-side only:** [thermal response qualification](artifacts/transport-low-v2/qualification.json)
reports finite/passive primitive range 2.0759843600705887e−29 to
0.999369002019102; the raw join at 4 is exactly identical. Thermal-envelope
angular difference is 3.2784393830905925e−10 and direct/face difference
4.3981099259830583e−13. Spectral order16/order8 projected maxima are
5.398714808535487e−10 at 265 K and 4.584636670301734e−9 at 320 K.
Actual low-mass solar, interpolation/series and independent acceptance remain
required. No production guard extension is qualified by these numbers alone.

**Ran, 01:46 UTC:** current [cargo-deny check](artifacts/security/result.json)
returns exit 1 with the same ten advisory/unmaintained/yanked findings as the
prior package; bans/licenses/sources pass. Dependency manifests, lockfile and
policy hashes remained unchanged. This failure is preserved without waiver;
no dependency migration is authorized here. The quality batch will reuse this
exact dependency-input result unless those inputs change, rather than repeat
an unchanged security run. Production/default adoption remains unqualified.

### r7 candidate and first independent review — 01:50 UTC

**Ran:** corrected reference r7
[agreement/closure evidence](artifacts/independent-audit/may-independent-reference-r7-agreement.json)
retains source/dependency/input hashes, separate-arm states, per-clock prefix and
phase vectors, event times, gross operands, closures/scales and endpoint receipts.
No own-arm frozen-tolerance breach is reported through clocks 10–35. Clock-35
history-arm difference is 5.09e−11 kg/m², phase mass-coordinate maximum
6.94e−17 kg/m², energy-coordinate maximum 8.20e−8 J/m² and event-time difference
0 s. These author results are pending independent review. The more precise
retained GDB producer operand gives post-endpoint mass 0.0803292271191412,
versus independent 0.08032922465195183; discrepancy approximately −2.46719e−9
kg/m² remains above tolerance. `SUPPORT_GAP_CONFIRMED` and
`numerical_agreement=NOT_QUALIFIED` remain separate conclusions.

Audit source is frozen while independent `/root/correctness` inspects this
first complete portion plus primitive thermal qualification. It is the primary
science/correctness reviewer, distinct from every author/adviser; later terminal
Rust/authority/workflow changes and accepted fixes will return to this same
reviewer. `/root/reference_impl` is idle pending its next continuation.
The production author continues low-solar qualification and contract-first
integration. Complementary QA review will be assigned at the integrated boundary.

| UTC | Active delta since 01:30 | Package / project total | Remaining | Evidence / decision |
| --- | ---: | ---: | ---: | --- |
| 01:50 | 0.3333 h | 0.6833 / 31.2807 h | 7.3167 h | Independent supportgap established; produceraccuracy unresolved; thermaldata generated; first correctnessreview active; all waits/concurrent wall charged once. |


### Withdrawn review finding: r7 solar geometry — 01:52 UTC

**Static, `/root/correctness`:** `may_independent_reference.py` converts longitude
to radians at line 41, then applies the degree-valued NOAA expression at line 51.
The supplied longitude is 243.241106655 degrees. Root's earlier correction request
was not actually implemented. **The r7 daylight trajectory, independent support-gap
confirmation, and producer/reference mass-discrepancy claims above are invalidated.**
Their raw numbers and the rejected source remain retained at
[r7 source snapshot](artifacts/independent-audit/r7-source/snapshot.json), but may
not support scientific decisions or production step-cap changes. Bare-prefix
evidence is unaffected by this solar defect; its other acceptance obligations
remain pending. Authentic producer rejection and explicit contract support gap
remain valid localization, not an independently qualified trajectory.

Principal accepts the blocker without waiver and instructs the same reference
author to preserve latitude radians, use admitted longitude degrees, rerun both
independently carried arms, regenerate source/dependency identities and return
results to `/root/correctness` for fix verification. Production author is notified
not to change the canonical numerical cap based on invalid r7 discrepancies.
This is a material review catch, not a physical impossibility or tolerance issue.


**Finding withdrawn after primary-source verification, 01:53 UTC.** Root checked
both current and frozen r7 driver SHA
`700d4ea6025f4e42fbfff6ce7987afabd1c81b4929b2e77bcef01c0e1d250263`, matching
r7's executed manifest. Line 41 converts only latitude; longitude is already
`float(site["longitude_deg"])`, in degrees. Root made no correction or rerun.
Reviewer `/root/correctness` explicitly retracts the longitude finding in full:
“I misparsed line 41; only latitude is converted, longitude remains degrees.”
The preceding invalidation based solely on that erroneous finding is withdrawn.
The r7 support-exit and accuracy numbers are restored as author-side reference
candidate evidence, still pending the rest of independent review. The producer
mass discrepancy remains unresolved, not waived. The root's premature acceptance
of the finding is recorded here rather than rewriting the evidence history.

The separate low-solar finding remains valid: `capture_low_solar.py` uses fixed
mu 0.503230284455169 and fraction 0.04. It does not yet qualify actual May
geometry/forcing or the whole production domain. The same production author
must bind actual input-derived angles/fractions and demonstrate interpolation,
cover scaling and domain support before using the asset in ordinary execution.
Also revise prospective rev41's claim that producer-localized operands exclude
all chronology/denominator defects; localization alone cannot establish that.

### Accepted r7 evidence gaps — 01:55 UTC

**Static, `/root/correctness`:** root accepts that the earlier r7 description
overstates per-clock conservation evidence. ColdComplete rows 10–33 retain
`final_cold` and pre/endpoint state but no explicit cold closure/scales/gross
record or post-cover. Phase rows 34–35 contain closure/integrals but aggregate
scales do not establish all 14 receiver predicates. Arm comparison omits cover
fraction and outcome-kind mismatch. Thus r7 is support-exit localization and
NOT_QUALIFIED evidence, not acceptance-item-4 completion. The author must retain
every clock's directional operands, per-owner residuals with uncancelled scales,
post-cover/history/drainage, outcome-kind and cover comparisons, and worst values.

The same reviewer identifies missing executable assertions for zero root
withdrawal and disabled/zero-capacity floor drainage in the conditional no-flow
proof. Supplied input currently satisfies those facts, so this is an evidence
coverage gap rather than an established flux defect. They must be checked and
retained at their applicable supports. These accepted findings do not change
physics or tolerances; they prevent unsupported qualification claims.

### One-hour principal reassessment — 02:09 UTC

The unchanged May has not completed a day. This is not a functional milestone.
The first integrated low-basis trial
[May candidate r1](artifacts/may-candidate-r1/cli.log) still rejects at the endpoint;
[r2](artifacts/may-candidate-r2/cli.log), binary
`e01381886f8cc6be037c8874238cc4c71a4c5d6456e8e4de74634b2bf23c082f`,
advances past that guard and rejects at V2 preparation. A focused test localizes
its wrapped error to `thermal boundary omitted coefficient`. The 1e−12
criterion is unchanged. Principal continues with a fully retained/qualified
low-series representation, appropriate refinement and reciprocal checks, then
another unchanged May execution. Both first failures remain retained; no partial
output or successful-day claim.

A second structural correction is required before declaring continuous support:
4 kg/m² is an interpolation boundary, not a physical regime transition. The
prospective revision-41 clock-start-only basis choice could reject an otherwise
valid within-clock crossing. Principal directs a single actual-forcing prepared
response spanning both qualified intervals, selecting the constitutive piece
from current stage mass, with exactly 4 using V1. Preserve high-range results,
no extrapolation, no failure-driven fallback, no solver restart and two-sided
crossing tests. Canonical authority precedes that code change.

Same-reviewer verification has accepted the repaired cold reference records and
actual-May shortwave data/custody/series checks. It retains open phase-prefix and
full-clock closure, cause-safe failure classification, producer agreement,
thermal interpolation/reciprocity and final workflow obligations. The original
reference author is correcting the phase records and classification now.

| UTC | Active delta since 01:50 | Package / project total | Remaining | Evidence / decision |
| --- | ---: | ---: | ---: | --- |
| 02:09 | 0.3167 h | 1.0000 / 31.5974 h | 7.0000 h | Continue bounded coefficient/composite-response correction; first real May nextboundary, no tolerancechanges. All waits and concurrentwall charged once. |

Forecast from this evidence: the first corrected May attempt is expected in
approximately 20–30 min according to the implementer; full depletion/publication
and producer-reference accuracy remain uncertain. Four-hour no-milestone
reassessment remains due at 05:09 UTC; implementation ceiling remains 09:09 UTC.

### Same-reviewer corrections through r10 — 02:12 UTC

`/root/correctness` independently reconstructs and accepts the actual-May solar
sweep's custody, 15 cosines, passive recipients, affine cover scaling and every
mu/cover/band series bounds: degree-21+ sum 3.351895358547237e−13; 33/17-node
dense refinement 4.062192249243424e−11. This resolves the fixed-angle finding
for the frozen May forcing, not generic production-domain qualification.

For [r9](artifacts/independent-audit/may-independent-reference-r9-review-fix.json),
the same reviewer verifies cold-clock closure/scales, exact post-to-next-pre
continuity, outcome/post-state comparisons and explicit hydraulic predicates.
For [r10](artifacts/independent-audit/may-independent-reference-r10-phase-folds.json),
it verifies phase prefix/remainder residual composition, zero prefix for clock
35, cause-safe support classification and exact arithmetic of clock/hour/prefix
folds. Fine energy maxima are 7.224298315122724e−8 J/m² per clock,
9.74441718426533e−8 per hour and 2.9752209229627624e−7 over the running prefix;
per-clock mass maximum is 5.095750210681871e−17 kg/m².

These do not close the reference: the full-clock records are still constructed
before the endpoint receipt, omitting P/H and post-receipt state from canonical
uncancelled scales. In addition, phase full-clock tolerance fields incorrectly
sum prefix/remainder limits. Root accepts both blocking findings; existing small
residuals do not excuse wrong support/scales. The same author is recomputing each
full-clock residual/scale from canonical initial/final state plus all directional
operands including P/H, retaining 1e−9 kg/m² and 1e−6 J/m² (never doubled), then
folding hours/prefixes. All previous unqualified versions remain retained; no
producer discrepancy or whole-day requirement is waived.

### Same-reviewer r13 verification and composite correction — 02:26 UTC

**Ran, `/root/correctness`:** the same independent reviewer accepts the bounded
r13 full-clock endpoint/scaling fixes. Frozen reference output
[may-independent-reference-r13-full-clock-fix.json](artifacts/independent-audit/may-independent-reference-r13-full-clock-fix.json)
SHA-256 `f63cdbd1fd897e1ebe8e5523e4e5903ef6dd5de310eebcbe901c3c992b244d31`
retains 26 occupied clocks per independently seeded arm through clock 35.
Reviewer reconstructed every residual, canonical uncancelled scale and exact
hour/prefix fold. Full-clock limits remain 1e−9 kg/m² and 1e−6 J/m², with
endpoint precipitation/enthalpy credited once and no summed subclock tolerances.
Source snapshot is retained in `artifacts/independent-audit/r13-source/`.
This closes those evidence defects only: the approximately 2.47e−9 kg/m²
producer-reference mass disagreement and complete 48-clock acceptance remain
open. Reference continuation now targets the independently captured low response
and the next actual physical boundary, without producer-seeded state.

Production r5 still failed at cold-clock custody. Principal static inspection
localized a remaining composite-support delegation defect in
`ColdThermalPrepared::supports`: a standalone low child recursively required a
nonexistent low child. The author corrected thermal and solar support dispatch,
removed the obsolete private basis argument, and reports a passing direct test
at 1+, 2.902, 3±, 4± and 11 plus both directions across 4 using one prepared
response. Remaining focused tests and a newly frozen/rebuilt r6 May run follow;
no whole-day result is claimed. Bare-prefix producer/reference localization is
next if numerical agreement remains unresolved; no speculative tolerance or
step-cap change is authorized by this observation.

### Low-response admission and sixth May result — 02:29 UTC

**Ran:** [metadata-low-r1](artifacts/metadata-low-r1/results.json) passes diff
whitespace, source anti-evasion and strict binding exposure/unit checks for
NATIVEGROUND, NATIVEPARAM and SNOWCOVER. Admission fails specifically because
`assets/cold_raw_basis_v2.bin` lacks a current contract binding. Source, HEAD and
index remained unchanged throughout this check. The sole production author owns
the explicit asset-binding correction; this result does not qualify runtime.

**Ran:** [May r6](artifacts/may-candidate-r6/cli.log) again exits 1 with
`NG-E-001 generic cold clock custody`; its retained source/binary and input
identities match before/after execution. The focused join test was insufficient
to reach the actual failure. Principal suspends further whole-May attempts until
a focused actual-input harness identifies and reproduces the underlying error.
This is a change in diagnostic approach after repeated failed cycles, not a
functional milestone or an extension of the eight-hour allowance.

### Frozen r6 preservation controls — 02:32 UTC

**Ran, principal:** the exact retained r6 executable
`a93d71fb4abe11c34bd9446cfd5243f164a5b0adddbbcb25e4e741398721e3f2`
passes all expected exits in the
[functional matrix](artifacts/functional-low-r6/results.json): R3, two-phase and
recooling publish both days; late failure exits 1 and retains day 1 only.
The [compatibility matrix](artifacts/compatibility-low-r6/results.json) reproduces
V1 day 2, dark V2 day 1 and daylight V2 day 1 byte-for-byte against their frozen
golden hashes. Input hashes, commands and output hashes are retained. These
executed preservation controls bound regression risk; they do not establish
May completion, public-reader acceptance of new transitions, independent
whole-day closure or the remaining required full correctness regression.

### Actual cover-domain boundary and principal continuation — 02:36 UTC

**Ran, diagnostic only:** instrumented source identifies optical preparation's
underlying rejection as `Domain("cover fraction")`, with carried
`f=0.041538162382912414`; see
[diagnostic log](artifacts/may-diagnostic-r1/cli.log). This exceeds the inherited
0.04 constructor bound and the hard-coded 0.04 thermal qualification envelope.
Thus r6's generic error did not establish another low-mass support failure.
The precise clock ordinal remains to be retained. Temporary prints are not
qualified production changes and will be removed; diagnostic results are not
independent trajectory evidence.

Principal authorizes bounded cover-support continuation within the unchanged-May
objective. The author must derive the domain from source-backed tile mixing,
canonical cover history and independent actual-input propagation, amend NG/NP
before implementation, and qualify angular, spectral, interpolation, omitted
series, reciprocity/passivity and actual forcing over that domain. Do not merely
raise a guard or leave the envelope at 0.04. Choose a justified supported domain
rather than successive arbitrary fractions; the physical interval 0<f<=1 is
only admissible if its unchanged mixing and numerical bounds are established.
No input tuning, tolerance relaxation or general optics campaign. Independent
whole-day acceptance and full critical regression remain required.

**Diagnostic ordinal resolved — 02:38 UTC:** the instrumented producer identifies
ordinal 40 as the first unsupported cover, f=0.041538162382912414. The integrated
low response therefore advances the unchanged job through clocks 36–39, without
completing or publishing the day. Independent low-reference confirmation remains
pending. Principal assigns the same author to derive and amend the justified
cover domain, with no extra owner confirmation. After removal of diagnostic
prints, freeze this critical increment for full correctness; the author can use
that interval for read-only derivation or a separate draft, preserving tested
source and contract custody until the suite completes.

### Frozen regression and cover-domain decision — 02:39 UTC

**Running:** full workspace correctness on the frozen low-response increment,
[full-low-r1](artifacts/full-low-r1/source.json), using
`cargo nextest run --locked --workspace --profile full --status-level fail`
through the pinned environment/heavy wrapper. Diagnostic prints were removed;
source, contracts and index are frozen until collection. The author prepares
only a separate draft/read-only derivation during this interval.

**Static derivation, author; adopted conditionally by principal:** canonical
SC-SNOWCOVER-001 defines f in [0,1]. At fixed covered mass m=S/f, material slab
transfer depends on m, optics and angle; tile snow terms scale with f, while
floor/reflection mix f times the covered response plus (1−f) times bare response.
The candidate supported interval is therefore 0<f<=1, rather than a narrow
patch around ordinal 40. This is not qualification. The prospective NG/NP
amendment and derived tests must retain exact old-domain behavior and establish
all absolute error/passivity/closure criteria at f=1 and actual May fractions.
Review all cover guards and numerical envelope/refinement scalings, including
solar slab preparation. If retained high-range coefficients fail the enlarged
absolute bounds, refine the representation canonically; do not relax tolerances,
clip fractions or extrapolate from the previous qualification domain.

### Independent low-response boundary — 02:44 UTC

**Ran, reference author; principal inspected completed output:**
[low-reference r3](artifacts/independent-audit/may-low-reference-r3.json) retains
30 accepted occupied clocks per independently seeded 10 s / 3 s arm, through
ordinal 39. Both first fail at ordinal 40 with `cold RHS material/cover domain`.
Both carry mass 0.14350103280797122 kg/m², cover 0.04153815798382621 and snow
enthalpy −181.21004347874313 J/m². This independently corroborates the producer's
cover-domain boundary without producer state seeding. Output remains explicitly
REFERENCE_FAILURE / unqualified, not a full-day acceptance result. Source/custody
and new low-clock closure review follow; the prior producer numerical disagreement
has not been resolved or waived. Earlier low r1 exposed another retained Tf-stage
4 kg/m² guard; r2's expensive repeated setup was interrupted and replaced by
algebraically identical per-clock preparation in r3, with diagnostics retained.

### Primary API finding and reference source custody — 02:45 UTC

**Static, `/root/correctness`:** `ColdRawBasis::low_embedded()` and
`for_covered_mass()` are public through the re-exported type, exposing caller
selection of the engine-only V2 companion contrary to NP21. Principal accepts
this blocker. The author must narrow visibility or remove an unnecessary
selector after the full-regression freeze, preserving the established public V1
API. The same reviewer will verify; the separate missing atomic asset binding
also remains open.

The independent low r3 author reports that its embedded manifest predates the
last metadata-only wrapper patch and does not bind that wrapper/diffuse dependency
completely. Principal does not silently backfill custody: preserve/reconstruct
the exact executed source from recorded edits, retain the metadata delta and
state evidence limits. This is bounded source recovery, not a rerun merely to
improve bookkeeping. Until resolved, r3 remains provisional diagnostic evidence.

### Full-cover failure and bounded numerical-support alternative — 02:52 UTC

**Ran, `/root/correctness`:** independent V1 reconstruction over all 24 May
longwave values finds f=1 omitted-coefficient sum 8.122452528781957e−12 W/m²,
above the unchanged 1e−12 criterion. Dense 257×129 full-versus-retained evaluation
also exceeds it: composed snow/litter errors reach 1.0189182830799837e−11 and
6.536993168992922e−12 W/m². Full-cover qualification FAILS; this is not merely
a conservative coefficient-sum artifact. Reviewer-owned reproduction is retained
under `artifacts/review-correctness/`. No guard-only full-cover extension.

Principal replaces the conditional full-cover candidate with a bounded numerical
qualification proposal, to prioritize unchanged-May delivery and preserve V1
coefficients/outputs. Independent primary review agrees this is legitimate:
SC-SNOWCOVER's physical f∈[0,1] law stays unchanged, while GenericCold may support
only 0<f<=f_q and atomically reject higher fractions without clamping or state loss.
The omitted-sum bound alone gives f_q≈0.1231155. Prospectively select candidate
**f_q=0.1**, conditional on the minimum independently established ceiling across
both bases' angular, spectral, interpolation, omitted-series, reciprocity,
passivity and closure criteria supporting it. Failure of any criterion is FAIL,
not permission to weaken it or successively tune a guard.

Before production expansion, independently propagate unchanged May to establish
its maximum required fraction within the qualified ceiling. Runtime preparation
must enforce the actual-forcing predicates generically, with no date/ordinal
selector or fraction-selected solver. Freeze authority/tests before implementation,
preserve old formulas and coefficients, and retain full-cover FAIL separately.
This is a strict prospective expansion of old numerical support, not narrowing
physical authority or retrospectively passing the full-cover experiment.

Complementary `/root/qa` reports HOLD on the known missing asset binding, public
V2 selector, incomplete cover implementation, current validation and full-day
acceptance. QA independently reconstructs the r3 wrapper to the recorded hash
using its recovery patch; this resolves the bounded recoverability claim without
upgrading r3's scientific status or rerunning solely for metadata. Same reviewers
own verification of accepted corrections and terminal evidence.

**Retained primary calculation supersedes provisional dense figures:** the
reviewer's final
[full-cover-v1-thermal-bound.json](artifacts/review-correctness/full-cover-v1-thermal-bound.json)
reports composed snow/litter maxima 7.234017701538903e−12 and
2.252195303672965e−12 W/m², respectively. Its calculation source SHA is
`a38c0ba7ee76164d4c66c36f6e59ad4967d0338167794443ce0b7486fd9dfc12`.
The omitted-coefficient maximum 8.122452528781957e−12 and full-cover FAIL are
unchanged. Use this retained result, rather than the earlier message-only dense
figures, for the bounded ceiling calculation.

**Full-low-r1 first failure — 02:55 UTC:** the ordinary solar boundary test still
expects rejection at mass 3.9999999999999996, now inside NG41's supported low
interval. Source remains frozen until the run finishes. The author will correct
the authority-derived boundary tests (including exterior <=1 and both sides of
4), retain this failed run, and rerun full correctness after the next complete
increment. No PASS or waiver is inferred from identifying the stale assertion.

### Critical regression terminal result and edit release — 02:57 UTC

**Ran:** [full-low-r1](artifacts/full-low-r1/full-workspace.log) completes with
3,005 PASS, one FAIL (the solar boundary assertion described above), and 41
skips. Test elapsed time is 1,013.287 s; command wall time 1,061.037 s.
[Source verification](artifacts/full-low-r1/post-run-source-verification.json)
confirms unchanged source, HEAD and index throughout. This is a failed full
regression, not a qualified increment.

**Ran:** [quality-low-r1](artifacts/quality-low-r1/results.json) passes workspace
formatting and doctests. Strict workspace/all-target Clippy fails on seven new
`raw_optics.rs` findings: boolean simplification, midpoint formulation, two
negated partial-order comparisons, and three lossless casts. The author owns
correction without suppressions. This run stops before the inherited runner
lint surface; it does not replace or clear the recorded 46 inherited findings.
Quality source/HEAD/index custody also remains unchanged.

Principal releases the source freeze after collection. The same author now
owns authority-first f_q=0.1 qualification/implementation, visibility and atomic
asset-binding corrections, actual boundary tests and touched lint fixes.
Independent input-only continuation remains parallel; no runtime promotion
before the bounded numerical and trajectory evidence. Author forecast is
45–60 active minutes to source-ready from release, followed by focused checks
and a newly frozen May execution. Full-day feasibility remains unestablished.

### Bare-prefix disagreement localized before snow — 03:06 UTC

**Ran, principal:** retained debug executable
`f2e53c8f44ab9c660e568996f20999e35ed2016371a3e302685aa6debfb39a9b`
was built during the custody-verified full-low-r1 freeze. Its copy, manifest,
GDB scripts, exact inputs and raw observations are retained under
`artifacts/producer-trace/`. GDB records all pre-clock states 0–10 without source
edits or producer seeding of the reference. Initial litter and all soil
enthalpies exactly match the input-derived independent initialization.
[Endpoint comparison](artifacts/producer-trace/bare-prefix-comparison.json)
finds a discrepancy already after clock 0: producer minus DOP reference litter
+46.13938086863345 J/m²; maximum soil difference 135.77804503962398 J/m².
After clock 9 these are −0.2314455492506795 and 269.0446243416518 J/m².
The later snow discrepancy cannot justify a speculative snow-step change.

**Static:** canonical bare authority uses full/two-half Euler with 1 J/m²
absolute and 1e−2 relative LTE, while the independent bare script uses tight
DOP853 integration. Principal assigns the primary reviewer to adjudicate the
specified discrete/continuum comparison and acceptance supports before deciding
whether the producer or reference needs correction. No tolerance is waived and
no attribution to a physics defect is yet made.

After repeated partial returns left the dense V2 thermal reconstruction undone,
principal assigns that numerical evidence directly to the primary reviewer as
independent verification, reusing its successful V1 reconstruction. Production
source ownership stays with the implementer. The same reviewer also verifies
accepted API/asset/corruption corrections; no extra author or solver path is added.

### Two-hour principal reassessment — 03:12 UTC

The ordinary May day is still not a retained end-to-end success. Low-mass support
advanced it through clock39; bounded f_q=.1 code and focused tests now exist.
V2 prepared-thermal independent reconstruction passes every explicit retained
criterion, but spectral-order threshold authority is unresolved. The reference
passed the old cover guard and reached a success-path reporting defect; its
result is not yet retained. Bare Euler-versus-DOP comparison remains under
independent authority review. Admission still fails: the V2 path must be bound
in the actual impact-map, not merely named in NP prose. Current strict lint
reaches the unchanged 46 runner findings; format/doctests pass.

Principal changes sequencing: execute one newly frozen unchanged-May **functional
diagnostic** now, while remaining independent qualification proceeds. This
supersedes the earlier internal wait-for-all-qualification condition solely for
a local unqualified experiment; no scientific acceptance, production commit,
release or default activation follows from its result. Freeze source, input,
asset and binary custody, retain first failure or actual output, then resolve
remaining evidence against the real result. This avoids delaying functional
knowledge behind incomplete qualification without waiving any criterion.

| UTC | Delta since 02:09 | Package / project total | Remaining | Decision |
| --- | ---: | ---: | ---: | --- |
| 03:12 | 1.0500 h | 2.0500 / 32.6474 h | 5.9500 h | Continue bounded cover verification, actual May diagnostic and bare-method adjudication. All concurrent work/waits charged once. |

The four-hour no-new-end-to-end reassessment remains 05:09 UTC; the hard
implementation ceiling remains 09:09 UTC. No allowance renewal.

### Retained full reference experiment and r7 first failure — 03:26 UTC

**Ran:** [f<=0.1 reference r4](artifacts/independent-audit/may-low-f010-r4-complete.json),
SHA `baab1842b4c0535a162aa9e99493204ea39126abb7c9ce9f812b147a83d1b6c9`,
retains all ten bare and 38 occupied clocks in independently carried10s/3s arms.
No arm comparison breach is reported. Both have max carried/post fraction
0.042335243178456716, minimum clock-start covered mass about1.50783318kg/m²,
and final tile snow about0.0294218564kg/m². This is an experimental result with
DOP bare seeds, not accepted producer agreement. No disappearance handler is
warranted by this trajectory; preserve the conditional acceptance scope instead
of manufacturing an exhaustion case.

The primary reviewer adjudicates that the bare producer-state comparator must
independently reconstruct canonical fine two-half Euler, not demand tight DOP
continuum endpoint equality. Closure and event-localization limits remain on
their specified supports. The DOP mismatch does not establish a producer defect
or justify a cap change. It remains NOT_QUALIFIED until the new independent
canonical bare and subsequent snow trajectories are compared. A fresh bounded
implementer `/root/bare_reference` owns this work after repeated incomplete
returns from the previous reference writer; previous results remain intact.

**Ran:** [r7](artifacts/may-candidate-r7/cli-result.json), binary
`e1c4d08deb2c78e1241118a31b6e0f9a663058528c7ad68b1f8d52a877b32713`,
source patch `763d90a0dbe9a454c615338dd3da2491a7eea057b94ef8e59ca9896640e4dfb4`,
exits1 after27.404s wall/27.395s user CPU with `NG-E-001 snow deposition geometry`.
No output; source/HEAD/index unchanged. The sole production author now localizes
this guard at native_ground.rs:810, including canonical mass versus derived SWE
readback, before any contract/test/code correction. Never snap authoritative
mass or relax a ledger tolerance to bypass it.

**Ran:** metadata-cover-r2 passes all nine commands including actual A0 asset
binding. QA verifies that fix and API restriction. QA's alert interpreting raw
`.04` factors as cover was retracted: they are NP16 floor reflectivity, not tile
fraction. Its repeated claim that the current solar test still rejects4− is
rejected by principal inspection: current source explicitly accepts4− and
rejects1−. Historical full-low-r1 remains FAIL and still requires a fresh run.

Order32 capture is reference-only and criterion was frozen before measurement
in NG42 and spectral32 pre-run manifests. The historical helper's order whitelist
caused a first no-data diagnostic; the equivalent Gauss-Legendre panel formula
was extended locally. A second no-data attempt oversubscribed31threads/worker
and was stopped. The current r3 uses eight workers with BLAS/OpenMP/MKL/NumExpr
threads fixed to1; all scientific criteria and runtime asset bytes are unchanged.

### First complete unchanged May and independent daily reconstruction — 03:49 UTC

**Ran:** r8 CLI completes one V3 day and all48 clocks. Binary SHA256
`f47275442acc4f3181847fc3c92bf72b79ce5035bc462fc823db6576b59065e7`,
complete candidate patch `838825f4b9773742d5f80c5b27c4bd152341f95de9ce3f1893032ba972b972ff`,
output day `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.
The author's build-session identifier was not accessible from root after
handoff. Root captured complete source during the frozen handoff, repeated the
incremental build to retain exit0 (1.302s), then ran May once (17.813s wall,
17.764s userCPU). This evidence repair is retained in `handoff-evidence-note.json`;
no claim that the root manifest preceded the author's original build. Source,
HEAD and index are unchanged across root's confirmed build/run.

`workflow-audit/may-r8-daily-r1.json` independently reconstructs all raw receiver
operands, daily footers and exact scales using pinned copies of the previously
reviewed V3 primitives. Both standalone snow/ground residuals and their combined
result pass. Five actual mutations reject: chronology, area, doubled contact,
snow energy scale and ground energy scale. The independent clock audit counts
34cold/14phase clocks, drainage0.14405903373251985kg/m² and paired contact
45367.1282442303J/m². This is an operand audit, not the numerical trajectory
oracle. Identical May retry succeeds and preserves both native files exactly;
no additional native file exists. V1 day2 and dark/daylight V2 controls remain
byte-identical to all three frozen goldens.

R3, two-phase and recooling controls pass. The historical `late-optical-timing`
negative control now succeeds with phases93,94,95. This is not silently counted
as a passing old test: `functional-geometry-r8` retains exit1 for its expected
failure mismatch. Its old r6 failure was `generic cold clock custody`; actual
new clock94 postcover and95 precover are0.04431022612699698, within the newly
qualified candidate f<=0.1 instead of the old0.04 bound. Primary review is
checking the needed positive regression and preservation of an actual late
negative/rollback witness. Current full regression is frozen and running.

`quality-geometry-r1` did not execute fmt/Clippy/doctests: tools/dev/develop
rejected concurrent use of the same Cargo target while full regression owns it.
All three logs retain this tooling block; they are not test or quality failures.
Run quality serially after the full run. Do not introduce a second target/cache
for this routine check. The 05:09 no-new-end-to-end contingency no longer applies
because r8 delivered a new end-to-end result; the09:09 implementation ceiling
and all scientific acceptance obligations remain unchanged.


### Reference completion and remaining workflow correction — 04:32 UTC

Ran: authored r13 bare/full48 comparison reports no breaches in either occupied
10/3 refinement arm, including cold face0 and snow-age aliases and chronological
bare fine-half component folds. Primary independent review is active. The bare
fold script labels zero branches from the oracle support basis; root requested
verification of actual zero published operands, signed receivers and all scales
against the separate raw daily audit before accepting complete coverage.

The full-May Direct/render/retry test completed its first diagnostic run in392s.
Its test input was then corrected to preserve the exact frozen control bytes and
assert the input digest, V3 version and48 clocks; the final full regression will
exercise those assertions. No scientific producer change was needed.

The first analytically out-of-domain P2 control did not reach late execution:
actual r8 CLI rejects its cold-run admission immediately (both attempts exit1,
no native outputs). This is retained in `artifacts/late-negative-r8` as failed
fixture evidence, not rollback acceptance. The author is correcting admissibility
while preserving the predeclared ordinal94/P2 cover-exit design.

For scoped publication, the71,526,519-byte r13 bare trace has a deterministic
gzip copy (11,839,732bytes) with exact decompression/hash verification under
`artifacts/publication-compressed`. Original raw evidence remains in place.
No binary or unrelated historical evidence has been staged.


### Independent reference disposition and actual late rollback — 04:41 UTC

Static + Ran: primary review is retained at
`artifacts/review-correctness/r13-reference-disposition.md`, SHA256
`a337a7a477aabb82e58fb898231cfe16713f66f34e97d930245fe445d9aa48cf`.
The reviewer independently reproduces784 bare half-pair closure/scale/LTE checks,
2,352 valid pre/mid/post states, direct zero branches, exactly matching bare
postowners and all22 cold/phase component coordinates. Largest phase energy
difference7.579728844575584e-9 J/m²; extensive age difference
3.1138286393783687e-16 kg day/m². No numerical breach was found.

Qualification remains blocked: completed full48 source identity differs from
the earlier prospective manifest, and retained comparator files omit direct
zero assertions, phase ground/face/age aliases and signed/scale records. The
reference author is correcting those reports and freezing the exact complete
source/dependency/input set before a new full48 execution. The bare r13 result
has valid prospective custody and passing independent checks; it is reused as
an immutable input, not needlessly re-executed. Old results stay diagnostic.

Ran: corrected P2 fixture SHA256
`59c088eb17247548e853da8f6332127feb32032e1735c30e78836e621c4c01e9`
passes admission. Real r8 CLI exits1 on day2 with typed generic cold custody
rejection, preserving exactly day1 JSON/manifest; failed retry retains both
byte-for-byte with no orphan. The day1 JSON also matches the original positive
control. Evidence: `artifacts/late-negative-r8-corrected`. The focused Direct
test proves full-frame rollback. Clock95 rejection is the analytic expectation
from the ordinal94 P2 endpoint; generic CLI text is not a localized clock trace.
The initial malformed fixture and failed admission remain retained separately.

Bounded gate applicability: no manifest, lockfile, dependency policy, toolchain
or workspace resolution changed. Testing strategy6.2.7 therefore introduces no
new dependency-migration gate for this bounded feature. The ten fresh inherited
cargo-deny failures remain unwaived adoption/release holds. Primary reviewer
agrees; this does not qualify campaign closure, release or default activation.
Strict Clippy remains mandatory for this critical increment and is being fixed.


### Native-owner proof and lint cleanup — 04:49 UTC

Ran: focused native-owner test passes after replacing its test-only snapshot
with binary64 bit fields (`u64`/`Option<u64`). It compares the admitted terminal
0.00048kg/m² receipt and attached partitions/cache before and after actual
commit, then after next-day frame seeding. The existing bad candidate rejects
atomically and the valid retry matches its uninterrupted control. It does not
claim execution of a second-day physics packet; the test discloses its frame
day-bound extension. Primary reviewer fix verification remains required.

Root owns the test-only helper extraction in supplied_native.rs: phase receipt
summation assertions remain unchanged, and the two controls call one identical
reader/publication helper. Preimages, intent, diff and hashes are in
`artifacts/root-lint-fixes`. Pinned formatting and whitespace checks pass;
focused execution is pending the concurrent publication refactor. Ownership
returned to the implementation author after the scoped edit. Strict Clippy
now reports44 remaining findings, all in supplied_native_publication.rs. The
full set of behavior-preserving extractions is authorized; no lint suppression.

The r14 full48 rerun reproduces r13 byte-for-byte. Root found its new pre-run
manifest still omits imported reference modules and actual NPZ/NPY inputs.
A complete successor manifest and rerun are commissioned; do not label the
r14 partial manifest complete custody. Corrected durable alias/scale reports
remain part of that same assignment.


### Four-hour checkpoint: functional target retained, qualification progressing — 05:09 UTC

The four-hour no-end-to-end-result contingency does not apply: unchanged May
already completed in r8. The adopted hard ceiling remains09:09 UTC; no renewal.

Ran: root executed the unchanged independent full48 reference under a complete
pre/post receipt at `artifacts/independent-audit/r16-execution`. Exact cwd/argv,
environment, Python/package identities, original source paths and immutable
inputs are retained. Exit0;254.933s wall/254.216s user CPU; both38 occupied rows
complete after the ten bare clocks; no source hash changed. Output SHA256
`8f514887d5b94481b9f52dd1ebbb95b4fc3222fd5fa6244ed17d74e30de085d1`
differs from r15 only in three absolute manifest path strings; every numerical
field is identical. Canonical state/event and complete-coordinate comparators
were re-executed against r16. Intensive age now separately compares each
trajectory using its own post-endpoint mass: maxima2.8311e-15/3.8581e-15day
against1e-9day. Reference execution cost is not the17.813s simulation runtime.

Root's `verify_bare_operands_r16.py` directly computes every stored half-step
residual and uncancelled tolerance (784 half records per arm),100 signed face
pairs per arm, exact zero branches, post-owner differences and duration folds.
All pass; mutations to residual, scale, nonzero flow and receiver sign reject.
Primary reviewer-owned final verification is active. Historical r13 bare
comparator source was exactly recovered from root's earlier tool read and
verified against its recorded d4cb79ef… hash; the overwritten full-coordinate
script remains a disclosed historical source-custody gap. The qualified
successor scripts are separately versioned and frozen.

The original implementer completed the owner proof and functional tests.
Root now owns the live publication lint refactor; `/root/lint_impl` supplies
staged wire/all-clock/fixture patches and `/root/daily_lint` supplies a staged
raw-ground audit patch. Root applied the reviewed wire and fixture patches,
extracted the phase validation stages while retaining check order/arithmetic,
and obtained two clean runner compile checks. Strict workspace Clippy accepts
those phase helpers; the remaining raw-daily/all-clock and fixture diagnostics
are being closed. Publication/control focused tests are running. No production
commit/push or terminal acceptance yet.


### Terminal source and workflow reconciliation — 05:27 UTC

**Ran:** the final release candidate r9 builds and completes the unchanged May
job, exit0, 16.749396 s wall /16.705309 s user CPU. These are one completed
OFE-day CLI costs, not per-proposal or reference costs. Runtime remains
non-blocking. Binary SHA256 `c335e8121984647f96bc75f0d3156927b8e74aa0122f9693549a036136fb830d`
is bound to base `a38384255d825295a3778b6e24a69c7f882cd520` plus source patch
`f3deb4a15d10b2c3613cb40baac984732861b8e5dd6c62d9e7568f8b826a3a9e`.
Source, HEAD and index are unchanged through build/run. V2 asset remains
`5fb0c7cacfa0adea2a9a71e627d5e5fd2dd9760bc888291573f562ad0f5ea223`.
See [execution receipts](artifacts/may-candidate-r9/cli-result.json) and
[source custody](artifacts/may-candidate-r9/source.json).

The terminal public day is byte-identical to independently accepted r8, SHA256
`8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.
This exact output identity reuses the independent full48 trajectory, component,
event, intensive-age and raw daily operand acceptance. It does not substitute
for terminal executable workflow or source review. The actual terminal retry
preserves the two day/manifest files exactly. R3, two-phase and recooling day2
outputs also remain byte-identical; V1 day2, darkV2 and daylightV2 goldens all
match. The formerly failing optical-timing case now succeeds inside f<=.1;
the separate analytically outside-cover fixture fails late and preserves day1
and its manifest exactly across retry, with no orphan. Its generic error is
not evidence of an exact internal failure ordinal.

**Ran:** [terminal quality](artifacts/quality-terminal-r1/results.json) passes
format, strict workspace/all-target Clippy with warnings denied, and doctests;
[terminal metadata](artifacts/metadata-terminal-r1/results.json) passes all nine
checks, including A0 and source anti-evasion. Both retain unchanged source,
HEAD and index. The final raw-ledger refactor passes35 focused tests and has
independent correctness acceptance in
[raw-daily-refactor-review.md](artifacts/review-correctness/raw-daily-refactor-review.md).
The full3012-test regression is running on frozen source; it is not yet PASS.

Terminal diff scope (including recovered uncommitted predecessor code):

| Surface | Final behavior and validation consequence |
| --- | --- |
| Resolved solver/owner, Direct frames/executor | Ordinary cold-to-isothermal phase continuation, gross exchanges and drainage custody; exact rollback and bitwise owner carry. Critical science/state validation. |
| Raw optics/solar/asset | Immutable qualified 1–4 covered-mass response, actual forcing, exact4 selects V1; numerical f<=.1 envelope. Independent transport and trajectory qualification, typed out-of-domain rejection. |
| Native ground SWE cache | One adjacent-positive-binary64 readback bound only; authoritative receipt/material mass and heat unchanged. Boundary/corruption and native-owner carry tests. |
| Supplied contract, daily sink, runner/reader | Versioned V3 mixed clocks and exact raw daily validation, atomic publication/readback/retry. Strict lint refactors preserve arithmetic and guard order. |
| NG/NP/index/impact map | Prospective authority and asset admission binding; no empirical, full-B or default grant. A0/binding/unit/anti-evasion and full contract suites retained. |
| Regression fixtures/tests | Frozen original May bytes, true late negative, physical boundary/alias tests and issued grammar/golden compatibility. No input tuning. |
| Package/roadmap/evidence | Bounded May delivery and recoverable independent evidence; no campaign/release/default claim. |

The ten unchanged dependency advisory failures remain unwaived adoption/release
holds under testing strategy6.2.7. No dependency, manifest, toolchain, policy or
external exposure change triggers dependency migration here. NG43's original
prospective HOLD records that revision alone granted no qualification; any
bounded May disposition below depends on separately executed and independently
reviewed evidence. General trajectory, full-B, release and default activation
remain outside that disposition. No contract text is changed during validation.

At05:27 conservative charge4.3000 h, project34.8974 h, remaining3.7000 h.
All concurrent work/waits remain charged once; no renewal of the09:09 ceiling.


### Terminal test correction — 05:45 UTC

**Ran:** frozen full-terminal-r1 completed3011PASS/1FAIL/41skip in1069.740 s
of tests (1120.215 s command); source, HEAD and index were unchanged. The sole
failure is the new frozen-May regression's lookup of terminal47 exclusively
under the `cold` arm. Actual issued V3 output correctly tags that clock
`phase_v3`; its right-end deposit then leaves cold snow. The run reached a
complete day, but this assertion failed before its retry. This failed regression
is retained and is not treated as PASS.

Root corrected only the test: select the last clock, require `phase_v3`, require
ordinal47, and read that phase arm's endpoint receipt. Exact0.00048 mass,
−1.465084826560739 enthalpy and all publication/retry assertions remain intact.
[Before/after custody and exact delta](artifacts/terminal-test-fix/correction.json)
prove the before source matches the failed-run freeze. The final test source
SHA256 is `903378221f585ee91fb6075b83f461c32dfb88e51ae93c48a9568f9ff4dba413`.
No production or authority bytes changed. The r9 executable workflow and
independent output evidence remain applicable to the same production behavior;
this is not a claim that the corrected Rust test has already executed.

Terminal-r2 format, strict all-target workspace Clippy, doctests and all nine
metadata checks pass with unchanged source/HEAD/index. The exact corrected
full suite is now running. Because the failing test itself takes minutes,
its next execution is inside that required full run after direct inspection of
the issued grammar and static exact-operand check; no redundant separate full
May test run is claimed. Both reviewers are verifying the bounded test fix.

At05:45 package charge4.6000 h, project35.1974 h, remaining3.4000 h.
The09:09 ceiling remains unchanged; all waits are charged.


### Closure, reviewer-owned verification and publication scope

Principal closes the authorized conditional objective: the unchanged May job
completes with independently verified evolution and conserved/readable publication.
The scientific acceptance predicates were preserved. No solver fallback, input
tuning, artificial melt, date selector, numerical tolerance relaxation, dependency
migration or default switch was introduced.

| Acceptance item | Terminal disposition and primary evidence |
| --- | --- |
| Cover/survivor/receipt chronology | PASS: independent input-start full48 propagation, exact receiver/cover/history reconstruction and alias-separating tests. |
| Missing material-response support | PASS in the frozen actual-May domain: immutable V2 response, authenticated V1 join, angular/spectral/interpolation/passivity/omission checks, independent order32 bounds. General full-cover remains unqualified. |
| Actual depletion transition | NOT REACHED: positive snow survives. Conditional investigation complete; no disappearance-handler claim. Existing exact-end negatives and boundaries retained. |
| Independent result | PASS: r16 source-custodied two-arm full48, event/component/intensive-age checks plus independently reconstructed bare-half operands; primary reviewer reproduced results. |
| Real workflow and publication | PASS: r9 CLI, full-r2 Direct/renderer/reader/retry, three positive mixed controls, analytic late negative, three compatibility goldens, rollback/no-orphan and exact prior bytes. |
| Critical validation | PASS: full-r2 3012/0/41skip,1261.545 s tests/1298.475 s command; required A1/A3/authority/fixture suites and auth11 included. A0/binding/unit/anti-evasion, strict quality and doctests pass. |
| Security/adoption/release | HOLD: ten inherited unchanged dependency advisories, plus the separately recorded physical/default qualification boundaries. No waiver or release claim. |

Full-r2 run ID `d60f7929-8b10-4710-acd2-da66eb5dc177` binds base
`a38384255d825295a3778b6e24a69c7f882cd520` plus terminal source patch
`f572ffae826c790cb14faae3aec44b587ad528bef6f96ef23e1a0531f0818589`, V2 asset
`5fb0c7cacfa0adea2a9a71e627d5e5fd2dd9760bc888291573f562ad0f5ea223`, and
the new P2 negative fixture already frozen above. The corrected May regression
passes in439.176 s; native-owner bitwise carry/rollback passes in0.477 s.
[Full receipts and JUnit](artifacts/full-terminal-r2/results.json),
[unchanged source verification](artifacts/full-terminal-r2/post-run-source-verification.json),
[quality](artifacts/quality-terminal-r2/results.json) and
[metadata](artifacts/metadata-terminal-r2/results.json) retain exact commands.
The test-only [r9→r2 source comparison](artifacts/terminal-test-fix/r9-r2-source-equivalence.json)
and reviewed before/after source justify reuse of the executed r9 binary result;
no regenerated scientific trajectory is substituted.

Independent reviewers are `/root/correctness` (primary Rust/science correctness,
Sol role) and `/root/qa` (complementary QA/evidence, Terra role), distinct from
root and the implementation/reference authors. Same reviewers verified accepted
fixes. Primary [final disposition](artifacts/review-correctness/terminal-bounded-disposition.md)
and QA [final disposition](artifacts/review-qa/r8-complementary-review.md) both
report no blocking finding. Their earlier findings and failed evidence remain
visible. Total publication-module size is a monitoring note, not a remaining
refactor requirement; phase/raw validators are already decomposed.

The terminal diff reconciliation above is unchanged except for the reviewed
cfg(test) arm correction and three narrow `.gitattributes` evidence-custody
rules. Those rules preserve hash-bound raw patch/log/pre-edit bytes; they do not
exempt production source or weaken numerical/authority checks. Git whitespace
checks apply to the final staged source and documentation. The frozen full run
qualifies this critical increment; this is not exact-clean-commit campaign or
release qualification. Staging/commit must preserve the frozen source bytes.

Publication includes the scoped production/test/authority/asset changes,
package/roadmap and this package's recoverable evidence. The final
[artifact inventory](artifacts/publication-inventory.json) identifies published
and local-only files; unrelated dirty/untracked work is excluded. Accepted r13
raw reference bytes are losslessly compressed with digest-verified recovery for
both actual and copied-source paths; the historical cache-byte ZIP is custody
only. See [recovery instructions](artifacts/publication-compressed/README.md).
Superseded large traces and captured executables remain locally retained,
without deletion or retroactive acceptance. Their original hashes and locations
are inventoried. Production is rebuildable from the published source and pinned
environment; captured r9 remains at its original package artifact path.

Principal retains ownership of the package Nix pin
`native-snow-depletion-20261217` (digest8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49),
the reference Python environment, captured binaries and local diagnostic traces
until the published source/evidence is reproduced from a fresh checkout or
superseded by the next native qualification package. No cache deletion is part
of this closure. Subsequent work starts from the actual remaining physical and
multi-day boundaries, not another arbitrary exact-end search.


### Published result — 06:13:45 UTC

Committed and pushed qualified source and scoped evidence as
`023a64b1e9bc29d375a819aa16d178fde9575af8` to `origin/main`. A read-only remote
lookup independently confirms that SHA. Staged frozen-source paths matched the
passing full-r2 snapshot with zero mismatches, and final staged whitespace check
passed. All unrelated untracked work and the inventoried local-only traces and
executables remain preserved. Tracked worktree was clean after publication.

This documentation-only closure records publication and the conservative
5.0794 h package charge (35.6768 h project cumulative). No production,
authority, test, asset, numerical evidence or acceptance predicate changed after
the qualified commit; no further validation run is triggered by this record.
The owner's eight-active-hour limit is not renewed. Remaining adoption/release
and physical-boundary holds are unchanged.
