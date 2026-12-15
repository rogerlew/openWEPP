# Qualified native inputs and zero-snow thermal composition

## Active implementation

**Recovery direction, 2026-12-15.** Apply the [functional model recovery
plan](../../ROADMAP.md#functional-model-recovery) and update the
[shared effort ledger](../20261210-native-ground-default-adoption-001/package.md#recovery-effort-ledger).
The May checkpoints below record completed diagnostics. Use them to test
a continuous input-driven model. Do not extend the sequence of public
hour selectors or create another hourly package.

### May 16 UTC intent

From eaab98236 extend the same RME Direct owner through hours 14–16 in one sequence. Use the existing dry solver, daylight support, donor switch and endpoint mixing. Require independent spectral, age, time, heat and mass reconstruction, crossed inputs and rollback, real CLI, worker and linked caller, prior bytes, two independent reviews, sunrise gates and full correctness. Preserve tolerances, default and C3 exclusions. Runtime remains non-blocking.

### May daylight results

**Ran, 2026-12-15.** The [16 UTC result](artifacts/daylight/daylight.json)
contains the unchanged 13 UTC record. The actual Direct sequence
preserved the noon and 13 UTC owners and completed three more
thermal and WB14/19 transactions on the running column. Each
recorded zero gross hydraulic edges, ingress and runoff. Sublimation
resumed with the hour 14 forcing and removed 92.63935 mg m⁻²
across six clocks. Snow remained cold as dry litter warmed through
freezing in hour 15. The modeled right-endpoint deposits added
0.01008 kg m⁻² in total.

| UTC end | Deposit (kg m⁻²) | Donor heat (J m⁻²) | Final ice (kg m⁻²) | Snow (K) | Dry litter (K) |
|---|---|---|---|---|---|
| 14 | 0.00144 | −13.655763 | 0.007193103 | 267.19717 | 269.94301 |
| 15 | 0.00144 | −11.964172 | 0.008611670 | 268.84590 | 273.27807 |
| 16 | 0.00720 | −48.246283 | 0.015741103 | 270.45474 | 276.27157 |

At 16 UTC the snow contained −89.09521363 J m⁻² with a mean age of
0.14460423 days. The common cold solver used 4956 accepted and 25
rejected step pairs for these six clocks. Runtime remains non-blocking.

**Scientific qualification.** Each hourly solar group has daylight
support in both clocks. Using the original mean in each conserves
its energy. The [offline optical generation](artifacts/daylight/optics.log)
checked NOAA site quadrature, separate direct and diffuse weights,
split layers and reflected and absorbed shares. The maximum change
on solar refinement was 1.56 × 10⁻¹¹ W m⁻². Over all six clocks,
snow absorbed 392.00138 J m⁻² of shortwave and litter absorbed
2700319.16359 J m⁻². The [independent integration](artifacts/daylight/oracle.py)
carried the previous reference, used raw mass nodes, an extensive
age moment and a separate donor root. Reducing the step cap from
10 to 3 seconds changed heat by at most 1.58 × 10⁻⁹ J m⁻².

[Readback](artifacts/daylight/audit.py) checked gross vapor and donor
heat, mixing and history, snow, dry litter, paired contact, each
conductive face and soil layer, hydraulic transfers, clock, hour
and running balances. [Real execution](artifacts/daylight/trial.log)
rejected 15 mutations including swapped equal-mass deposits and
compensating heat errors. The sixteen-hour residuals were
9.09 × 10⁻¹⁹ kg m⁻² and 1.18 × 10⁻⁸ J m⁻² or less. Maximum
differences from the independent calculation were 6.89 × 10⁻¹⁶ kg m⁻²,
2.79 × 10⁻⁸ J m⁻² and 4.67 × 10⁻¹⁵ days.

**Integration.** I corrected the draft runner provenance for hours
14–16, required a typed failure for exchanged receipts and retained
the earlier owner snapshots. Cumulative balances are enforced at
each new endpoint. The shared cold function is now named
`may_cold_clock`, addressing the sunrise review note. The Direct
route uses one input structure and the same admission for all four
daylight hours. I corrected a borrow conflict, grouped the extrema
slices and kept parity checks compatible with Rust 1.85.

The [source inventory](artifacts/daylight/source.sha256) against
eaab98236 covers ten Rust files in the orchestrator and runner,
SC-NATIVEGROUND revision 34, SC-NATIVEPARAM revision 14, SC-PLANT
revision 40, two assurance locks and one transaction. Other changes
are the roadmap, package record and daylight evidence. The [input
inventory](artifacts/daylight/inputs.sha256) binds previous sources,
scripts, coefficients and output records. Use the sunrise
reproduction environment with `b` set to
`docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/daylight`.
Run `forward.py --check` separately for the planning screen.

**Independent review.** [Original responses](artifacts/daylight/reviews.md)
are from two independent reviewers separate from the authors and
each other. `/root/dayreview` questioned whether the omitted-band
bound accounted for the last deposit. It enters after the last
positive-duration exchange. I made the [two bounds](artifacts/daylight/tails.log)
explicit. The maximum fraction used was 0.00086372527 with an
omitted-energy bound of 0.031816 J m⁻² per receiver per half hour.
Including the new 16 UTC stored cover of 0.00158310326 would give
0.058315 J m⁻² under the same spectral assumptions. Neither bound
alters the numerical closure criterion. The same reviewer verified
the clarification and reran qualification. `/root/dayqa` checked
the integrated route, endpoint snapshots, cumulative closure, input
guards, publication, rollback and retry. No blocking finding remains.

**Ran and accepted for the guarded 16 UTC prefix only.**
[Scientific replay](artifacts/daylight/qualify.log), [22 focused
tests](artifacts/daylight/focused.log) and [33 additional
checks](artifacts/daylight/gates.log) passed. A0 included admission,
units, binding exposure and fixture integrity. Format, strict lint,
doctests, anti-evasion, authority, thermal and Stage 0 passed.
[A1](artifacts/daylight/a1.log) passed 1165 tests with six skipped.
A3 reproduced the [linked caller, CLI and worker](artifacts/daylight/daylight.log),
prior May outputs, June controls, restart and late-failure recovery.
The pinned adoption invalidated no authority. [Generation
verification](artifacts/daylight/verify-generation.log) replayed 108
transitions. [Full workspace regression](artifacts/daylight/full.log)
passed 2826 tests with 39 existing skips. The Git index and both
inventories verified before and after execution.
Final QA rechecked the staged sources, both radiation bounds, the
planning screen and the terminal evidence. Both reviews are complete.

This modeled scenario makes no empirical calibration or observed
phase claim. It remains default-off. Later hours, wet snow, nonzero
hydraulic transfers under snow, snow restart, daily completion and
C3 remain outside this qualification.

### May sunrise intent

From 8b8738a88 continue the May Direct state from noon through 13 UTC. Resolve actual daylight support, each solar group, receiver heat and the third modeled dry endpoint under the existing H&P bracket. Preserve the single solver, C3 exclusions, earlier results, transaction rollback and unchanged tolerances. Require independent spectral and time refinement, layer and prefix conservation, typed negatives, CLI and worker, two independent reviews, full correctness and the noon gate set. Runtime remains non-blocking.

### May sunrise results

**Ran, 2026-12-15.** The [13 UTC result](artifacts/sunrise/sunrise.json)
retains the authenticated noon prefix. [Direct, CLI and supervised
worker](artifacts/sunrise/trial.log) advanced the same May 1 RME plot.
The first clock accumulated 3.665969 mg m⁻² of frost and the second
3.844370 mg m⁻². At second 46800 the third modeled dry receipt added
0.00144 kg m⁻² at 268.34986256 K carrying −14.55708881 J m⁻².
The resulting cold volume contains 0.00575374284241 kg m⁻² at
266.853184 K with −76.08354602 J m⁻² and mean age 0.24379506 days.
Cover increased to 0.0005759118591 only at the endpoint. The
actual hydraulic plan had zero gross edges, ingress and runoff.

[Site geometry and optical projection](artifacts/sunrise/optics.log)
place the first positive cosine sample 2744.344 s after noon.
Only the second half hour has daylight support. Double each hourly
group in that half hour and use zero in the first. This prescription
preserves the four hourly integrals exactly. It models clock means,
with no claim of measured subhourly timing. At beam cosine
0.028534871106, the integrated snow and litter solar receipts were
0.44271202 and 6620.44395225 J m⁻² respectively. The common solver
uses a precomputed response. The [spectral checks](artifacts/sunrise/optics.py)
cover split layers, passive receiver shares and reflection by band,
directional weights, angular refinement and interpolation.
The [out-of-band bound](artifacts/sunrise/tails.log) was 0.015916 J m⁻²
per receiver per clock, independent of numerical conservation.

[Independent time integration](artifacts/sunrise/oracle.log) used
the original mass nodes, an extensive age moment and a separate
bracketed hydrometeor solution. Refinement from 10 to 3 seconds
changed heat by at most 1.13 × 10⁻⁹ J m⁻². The [readback](artifacts/sunrise/audit.py)
checked both solar receivers, longwave, air exchange, contact,
all ten soil faces and layers, frost enthalpy and history, mixed
age and geometry, transport, manifests and the noon prefix.
Maximum differences were 3.06 × 10⁻¹⁶ kg m⁻², 4.75 × 10⁻⁹ J m⁻²
and 1.63 × 10⁻¹⁴ days. Thirteen-hour residuals were
6.85 × 10⁻¹⁹ kg m⁻² and 1.14 × 10⁻⁸ J m⁻². Thirteen mutations
were rejected, including compensating solar and sensible heat errors.

**Integration and review.** The [initial selector](artifacts/sunrise/cli-red.log)
was rejected. A [failed integration test](artifacts/sunrise/noon-owner-red.log)
caught an attempt to validate the noon prefix with the 13 UTC owner.
I preserved the actual noon owner before advancing, extended the
whole-prefix check through the third receipt, and consolidated the
cold solver on one optical selection. I also extracted clock and
flux checks and corrected digit grouping to satisfy strict lint.
[Independent reviewers](artifacts/sunrise/reviews.md) were separate
from the authors and one another. `/root/sunreview` inspected the
corrected balances, input custody and trajectory and reran scientific
qualification. `/root/sunqa` checked the owner fix, rollback, source
identity and audit. Neither found a blocker. QA recommended renaming
the private `may_night` function when extending the shared cold clock.

The [source inventory](artifacts/sunrise/source.sha256) against 8b8738a88
covers ten Rust files in the orchestrator and runner, three science
contracts, two assurance locks and one transaction. The remaining
changes are this package record, evidence and roadmap. The new
`NativeGroundNightReport` solar fields require external Rust struct
literals to supply both receipts. Earlier serialized results retain
their schemas. The [input inventory](artifacts/sunrise/inputs.sha256)
binds scripts, prior records, optical dependencies and checked outputs.
For reproduction run the noon sequence below with `b` set to
`docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/sunrise`.
Include the isolated netCDF4 environment and the broadband artifact
directory on PYTHONPATH with the earlier numerical dependencies.
Run `forward.py --check` separately for the planning screen.

**Ran and accepted for the guarded 13 UTC prefix only.** [Scientific
replay](artifacts/sunrise/qualify.log), [20 focused tests](artifacts/sunrise/focused.log)
and [32 further checks](artifacts/sunrise/gates.log) passed. A0 covered
admission, units, binding and fixture identity. Workspace format,
strict lint, doctests, authority, anti-evasion, thermal and Stage 0
passed. A1 passed 1163 tests with six skipped. A3 reproduced the
[real runner result](artifacts/sunrise/sunrise.log), all prior May
selectors, June dry and rain controls, restart, failure and retry.
The [generation check](artifacts/sunrise/verify-generation.log)
replayed 107 transitions with no authority invalidated by adoption.
[Full workspace regression](artifacts/sunrise/full.log) passed 2824
tests with 39 skipped by existing settings. Both inventories and
the Git index verified before and after. The additional planning
screen and its output were included in the input inventory before
the full regression. Production sources remained unchanged.
Final QA rechecked the staged source, both inventories, the planning
screen and terminal evidence. All review conditions are satisfied.

The exposed scenario is a modeled prescription. There is no site
calibration or observed phase claim. Wet snow, nonzero hydraulic
transfer under snow, later hours, full May days, restart under snow,
C3 and default activation remain outside this qualification.
Runtime remains non-blocking.

### May noon intent

From da69fbba8, advance the existing Direct run through hours 7–12 without replay. Resolve the change of vapor donor under cold dark forcing, preserve separate sublimation and frost integrals and history, verify each thermal and hydraulic transaction, independent dense time and spectral reconstruction, rollback, earlier bytes and real runner and worker. Require two independent reviews and full correctness. Runtime remains non-blocking. Preserve C3 and default exclusions, typed guards, tolerances and the single production solver.

### May noon results

**Ran, 2026-12-15.** [Direct, CLI and worker](artifacts/noon/trial.log)
advanced the May 1 bare-litter plot through 12 UTC. The [noon
result](artifacts/noon/noon.json) embeds the unchanged six-hour
record. Six more WB14 and drainage transactions used the same live
state. All six recorded zero hydraulic edges, ingress and runoff.
From 06 to 12 UTC sublimation removed 18.8648195 mg m⁻² and frost
returned 11.7144138 mg m⁻². The ice ended at 0.00430623250369 kg m⁻²,
266.59497776 K and −59.27764469 J m⁻² with mean age 0.284042797 days.

The common adaptive solver located the vapor reversal at
09:06:00.902342 UTC, within 0.060 µs of the [independent
root](artifacts/noon/oracle.log). Ice temperature sets the outgoing
vapor heat and air temperature sets incoming heat. Gross frost enters
cover history and dilutes mean age even when sublimation occurs in the
same clock. [Independent integration](artifacts/noon/oracle.py) tracks
the extensive age moment and reconstructs exchange from the spectral
nodes. Tightening the reference step cap from 10 to 3 seconds changed
heat by at most 2.22 × 10⁻⁹ J m⁻². [Six separate sky
projections](artifacts/noon/sky.log) pass the retained refinement checks.
The [omitted band bound](artifacts/noon/tails.log) of 0.015918 J m⁻²
per receiver per half hour is a physical approximation bound separate
from numerical conservation.

[Independent readback](artifacts/noon/audit.py) checked the prior
prefix, both gross transfers and donor heats, paired contact, all
ten conductive faces and soil storage changes, snow and litter,
cover history and each thermal to hydraulic handoff. Twelve-hour
residuals were 1.09 × 10⁻¹⁸ kg m⁻² and 1.61 × 10⁻⁸ J m⁻². The largest
discrepancies from the independent calculation were 2.29 × 10⁻¹⁶ kg m⁻²,
1.08 × 10⁻⁸ J m⁻² and 5.81 × 10⁻¹⁵ days. The audit rejected twelve
mutations. The runner rejected conflicting inputs and existing targets.
A failed second link left no result and retry reproduced the bytes.

This qualification is confined to the modeled cold, dark prefix.
It establishes neither empirical site calibration nor performance
at nonzero hydraulic transfer under snow. Daily May completion,
restart under snow, C3 and default activation remain excluded.
Runtime remains non-blocking. External Rust literals for
`NativeGroundNightReport` must supply frost, incoming and outgoing
vapor heat, age and optional reversal time.

**Review and integration.** [Review responses](artifacts/noon/reviews.md)
are from two independent reviewers separate from each other and
from the authors. During integration I removed the draft second
integrator, put the new receipts on the common solver, generalized
hour-six transport and added complete hourly and prefix reconstruction
before publication. `/root/noonreview` verified the balance changes
against the pinned inventory and reran the oracle and mutation audit.
The reviewer found no outstanding science or correctness issue.
`/root/noonqa` rechecked the staged changes, both balance guards,
input custody, rollback, earlier results and full regression evidence.
QA passed without findings. Both reviews are complete. Accepted
for the guarded noon prefix only.

**Ran.** [18 focused tests](artifacts/noon/focused.log) and [31
additional checks](artifacts/noon/gates.log) passed. A0 covered
admission, units, binding and fixtures. The workspace passed formatting,
strict lint, doctests, anti-evasion, authority, thermal and Stage 0.
[A1](artifacts/noon/a1.log) passed 1161 tests with 6 skipped. A3 covered
the linked Direct caller, CLI and worker, earlier May bytes, June pair,
restart, inventory and late publication failure. The [terminal
runner](artifacts/noon/noon.log) reproduced the archived result. The
generation-pinned scope change invalidated no authority. [Generation
verification](artifacts/noon/verify-generation.log) replayed 106 transitions.
[Full workspace correctness](artifacts/noon/full.log) passed 2822
tests with 39 skipped under the existing profile. Both inventories
and the Git index verified before and after execution.

The [source inventory](artifacts/noon/source.sha256) from da69fbba8
covers ten Rust files in the orchestrator and runner, SC-NATIVEGROUND
revision 32, SC-NATIVEPARAM revision 12, SC-PLANT revision 38, two
assurance locks and one transaction. Remaining changes are this
record, noon evidence and the roadmap. The [input inventory](artifacts/noon/inputs.sha256)
binds earlier sources, scripts, coefficients and the checked results.
Reproduce from the repository root using the hour-six numerical
environment and the pinned development environment.

```sh
b=docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/noon
bash "$b/qualify.sh"
tools/dev/develop bash "$b/gates.sh"
tools/dev/develop bash "$b/frozen.sh"
```

### May hour six results

**Ran, 2026-12-15.** The [06 UTC result](artifacts/six/six.json)
contains the unchanged 05:30 document and the second thermal
interval, deposit, complete ground receipt, cover clock 12 and
posttransport stores. The modeled bare-litter plot lost 6.61709057
mg m⁻² by sublimation during hour six and took in 0.00072 kg m⁻² of
ice carrying −5.02671163 J m⁻² at second 21600. One volume remains at
268.21670649 K with 0.00431338290943 kg m⁻² and −44.68628622 J m⁻².
The fraction increased to 0.000431974064325. The canonical inverse
history is 599652.58 kg m⁻² and is excluded from water storage.

The production path keeps the actual WB14 receiver and drainage
sequence alive from the first hour. The occupied proposal uses
the same hydraulic planner and caloric transport. The sealed plan
recorded zero gross edges and zero ingress or runoff. The dry
hydraulic endpoint exactly equals the thermal state. This result
does not qualify nonzero hydraulic transfers under snow. The two
thermal intervals used 1571 and 64 accepted step pairs respectively.
Runtime remains non-blocking.

**Ran.** [Independent readback](artifacts/six/audit.py) reproduced all
ten conducting faces, surface exchanges, snow and ground balances,
age, geometry and cover. The [workflow](artifacts/six/trial.log) rejected
19 output mutations including compensating errors. Six-hour residuals
were 2.41 × 10⁻¹⁹ kg m⁻² and 2.73 × 10⁻⁸ J m⁻². Hour-six heat residual
was −3.15 × 10⁻⁹ J m⁻². Largest differences from the [independent
reference](artifacts/six/oracle.log) were 2.56 × 10⁻¹⁷ kg m⁻² and
2.21 × 10⁻⁸ J m⁻² or less. The modeled phase, timing, homogeneous
mixing and diagnostic age carry no empirical site calibration claim.

**Review and fixes.** Both independent reviewers were separate from
the authors. [Original responses](artifacts/six/reviews.md) cover the
first and final source inventories. During integration I corrected
the draft face aggregation to add each pair of corresponding faces
and connected the occupied proposal to the existing hourly loop.
`/root/sixreview` identified 14.4035398178 J m⁻² of paired snow contact
missing from the synthesized ground receipt. Added the explicit debit,
canonical thermal closure before proposal transfer, rejection on bare
receipts and strict independent hour and column closure before return.
`/root/sixqa` identified whitespace failures and verified their correction.
After [the June inventory comparison failed](artifacts/six/pair-ledger-failed.log),
I moved contact out of the water ledger to the other heat terms on
NativeGroundReceipt. Both reviewers verified the four affected files
again. The [original June inventory check](artifacts/six/pair.log)
passed without fixture or reader changes. The new public receipt field
requires external Rust struct literals to specify the contact term.

**Ran and accepted for the guarded prefix only.** [16 focused
tests](artifacts/six/focused.log) include equal donor heat under foreign
support, bare contact rejection and atomic retry. [30 checks](artifacts/six/gates.log)
passed including A0 admission, units, binding exposure, format, strict
workspace lint, docs, authority, thermal, Stage 0, anti-evasion, A1
(1159 passed), A3 linked caller, CLI, worker, late publication failure,
earlier May selectors and June continuity and restart. The [final
runner](artifacts/six/six.log) reproduced the archived bytes. One
generation-pinned plant scope amendment invalidated no authority.
[Verification](artifacts/six/verify-generation.log) replayed 105 transitions.
[Full workspace correctness](artifacts/six/full.log) passed 2820 tests
with 39 skipped under the existing profile. The Git index and both
hash inventories verified before and after.

The [source inventory](artifacts/six/source.sha256) from 529c29e96
covers nine Rust files in the orchestrator and runner, three science
contracts, two assurance locks and one transaction. Remaining changes
are this package record, six-hour evidence and the roadmap. The
[input inventory](artifacts/six/inputs.sha256) binds fixtures, independent
reference and scripts. Reproduce at the repository root with
`d=docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/six`.
Use the Python environment described below for `bash "$d/qualify.sh"`.
Run `tools/dev/develop env TMPDIR=/tmp/owp-rme bash "$d/gates.sh"`
and then the same command with `frozen.sh` on a stable index.
The historical adoption command applies only to its recorded parent.
Daily snow completion, later frost, default activation, C3 and restart
extensions remain outside this acceptance.

### May hour six intent

From 529c29e96 complete the 06 UTC endpoint on the same Direct hydraulic
trajectory. Advance the second cold interval with pre-deposition cover,
install the source-bound second dry receipt once and commit the sixth
hydraulic transaction. Require independent reconstruction of each
receiver, material, cover, water and enthalpy through transport, typed
negatives, rollback, linked Direct, CLI, worker, June controls, both
independent reviews, all applicable gates and full regression. Preserve
earlier selectors and exclusions. Runtime remains non-blocking. No
daily or restart extension.

Use the occupied-clock projected-area ledger below with the following
additional operands. The enclosing hour and the six-hour column each
count the atmospheric and material sources once.

| Field | Units | Origin and role |
|---|---|---|
| Second dry input | kg m⁻² and J m⁻² | Hour-six GFS integral and actual prescribed dry H&P receipt, external credit at 21600 s |
| Snow after mixing | kg m⁻² and J m⁻² | Surviving ice plus receipt, one store |
| Cover fraction and history | fraction and kg m⁻² | Existing-snow clock 11 update with start mass and sealed snowfall, separate from water inventory |
| Transport | kg m⁻² and J m⁻² | Hour-six WB14 and hydraulic planner, gross transfers and posttransport stores |
| Temperature, thickness, SWE and age | K or °C, m, m and days | Diagnostic reconstruction, including zero age for arriving ice |

**Ran.** The [prior CLI](artifacts/six/cli-red.log) rejected the new
selector. [Independent calculation](artifacts/six/oracle.py) uses
the 05:30 DOP853 solution and retained spectral factors. It checks
10 and 3 s maximum steps and solves the prescribed ice donor with
Brent's method only in the offline check. Production keeps the
canonical bounded bisection and all existing closure thresholds.
The donor's 2106 J kg⁻¹ K⁻¹ defines its input heat. The resolved
store uses 2100 J kg⁻¹ K⁻¹ to recover temperature after mixing.
Reconstructing donor heat with the store capacity would lose energy.

**Execution correction.** I initially assigned overlapping time windows
to two source writers in disjoint crates. The bounded execution standard
requires one source writer. I stopped runner edits and serialized the
remaining implementation and corrections. Both authors are excluded
from independent review.

### May occupied clock results

**Ran, 2026-12-15.** The [05:30 UTC prefix](artifacts/night/night.json)
continues the May 1 bare-litter case from the same five completed
hydraulic hours. The first 1800 s of occupied ground lost 4.42157559
mg m⁻² by sublimation. The surviving 0.003595578424407 kg m⁻² of ice
holds −38.9411247802 J m⁻² at 267.992723 K. Litter cooled to 270.994977 K
with no water to freeze. The 06 UTC precipitation remains unconsumed.
This is a modeled prefix. Daily publication, default activation, C3,
restart and site calibration remain outside this result. Runtime remains
non-blocking. The cold interval took 1571 accepted step pairs.

**Ran.** [Linked Direct, CLI and worker](artifacts/night/night.log)
reproduced the result, including byte equality across CLI and worker.
A forced second-link error left no files and retry succeeded. Altered
inputs failed. The [earlier selector](artifacts/night/may.log) retained
its original bytes. [Independent readback](artifacts/night/audit.py)
found residuals of −1.35 × 10⁻¹⁹ kg m⁻² and −1.97 × 10⁻⁹ J m⁻².
Largest receipt discrepancies against the independent time integration
were 3.84 × 10⁻¹⁷ kg m⁻² and 1.94 × 10⁻⁹ J m⁻² or less.

**Ran.** [Qualification](artifacts/night/qualify.log) regenerated all
42 sky coefficients for the 213.7 W m⁻² blackbody prescription. Time
refinement from 10 to 3 s maximum steps changed the DOP853 reference
by at most 5.98 × 10⁻¹⁰ J m⁻². The [spectral tail](artifacts/night/tails.log)
bounds omitted energy by 0.013233 J m⁻² per receiver, separately from
numerical closure within the prescribed band. The [first production
trial](artifacts/night/coarse-failed.log) rejected the coarse stage.
[Stage reconstruction](artifacts/night/stages.log) showed a spurious
temperature inversion at 56.25 s. The 28.125 s proposal preserved
the physical domain. Only the initial cold step changed.

**Independent review and disposition.** Accept only this thermal
prefix on the [reviewed source](artifacts/night/source.sha256).
The two [independent reviewers](artifacts/night/reviews.md) were
separate from implementation and verified their own findings.
`/root/nightreview` found a shared soil guard admitting exactly
freezing soil. Restored strict thaw and checked the boundary and
its next representable value. The reviewer also verified the distinct
arrival witness, storage readback, reference limits, independent
fixed-step integration and sky projection. `/root/nightqa` verified
the [input inventory](artifacts/night/inputs.sha256), source hashes,
tests and resolution of the [initial lint failure](artifacts/night/clippy.log).
After the coarse-stage rejection and lint failures, retained the
canonical stepper, separated segment rates and worker ID parsing
and checked the negative controls again. No tolerance change.

**Ran.** [14 focused tests](artifacts/night/focused.log) and all
[29 checks](artifacts/night/gates.log) passed. These include admission,
units, binding exposure, format, strict workspace Clippy, docs,
anti-evasion, A0 authority, A1 domain (1157 passed), A3 production
workflows, thermal and Stage 0 tests, and June controls including
checkpoint and failure injection. Two generation-pinned SC-PLANT
amendments cover the prefix and corrected scope note. Both retained
all authority. [Generation verification](artifacts/night/verify-generation.log)
replayed 104 transitions. [Full correctness](artifacts/night/full.log)
passed 2818 tests with 39 skipped under the existing profile. Both
hash inventories verified before and after with unchanged Git index.

Terminal changes from 630c473fe comprise eight Rust files in Direct,
native ground and the runner, three canonical contracts, two assurance
locks and two transactions, this record, night evidence and the roadmap.
Reproduce from the repository root with the package path as `p` and
`d=$p/artifacts/night`. Run `bash "$d/qualify.sh"` with the NumPy and
SciPy versions recorded in qualify.log available to .venv. The local
run used `LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu PYTHONPATH=/tmp/rme-mie`
for Python only. Run `tools/dev/develop env TMPDIR=/tmp/owp-rme bash "$d/gates.sh"`
and then the same command with `frozen.sh`. Use a writable scratch
directory and keep the index unchanged while executing. The adoption
scripts document historical transactions and require their respective
parent generations.

### May occupied clock intent

Base 630c473fe. Advance the actual occupied May owner through the first
1800 seconds of hour six. Preserve the prior result schema and bytes.
Use the existing resolved conservative solver, actual nighttime sky,
one cold ice volume, dry litter and unfrozen soil. Check for vapor
reversal and phase boundaries in an independent time integration before
qualifying the subset. Require exact custody, the clock map, a distinct
runner publication, negative controls, atomic retry, independent
reconstruction of every receiver and coupled closure to 1e-9 kg m⁻² and
1e-6 J m⁻². Require angular and spectral projection checks under
revision 23, time refinement and typed rejection outside the supported
domain. Run source admission, units, BEI, strict lint, authority,
domain, CLI, supervisor, June controls and full correctness regression.
Require two independent reviews including scientific qualification.
No C3, day success, restart extension, clipping, fallback, tolerance
change or performance gate. The sixth-hour precipitation remains a
separate endpoint obligation at 06 UTC. Reassess if the phase or
support assumptions fail.


All following operands use projected tile area with no additional normalization.

| Field | Units | Source and ownership |
|---|---|---|
| Starting state | kg m⁻² and J m⁻² | Authoritative hour-five hydraulic endpoint and arrival snow inventory |
| Final soil, litter, upper ice | kg m⁻² and J m⁻² | Authoritative revision 30 occupied owner |
| Sublimation | kg m⁻² outward | Integrated ice vapor export, authoritative mass loss |
| Surface LW, sensible, vapor | J m⁻² inward | Signed atmospheric exchange by receiver, authoritative |
| Contact and ten conducting faces | J m⁻² | Authoritative transfers into snow and downward respectively |
| SWE, temperature, age, thickness, history, cover | m, K, d, m, kg m⁻², fraction | Derived diagnostics and cover state, no extra stores |

### May first arrival results

**Ran, 2026-12-15.** The [May 1 result](artifacts/may/arrival.json)
reaches 05 UTC on the modeled RME bare-litter plot. The CLI and
supervised worker produced identical bytes. The linked caller inspected
the occupied owner. The prefix completes five Direct thermal and
hydraulic transactions, ten cover clocks and one dry arrival at second
18000. The modeled phase and point timing are prescriptions. The GFS
record supplies the integrated mass. This experiment covers no positive
duration with snow and publishes no daily result. Default activation,
C3 and restart scope are unchanged. Runtime remains non-blocking.

**Ran.** [Eight GRIB2 messages](artifacts/may/extrema.log) bind the
matched 2 m temperature extrema. Replay with ecCodes using
`artifacts/may/extrema.py 20240501` from this package. The earlier
[forcing audit](artifacts/snow-input/may-verify.log) covers the hourly
solar projection. The empty [management record](artifacts/may/management.txt)
applies only to this dated plot. The 24-hour PT carrier uses 0.00022032 m
of precipitation. The only material input consumed by 05 UTC is
0.0036 kg m⁻² with −17.540609330314524 J m⁻². The modeled dry ice
is 100 kg m⁻³. The total water residual is zero and the absolute
heat residual is 2.96 × 10⁻⁸ J m⁻² over 770 accepted thermal steps.

**Ran.** [The pre-change selector](artifacts/may/cli-red.log) failed
closed. The [first audit](artifacts/may/first-audit-failed.log)
incorrectly equated CTSM history with stored mass. SC-SNOWCOVER-001
defines history by the inverse cover curve. The corrected
[audit](artifacts/may/audit.py) checks that history separately and
counts the deposited layer exactly once. The first build warnings were
resolved by restricting internal interfaces and sharing the forcing,
daily PT and packet code. The [final replay](artifacts/may/may.log)
passed linked Direct, standalone CLI and supervised worker execution,
independent initial-state and balance checks, seven receipt mutations
and all manifest checks. Injecting EIO on the manifest link left no
committed result. Retry succeeded and duplicate publication preserved
both files. Tampering with each input class or selector left no output.
The [focused run](artifacts/may/focused.log) includes the Rust
publication test, occupied-owner refusal, changed frame, competing snow
input and altered atmospheric forcing.

**Independent review.** /root/may_review found that the public Direct
operator could accept modified caller inputs. It now compares the
complete unadvanced frame, full day and all 24 hourly operands to the
frozen scenario. The reviewer verified the correction, reconstructed
zero water imbalance and paired-face residuals, and bounded hourly
heat error at 4.63 × 10⁻⁸ J m⁻². The [initial admission
failure](artifacts/may/unbound-point.log) exposed a missing impact
binding for the embedded source. The new critical mapping and byte
comparison keep that projection bound to the reviewed product.
The [generation amendment](artifacts/may/adopt-apply.json) records
SC-PLANT-001 v35 with identical check and apply output and no invalidated
authority.

**Review closure.** /root/may_qa independently replayed all eight
extrema from the retained GRIB2 messages at node 1230876. QA flagged
the failed audit, missing disposition, warnings and lack of an automated
publication test. The same reviewer verified those corrections. The
test uses a PID-based directory, so a killed process can leave a stale
directory if the PID is reused. Both reviewers worked independently
of the authors and each other. Their [final responses](artifacts/may/reviews.md)
apply to [17 source files](artifacts/may/source.sha256) over 52565dd13.
Execution and final regression evidence are maintained by the parent.

**Ran, terminal disposition.** The [29 package checks](artifacts/may/gates.log)
passed, including A0 admission, strict binding and units, source and
authority checks, 15 surface-energy tests, 17 thermal authority tests,
1,154 domain tests, workspace lint and doctests. June 30 and the
June 22–23 pair passed publication, independent readback, restart
and fault controls. The [full workspace profile](artifacts/may/full.log)
passed all 2,815 selected tests with 39 skipped. The index and
[fixture hashes](artifacts/may/inputs.sha256) stayed fixed. The
terminal scope includes nine Rust files, one embedded point file,
three science contracts, the critical impact-map entry and the three
assurance records. The remaining changes preserve fixtures, evidence,
the package and roadmap. The previously local May analysis, metadata,
index and extraction script are included for clean-checkout replay.
Replaying `inputs/initial/extract.py` reproduced the retained JSON.
The runner uses the existing pinned development toolchain. No extra
environment pin or retained executable is required. From repository
root run the package's `artifacts/may/gates.sh` then
`artifacts/may/frozen.sh` via `tools/dev/develop env TMPDIR=/tmp/owp-rme bash`
with a writable scratch directory. The generation amendment script
records the historical parent generation and is not a replay step.

**Accepted boundary.** Only the May first arrival qualifies.
The next occupied interval, snow-day publication, full snow lifecycle
and default cutover remain open.

### May arrival implementation intent

Base 52565dd13. Integrate a closed May 1 modeled first-event prefix
through the production runner and the Direct hourly candidate. Preserve
all five complete thermal and hydraulic transactions and advance ten
cover clocks. The modeled endpoint impulse is a separate prescription
for this admitted sequence, never a relabeling of a measured event.
Use authoritative density, actual matched extrema, empty dated
management, closed source identities and signed heat. No provisional
physics, clipping, fallback, new default, C3, routing or time-budget gate.
Do not publish a partial day as daily success. Verify the first unsupported
occupied continuation and post-deposit rollback. Amend canonical authority
first, then RED, focused and negative tests, independent reconstruction,
linked caller and real CLI and worker, dual review, source admission,
BEI, unit, A1, applicable A3, full workspace correctness and strict lint.
Reassess at a scientific failure or two failed corrections. Permit bounded
infrastructure retries on verified unchanged sources. Keep the index
fixed during full regression.

Add a critical SC-NATIVEGROUND-001 impact-map binding for the exact
point projection required by independent review. Keep source equality
in the regression and exercise the low-level altered-forcing rejection.


### Snow forcing follow-on intent

Test the retained 2024-05-01 00 UTC cycle before new acquisitions. It
has a qualified RME initialization and cold precipitation hours. Apply
the four-node solar feasibility test to May sunset, keeping all node
prefixes at hours 3 through 6 within their open GRIB cells, since hours
starting 03 through 05 UTC are dark. Require exact modeled site endpoint
conservation. A disjoint node rules out that source even before phase
qualification. This diagnostic cannot authorize production use. No date
splicing, instantaneous phase assignment or new solver development.

If all four sunset bands pass, extend to all 24 hours. Require the
existing fixed endpoints and nearest-node non-solar inputs. Keep the
first two sunset prefixes and use the common fractional position for
hours 3–6. Require open cells, zero darkness, nonnegative increments
and exact six-hour conservation. Test precipitation with the adopted
caloric brackets before attempting a production adapter.

Run the dry-snow hypothesis alone through the real Direct publication
executor as a rejection test. Require the same dated column and
nonnegative rates. Use 24 dry-snow caloric calculations and zero
liquid receipts, plant-free zero root demand as a test witness and the
prior hydraulic diagnostic fixture. Only mass can enter the current
snow slot. Keep heat explicit in the source readback. Require no
commit and identical prestate on rejection. This is not an adopted
phase rule, daily PT result or an authorized bypass of the runner.

### Source-driven May rejection

**Ran.** The [May source replay](artifacts/snow-input/product.log)
passed the four-site sunset constraints for all bands. The earlier
single-node failure stands. At the four bracketing nodes and the site,
peak geometric elevation in the minute samples from 03 through 12 UTC
was below −3°. The first two prefixes stay fixed. The common fraction
within the four remaining open cells preserves the exact weighted
six-hour endpoint. The remaining three blocks use the fixed-endpoint
projection independently at each node. No replacement hours or changes
to the precision bounds. The prior identical-cycle scalar extraction
and the authenticated packing manifest supply thermodynamic variables,
longwave and precipitation. The [hourly candidate](artifacts/snow-input/point.txt)
is a model scenario only.

[Separate phase tests](artifacts/snow-input/brackets.log) evaluated
the production Harder–Pomeroy producer with each of two fixed hypotheses.
All twelve positive hours admit dry ice and all twelve reject liquid
under the existing non-supercooled bracket. This cannot measure the
phase. No runtime phase switching is authorized. Test dry snow for
the whole record. Total water is 0.22032 kg/m². The first positive
hour spans 04–05 UTC, with 0.0036 kg/m², 270.83642379836516 K and
−17.540609330314524 J/m² relative to melting ice.

[Direct rejection](artifacts/snow-input/first.log) used the real May
analysis and the existing production publication executor. A
[read-only trace](artifacts/snow-input/trace-first.log) locates the
first failure at zero-based hour 4, second 14400. Direct rejects a
positive ground snow input before proposal. The test compares the entire
frame to its original value and would fail on either publication callback.
The packet exposes only the mass. No caloric receipt is consumed, no
state commits, and no real snowy day succeeds. This diagnostic uses
the hydraulic test fixture and zero plant demand. It does not supply
a qualified PT carrier, a managed runner or observed new-snow density.

The first index download exposed a concurrent partial read. The downloader
now links a complete temporary file and compares concurrent responses
byte for byte. A clean acquisition reproduced the previous seven complete
files. For replay from the repo root, set u to this package's
artifacts/snow-input. Use the [decoder environment](inputs/decoder-requirements.txt)
only for acquisition. Run `.venv/bin/python -B "$u/product.py"` and
`tools/dev/develop bash "$u/probe.sh"` for reconstruction and Direct.
Keep this failure as the negative control for unsourced mass.

#### Independent verification of the rejection

**Ran.** /root/solar_review [refetched and verified](artifacts/snow-input/may-verify.log)
24 NOAA indexes and 96 solar messages. Separate arithmetic matched
all node constraints, exact site endpoints, hourly signs and binary64
values. The nine zero hours end at 04 through 12 UTC. The four daily
totals in beam-visible, diffuse-visible, beam-near-IR and diffuse-near-IR
order are 6.677095, 6.355770, 9.161399 and 5.494432 MJ/m².
The verification establishes a diagnostic candidate only.

**Static and ran evidence.** /root/pair_review verified the actual
ProductionDirect guard, full-frame rollback and absence of callbacks.
The first four candidate hours precede the guard. No test here establishes
rollback after snow mutation. The reviewer requested explicit assertions
in the bracket comparison. The corrected test requires twelve positive
hours, a typed incompatible bracket for each liquid hypothesis and a
positive receipt for each dry-ice hypothesis. It compares the entire
transcript to the retained values. The initial build attempt encountered
the shared heavy command lock. [The terminal probe](artifacts/snow-input/probe.log)
identifies its sources and linked libraries. On recheck /root/pair_review
confirmed all twelve discriminators, the observed sequence of four bare
hours and the rejection at second 14400, and the exact frame comparison.
No Rust production change,
contract amendment or acceptance of snow follows from this experiment.

### Next production boundary

Use the [cutover roadmap](../../ROADMAP.md#delivery-order). The adoption
package owns [dry continuation and restart](../20261210-native-ground-default-adoption-001/package.md#june-2223-continuation-and-recovery).
Use the May 16 UTC state as a regression case for the continuous
runner's first melt transition. The
[conditional screen](artifacts/daylight/forward.log) starts from the
actual 16 UTC stores. Under a dry prescription for hour 17 it adds
0.03168 kg m⁻² at 270.6824 K and retains covered mass in range.
An hour 18 trial crossed the cold limit about 846 s after 17 UTC.
That trial time is not a solved event. The [screen](artifacts/daylight/forward.py)
does not qualify phase or run hydraulics. Verify the hour 17 donor
and cover, locate the first zero of cold content with independent
refinement, and test the matched thermal and material transition
before admitting positive-duration melt. Preserve prior May and June
results. Keep unsupported mixed or wet states typed and unpublished.

**Cutover incomplete. Runtime remains non-blocking.** The
[June plant-free job](#connected-june-results) runs 24 hours through
Direct and now [publishes the native daily result](../20261210-native-ground-default-adoption-001/package.md#native-daily-result). [Discrete arrival](#dry-arrival-results)
now creates a dry snow layer and one or two thermal volumes after a
bare half-hour. The runner test and external caller supply that separate point
event. The actual June job remains snow-free.

[Clock-start contact](#clock-start-thermal-contact) handles complete
melt when the covered inventory qualifies for the common node.
[Draining melt](#draining-melt-results) now locates exhaustion,
transfers water and energy, and finishes the bare remainder for a
manufactured unresolved ice store on the June first half-hour.
The largest test case melted in 0.156186223 s. Independent reviews
and 2,801 full-profile tests passed. This separate entry uses fixed
dry-ice optics and the validated June column.

The [one-volume deposit](#carry-results) and [two-volume melting
case](#two-volume-results) now cross the forcing boundary, reach the
common node, exhaust and continue bare through 7200 s. Both use
prescribed arrivals and the real June input builder. The two-volume
case requires both stores at the melting point. The full regression
passed 2,806 tests. Cold two-volume gradients, surviving common-node
ice, refreeze, reverse transfer and snow-day publication remain guarded.
Codex holds
[delegated project authority](../../standards/bounded-agent-execution.md#delegated-project-authority)
to resolve these dependencies and execute follow-on work.

## Owner direction and disposition

**Partial implementation. Runtime remains non-blocking.**
[The June plant-free experiment](#connected-june-results) now reaches
the real 24-hour Direct consumer from both the hillslope CLI and
the watershed supervisor. Its independently reconstructed balances
close. The original typed publication rejection remains on the legacy callback.
The [finite-depth photon comparison](#photon-comparison-and-independent-review)
rejects the earlier hemispheric approximation. The new
[discrete-ordinates reference](#dry-grid-results) passes both angular
resolutions and the independent sampling check on the seven-wavelength
dry grid. The [revised sensitivity](#seven-line-sensitivity-and-bare-energy)
confirms that total longwave flux alone leaves snow absorption
underdetermined. The [dry broadband experiment](#dry-broadband-results)
passed using an explicitly prescribed blackbody spectrum.
[Wet grain carry](#wet-nir-results) passed a
prescribed near-infrared melt and refreeze check. The [wet thermal
comparison](#wet-thermal-results) resolves a shift in heat between
snow and litter at melting. The sign of the total change remains
uncertain. [Remaining holds](#remaining-scientific-and-integration-holds)
still prevent production adoption.

The owner requested this package on 2026-12-12: "i've already dispositioned the
runtime as non-blocking. scaffold work-packge for fresh agent to complete the
qualified inputs, zero-snow thermal composition blockers". **Runtime is already
dispositioned as NON-BLOCKING.** This specific owner direction takes precedence
over conflicting inherited runtime-prerequisite guidance for this work. The predecessor agent incorrectly reinstated a
runtime blocker. That interpretation is superseded. Retain cost observations and
original targets as information; do not gate this package or adoption on meeting
them, reopen that owner decision, or divert into an optimization campaign.
Scientific validity, conservation, source qualification, and truthful claims remain
required. Runtime disposition does not relax those requirements.

Objective: deliver qualified, source-traceable native parameter/state/forcing
inputs through real runner/Direct builders, and complete the canonically selected,
independently reviewed unresolved-snow/litter thermal composition through creation,
resolved-snow remapping, and exhaustion. Finish working producers and consumers,
not just another inventory, proposal, or disconnected demonstration.

Start in `/workdir/openWEPP-ecohydrology-reset`, **not** ambient
`/workdir/openWEPP`. Branch `main`, base
`94e8cef7c0f52dcf1b60035af2a45af31a7d16e9`, substantial retained dirty/untracked
work. Verify actual state; preserve unrelated work. No branch change, commit, or
push is requested. This package is the maintained record for these blockers;
the [adoption package](../20261210-native-ground-default-adoption-001/package.md)
retains the broader cutover obligations and historical evidence.

## Starting source and recoverable evidence

The working source was restored to accepted **parameter-provider r5**, not the
unfinished growth draft. In the predecessor's `artifacts/` directory:

- `native-parameter-provider-freeze-20261212-r5.json` and `.tar.gz`: 47 source/input
  files, exact-base recovery; dual reviewed provider. Full run
  `fbb8b23e-305c-45bd-b060-dfbd5b38517c` passed 2778/2778, 39 skipped.
- `native-parameter-provider-r5-root-checks-20261212.json`: authority and full
  regression commands/results. Matching source can reuse scoped evidence;
  it does not qualify new inputs or snow coupling.
- `native-provider-tested-checkpoint-restoration-20261212.json`: restoration
  verification and exact growth-overlay recovery instructions.
- `native-growth-carry-quality-source-r3-20261212.tar.gz`: preserved four-file
  unfinished overlay, SHA256
  `fdc760d0d71784d0c9c7ca005d518d4cfdcf417ecbb7e595f8a068a08aa672be`.
  Limited carry/source/replay review and two focused tests passed; actual
  residue/no-transfer admission, callbacks, full fixture conversion, restart,
  and full regression did not close. Do not apply it wholesale or call it accepted
  production integration. Reuse only what is needed and verify the resulting join.

Retained production components include native thermal/floor evolution, conservative
hourly caloric transport, shared WB14 hydraulics, native PMET/cap planning, daily
native custody, management-derived initial biology, and restricted external
precipitation calorics. Default remains legacy Direct; public native publication
is guarded. Existing component tests are not normal caller qualification.

## Authority and existing approvals

Follow the [package guide](../AGENTS.md),
[kernel preparation standard](../../standards/kernel-work-package-preparation.md),
[science obligations](../science-obligations.md), and
[validation strategy](../../standards/testing-and-gate-strategy.md).
Read affected canonical definitions, equations, units, guards and dependencies
before edits, rather than loading the predecessor's entire chronological record.

| Mechanism | Canonical entrypoint / relevant scope |
| --- | --- |
| Native receiver and transfers | `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md`; current parameter/caloric domains, hourly ownership and closure, INV-016/018 |
| Accepted parameter provider | `docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md`; whole-layer hydraulic declaration, immutable RME singleton, model-derived limits and OPEN gaps |
| Precipitation calorics | `docs/specifications/science-contracts/contracts/SC-PRECIPCALORIC-001.md`; prescribed non-supercooled rain/dry snow, producer scope versus receiver scope |
| Hydraulic/source semantics | `docs/specifications/science-contracts/contracts/SC-SOIL-001.md` and `SC-INFILE-SOIL-001.md`; corrected porosity/FC/WP, D-SOL-004, G-SOL-012, SOL-GAP-001; inspect actual producer requirements |
| Radiation and boundary producers | `docs/specifications/science-contracts/contracts/SC-CLIMATE-001.md`, `SC-VEGETATION-001.md`, and affected snow-energy constitutive authority |
| Snow history | `docs/specifications/science-contracts/contracts/SC-SNOWCOVER-001.md`; fixed 1800-s clock, begin/complete chronology, source history and atomic ownership |
| Shared thermal composition | `docs/specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md`, revision 3 and OBL-LANDSURFACEENERGY-P-006; `SC-SNOWENERGY-001.md`, resolved thermal volumes and revision 14 / OBL-SNOWENERGY-P-010 |
| Biological/material interface | `docs/specifications/science-contracts/contracts/SC-PLANT-001.md`, INV-042/043; read when touching shared state/material custody |

Existing owner approvals persist: snow-cover history; rain-capacity and conservative
hourly transport; native PMET/frozen cap; development and independent review of a
CTSM-style common thermal node for unresolved snow/native litter with conservative
area/material transfers and resolved-snow remapping; the restricted Harder-Pomeroy
external producer with its bounded solver exception; and the bounded RME parameter
provider using CLM5 thermal properties, retention through qualified FC/WP, and
Napoly generic litter. Do not request those approvals again.

Resolve the current snow HOLD through source-backed canonical selection and
review before dependent production implementation. The HOLD is the problem this
package must resolve, not a reason to stop at rediscovering it. Existing bounds
against unapproved new empirical methods/solvers, fallback chains, tolerance
relaxation, and C3 expansion persist. If a genuinely additional scientific choice
is indispensable, prepare the exact equations, source/parameter domain, candidate
producer, alternatives, and affected invariants for the smallest owner decision;
continue independent authorized work meanwhile. Routine adapters, contract
completion within adopted methods, source threading, and rollback repairs do not
need renewed permission.

## Qualified-input workstream

Start with Reynolds Mountain East Douglas Fir NRP1, profile `IERCO00TW`, ten
contiguous intervals from 0 to 1.42 m. Reuse the prior review of all 14 repository
snow datasets; the owner knows no additional site and has already supplied the
Reynolds archive. Do not ask them to repeat that search or upload again.

Retained inputs live under
`docs/work-packages/20261210-native-ground-default-adoption-001/inputs/data-review/`:

- `rme-owner-20261211/douglas-fir-nrp1-selected-inputs.json`, SHA256
  `bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929`.
- Owner ZIP `Dataset_for_Soil_Properties_of_Reynolds_Mountain_East_a_Subcatchment_of_Reynolds_Creek_Idaho_Patton_03072019.zip`,
  SHA256 `5b84775f94b0a6d3b742a449e642d04caa2d22348ca753a89ac34782280f8fb4`.
- `sources.json`, `reynolds-recovery.json`, `reynolds-soilmoisture.zip`,
  `reynolds-soiltemperature.zip`, and acquisition/extraction receipts.
- Mandan soil observations and NCSS responses; GFS surface-flux index/acquisition
  records; CFSR metadata. Catalogs and nearby stations are leads, not qualified
  values for this pit. Inspect actual bytes and support before binding.

Build a compact operand-lineage table here before implementation: each consumed
field, units, area/volume/layer support, time support, source/version, producer,
uncertainty/limitations, and authoritative versus diagnostic role. Resolve:

| Input family | Current gap and required completion |
| --- | --- |
| Hydraulic/material parameters | Qualified whole-layer porosity, absolute FC33/WP1500, and the CEC/conductivity/anisotropy operands actually required by the selected normal hydraulic producer. Bind the approved thermal/retention provider to that producer with explicit coarse-fragment/entrapped-air convention and layer mapping. |
| Initial column | Actual site/depth/time-bound mass-temperature or mass-enthalpy state, including litter and phase; otherwise an explicitly adopted, reviewed initialization prescription. Preserve caloric identity, physical domain and conservative remap; no cold-start alias or zero default. |
| Atmospheric/radiative forcing | Actual payloads and complete chronology: four-band direct/diffuse shortwave, longwave, meteorology, canopy/boundary inputs, precipitation phase and supplied enthalpy. Resolve wavelength bands, accumulated versus instantaneous fields, time zone/intervals, height/spatial support and missingness. Wire H&P only within its approved domain. |
| Real consumption | Runner intake/builders -> native parameter/initial column/hourly packet -> actual Direct consumer and shared watershed hillslope-job entry. Preserve typed rejection of missing or incompatible operands. Do not let a declared tuple or synthetic test fixture qualify production data. |

Specific traps: RME coarse-particle density is not whole-soil density; electrical
conductivity is not hydraulic or thermal conductivity. Selected bulk densities
include measured and published modeled values; preserve that distinction. The
unbounded litter row contains 2.55 kg C/m2 while generic Napoly dry litter mass
is 1.35 kg/m2: do not claim the prescription represents observed litter inventory.
The terminal 1.42-1.52 m row is excluded. Rosetta parser custody is not authority
to replace FC/WP; current Saxton frozen-conductivity scope is not a water-potential
producer. Preserve supplied decimal thickness literals rather than redefining
them through binary endpoint subtraction.

Choose and qualify a usable source route; do not merely repeat the missing-field
list. Pursue accessible datasets/providers and existing canonical producers first.
A different repository site may be justified by actual source completeness, but
must not silently broaden the singleton RME provider or relabel its qualification.
Separate model-derived provenance from empirical site validation; lack of unique
calibration must not stop authoritative implementation/readiness work.

## Zero-snow thermal-composition workstream

Retain accepted snow history: one fixed 1800-s physical clock; when prior drainage
and new snow are zero, positive-snow cover can persist; current drainage acts on
the next clock; vapor loss does not reset cover/history; exact material exhaustion
resets through the joined transaction. Do not force cover to zero as mass tends
to zero, replay history on numerical substeps, or insert epsilon snow.

The concrete unresolved limit is `S -> 0+` at fixed `f > 0`. A common temperature
alone does not remove the opaque-tile longwave difference
`f * (epsilon_snow - epsilon_litter) * (sigma*T^4 - LW_down)`.
Qualify a finite-depth radiative/thermal composition that reaches the bare-litter
limit while preserving the accepted history and actual material/energy state.
Equal emissivities, restricted illumination, a scalar spectral rescale, or lost
energy are not substitutes for that proof.

Retained primary references: the predecessor's `inputs/data-review/` contains
`thermal-optics-source-acquisition.json`, Warren-Brandt ice optical constants,
Warren/Dozier papers and CTSM source extracts. The
`20261208-joint-ownership-authority-refreeze-feasibility-001/artifacts/primary-sources/sources.json`
manifest locates retained CLM5, Napoly and related literature. Consult the
predecessor's targeted snow-boundary notes for prior findings, not as replacement
authority. A spectral candidate still needs qualified material/grain/temperature/
wetness optical products, incident thermal spectrum including canopy, and litter
response/tails. A source-backed finite-depth broadband alternative may be evaluated;
spectral resolution is not a mathematical requirement. Raw optical constants and
scalar DLWRF alone do not qualify either route. Do not start a new optical solver
campaign without resolving the inherited solver boundary.

Complete the selected equations, regimes, parameter domain, caloric conventions,
area mapping and guards in the owning SC contracts, with independent review.
Then implement the unresolved common thermal node and conservative transfers into
and out of resolved one/two-volume snow. Resolve both named promotion HOLDs only
with their actual scientific obligations satisfied, not by editing status alone.
Preserve supplied signed enthalpy across unequal caloric laws; material enthalpy
and non-material unallocated energy remain distinct exactly-once receipts.
Localize exhaustion, commit its transfer, rebuild the boundary, and integrate
only remaining time. Refreeze/solid overflow, changing covered area, late snowfall,
and rollback must retain full material/energy/source/clock custody.

## Connected execution, review and acceptance

1. Verify restored source and retained inputs; record each gap's real producer
   and the chosen completion route. Start authorized acquisition and source
   qualification immediately. Document any genuinely new scientific decision
   precisely; do not stall both workstreams on a routine missing adapter.
2. Settle canonical input/composition authority and independent reference cases.
   Freeze scientific predicates, data roles and tolerances before measurement.
   Add contract-derived tests and retain genuine pre-implementation failures;
   distinguish structural RED, behavioral RED, and retrospective experiments.
3. Implement producers and necessary production/transaction adapters. Use the
   existing Direct and snow owners. Do not substitute another planner, isolated
   parameter API, test-only caller, or repeated scaffolding return for delivery.
   Complete dependency plumbing required for these consumers; broader growth,
   vegetation transfer and full restart/default rollout remain explicit adoption
   obligations, not reasons to claim these blockers closed prematurely.
4. Demonstrate a source-qualified initial state and forcing stream reaching the
   actual consumer, with ordinary hillslope entry and shared watershed job-path
   evidence. Prove units/support/provenance and independent mass/enthalpy balances.
   For snow, test exact zero, small positive mass at fixed positive cover, creation,
   exhaustion within an interval, refreeze, resolved/unresolved remapping and
   area changes. Include unequal caloric laws, nonzero unallocated energy with
   zero liquid, duplicate/wrong-basis receipts, missing optics/forcing and late
   failure rollback. Reconstruct balances independently of producer calculations.
5. Obtain two independent complementary correctness and QA reviews; authors and
   material design advisers cannot review their own design. Same reviewers verify
   fixes. Orchestrate concrete bounded deliverables with one source writer; use
   the package's standard model/concurrency routes and minimal task packets.
   Two failed correction cycles/60 active minutes trigger internal reassessment,
   not automatic owner handoff. No new owner hard time/run cap is imposed here.
6. Run applicable A0/A1/A3, unit/BEI, focused/domain and real consumer checks under
   the testing strategy, plus formatting, strict affected/all-target lint, and
   immediate full-workspace correctness for critical physics/transaction changes.
   Exact terminal source must receive required closure gates. Run anti-evasion and
   auth11 guards when external suite posture/cohort/required bindings are touched.
   Runtime results are informational and cannot convert a scientific PASS to HOLD.

Acceptance requires both working input consumption and reviewed continuous
zero-snow composition with conservation, domain guards and authentic execution
proof. A source inventory, analytical common-temperature argument, or passing
synthetic component tests alone cannot close either blocker. Record broader
adoption dependencies separately; do not claim complete all-weather/default
adoption while actual growth/material ownership/restart obligations remain open.
Initial readiness: `science_implementation_status=NOT_IMPLEMENTED` for the missing
input joins and `AUTHORITY_MISSING` for the unselected zero-snow composition
(accepted components remain implemented);
`calibration_evidence_status=NOT_CALIBRATION_READY`;
`identifiability_status=NOT_ASSESSED`. Reconcile applicable readiness obligations
as execution progresses, with prospective DIAGNOSTIC_ONLY/CALIBRATION/
INDEPENDENT_VALIDATION data roles. This package does not demand empirical site
calibration as a precondition for every authoritative model-derived prescription.

## Execution and evidence safeguards

Use `tools/dev/develop env CARGO_TARGET_DIR=<current-source-target>
TMPDIR=<scratch> cargo ...`, with `env` after the wrapper; repo Python is
`.venv/bin/python`. Use nextest for ordinary test execution. Each isolated source
copy needs its own target directory; a prior shared-target retrospective replay
made later build attribution unreliable. Earlier accepted r5 evidence predates
that incident. Never overwrite a failed log with a later result or report PASS
without inspecting exit, selected-test count and actual summary.

Do not mutate a frozen running tree. Preserve exact source/base and necessary
inputs before correction or cleanup; temporary source is not durable custody.
Do not directly run a mutating formatter on include fragments: it previously
caused broad unrelated churn. Use the repository formatting workflow and inspect
the actual diff. Retain source/data/reference evidence under the owning package;
link predecessor assets instead of copying or deleting them. Track required Nix
pins and cache release conditions under the bounded-execution standard.

First fresh-agent action: verify the r5 snapshot and acquisition manifests,
inspect the relevant canonical input and zero-snow obligations, then record the
concrete producer/composition completion routes and start the first authorized
acquisition or implementation step. Do not reopen runtime qualification.

## Scaffold verification

Ran documentation link/path and retained-asset checks, active/catalog routing
checks, and `git diff --check`: PASS. Verified all 47 accepted r5 source/input
hashes remain unchanged. No Rust tests or new scientific runs were executed for
this documentation-only preparation; implementation and package acceptance are
still pending the fresh agent's execution.

## Execution 2026-12-12

IN PROGRESS. Verified main at the stated base, 47/47 r5 paths and both named
RME digests. Preserving the dirty tree. Runtime remains non-blocking.
First checkpoint covers actual GFS byte extraction and RME hydraulic producer
compatibility, alongside finite-depth broadband literature qualification.
Use the scope, checkpoints, checks and reassessment rules above, one authentic
connected run with the specified controls after focused checks and review.
Stop dependent production changes at unapproved scientific choices. Retain
diagnostic data separately from scientific acceptance. No default switch.

### Operand lineage and checkpoint predicates

Intent is implementation. The atmospheric and initial-state acquisition below
is DIAGNOSTIC_ONLY. No calibration or independent validation use. Preserve
original messages or hashes, time support, grid and missingness. For the
initial water diagnostic require intact indexed records, common nearest cell,
unfrozen T, total equal to liquid, and exact decimal overlap closure on 0–1.42 m.
No test of hydraulic admissibility follows from this arithmetic.

| Operand and units | Basis and time | Source, producer and limits |
| --- | --- | --- |
| dz m, C kg/m², sand/clay %, gravel vol %, SOM mass % | ten pit layers, 14 July 2015 | Patton archive, NAD83 UTM 11N, curated r5 thickness and thermal inputs authoritative only per SC-NATIVEPARAM. Gravel and SOM diagnostic pending method review. No density substitution. |
| phi, FC33, WP1500 m³/m³, vertical Ks m/s, lateral ratio, CEC | total bulk layer including air, static | Normal WB11 projection and SCON need separate qualified inputs. INV-SOIL-018 startup splits 0.2 m layers and cannot preserve this grid. No qualified tuple. |
| soil T K, total and liquid volume fractions, SWE kg/m², snow depth m, skin T K | GFS analysis 20240501 00 UTC, Gaussian grid, four depth cells | NOAA sflux f000, ecCodes, diagnostic overlap only. Skin and intercepted canopy water have no litter identity. No litter W/I kg/m² or H J/m² measured. |
| direct and diffuse VIS/NIR, LW W/m², precipitation kg/m²/s | GFS surface, forecast cycle as above, cumulative means reset every six hours | Recover hourly integrals by adjacent differences within each block. Require complete finite nonnegative fields without clipping. Spectral, canopy and spatial transfer remain unqualified. |
| T K, q kg/kg, wind m/s, pressure Pa | 2 m, 2 m, 10 m, surface respectively, forecast instants | GFS grid model, no interval or canopy equivalence. H&P needs prescribed phase and qualifying humidity, no calendar or phase inference. |
| floor and grain optics, area fraction, material and heat receipts | tile and covered area, fixed 1800 s cover history, signed J/m² and kg/m² | SC-SNOWCOVER begin/complete and LSE v3 / SNOWENERGY v14 draft. No grain distribution, wetness optics or litter spectral product in the pit data. |

Selected diagnostic route uses f000 and contiguous f001–024 from the same
cycle. Forcing acquisition assigned to /root/forcing. Read-only /root/soil
traced the typed WB11 projection at 00_builders_and_authority.rs:960 and the
biology-only constructor at 05_runner_execution_and_outputs.rs:397. Native
column admission at 00_core_frames.rs:1728 requires complete parameters and
state. SC-NATIVEGROUND hourly custody, SC-NATIVEPARAM open obligations and
SC-PRECIPCALORIC INV-002/003 exclude passing arbitrary declarations through.

### Conditional reference cases before production

Freeze exact rational equality for the following algebraic checks, with all
optical coefficients and node states ASSUMED_FOR_EXECUTION. These are
independent conservation constraints on any proposed model. No fit, optical
depth-to-mass relation or numerical tolerance is selected here.

For a symmetric diffuse slab with reflectance r, transmittance t and
absorptance a=1-r-t, let L be downwelling flux and B the common blackbody
flux. For litter emissivity e, solve the two linear balances
D=tL+rU+aB and U=eB+(1-e)D at the lower interface. The top flux is
R=rL+tU+aB. Require L-R=a(L+U-2B)+e(D-B), including the underside emission.
For the nonsingular domain 1-r(1-e)>0, subtract B in both equations to get
`R-B=[r+t²(1-e)/(1-r(1-e))](L-B)`. Thus r→0,t→1 implies the bare limit for
every finite L and B at fixed cover. Opaque unity snow remains a negative
control. This proof makes no assumption that an actual product reaches
those limits. Solar application would require directional response too.

Check remapping by independently summing tile inventories before and after
area redistribution and layer collapse, signed donor energy at unequal
heat capacities, and distinct zero-liquid heat. No synthetic test implies
production activation, chronology or qualified optics.

### Decision boundary and source evidence

At this checkpoint three choices awaited owner direction. The later
authorizations and qualification results supersede this shortlist. The existing CTSM common-node development
approval, bounded H&P solver and r5 thermal prescription stand.

1. Model the singleton hydraulic branch using [Saxton and Rawls
   2006](https://www.atmos.illinois.edu/~sshu3/model/saxton2006.pdf), Table 1,
   equations 1–3, 5, 15–16, 18 and 21–22. Use sand and clay fractions and
   fine-earth loss-on-ignition SOM percent (archive MetaDATA). For the
   saturation regression, the signs +0.278 S and −0.018 S OM follow
   [ADOT Appendix B §B.3.1.2](https://azdot.gov/sites/default/files/2019/07/2014_adot_hydrology_manual_appendix_b.pdf)
   and frost_entry.rs:222. Do not use the frost branch's WP floor.
   For matrix saturation p, FC x, WP y and observed gravel volume v propose
   (phi,FC,WP)=(1-v)(p,x,y), B=ln(1500/33)/ln(x/y),
   Ks=1930(p-x)^(3-1/B)·2(1-v)/(2+v) mm/h. This treats gravel as impermeable
   and uses the volume form of the random-inclusion correction. Retain total
   pore volume without further air discount. Require finite 0<y<x<p<1,
   0≤v<1, positive conductivity. Proposed isotropy ratio 1 and no SCON/CEC
   on this branch are new assumptions. Bind to WB11/14 only after amending
   SC-SOIL INV-015/017 and SC-NATIVEPARAM. The alternative requires measured
   hydraulic inputs and a qualified grid-preserving projection. The archive's
   measured and modeled bulk densities remain separate and unused.
2. [Analysis](inputs/initial/analysis.json) uses the nearest regular Gaussian
   grid point at 1770.14 m, 3.726 km from the 2053 m pit. The four cells
   contain unfrozen water. Their exact overlaps yield 414.36 kg/m², with
   0.303 m³/m³ at depth. The bottom interval has 60.45% gravel, so that
   value would require matrix porosity at least 0.303/0.3955 ≈ 0.766.
   No clipping is admissible. Proposed model start uses M_i=1000 dz_i FC_i,
   and the analysis T on each overlap. Sum each overlap's SC-NATIVEGROUND
   all-liquid enthalpy using target thermal properties, then invert once per
   layer. Prescribe dry Napoly litter at analysis skin T=282 K (explicit
   scenario only). No observed litter, site equivalence or equilibrium with
   the grid is implied. Alternative is a time-matched pit and litter profile.
3. Evaluate a new geometric grey approximation only if authorized. Under
   independent random opaque convex grains, projected area/mass is SSA/4
   for isotropic orientation. Proposed vertical depth u=SSA·S/(4f) for
   tile ice S kg/m², f>0 and finite externally supplied ice specific surface
   area SSA m²/kg. A purely absorbing geometric screen would have r=0,
   t=2∫₀¹ μ exp(-u/μ)dμ. Then 0≤1-t≤2u by 1-exp(-x)≤x. This gives the
   transparent endpoint without changing the cover clock. The [TARTES
   documentation](https://snow.univ-grenoble-alpes.fr/tartes/tartes_scientific_doc.pdf)
   motivates the projected-area construction only. It does not validate
   thermal opacity, independent packing, wet grains or an SSA product.
   No new solver, empirical coefficient or extension to sunlight is assumed.
   The spectral alternative needs the missing wavelength-resolved inputs
   in the original brief. Neither route yet satisfies P-006/P-010.

Forcing source finding: [CCPP GFS radiation output definitions](https://dtcenter.ucar.edu/GMTB/v6.0.0/sci_doc/_g_f_s__r_r_t_m_g.html)
include UV in VIS. [CCPP physics v6 source](https://github.com/NCAR/ccpp-physics/blob/87d4b6c3ffd4cd4ab2ed7e5b5a2cb3c52f7f350b/physics/radsw_main.F90#L3130-L3146)
lines 367, 452, 3130–3146 and 3905–3920 split band 24 (12850–16000 cm⁻¹)
equally into both groups for each angular component. This is reference
implementation evidence, not an exact operational build attribution. The
four fields cannot identify a sharp 0.7 µm split, sub-canopy flux or the
five separate bands in the predecessor proposal. No C3 expansion.

### Execution evidence and readiness

[Source verification](artifacts/verify_sources.py) with repo Python passed
[all retained manifests checked](artifacts/sources.log). Total bulk density
is measured in layers 2, 5, 7 and 9 and modeled in 1, 3, 4, 6, 8 and 10
(one-based). Neither density supplies hydraulic observations.
[Initial reconstruction](inputs/initial/extract.py) uses the stored index
and byte range in inputs/initial with Python eccodes 2.50.1, eccodeslib
2.50.0.34 and pyproj 3.8.0 installed into an isolated import directory.
[Exact reference](artifacts/reference.py) ran with repo Python and passed
[90 radiative cases and inventory checks](artifacts/reference.log).

Ran from checkout root with tools/dev/develop env, CARGO_TARGET_DIR under
/workdir/.cache/openwepp/targets/ (rme-1212 for admission and the existing
openWEPP-ecohydrology-reset-7d17adb821c3 checkout target for nextest),
TMPDIR=/tmp/owp-rme. No frozen experiment or additional environment pin.
The package retains evidence locally through qualification.

- [Authority](artifacts/authority.log) — bash tools/release/check_science_contract_admission.sh
  --base-ref 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9 --worktree passed.
  Repo Python tools/release/check_sc_unit_compliance.py --path passed for
  NATIVEPARAM, NATIVEGROUND, PRECIPCALORIC, SNOWCOVER, SNOWENERGY and
  LANDSURFACEENERGY. tools/check_sc_binding_exposure.py --strict passed
  for the first four and failed for the last two (2 and 10 issues).
  Draft status and classification fail on both. LSE also nests eight
  non-index rows in BEI scope. Admission does not promote either draft.
- [Components](artifacts/components.log) — cargo nextest run -p
  openwepp-hillslope-orchestrator -p openwepp-meteorology --test
  native_parameter_provider --test native_public_packet --test
  precipitation_caloric --status-level fail passed 16/16, none skipped.
- [Guards](artifacts/guards.log) — cargo nextest run --test
  advisory_linter_authority_contract --test auth11_required_suite_obligation_guards_contract
  --status-level fail passed 10/10, none skipped.

| Readiness obligation | Disposition and evidence |
| --- | --- |
| Typed parameters | BLOCKED. SC-NATIVEPARAM lacks a qualified hydraulic binding and optics. |
| Observation operator | BLOCKED. inputs/initial/analysis.json covers grid water, no site litter or flux comparison. |
| Deterministic candidate | BLOCKED. SC-NATIVEGROUND has no qualified connected start. |
| Objective reconstruction | BLOCKED. No paired observations in the operand table. |
| Sensitivity | BLOCKED. artifacts/reference.py varies optical assumptions only. |
| Identifiability | BLOCKED. The source evidence cannot separate grain, illumination and litter effects. |
| Boundary and failure reporting | BLOCKED. artifacts/authority.log retains failures, no joined event runs. |
| Equifinality and uncertainty | BLOCKED. No admitted candidate family or joint observations. |
| Synthetic recovery | BLOCKED. Conservation witnesses exercise no parameter recovery. |
| Additional data inventory | PASS. Operand lineage and decision boundary above include support and missing products. |

For forecast reconstruction, check every hour against retained forecast
windows and report exact decimal integrated totals from each block endpoint.
Report any negative reconstructed component even at night. No negative
tolerance or inferred phase. Check the pinned CSV against the initial grid.

### Forecast result and independent review

Ran first extraction of 288 NOAA GRIB messages, 12 fields per hour.
[Independent decimal reconstruction](artifacts/check_day.py) reports
[negative hours](artifacts/day-first.log) in the reconstructed hourly
means. Hour 4 includes floating-point-scale negatives. Hour 5 beam NIR
is −0.024 W/m² and diffuse UV+VIS −0.008 W/m². Hour 6 diffuse NIR is
−0.008 W/m². Hour 23 PRATE is approximately −4×10⁻⁷ kg/m²/s despite a
positive 0.22032 kg/m² daily total. No inference about the exact cause
of these differences. Reject this cycle for native admission. The initial
extractor's CPOFP probability label is incorrect. An instantaneous percent
frozen field, including out-of-range −50 when some reconstructed hours are
wet, cannot partition interval mass. H&P was not applied. An alternative
requires independently supported interval products, compatible spectral
definitions and canopy geometry. Shifting a negative mass to another hour
would change the prescribed receipts.

Recreate the decoder with [pinned dependencies](inputs/decoder-requirements.txt)
in a new disposable directory, keeping the checkout venv unchanged. Run from
checkout root (forecast replay requires NOAA network access and a separate
output copy to preserve original evidence).

```sh
p=docs/work-packages/20261212-native-inputs-snow-composition-001
decoder=$(mktemp -d)
.venv/bin/python -m pip install --target "$decoder" -r "$p/inputs/decoder-requirements.txt"
export PYTHONPATH="$decoder" LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu
.venv/bin/python "$p/inputs/initial/extract.py" | cmp - "$p/inputs/initial/analysis.json"
.venv/bin/python "$p/artifacts/verify_sources.py"
.venv/bin/python "$p/artifacts/reference.py"
# Both diagnostic audits must return 2 with REJECT, never a decoder error.
.venv/bin/python "$p/artifacts/check_day.py" --first
.venv/bin/python "$p/artifacts/check_day.py"
```

Independent correctness review by /root/correctness (rust_code_reviewer,
read only, initial and conditional checkpoint, forecast excluded). Original
verdict and findings:

> No blocking correctness findings for the bounded checkpoint.
>
> Static: The conditional slab-radiation identity and transparent-limit derivation in `artifacts/reference.py` are algebraically correct. The remap, unequal-caloric receipt, and zero-liquid heat examples conserve their stated operands.
>
> Ran: Reproduced all 90 radiation cases and energy witnesses. Replayed `inputs/initial/extract.py`; output matched `analysis.json` byte-for-byte. The retained GRIB hash, 18 indexed records, common grid cell, 1.42 m overlap, unfrozen total=liquid values, and 414.36000 kg/m² water closure were confirmed.
>
> Residual risk and missing tests:
>
> - Optics remain `ASSUMED_FOR_EXECUTION`; no qualified snow mass/depth/grain/wetness-to-optics relation, directional response, canopy spectrum, or tolerance exists.
> - Initial data are `DIAGNOSTIC_ONLY`; no litter `W/I/H`, soil enthalpy projection, or qualified hydraulic tuple is established.
> - LSE v3 and SNOWENERGY v14 remain draft/BEI-invalid with explicit promotion holds.
> - Forcing chronology, actual consumer path, contract promotion/dual review, and production conservation/rollback evidence remain outstanding.
> - The decoder environment under `/tmp/rme-decoder` is nondurable; later closure should record durable dependency/replay custody.
>
> Verdict: approve this diagnostic/algebraic checkpoint only. The package remains in progress and is not ready for production integration, activation, qualified-input acceptance, or closure.

The corrected NOAA extraction ran via
`.venv/bin/python "$p/inputs/gfs/extract_rme_gfs_sflux.py"` with the
decoder environment above. It writes directly beside the script, so replay
in an isolated copy. First receipt stored unchanged in
`inputs/gfs/first/original-receipt.json`, alongside an annotated receipt
with the relocated path. The revised extract includes individual message
hashes, byte ranges and missing-value flags. [NOAA Table 4.2-1-1](https://www.nco.ncep.noaa.gov/pmb/docs/grib2/grib2_doc/grib2_table4-2-1-1.shtml)
identifies CPOFP. [Decoder reinstallation](artifacts/decoder-replay.log)
in a fresh directory reproduced the initial JSON exactly. The first
[relocation replay](artifacts/day-first-replay.log) and corrected
[day audit](artifacts/day-final.log) both exited 2 with REJECT, as
required for the known negatives. Both validate index digests, hourly
support, UTC timestamps and payload digest. The [anti-evasion check](artifacts/antievasion.log)
passed via bash tools/release/check_authority_suite_antievasion.sh.

Independent QA by /root/qa (rust_qa_reviewer, read only). Original response
before relocation and rejection fixes:

> Findings
>
> - **Blocking — `artifacts/check_day.py:9-13`; `inputs/gfs/first/*-provenance.json:217-219`.** The relocation leaves the retained day checker non-reproducible: it still reads `inputs/gfs/<prefix>`, while both artifacts are now under `inputs/gfs/first/`; provenance’s `payload.path` is likewise stale. I ran it: `FileNotFoundError`. The pinned CSV’s SHA-256 does still match the recorded digest. Update/re-run the checker and record the new successful result before treating this evidence cut as accepted.
>
> - **Blocking for any claim that the first forecast is admissible/nonnegative — `artifacts/check_day.py:43-46`; `artifacts/day-first.log`; `inputs/gfs/first/*.csv`.** The diagnostic correctly exposes negative reconstructed hourly components at hours 4–6 and 23, including material values: NIR beam −0.024 W/m² (h5), NIR diffuse −0.008 W/m² (h6), visible diffuse −0.008 W/m² (h5), and PRATE −4e-7 kg/m²/s (h23). This supports rejection of this forcing sample under the package’s explicit “no clipping, finite nonnegative” predicate. However, the checker only prints the negative-hour list and exits successfully; it does not encode the stated rejection. A future consumer/admission gate must fail closed on any such value, while preserving the raw diagnostic.
>
> - **Moderate — `inputs/gfs/extract_rme_gfs_sflux.py:45, 227-257`; package execution evidence.** The extraction itself cannot currently be dependency-replayed as a durable, self-contained operation: it writes to `inputs/gfs`, whereas retained evidence was moved to `first`, and the documented decoder environment is `/tmp/rme-decoder` with only an ecCodes API version recorded. The supplied CSV can be integrity-replayed (digest matches), and I independently verified all 24 retained index paths exist and match their manifest hashes; byte re-extraction remains unproven until the decoder dependency custody and output-location contract are recorded. This excludes the final extractor WIP from review.
>
> Non-blocking debt/follow-ups
>
> - `reference.py` passed locally (90 radiation identities plus inventory witnesses), but correctly remains algebraic-only evidence; it provides no qualified optics, forcing, or joined consumer proof.
> - The existing component/guard logs show focused tests passing, but do not change the explicit production blocks: draft/BEI-invalid snow contracts, no qualified hydraulic tuple or initial litter state, no phase/enthalpy forcing, no connected consumer/replay/conservation evidence.
>
> **QA verdict:** The bounded diagnostic conclusion—reject this first forecast for production use and retain it as diagnostic evidence—is supported. The checkpoint record itself should remain pending until the relocated checker/provenance is repaired and rerun; it is not production-admissible or closure-ready.

Same-reviewer verification by /root/qa:

> Findings
>
> - None for the bounded diagnostic-rejection checkpoint. The corrected receipt locates the moved first CSV, preserves the original receipt, and both `check_day.py --first` and default audit now independently exit **2** with `REJECT negative hourly input`. I ran both.
>
> Non-blocking debt/follow-ups
>
> - `inputs/decoder-requirements.txt` pins the decoder stack, and `decoder-replay.log` shows a fresh install reproducing `initial/analysis.json`; the revised GFS payload has per-message ranges/hashes and missing-value flags. Missing evidence remains an independent clean-network re-extraction comparison of the revised 288 GFS messages to its final CSV/receipt. The current logs validate the retained final CSV, index digests, UTC/hourly support, and rejection—not a second byte download.
> - Retain the stated production limits: both GFS samples are rejected for negative hourly values; CPOFP cannot supply phase/enthalpy; forcing, inputs, optics, contracts, and joined-consumer evidence remain blocked.
>
> **QA pass:** Prior reproducibility and fail-closed-rejection findings are verified fixed for this checkpoint. Approve only the diagnostic outcome that both retained forecasts are rejected; no production admission, qualification, or package closure follows.

Subsequent orchestrator check: copied the final extractor and predecessor
indexes alone to an empty directory mirroring package paths, used the
fresh decoder install and re-downloaded the same cycle via NOAA byte
ranges. Compared the complete range_messages array (288 records, including
offsets and digests) and CSV bytes against the corrected extraction.
[Replay passed](artifacts/forecast-replay.log). This repeats the same
algorithm. It provides no independent physical qualification. Across the
two retained extracts every decoded value matched, including 19 out-of-range
CPOFP values. See [extraction evidence](inputs/gfs/checks-20261212.json).
The extractor relies on index field labels and common grid geometry.

### First diagnostic disposition before model authorization

**HOLD for science and input support. Runtime remains NON-BLOCKING.**
Historical completed-OFE-day targets 500/750/1500/2500 μs are informational.
No integrated timing was taken. Current science_implementation_status is
NOT_IMPLEMENTED for connected inputs and AUTHORITY_MISSING for composition,
calibration_evidence_status NOT_CALIBRATION_READY and identifiability_status
NOT_ASSESSED. The numerical day rejection is a completed negative diagnostic.
No customer-facing or scientific implementation is accepted by that result.

Diff reconciled to package-local acquisition, reconstruction, evidence,
this record and two work-package locators. [Evidence hashes](artifacts/SHA256SUMS)
cover local inputs and diagnostics. Base and inherited changes preserved,
no branch, commit or push. Git diff whitespace, relative package links and
locator checks passed. No new Rust or canonical changes, no implementation
RED, A1/A3 closure suite, Rust format/lint, full correctness or connected
hillslope/watershed run in this checkpoint. Existing r5 component checks
do not cover missing production work. No activation or change to legacy Direct.

Next decision is adoption or replacement of the three proposed model
prescriptions. Actual compatible forcing and litter/canopy optics still
require source qualification. Resolve these before promoting the contracts,
then require contract-derived RED, the real builder and consumer paths,
joined event/remap and rollback tests, two independent implementation reviews
and exact-source closure gates under the original acceptance criteria.

Same-reviewer follow-up by /root/correctness, evidence scope only:

> Findings: none blocking for the bounded diagnostic-rejection checkpoint.
>
> Static: package.md:329-375 clearly holds all three hydraulic/start-state/grey-optics candidates as pending owner decisions, labels their new assumptions, requires contract amendment before binding, and states neither optical route satisfies P-006/P-010. I find no language adopting them or authorizing dependent implementation.
>
> Ran: current `artifacts/SHA256SUMS` verifies every listed artifact/input. Both `check_day.py --first` and default independently returned exit 2 and byte-matched `day-first-replay.log` / `day-final.log`. Both retained extractions have identical 408 common source/hourly cells and the same negatives: h5 NIR beam -0.024000000000006468 W/m2, h5 visible diffuse -0.008000000000012934, h6 NIR diffuse -0.007999999999980597, and h23 PRATE -3.9999999999999913e-7 kg/m2/s (plus h4 floating-scale negatives). Thus rejection under the frozen no-negative/no-clipping predicate is supported for both first and final extraction; neither is admissible forcing. The corrected audit fail-closes rather than merely printing.
>
> Decoder/custody: exact decoder versions are retained in `inputs/decoder-requirements.txt`; `decoder-replay.log` records a fresh install and exact initial JSON match. The completed clean-network forecast replay records PASS for all 288 URL/range/message SHA records and byte-identical final CSV; manifest now includes and verifies `forecast-replay.log` and `checks-20261212.json`. Initial GRIB bytes are retained; forecast bulk bytes are not, but per-message URLs/ranges/SHA256 and 24 index hashes satisfy the package’s declared “messages or hashes” diagnostic custody route. Residual limitation: replay remains network/PyPI dependent (wheels and forecast GRIB bytes are not locally frozen), so this is not offline/release custody or source qualification.
>
> Verdict: APPROVE EVIDENCE CHECKPOINT ONLY — accept the negative conclusion and repaired reproducibility/custody evidence. Do not adopt any of the three proposals, admit forcing, or infer package/production readiness.

## Authorized model development

Owner now authorizes all three bounded development routes in Decision boundary
above plus conservative forcing reconstruction where supported by source
precision. This supersedes prior pending-decision language. No empirical
calibration prerequisite, C3 expansion, clipping, tolerance relaxation,
solver fallback or runtime gate. Acceptance retains independent science review,
typed guards, real Direct and watershed consumption and full regression.
Reverified all 47 r5 paths, source manifests and 27 diagnostic files before
changes. Checkpoint 1 is SC-NATIVEPARAM model-derived corrected hydraulics and
FC / analysis T initialization, including independent ten-layer reconstruction,
structural RED, focused tests, BEI, units, admission and strict lint. Checkpoint
2 checks packing support and grey composition before dependent production
changes. Use original execution controls and validation gates above. Preserve
separate model and observational identities. Sole Rust writer /root/producer.

Forcing qualification predicates before reconstruction: bind all 144 GRIB2
mean records to the first diagnostic hashes, use actual packing metadata
and nearest rounding cells. For each six-hour block require nonnegative
hourly amounts, every prefix within its source precision cell and final
integral exactly equal to the encoded block total. Reject infeasible blocks.
No reclassification of the original raw differences. Independently sample
NOAA HRRR 20240501 00 UTC one-hour APCP, WEASD and FROZR to test an alternate
phase source. Keep total and components from one grid and one time support.
Do not transfer phase fractions between forecasts. Diagnostic until reviewed.

### Current model and radiation work

SC-CLIMATE v25 records the single external packing procedure. Metadata from
[144 messages](inputs/precision/packing.json) was re-read using acquire.py
and matched the previous SHA-256, time and point values. The original
[structural RED](artifacts/reconstruction/structural-red.log) preceded
implementation. The first run failed exact ecCodes decimal replay for
hour 5 PRATE. Reproducing sequential divide-by-ten evaluation instead of
a rounded decimal power restored exact equality, with no tolerance.
[Four tests](artifacts/reconstruction/test2.log) pass, including an exhaustive
partition check of every block. [Exact fractions](artifacts/reconstruction/hourly.json)
preserve each six-hour total. No downstream phase, canopy or darkness
qualification follows. [HRRR](inputs/precision/hrrr.json) hourly records at
index 1355027 show zero decoded total and positive accumulated WEASD at
hours 9,15,16. See [NOAA HRRR definitions](https://rapidrefresh.noaa.gov/internal/pdfs/2017-18_Winter_Weather_Experiment_HRRR_HRRRE_Documentation.pdf).
The different grid and missing phase consistency prevent substitution.

SC-LANDSURFACEENERGY v4 and SC-SNOWENERGY v15 conditional reference
precedes validation. /root/optics gave design advice only. Compare E3
against independent ray integration at 70 decimal digits, absolute 1e-40
W/m² for analytic identity checks only, exact fractions for phase and
mass examples. Include split layers and non-isothermal exchange. Synthetic
inputs ASSUMED_FOR_EXECUTION. Retain P-006 and P-010 pending scientific
qualification. BEI now uses active unpromoted-binding rows for the drafts
and correctly scopes the LSE alias/guard tables outside the index.

### Integration decision and evidence custody

[Initial A0 failure](artifacts/reconstruction/admission1.log) correctly
rejects amendments to whole in_review contracts. No status bump is warranted
for unqualified science. Keep the development proposals as reviewable
base-relative patches, separate from runtime authority. The frozen
[CLIMATE](artifacts/review/CLIMATE.patch),
[LANDSURFACEENERGY](artifacts/review/LANDSURFACEENERGY.patch) and
[SNOWENERGY](artifacts/review/SNOWENERGY.patch) deltas have
[BEI and unit checks](artifacts/review/drafts.log) on the proposed text.
The [SOIL proposal](artifacts/model/sc-soil-native-branch-candidate.patch)
is reserved for later integration. No legacy SCON projection changed.
The production increment depends solely on SC-NATIVEPARAM and the existing
SC-NATIVEGROUND seeding rules. It cannot depend on any review patch.

The [grey comparison](artifacts/grey/run1.log) with mpmath 1.3.0 reproduces
common-temperature and split-layer limits and unequal-temperature exchange,
plus 56 exact equilibrium examples. It does not identify wet/dry grain SSA
or a finite-depth solar product. Reconstructed hour 6 retains 0.012 W/m²
NIR beam after dark. Prefix 3 NIR beam has integral 83.400 W h/m² and
half-cell 0.012 W h/m², below the fixed 83.424 W h/m² block endpoint even
at the upper edge. Exact block conservation and zero beam throughout the
last three hours are incompatible at that precision. No physical admission.

[Independent Decimal reconstruction](artifacts/model/reconstruct.py) reads
the archive fields and exact analysis overlaps without calling Rust. At 52
decimal digits the [vectors](artifacts/model/decimal.log) give 368.961780276
kg/m² soil water, 140492987.1491 J/m² soil H and 23010.885 J/m² dry litter H.
The ten rows list phi, FC, WP, vertical Ks in m/s, M, H and T. Distinguish
this scenario from the original 414.36 kg/m² diagnostic.

Execution defect: the assigned writer started the Rust implementation before
adding the new test. No genuine structural Rust RED is claimed. The first
post-edit compile failure was reported as a constant-name and accumulator
issue. Its initial log was overwritten and is unavailable. A subsequent
[frozen-vector failure](artifacts/model/native-parameter-modeled-focused-rerun.log)
shows layer 9 conductivity error 22 ULP at an unchanged 16 ULP bound.
Reassessment after the compile and lint failures: keep the same writer,
preserve every new log and use the algebraic Table 1 drain term directly
to avoid subtracting nearly equal capacities. Do not change acceptance.

Correction to earlier replay instructions: artifacts/verify_sources.py
checks the untouched r5 starting tree and will detect intentional v2 changes.
Reproduce it only on r5. Current-source verification uses
artifacts/review/check_source.py and the scoped archive above the retained
47-file r5 tarball. Confirmed all 47 members of the retained tarball
match the predecessor manifest independently.

### Model checkpoint results

**Model-only checkpoint reviewed. Package HOLD.** The owner approved
bounded development, without requiring measured calibration. The new
`produce_rme_modeled_native_initial_column` and SC-NATIVEPARAM v2 implement
the ten-layer singleton, isotropic conductivity, exact overlap seed, and
prescribed dry litter. The real orchestrator constructor admits the
column in an integration test. No runner selector, ordinary hillslope job,
watershed job, hourly consumption or production snow transaction was added.
Legacy Direct stays the default. No runtime target conditions this result.

[Final provider run](artifacts/model/native-parameter-modeled-focused-direct-drain.log)
passed 6/6 after evaluating the drain term directly and using integer
centikelvin differences for litter. The latter corrected the separate
[16 versus 2 ULP failure](artifacts/model/root-diagnosis.log).
Frozen test bounds are 8 ULP for the tuple/mass, 16 for conductivity,
32 for soil H, 2 for litter H. These are binary64 reference comparisons,
not changes to production tolerances. No clipping. Earlier compile and
format log losses and the missing pre-implementation Rust RED remain
process defects. The available focused log contains success only.
The four Python reconstruction tests have genuine structural RED and
[passing replay](artifacts/reconstruction/test2.log).

Ran [validation script](artifacts/review/validate.sh) with tools/dev/develop
env CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3
TMPDIR=/tmp/owp-rme bash "$p/artifacts/review/validate.sh" cut2.
The [first snapshot attempt](artifacts/review/cut1.log) rejected the intended
registry note because it was already included in the r5 manifest. Added
that exact path to the change set before freezing. [Cut 2 command exits](artifacts/review/cut2.log)
and [source manifest](artifacts/review/cut2/model.json) bind the actual run.

| Check | Observed result |
|---|---|
| A0, SC-NATIVEPARAM strict binding and unit checks, diff whitespace, workspace fmt, strict workspace all-target Clippy | PASS |
| A1 orchestrator and runner | [1,079 passed, 6 skipped](artifacts/review/cut2/a1.log) |
| Advisory and auth11 targets, source anti-evasion | [10 passed](artifacts/review/cut2/authority.log), script PASS |
| Doctests | No doctests selected in either affected crate, no behavioral evidence |
| A3 and assurance | Current native-parameter entries in tools/release/authority-policy/impact-map.json have no external suite or assurance watch. No cohort or dependency changes. No empirical conformity claim. |
| Full workspace nextest profile full | [2,779 passed, 39 skipped, 222 binaries](artifacts/review/cut2/full.log), run 2474c204-2bd2-408f-b1c5-fcc6bdcc97b9. 777.062 s test wall time, not a model benchmark. |
| Frozen source | [All 49 paths and archive verified](artifacts/review/cut2/terminal.log) before and after full execution |

Recreate the tested cut with the stated Git base, predecessor r5 archive,
then [cut 2 overlay](artifacts/review/cut2/model.tar.gz). The only changes
to those paths since regression are the two work-package locator summaries.
The [final local overlay](artifacts/review/record/model.tar.gz) includes
those locator edits. Keep all under package custody through adoption.
No new Nix pin, commits, pushes or branch changes. Earlier SHA256SUMS refers
only to the first diagnostic checkpoint. No production dependency on
unadmitted draft proposals or the local decoder environment.

### Independent model review and disposition

Static and Ran. /root/correctness reviewed the science and code. /root/qa
independently reviewed tests and evidence. Neither designed or authored
the solution. /root/producer was the Rust writer. /root/optics gave design
advice only. Reviews were scoped to the modeled column and conditional
science evidence. No review grants activation.

| Finding | Decision and verification |
|---|---|
| Correctness A1, draft lifecycle | Accepted. Restored prior canonical files and checked reversibility of the proposal patches. No changes to prior draft classifications in production authority. |
| Correctness A2, contradictory GAP-NATIVEPARAM-001 | Accepted. Distinguished the model prescription from site observation and retained explicit remaining scope. |
| Correctness A3, missing overlap equation and ten-layer obligations | Accepted. Added exact integer support, M/H equations, independent vectors and test obligations. Same reviewer verified A1–A3. |
| QA B1, prior red conductivity and lint logs | Accepted and corrected, no bounds changed. Same reviewer verified fixed tests and strict lint. |
| QA B2, missing site observations | Retain as empirical limitation. Rejected as a prerequisite for the owner-approved model prescription. QA confirmed this scope. |
| QA B3, unsupported forcing and optics | Accepted. No activation. |
| QA B4, unadmitted drafts | Accepted. Review patches remain separate. |
| QA B5, format | Reviewer withdrew after reconciling superseded pre-format failure with cut 2 hashes and successful workspace fmt. |

Final correctness response:

> Static + Ran — `/root/correctness`
>
> Findings: none in the modeled initial-state increment.
>
> Resolved prior findings:
>
> - SC-NATIVEPARAM v2 now specifies SOM as percent, the direct Saxton–Rawls drain expression, whole-layer gravel scaling, exact integer-centimetre overlaps, and centikelvin litter energy (SC-NATIVEPARAM-001.md:75).
> - Rust follows that prescription with strict finite/order/positive guards and no clipping or fallback (native_parameters.rs:624).
> - Initial mass/enthalpy is constructed overlap-by-overlap and passed once through the canonical seed inversion (native_parameters.rs:714).
> - Tests reconstruct all ten `phi/FC/WP/Ks/M/H` rows and exercise actual Direct admission (native_parameter_provider.rs:538).
> - The three unrelated canonical contracts and SC-SOIL are unchanged; their proposals exist only as review patches. Production does not depend on the SC-SOIL proposal.
>
> Ran:
>
> - Focused nextest: 6/6 passed.
> - Independent 52-digit Decimal reconstruction: all ten rows match; totals are 368.961780276 kg/m² water, 140492987.1491 J/m² soil enthalpy, and 23010.885 J/m² litter enthalpy.
> - `cargo fmt --all -- --check`: passed.
> - Scoped strict Clippy with `--no-deps`: passed.
> - Scoped `git diff --check`: passed.
>
> Residual risk: no full-workspace regression was run. Strict Clippy including dependencies is currently blocked by unrelated climate-adapter lint failures in the shared dirty worktree. Hydraulic runtime activation, forcing, optics, watershed/default rollout, and empirical site qualification remain explicitly outside this approval.
>
> Verdict: **APPROVE the corrected modeled-initial-state increment.** This is not package-wide or production-readiness approval.

The reviewer's separate lint observation and run scope are distinct from
the orchestrator's cut 2 validation. [Workspace lint](artifacts/review/cut2/lint.log)
explicitly checked openwepp-climate-runtime-adapter and finished successfully.
Full regression subsequently passed on that same source.

Final QA response:

> Updated verdict: the formatting finding is withdrawn.
>
> `artifacts/review/cut2.log:14` records `format exit=0 cargo fmt --all -- --check`, and the current `native_parameters.rs` hash exactly matches the cut2 manifest. Lines 660–662 match the `+` (rustfmt-required) side of the older `native-parameter-modeled-fmt-final.log`; that log captured the pre-format source, not the frozen terminal cut.
>
> I attempted the requested current re-run, but it was blocked before Cargo executed because the specified target is owned by another task. This is host-lock friction, not a formatting failure.
>
> Scoped model-only verdict: PASS. The frozen source, tests, and SC-NATIVEPARAM v2 match cut2; focused nextest is 6/6 and strict Clippy passes. No empirical, forcing, activation, or watershed readiness claim is supported or implied.

### Remaining acceptance

A separate [same-grid top-of-atmosphere diagnostic](inputs/precision/toa.json)
shows the same 897.84 W h/m² cumulative incoming energy at forecast hours
3 and 6 to archived precision. This corroborates the support problem.
No allocation can both preserve the fixed NIR beam endpoint and put the
entire beam into hours 1–3 within the prefix-3 cell. A physically supported
hourly product or independently justified source convention remains necessary.
No interval phase and supplied caloric stream was established. Grey exchange
needs material and wetness support and a finite-depth solar response.
The common node has reference equations only. Creation, exhaustion,
resolved remaps, reverse transfers, late deposition and rollback remain
unproven in the actual joined consumer. No promotion of P-006 or P-010.
Readiness is IMPLEMENTED for the modeled initializer only, NOT_IMPLEMENTED
for the production joins and AUTHORITY_MISSING for complete optical composition,
NOT_CALIBRATION_READY and NOT_ASSESSED. Existing readiness blocks remain
for the integrated model. Runtime remains informational.

### Continuation intent

Continue the remaining joins under the existing owner bounds. Screen earlier
GFS forecasts valid at the same UTC hours for a conservative daylight-supported
record. Investigate material authority and qualify the native hydraulic intake
where supported. Preserve C3, typed failures and public guards. Treat changes
to numerical paths as critical with contract-derived tests before implementation,
independent correctness and QA review, applicable authority gates and frozen
full regression. External data screening alone carries no production claim.
Runtime remains informational.

### Earlier-cycle and hourly reanalysis screen

Ran. The 49-path model archive verified before the continuation. The
[offline screen](inputs/cycles/verify.py) checks a pinned manifest and
the 21 GEOS-FP point responses. Run it and [evaluate.py](inputs/cycles/evaluate.py)
with repository Python. [Network replay](inputs/cycles/replay.py) uses the
same isolated decoder as above. All [120 GFS ranges and index digests](inputs/cycles/replay.log)
reproduced, including 24 top-of-atmosphere records. The earlier six cycles
end at identical valid hours on 1 May 2024 UTC. At hours 3,4,5,6 each cycle
reports cumulative incident TOA shortwave 897.84, 897.84, 897.80, 897.84
Wh/m² at encoded precision. Require flat surface cumulative components after
hour 3 for these dark intervals. For each of the four bands and h=3,4,5
require abs(6 y6 − h yh) < h qh/2. Respectively 6,8,8,7,3,9 of the 12
constraints fail at cycle ages 6 to 36 hours. No full-day inference or
mixing across rejected cycles. [Exact results](inputs/cycles/verify.log).

[GEOS-FP](inputs/cycles/geos.json) from NASA's assimilation server supplies
hourly model means at 43° N, 116.875° W on the nearest 0.25° by 0.3125°
grid, indices 532,202 and times 56232 through 56255. First center 00:30
UTC on May 1 follows the dataset's 2017-12-01 origin. The initial time
check failed with a proleptic Gregorian ordinal. The retained server
[axis origin](inputs/cycles/time-origin.txt) and elapsed hourly indices
reproduce all returned coordinates. Use [NASA field definitions](https://gmao.gsfc.nasa.gov/pubs/docs/Lucchesi1203.pdf).
LND PRECTOT and PRECSNO yield exact binary32-derived integrated water
0.02092956602358642 kg/m², of which 0.002458710102865025 is snowfall.
Liquid candidate is the within-LND residual. This accounting does not
identify dry grains, non-supercooled rain or caloric receipts. LFO metadata
says instantaneous while the specification describes averaging. Its summed
components differ from LND in four intervals, including two incompatible
with a fixed LND endpoint under simple binary32 rounding. Keep LFO as
a separate diagnostic. The earlier evaluate2 log used LFO provisionally.
Only [evaluate3](inputs/cycles/evaluate3.log) reflects the final LND screen.

All four PAR and NIR fluxes vanish during the nine zero-TOA hours. Their
sum leaves up to 15.118125915527344 W/m² of SWGDN unassigned. No allocation
of this remainder to beam or diffuse. LWGAB is absorbed radiation. Neither
LWGAB nor a ratio of hourly means establishes downwelling longwave.
For a diagnostic using 2 m QV2M and surface PS, invert the
[NOAA moist-air relation](https://downloads.psl.noaa.gov/BLO/Air-Sea/wcrp_wgsf/flux_handbook/fluxhandbook_NOAA-TECH%20PSD-311v3.pdf)
as e=PS q/(0.622+0.378 q). The rain lower endpoint residual is positive
at hours 2–8 and 17–19. This excludes that hourly combination under
SC-PRECIPCALORIC. It does not infer a phase switch or test precipitation-
weighted subhourly humidity. No corrections to measured values or tolerances.

Static. Direct accepts variable layer counts. The native hydraulic check
in 03_executor.rs requires the precise upper depth phi dz − WP dz and
FC depth (FC−WP) dz. WB19 also uses FC depth + (1−coca) dz and a separate
water-yield correction in subsurface.rs. No extra porosity multiplier in
SC-NATIVEPARAM does not by itself define this drainable-storage convention.
Retain the existing source-owned WB14 day witness and its ordinary Ke,
matric, depression and storage selection. No SCON/CEC substitution or
runfile inference. Installing the column alone fails at the mandatory
native hourly packet check. No synthetic runner input or publication.

### Optical development extension

Owner explicitly authorized bounded development and independent review
of grain-size history using retained CTSM/SNICAR data, wet-grain optics,
and finite-depth solar scattering with layerwise conservation. Production
use remains gated by qualification. Preserve C3, no clipping, tolerance
relaxation or fallback chains. The earlier grey-only boundary is superseded
for this development. Establish physical and numerical domains, source
identities, transparent limits and conservative reference cases before
dependent code. No activation or new physics accepted by this extension.

### Finite-layer optical reference intent

Test a clean, equal-radius interstitial sphere prescription in the
[Donahue et al. §3.3.1](https://tc.copernicus.org/articles/16/43/2022/)
near-infrared range 0.9–1.7 µm. Use the retained Warren–Brandt ice
table and [Rowe at 273.15 K](inputs/solar/url.txt), SHA-256
c4bb53b5af850ae0488701087ff876701cec221e275a368db9d76051e06eb13f.
For projected-area masses I>0, W>=0 and covered fraction 0<f<=1, set
V=I/rho_i+W/rho_w, v=(W/rho_w)/V and r the effective grain radius
in m. Require 30–1500 µm, 0<=v<=0.25 and coexisting phases at melting.
Use separate Mie efficiencies at equal r in air, interpolate tabulated
complex indices linearly at prescribed wavelengths with no extrapolation.
Volume-mix Qext, Qsca and g per the paper. Set tau=3 V Qext/(4 r f),
w=Qsca/Qext. This specifies a scenario on condensed volume, with no
pore air in v. The study used optically thick DISORT. Its validation
cannot transfer to a finite layer, thermal radiation or broadband forcing.

For the finite layer test one delta-scaled quadrature closure throughout.
[Two-stream comparison](https://tc.copernicus.org/articles/13/2325/2019/)
describes the Toon family and distinguishes the usual band choices.
Our single quadrature branch is a model choice. Set a=1−w g²,
x=a tau, o=w(1−g²)/a, b=g/(1+g), p=sqrt(3)(2−o(1+b))/2,
q=sqrt(3)o(1−b)/2, c=(1−sqrt(3)b mu)/2. For beam cosine 0<mu<=1,
downward depth x and downward diffuse D, upward diffuse U and beam B,
test the linear system

    D' = −p D + q U + o (1−c) B/mu
    U' = −q D + p U − o c B/mu
    B' = −B/mu

Use top incident D,B and Lambertian floor U=alpha (B+D). The layer
absorbs the top minus bottom net flux B+D−U. Its derivative is
−sqrt(3)(1−o)(D+U)−(1−o)B/mu. As x goes to zero the propagator
is identity, so the floor sees bare illumination and no layer retains
finite power. Apply f once to covered fluxes and 1−f to bare. Verify
zero, thin, split, unequal layer, reflective, absorptive, beam/diffuse,
resonance and rejection cases. Use an independent absorption integral,
70 decimal digits and absolute 1e−40 W/m² in bounded reference examples.
No production tolerance or numerical solver adopted. No use of angular
or spectral rescaling to manufacture incident data.

Independent screening review. Static and Ran. Correctness and QA approved
the exclusions only. QA's manifest finding was corrected and reverified
with pinned hashes and network replay. Correctness confirmed FLX total
precipitation differs from LND in 24 hours and FLX snowfall in 11. Exclude
both FLX water fields. NIR from FLX and PAR from LND are only a comparison
against RAD SWGDN. Negative rain lower residuals cannot prove admission.
Direct guards compare paired hydraulic inputs but do not authenticate
WP/FC/Ks against the modeled vector. SC-WATBAL WB19 explicitly prohibits
an implicit FC-only drainage fallback. Any native coca prescription must
be explicit and reviewed. No changed production path or regression claim
in this source screen.

### Matched-date and hydraulic authority extension

Owner authorizes a different RME date with same-date GFS soil and litter
temperatures and the same forcing checks. Screen northern summer when the
sunset block has more illuminated prefixes. Require vanishing night,
strict source cells and preserved endpoints, authenticated four-component
and meteorological support, phase/energy and matched warm start as before.
Owner additionally authorizes developing and independently reviewing
coca=1 explicitly for the modeled whole-layer RME singleton only. It sets
the entrapped-air subtraction to zero in water yield and the additional
storage above FC to zero in WB19. No change to SCON or legacy routing.
This is a model convention, without observation or activation claims.

### June 30 model scenario intent

Owner authorizes testing modeled liquid rain only for 2024-06-30 UTC
hours ending 15 and 16 with unchanged H&P non-supercooled guards, and
a bare litter-covered modeled RME column with PAI=0 and no canopy. Treat
forecast end-step 2 m T and q, surface pressure and 10 m vector speed
as piecewise constant right-endpoint prescriptions over the preceding
hour. They are instantaneous model states. Compute e in Pa externally
using the NOAA relation above, then supply e with explicit conversion
lineage to the actual caloric producer. Compare mass, temperature and
enthalpy to an independent high-precision reference using the existing
temperature half-width and its enthalpy image. Freeze each PRATE block
endpoint and all four SW components and DLWRF separately. For the
sunset block set prefixes 4 and 5 to the encoded 6-hour endpoint only
when both strict cells contain it and all increments are nonnegative.

Use Napoly 2017, retained PDF Table 2 Le Bray conifer scenario soil
VIS/NIR albedos 0.10/0.18 and Appendix A eq A5 soil-to-litter prescription.
Apply as explicit model coefficients to the GFS component groups, without
spectral reclassification. At zero snow, emissivity 0.96 and ground
momentum roughness 0.01 m follow pinned [CTSM ground selection](https://github.com/ESCOMP/CTSM/blob/fdfc03a0abec838ec0b66663a6a2f5e619cd2611/src/biogeophys/CanopyTemperatureMod.F90#L362-L383)
and [zlnd](https://github.com/ESCOMP/CTSM/blob/fdfc03a0abec838ec0b66663a6a2f5e619cd2611/src/main/clm_varcon.F90#L113).
Select neutral bare displacement zero, zref=10 m, z0m=z0g=zlnd.
No claim of forest canopy, RME calibration or observed phase. Retain
explicit external forcing and no C3 activation.

### Matched scenario execution

Ran. The [summer search](inputs/summer/) tested the four surface component
prefixes for 260 dates. June 30, 2024 and June 11, 2025 passed that limited
surface check. The latter [failed](inputs/summer/second-check.log) because
the 18–24 UTC precipitation endpoint 0.0002628 is below the first prefix
0.0002632 even after its half-cell 0.0000002 (rates times hours). No dry
candidate among these dates. Early search logs include a TOA diagnostic
prefilter. [components.py](inputs/summer/components.py) separately checked
surface fields for the 53 TOA-prefiltered dates. No TOA values were
substituted, corrected or consumed. Specifically on June 30 the TOA
integrals at hours 4, 5, 6 are 1311.28, 1311.30, 1311.36 Wh/m².
This is inconsistent under the fixed TOA endpoint test. No independent
TOA closure claim. The four consumed surface components each preserve
their own exact encoded six-hour endpoint and all strict prefix cells,
including zero flux for hours ending 5 through 12. The modeled right-end
states and surface irradiances are not observations.

[Source manifest](inputs/summer/june30.sha256) pinned by custody.py.
All 25 indexes, 288 point records with original range message hashes
and 18 analysis messages [reproduced](inputs/summer/replay.log) in
a second network acquisition. Use repository Python in the stated
decoder environment to run inspect_day.py 20240630 and compare stdout to
[first.log](inputs/summer/first.log). Keep the failed alternatives for
diagnostic custody. For the modeled day skin T=307 K and four analysis
layers 299, 289.8, 286.76, 283.74 K are unfrozen. No snow or canopy
water in the analysis. Only model parameters are taken from the earlier
initializer. Its May state is discarded.

[run.sh](artifacts/june/run.sh) under tools/dev/develop compiles two
external checks with the unchanged workspace libraries. [Run 3](artifacts/june/run3.log)
calls the actual H&P producer for all 24 hours. Positive receipts
0.04752 and 0.049248 kg/m² at 283.309076179 and 283.395214411 K
yield 36446.302082442 J/m². [Independent 55-digit bisection](artifacts/june/rain.py)
confirms both accepted temperature intervals and their energy images.
CPOFP remains excluded. The pressure input is an externally derived Pa
value with explicit q conversion metadata. Receiver humidity convention
must preserve the external conversion and its source identity.

The second check projects the ten layers with the June overlap energies
and calls the real standalone NativeGroundConsumer. Fourteen dry hours
complete in 1560 accepted steps. Maximum whole-column absolute energy
residual was 6.48e−8 J/m² or smaller from direct pre/post sums, independently
reconstructed shortwave and other receipt terms. All water residuals zero.
Hour 15 returned typed Unsupported("rain without receiver"). Serialized
state is byte-identical across the rejection. Run 1 failed parsing the
total line, run 2 used an algebraically combined temperature difference,
run 3 retains the individual overlaps. These checks neither invoke the
joined Direct daily receiver nor qualify runner or watershed dispatch.
No modification of native rejection or legacy publication. No new
production diff, new workspace regression or promotion claim.

### Historical Direct diagnostic intent (superseded)

The early probe below used a scalar that omitted residual liquid and a
zero PT demand. It cannot support a water inventory or climate demand
claim. The [runner regression](#june-runner-and-inventory-results)
supersedes it with the corrected total and a positive demand sensitivity.

Exercise the actual ProductionDirect interleaved executor and its guarded
publication rejection using the June column and full packet. This is
ASSUMED_FOR_EXECUTION for nonsite setup. Single unit plot of 1 m length
at pit slope 13.2 degrees, no tillage, no restrictive layer, no drain,
hourly 24 bins, solwpv mode 2006, isotropic and explicit neutral coca.
Use default unadjusted top Ks, first-layer FC depth above WP, sum of top
two layers' available storage and no depressions following the current
runner's infiltration authority. Assume zero LAI/root and zero potential
as a branch probe only. No climate demand, managed biology or runner
qualification inferred. Require no legacy row or frame mutation on typed
rejection. Do not bypass the publication guard.

### June Direct and conservation results

Ran the [joined June diagnostic](artifacts/june/join2.log). The first
Direct trial sent the rain twice and correctly failed. The corrected
packet carries exactly the supplied H&P mass and heat in its receipts,
with the raw rain field zero per INV-NATIVEGROUND-008. The Direct
ProductionDirect interleaved executor reached the native daily publication
guard after completing the 24 hourly WB14 and hydrology candidates and
constructing the private inventory. See
`direct_runtime/03_executor.rs` at 637–678, 2307 and 2517–2523 and
`01_publication.rs` at 483–491 and 515–522. The return was
`UnsupportedNativeGroundJoin { source: "native daily publication record" }`.
No legacy output or lane commit. The complete frame remained equal to
the initial frame. Negative controls verified NG-E-003 for raw rain
alongside the receipt and NG-E-001 for invalid final-hour humidity.
The latter is a pretrial forcing check. There is no recorded count of
completed hours in that rejection. The earlier join.log records a
harness refactoring error corrected before join2.

[Independent June reconstruction](artifacts/june/audit.py) uses cumulative
thermal integrals over depth and 52-digit decimal hydraulic evaluation
from the ten archived rows. [Results](artifacts/june/audit.log) give
368.9617802760 kg/m² at field capacity, 173285081.9953 J/m² in soil and
88013.385 J/m² in dry litter. Largest discrepancies in mass, soil H and
litter H are 3, 6 and 1 ULP within the earlier 8, 32 and 2 limits.
The audit checks the 288 record identities and re-sums the rational
series into all 144 open packing cells with 24 exact endpoints.
[NOAA geometry](https://gml.noaa.gov/grad/solcalc/solareqns.PDF) at
minute spacing gives geometric crossings at 03:25 and 12:16 UTC.
[All four components](artifacts/june/daylight.log) vanish from 04:00
to 12:00 UTC when sampled solar elevation never exceeds −2.3912°.
Positive hourly means have daylight support during their intervals.
No inference of subhourly beam geometry or within-band spectra.

The [traced replay](artifacts/june/traced.log) adds a commit observer
that fails if called and [independent receipt checks](artifacts/june/closure.rs)
on the standalone dry prefix. For each of 1560 accepted pieces the
check reconstructs shortwave, litter phases and enthalpy, paired faces,
all ten above-freezing soil inventories and whole-system water and heat.
It uses the absolute terms alone of INV-NATIVEGROUND-005, 1e−9 kg/m²
and 1e−6 J/m². This strengthens the original external hour check.
The [first clock check](artifacts/june/clock-red.log) incorrectly accumulated
the two half-steps separately. The corrected check requires equal durations,
exact starts on the solver's paired proposal clock, exact 3600 s completion
and contiguous pre/post states. No production numerical change.
At this checkpoint the private joined inventory was inaccessible for an independent
full-day receipt reconstruction through this guarded public API.

### Snow reference results

The [grain specification](artifacts/solar/grain.md) and [unit replay](artifacts/solar/evidence/table_units.log)
resolve the legacy SNICAR metadata discrepancy. All axes and coefficient
bytes agree with the corrected GLASS companion. Domain tests now isolate
each rejection. A [failed overflow check](artifacts/solar/evidence/domain-red.log)
prompted explicit rejection of nonfinite total layer mass. The original
missing-module transcripts are historical reconstructions and carry no
contemporaneous RED credit. The layer, domain and [zero-depth precision](artifacts/solar/evidence/precision-red.log)
failures are captured checks. Empty stacks now use the same 70-digit
arithmetic as positive stacks and distinguish binary64 from decimal albedo.

[Ten tests](artifacts/solar/evidence/node.log) cover grain history,
[monochromatic finite layers](artifacts/solar/optics.md) and
[conditional common-node exchange](artifacts/solar/qualification.md).
For the prescribed 1 µm stack at fixed f=0.4, changing ice from 1e−3
to 1e−12 kg/m² reduced the NIR difference from bare from 0.117 to
1.17e−10 W/m². At 400 W/m² sky the grey difference decreased from
0.103 to 1.10e−10 W/m². Both signed exchanges close with 280 and
400 W/m² sky. Half and full latent packets check internal heat against
the exact node. These examples use prescribed energy packets and do
not determine melt timing. [Four exact-rational tests](artifacts/grey/remap.log)
exercise [dry conservative remapping](artifacts/grey/remap.md), threshold
neighbors, refreezing, paired heat and typed rejection after the
[structural failure](artifacts/grey/remap-red.log). Both area conversions
use the covered-area physical constants. No event solve or cover update.

### Remaining scientific and integration holds

This earlier inventory predates the [June deposit and subsequent
warming](#occupied-second-half-hour-results). See [active implementation](#active-implementation)
for current coverage. The broader optical and reporting limits below
still apply outside the qualified cases.

1. The [bounded plant-free route](#connected-june-results) satisfies
   the requested diagnostic entry and inventory check for one day.
   INV-NATIVEGROUND-017 still forbids native daily publication. A
   successful native report, watershed pass and downstream routing
   require their own output and carry contracts. Preserve C3. Managed
   crops, live canopies, positive litter transfer and continuation
   still require INV-018 and the actual biological owners.
2. Solar remains a small-depth NIR reference. The GFS groups do not
   uniquely supply its incident wavelengths or angles. Qualify group
   response, optical thickness range, material density and gradient
   history, wetness and thermal interception before production. The
   Rowe data and Donahue range cannot by themselves support the visible
   and UV group. Grey geometry alone does not validate thermal opacity.
3. The [dry hemispheric projection](#dry-thermal-scattering-results)
   resolves the incorrect first-order response on the tested grid.
   It failed the finite-depth photon test. The [discrete-ordinates
   reference](#dry-grid-results) passes that test for dry spheres.
   The [dry broadband experiment](#dry-broadband-results) qualifies a
   prescribed sky at two common temperatures. The [wet thermal
   experiment](#authorized-wet-thermal-experiment) isolates the
   liquid fraction at melting. General material properties, packing
   and production spectral forcing remain open.
   The reviewed draft
   equations need admissible contract integration,
   complete clock and event ownership, actual depletion and remaining-time
   restart, material and unallocated energy receipts, overflow and rollback
   under the existing owners. Preserve P-006 and P-010. No site calibration claim,
   default adoption, production snow or successful publication.

### Reproduction and scope

Use the checkout root and tools/dev/develop. The reference environment
uses Python 3.12 with numpy 2.2.6, scipy 1.15.3, miepython 3.0.2 and
mpmath 1.3.0. Set PYTHONPATH to those isolated packages and
RME_REFERENCE_LIBRARY_PATH to the directory providing libstdc++.so.6
(on this host /usr/lib/x86_64-linux-gnu). Run
`bash docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/review/replay.sh`.
The replay authenticates the two NetCDF versions, runs both test suites,
checks illumination, rebuilds the production libraries, and runs the
external standalone and Direct checks. Both scripts source build.sh and
compile the caloric checker before use, including in fresh scratch space.
The structural RED and clock-failure logs preserve the original
temporary staging paths. Use the package paths for reruns.

SC-NATIVEPARAM-001 v2 INV-007 binds the earlier 282 K litter initializer.
The June diagnostic uses 307 K and matching soil temperatures outside
that frozen production constructor. It does not silently assign the June
date to the May product. Production would require a distinct dated
binding with its own admission tests. The reconstruction and thermal
contract drafts remain outside canonical runtime authority. All June
and snow cases are DIAGNOSTIC_ONLY. No statistical calibration claim.

### Validation and independent review of the June checkpoint

Ran on the retained base 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9
plus the existing worktree. [Validation transcript](artifacts/review/june-screen.log)
and [full profile](artifacts/review/june-screen/full.log) record admission,
strict binding exposure, units, formatting, all-target workspace Clippy
with warnings denied, anti-evasion and 10 authority tests passing.
The orchestrator and runner ran 1079 tests with 6 skipped. Full workspace
nextest passed 2779 with 39 skipped in 773.714 s. Both crate doc-test
harnesses selected zero tests. The [49-path verification](artifacts/review/june-screen/terminal.log)
matched before and after the run. The regression covers the existing
production cut. This continuation changed package evidence and diagnostic
code only. The [separate replay](artifacts/review/june-replay.log)
exercises those external checks using freshly linked libraries.
[Checksums](artifacts/review/june-screen.sha256) cover inputs and artifacts
excluding Python cache files and the checksum list itself. Verify from
the package directory with `sha256sum --quiet -c artifacts/review/june-screen.sha256`.

Static and Ran. Independent correctness and QA reviewed the June case,
grain table, optical and common-node references. Correctness verified
the durable companion and unit correction, the independent June audit,
exact remap guards and paired half-step accounting. QA verified the
explicit conversion from covered-area depth and mass thresholds and
the separate empty-stack precision check. The first Direct replay script
depended on a previously built caloric checker. Both scripts now compile
it from the same [build steps](artifacts/june/build.sh). A
[fresh standalone run](artifacts/june/standalone.log) reproduced all
three rejection paths. The original join2 and traced logs document earlier
iterations. The final replay and standalone logs cover the revised scripts.
QA independently reran Direct in a fresh temporary directory, verified
the manifest and cleared the replay finding. Both reviewers approved
only the bounded diagnostic evidence. Correctness inspected the final
trace checks statically and independently ran the Python tests. Neither
review grants production acceptance. Runtime remains non-blocking.

### Dated production increment intent

Extend SC-NATIVEPARAM-001 and its existing immutable producer to select
the June 30 analysis by exact cycle and column digest. Preserve the May
entry and its vectors. Keep the same singleton and FC rules. Reject
wrong or crossed source keys before producing state. Use the 52-digit
independent June audit and existing 8/32/2 ULP bounds, contract-derived
RED before Rust edits, both reviewers and immediate full correctness.
Rewire the June diagnostic to exercise the actual dated export, eliminating
the external reconstruction as a state producer. Verify Direct retention,
complete rollback and negative controls. This increment does not activate
a default or remove publication, biological or C3 guards. Runtime remains
non-blocking.

### Dated initializer results

SC-NATIVEPARAM-001 v3 now binds the May 1 and June 30 cycles to their
own column SHA-256, soil temperatures, dry litter temperature and Direct
source identity. The production API
`produce_rme_modeled_native_initial_column_for_analysis` requires both
keys. Unknown pairs return `InitialAnalysis`. The existing no-argument
May path retains its prior output. The dated method receives keys only,
so [intake](artifacts/dated/feed.py) verifies the source manifest, obtains
the cycle from the index and hashes the actual column. The Direct check
passes the exported column unmodified. It also pairs the June owner with
a packet carrying the May identity consistently across the WB14 and root
witnesses. Direct rejects the immutable binding before mutation.

The [contract test RED](artifacts/dated/red.log) recorded both missing
API and missing error variant. [Focused tests](artifacts/dated/focused.log)
pass 7/7. The [first replay](artifacts/dated/prior-seed-red.log) exposed
a single last-bit difference in litter H relative to the old external
seed. The old diagnostic used the decimal product 1.35. The producer
evaluates .03 × 45 before multiplying by 1926 and 33.85. This yields
88013.385 J/m², exactly the binary64 rounding of the independent decimal
result. [Readback](artifacts/dated/vectors.py) requires that exact
operation order, all other fields bit-identical and the original
8/32/2 ULP comparisons. No comparison bound was enlarged. Prior V2
harness sources are [archived](artifacts/dated/prior-harness.tar.gz).
Run [check_prior.py](artifacts/dated/check_prior.py) to verify all 641
historical manifest entries against the correct versions.

### Conditional event and thickness results

[Protocol](artifacts/event/intent.md) and [event replay](artifacts/event/remainder2.log)
exercise the fixed clock with the actual cover component, two independent
time integrals and the common-node projection. These are manufactured
diagnostic cases. In the 0.125 kg/m² case the exhaustion time is
507.58293435 s. Litter at the event contains 0.125 kg/m² liquid and
0.75 kg/m² ice. Two distinct continuations start there.

* The isolated analytic case adds only bare longwave heat. Its 1800 s
  phase masses are 0.43868423 and 0.43631577 kg/m².
* The [real native consumer](artifacts/event/remainder.rs) starts from
  the event phases and event enthalpy. It integrates 1292.41706565 s
  in six accepted pieces, including vapor, sensible and soil exchange.
  The second case with 1e−8 kg/m² ice exhausts after 41.2012 µs and
  advances the remaining 1799.9999588 s in ten pieces. Both reconstruct
  pre/post heat and mass, preserve exact duration, reject replay and
  restore the full serialized checkpoint on a bad second request.

The pre-event soil is held fixed. The diagnostic joins a quadrature
reference to a newly initialized native consumer. It does not implement
continuous coupled production integration. The [late discrete case](artifacts/event/late.rs)
preserves 2600.1 J/m² of prior non-material floor heat at zero water.
The H&P producer supplies −2337.54601162 J/m² for 0.125 kg/m² of dry
snow at 1799 s. The projected snow temperature is 264.245063 K versus
the donor's 264.270433 K. An actual saturated 250 K donor fails the
receiver domain after the caloric change. Identity, order, duplicate,
basis and geometry failures preserve the prior state. The retained
[clock](artifacts/event/red.log), [discrete](artifacts/event/late-red.log)
and [remainder](artifacts/event/remainder-red.log) failures precede
their respective implementations.

The [optical depth experiment](artifacts/solar/depth.md) uses a boundary
form of the same NIR equations. At 1.3 µm and optical depths 209.23 and
211.51 the column absorbs 21.89500906 and 0.00005076 W/m² in the two
layers. Floor absorption including bare area is 48.3 W/m². Splitting
each layer four ways preserves the result. [Five tests](artifacts/solar/evidence/depth2.log)
pass after the [structural RED](artifacts/solar/evidence/depth-red.log).
No production solver branch was added.

The [thermal material screen](artifacts/solar/thermal_screen.md) evaluates
[56 individual sphere cases](artifacts/solar/evidence/thermal.log).
Absorption efficiency ranges from 0.8654 to 1.2623 and transport scattering
from 0.0153 to 0.1834. A unit projected absorption coefficient and zero
scattering are approximations. These samples neither quantify broadband
error nor establish a calibration requirement. The event solution is
conditional on that grey model. Material qualification, broadband forcing
and actual coupled event admission remain open.

### Dated validation and independent disposition

Ran [terminal gates](artifacts/review/dated.log) on the existing worktree
at 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9. The [source freeze](artifacts/review/dated/model.json)
and associated archive matched through final replay. Of 49 retained paths
only native_parameters.rs, the orchestrator lib.rs, native_parameter_provider.rs
and SC-NATIVEPARAM-001 changed versus the previous June freeze. Admission,
binding exposure, units, formatting, strict all-target workspace Clippy,
anti-evasion and all 10 authority tests passed. Both doc-test harnesses
selected zero tests. Runner and orchestrator passed 1080 with 6 skipped.
[Full workspace](artifacts/review/dated/full.log) passed 2780 with 39 skipped
in 790.187 seconds. Runtime remains non-blocking.

The [rebuilt replay](artifacts/dated/replay.log) records the four Direct
outcomes, independent export comparisons, source and executable hashes,
4 remap tests, 15 optical/composition tests, the late receipt test and
2 event tests. [Replay script](artifacts/review/replay.sh) uses the
environment above. Verify the 697 current evidence entries from this
directory with `sha256sum --quiet -c artifacts/review/dated.sha256`.

Static and Ran. Independent correctness and QA approved the frozen
production change and the scoped diagnostic evidence. The reviewers
checked dated source identity, independent arithmetic, rollback and
optical conditioning. They reproduced the event cases and verified the
explicit distinction between event-time and final phase inventories.
QA verified formatting after the new Rust remainder file was formatted.
Correctness verified the cold receipt rejection and thermal screen.
The orchestrator ran Cargo validation. The reviewers did not independently
repeat the workspace campaign.

Disposition is partial. The initializer is implemented for both cycles.
Ordinary hillslope and watershed jobs still lack the authenticated
managed input and demand join. Direct rejects native publication as
required. The benchmark's cloned receiver is evaluated speculatively,
outside the coupled production transaction. Its pre-event dynamics,
material and thermal optical qualification, shared event commit before
boundary reconstruction, and production rollback remain open. Preserve
all earlier exclusions and promotion holds.

### Direct hydraulic projection and runner test intent

Adopt the authorized singleton neutral air input under SC-NATIVEPARAM
and unchanged INV-SUBHYD-012/019. Add a dated model export for both
columns. Check all ten layers against independent hydraulic reference
values and exact Direct expressions. Use the runner's actual infiltration
and PT authorities with the June forcing and joined hourly Direct guard
in a regression test. For this sensitivity case use sampled hourly 2 m
temperature extrema and incident-energy-weighted VIS/NIR albedo as a
declared PT input. Hold geometry, no crop and no tillage as assumptions.
No observed daily extrema, managed receipt or ordinary job claim.
Retain duplicate, late, identity and rollback checks. Run red before
implementation, focused checks, dual review, A0, binding and units,
workspace formatting and strict lint, authority, runner/orchestrator,
full workspace correctness, and retained evidence replay. Runtime remains
non-blocking. No publication, growth, input-default or solver changes.

### June inventory and optical limit check intent

Independent review found that using available water for the initial
scalar omits residual liquid. Reproduce the runner rejection, use native
total mass for the scalar and the runner's raw layer check for day inputs,
and retain the incorrect setup as a negative. Supersede the external
diagnostic for current replay while preserving prior evidence. Inspect
the actual runner test binary at the private pre-publication inventory
using a debugger with no inferior writes or function calls. Check all
24 receipts, layer changes, forcing and integrated boundary terms,
paired faces, zero hydraulic transfers and terminal inventory. Require
the existing absolute mass and heat terms and reject corrupted evidence.
Keep this independent of publication authority.

For the conditional isothermal node, derive an optical bound for arbitrary
passive reciprocal scattering from the first extinction event. Check
the zero-depth limit and the previous grey result against the retained
monochromatic sphere data. This is a sensitivity analysis, without a new
production transport prescription or any assumed incident spectrum.

### June runner and inventory results

SC-NATIVEPARAM-001 v4 gives both warm dated results a Direct subsurface
export. The arithmetic preserves separate FC and available water expression
orders. Static review confirmed the WB19 threshold, porosity and isotropic
conductivity convention. The two added exact impact-map entries bind
the runner test and fixture to the same contract and critical A1 gate.
Neither has an external suite or assurance watch. There is no empirical
cohort change. No runtime selection, solver, tolerance or SCON change.

The [runner test](../../../crates/openwepp-runner/src/hillslope/tests03/rme.rs)
executes real WB14 input selection and PT computation and supplies their
results to ProductionDirect. The only PT climate operands read are the
sampled temperature extrema and radiation. The [independent calculation](artifacts/hydraulic/reference.log)
gives 26.4926592 MJ/m² of solar energy, effective prescribed albedo
0.1397557953 and Eu 0.008032091 m. The weighted surface reflectance as
a PT soil input and 12.85 to 25.75 °C hourly range are explicit sensitivity
assumptions. The no-crop witness gives Ep zero and Ws one. Unit plot,
bare status and zero roots remain scenario inputs. This test exercises
the runner authorities directly and constructs a typed frame. It does
not parse an ordinary hillslope or watershed job or prove INV-018.

Independent correctness identified the earlier use of 0.1282497897 m
above residual as the lane scalar. The [red run](artifacts/hydraulic/scalar-red.log)
reproduced the ordinary runner's typed raw/scalar inconsistency.
The native seed supplies 0.3689617803 m including residual water.
The corrected test checks the raw layer sum via the ordinary runner,
passes that sum to both day inputs and rejects the earlier scalar.
Both reviewers verified this repair. The published historical harness
and logs remain available only as earlier evidence.

Ran [observe.sh](artifacts/hydraulic/observe.sh) against the hashed
unoptimized runner libtest binary at the production inventory handoff
in 03_executor.rs line 2523. GDB 17.1 reads local debug data with inferior
function calls disabled. A breakpoint pauses the process before inventory
installation and execution continues to the expected typed rejection.
This inspection depends on the source line, debug types and Rust layout.
It changes no numerical operand, visibility or publication decision.
[Actual receipts](artifacts/hydraulic/read1/inventory.json) cover
24 hours with 2342 accepted pieces. [Independent reconstruction](artifacts/hydraulic/check1.log)
checks hourly states, phase and mass, paired heat transfers, all ten
soil layers and daily totals. It uses integrated longwave and sensible
receipts, reconstructed incident shortwave absorption and external
H&P rain calorics. It does not recompute the adaptive trajectory.
The warm soil capacity check uses the independently checked initial
state as the reference. The full increase was 0.096768 kg/m² and
78627.36337546 J/m². Daily differences were 5.55e−17 kg/m² and
−7.74e−8 J/m² within 1e−9 and 1e−6. Eight corruptions were rejected.
The two rain receipts stay in litter. There was no vapor exchange,
ice change, floor drainage, infiltration, lateral flow or root uptake.
These zero terms are tested explicitly. Positive hydraulic transfer,
managed growth, accepted publication and restart remain open.

Two runner test binaries from the focused and workspace builds returned
[byte-identical inventories](artifacts/hydraulic/read2.log), digest
`3ff655ae4d68dfc13f96e474b9d77141d625ffe00fc2a61d48bd7a3cbef58e72`.
The [strengthened check](artifacts/hydraulic/check3.log) also rejects
omitted WB14 retention mass, floor drainage mass and gross freezing.
The original script is preserved in read1/original_audit.py.txt.
To reproduce, run from checkout root with GDB available and the chosen
runner test executable from a debug build. Supply its absolute path
and a fresh directory to `bash artifacts/hydraulic/observe.sh` using
the package-relative script under this directory. Run
`.venv/bin/python -B` on audit_inventory.py with the resulting inventory.json.
The paths for these runs are recorded in each identity.sha256. No test
binary selection by modification time or wildcard.

### Thermal scattering and the zero-depth limit

The [first-interaction proof](artifacts/hydraulic/limit.md) shows that
snow heating and the total exchange difference from bare vanish at fixed
positive cover for a common temperature, provided spectral extinction
depth goes to zero almost everywhere under fixed integrable radiation.
It permits arbitrary passive reciprocal multiple scattering in that
isothermal geometry. This result separates the continuity question from
the physical accuracy of the finite-depth approximation.

[First bounds](artifacts/hydraulic/limit-grid.log) on 168 dry,
monochromatic cases leave every grey **total** within the initial interval.
At 1e−6 kg/m² they exclude 13 of 28 snow shares and five litter shares.
These are separate tests of two recipients. The [single-scattering
escape check](artifacts/hydraulic/escape-grid.log) narrows the total
interval by subtracting a lower bound on energy that escapes after one
scatter. For masses 1e−6, 1e−9 and 1e−12 kg/m², the grey **total** lies
above the sharper upper bound in 16, 27 and 27 of 28 cases respectively.
For 100 µm radius, 50 µm wavelength and 1e−6 kg/m², the grey covered
absorptance is 0.9600032711 versus an upper bound of 0.9600024684.
These small discrepancies concern exact equivalence to an idealized
independent sphere model. They do not quantify broadband bias or
establish a calibration requirement. The two tests assume neither a
flat incident spectrum nor a fitted correction. No production solver
or optical constants changed. Retain the grey reference for conditional
calculations and preserve P-006 and P-010.

The seven tests cover zero depth, signed grey exchange against the
existing angular solution, conservative scattering bounds, domain
guards, ice data and the independent isotropic single-scattering integral.
The red transcripts establish a missing module only. limit1 and limit2
record a missing shared library path and a name collision with the
PT reference. The working command uses the existing LD_LIBRARY_PATH
and resolves the intended grey reference explicitly.

### Thermal development decision

At the hydraulic checkpoint authorization covered grey thermal development, wet grain
optics and finite-depth scattering of sunlight. The owner later authorized
[the dry-grid study](#authorized-thermal-scattering-test-intent).
The following is a candidate only. No production change follows from
these diagnostics. Keep the conditional grey solution available as an
independent limiting reference. Never use it as a fallback on invalid
material or spectrum.

At one wavelength let D and U be downward and upward hemispheric
spectral fluxes, x the covered extinction depth increasing downward,
B the Planck hemispheric spectral exitance π times blackbody radiance,
w the single-scattering albedo, and g the first angular moment. The
[hemispheric mean coefficients and thermal source](https://www.iap.fr/useriap/beaulieu/ARIEL/Cours-Benjamin-charnay.pdf#page=70)
motivate testing a single linear system in each isothermal layer.

    p=2−w(1+g), q=w(1−g)
    dD/dx=−pD+qU+(p−q)B
    dU/dx=−qD+pU−(p−q)B

Require 0≤w≤1, −1≤g≤1, nonnegative finite depth, finite passive
material data, diffuse incident D at the top and U=eB_l+(1−e)D at
the floor. Compare the net face differences with the separate integral
of (p−q)(D+U−2B) over each layer. Test thermal equilibrium, sign reversal,
pure absorption, splitting invariance, first-interaction and one-scatter
bounds, opaque/thin behavior, exact absence and unchanged cover. This
closure is an approximation needing qualification. It can disagree
with angular transport even for pure absorption. Other choices include
retaining the conditional grey model within a demonstrated error domain
or deferring a thermal solver pending measured bulk properties.

A first diagnostic could consume dry ice radii and individual wavelengths
from the pinned grid above. Whole-spectrum use separately requires
qualified sky and litter spectra, frequency integration and tail coverage,
material packing and a wet-state prescription. Scalar downwelling LW
does not specify a spectrum. No zero-tail, scalar rescale, arbitrary
mixing or transposition of the solar closure. Changes would require
SC-LANDSURFACEENERGY P-006 and SC-SNOWENERGY P-010 review, including
the signed heat received by the common node and each resolved stratum.

### Hydraulic validation and independent review

Base main 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9. The [source manifest](artifacts/hydraulic/cut4/model.json)
and matching model.tar.gz retain seven files over the dated initializer
freeze. Five inherited files changed, namely the parameter module, its
integration tests, runner test include list, native parameter contract
and impact map. Two added files contain the runner test and its input.
The 51-path check covers the accumulated package cut. No branch change,
commit, push or removal of unrelated dirty work.

Ran [validation](artifacts/hydraulic/cut4.log) with the established target
and scratch settings. The provider and runner test first failed because
the projection method was missing. The focused provider then passed
8/8. A transient target contention preceded that successful retry.
Initial A0 refused the new test without a current exact-path binding.
The contract exposure table alone did not establish that binding.
Two exact impact-map entries resolved it. The initial runner lint,
cut1 edition formatting and cut2 long-test failures prompted a review
of the fixture construction and exact layer comparisons. The cut3 script
was stopped before the full gate to address the independently identified
scalar problem. Its already running two-crate suite finished, but that
result cannot validate the corrected test.

Cut4 passed fixture regeneration, raw/scalar consistency, the guarded
runner test, whitespace, A0, six binding exposures, units, workspace
formatting and strict all-target Clippy, anti-evasion, all ten authority
checks and 1082 runner/orchestrator tests with six skipped. The two
doc-test harnesses selected zero tests. Runtime remains non-blocking.

Static and Ran. Independent correctness approved the bounded projection
and runner increment after verifying the corrected liquid scalar and the
historical scope distinction. Independent QA reviewed exact source,
guards, provenance, A1 completion and the two debugger captures. Both
reproduced the supplemental optical checks and independently reran
the receipt reconstruction. The reviewers did not run Cargo. Their
bounded disposition retains all activation holds. QA requested recording
the numerical environment. The [dependency and input record](artifacts/hydraulic/environment.json)
hashes the Python executable, package trees, bundled libraries and
metadata excluding bytecode, and each named external audit input.
It does not archive the host or replace the numerical source receipts.

Ran full workspace correctness with the full profile, run
`cc4b25c4-adfb-40f7-929c-e7024eb7d180`. [Result](artifacts/hydraulic/cut4/full.log)
2782 passed, three slow and 39 skipped in 786.500 seconds. All 51 paths
matched before and after the run and after the [rebuilt replay](artifacts/hydraulic/replay.log).
That replay checks the revised external Direct diagnostic against
the production hydraulic export, including 0.36896178027602705 m
for both native liquid and aggregate layers. Its PT input is the
independent decimal reference. The separate runner test executes the
production PT calculation. All four guarded outcomes were reproduced.
The replay passed four remap, fifteen optics/composition, one late
receipt, two event and seven new limit/escape tests, plus the input,
environment and inventory comparisons. From the package directory
run `sha256sum --quiet -c artifacts/hydraulic.sha256` to verify the
807 retained evidence and input files, excluding bytecode caches.
The dated 697-entry evidence manifest also verifies unchanged.

**Disposition remains partial.** The corrected soil export and bounded
June runner test are implemented. The authentic daily inventory closes
before the publication guard. Ordinary job intake and shared watershed
use still need the managed biology and residue transaction, verified
packet provenance and actual plot selection. The optical result resolves
the conditional isothermal continuity question. It does not qualify
finite-depth solar or thermal inputs or the coupled snow clock.
The owner subsequently authorized the bounded thermal scattering
test below. Keep all earlier C3 and publication exclusions and the
owner's non-blocking runtime disposition.

### Authenticated June intake intent, 2026-12-13

Continue from hydraulic cut4 on main at 94e8cef7c. The 807-file manifest
verified before editing. The June test still constructs weather and caloric
receipts locally and supplies a digest literal to select the analysis.
Adopt SC-NATIVEPARAM-001 v5 for the authenticated external point product
only. Move paired intake into the runner library. Require both original
analysis bytes and the exact reconstructed point product. Preserve typed
failure, provenance, right-endpoint convention, H&P identity and the
single rain writer. Exercise the normal library build from an external
caller and the existing joined runner/Direct test with no parallel
test producer. Test byte mutation, foreign cycle, shifted hours, missing
input and independent mass, radiation and enthalpy checks before acceptance.
No duration cap or runtime gate. Keep the broader managed selection and
INV-018 hold, no default change or thermal solver extension. Run focused
red/green, A0, units, BEI, strict lint and format, anti-evasion, authority,
A1, immediate full regression, rebuilt replay, receipt comparison and
independent correctness and QA review. Stop activation at missing authority.

### Multi-clock remap check intent

Extend the isolated reference using the approved cover owner and proposed
v15 enthalpy accounting. No new physics, forcing interpolation or production
assembly. Take an explicit initial history of 1 kg/m², fraction 1/64,
positive prior drainage 0.25 kg/m², topographic deviation 25 m and two
dry strata at density 150 kg/m³. Each holds 3/8 kg/m² of ice at offsets
−2 and −4 K. The lower includes 1/8 kg/m² refrozen ice. Initial litter
at melting carries 0.1 kg/m² ice and 0.01 kg/m² liquid. Treat this as
a manufactured initial state to isolate repartition, without claiming a
previous climate trajectory. The first 1800 s cover change should collapse
two volumes into the common node at fixed tile mass and volume. The
negative signed inventory must refreeze the litter water exactly. At the
next clock start add 0.5 kg/m² prescribed dry snow at 150 kg/m³ with actual
external H&P signed enthalpy using 265 K air and 250 Pa vapor pressure.
Require one resolved volume and no change to litter at promotion. A
third clock with no new inputs must preserve the state. All intervening
heat and material fluxes are disabled to isolate the boundary maps.
Use exact rationals for the independent remap, native litter readback,
paired internal heat, label/geometry checks and atomic rejection of a
stale clock and a wrong proposal. Use 1e−9 kg/m² and 1e−6 J/m² absolute
terms for Rust comparisons. Retain dry snow as external evidence only.

### Managed path diagnostic intent

Trace the ordinary public DirectProductionExecutor on isolated copies of
the CLI01 two-day fixture. Compare the original with a control changing
only the two stated decomposition rates to zero. Inspect the actual
growth, litter and residue construction with debugger calls disabled.
This isolates possible disqualifiers for the managed join under INV-018.
It cannot supply June weather, site management or RME provenance. Preserve
the fixture and release suites unchanged.

### Reverse packet diagnostic intent

Use the proposed collapse rule and SC-LANDSURFACEENERGY v3 overflow
order with actual cover proposals and native litter readback. This
isolated manufactured switch starts with 0.5 kg/m² ice, 0.005 kg/m²
retained liquid at melting and 3.6 kg/m² litter ice. Set the prior
fraction to 1/4, history to 1.01 kg/m² and prior drainage to 0.505
kg/m². Cover uses total resolved water and the regime uses ice only.
Hold external fluxes at zero. Check three floor states at the instant
of collapse, giving all-solid, mixed and liquid-only excess. Use
exact rational arithmetic for both remaps. Export liquid first and
carry the actual signed solid enthalpy to the surviving snow. Rebuild
the common node after the caloric change and require no repeat export.
Require separate lineage, receiver and area checks and rollback on
tampering. Compare real cover and native floor states with the existing
1e−9 kg/m² and 1e−6 J/m² absolute terms. The liquid ledger ends at
handoff. No hydrology partition, new solver, optical closure, production
transaction, snow-free nucleation or continuous-time claim.

For this isolated comparison, treat the retained liquid released by
layer collapse as a remap, separately from the clock drainage flux.
This follows the separation of qout in SnowHydrologyMod.F90 lines
547–557 and zwliq at lines 993–1000 in REF-SNOWCOVER-003. Litter
overflow into hydrology is separately identified. The initial
state has no current-clock snow percolation. This interpretation
does not select new production history terms.

### Shared job diagnostic intent

On fresh temporary copies only, repeat the unmodified and zero-rate
CLI01 controls in both the ordinary Direct caller and the actual
WatershedRunPlan supervisor using the built openwepp-cli-hill. Require
a real worker, generated job, fresh pass and manifest validation, inspect
runtime selection, compare output bytes and verify a missing expected
pass is rejected. This is a path control. Neither case supplies the
June RME management, optics or weather.

### Paired June intake results

**Ran.** [SC-NATIVEPARAM-001 v5](../../specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md)
now binds the June point product and analysis together. The runner
library exports [prepare_rme_june_native_inputs](../../../crates/openwepp-runner/src/rme.rs).
Its input is the retained June 00 UTC analysis and the byte-exact 24-line
point extraction. It checks both digests before projection. The result
keeps the modeled column, 24 requests, all original H&P results and the
corresponding receiver records behind read-only accessors. Changing the
cycle, truncating either file, reordering hours or modifying either byte
stream fails before return. This authenticates a registered extraction.
It does not infer phase from an instantaneous forecast or decode a new
GRIB product. PAI zero, prescribed warm liquid in hours 15–16 and the
right-endpoint convention remain modeling choices.

The [external client](artifacts/paired/consumer.rs) linked the normal
library build. The [reconstruction](artifacts/paired/cut5/linked.log)
verified source custody and every hourly field, including 120 radiation
values and 24 precipitation masses. Only the two prescribed hours
carried water. They delivered 0.096768 kg/m² and 36446.30208244 J/m²
in total. Raw rain was zero throughout. The dry prefix reproduced
1560 accepted pieces. The [runner test](../../../crates/openwepp-runner/src/hillslope/tests03/rme.rs)
exercised the actual PT calculation and Direct execution. The client
and runner both rejected crossed initialization, duplicate rain, invalid
late forcing and final unsupported publication with the frame unchanged.
The soil inventory was 0.36896178027602705 m in both representations.

The [focused](artifacts/paired/read-3ae006630bd3c314.log) and
[workspace](artifacts/paired/read-4fb6bf40239f73d2.log) debug builds
returned byte-identical 24-hour inventories, also identical to hydraulic
read1. Both were observed at the daily publication guard. The independent
[ledger audit](artifacts/paired/check-4fb6bf40239f73d2.log) reproduced
2342 accepted steps, 0.096768 kg/m² of net water gain and 78627.36337546
J/m² of net energy gain including radiative, sensible and rain inputs.
Water and heat residuals were +5.55e−17 kg/m² and −7.74e−8 J/m². Eight
corruptions and three omissions were rejected. No successful commit,
positive infiltration or biological uptake is implied.

### Managed and shared job results

**Ran.** [Managed observations](artifacts/paired/managed-audit.log)
from 1–2 January 2000 used the CLI01 cropland fixture. GDB calls into
the inferior were disabled. Both days showed inactive annual growth,
no annual action, zero LAI and live biomass, and prior stress factor 1.
The measured preview and repeated custody updates agreed. The ordinary
operator decayed 0.001377956626 and 0.001092980080 kg/m². Changing only
oratea and orater to zero in a temporary control removed that decay,
as permitted by INV-PLANT-022. On day one the standing residue floor
still supplied 1e−5 kg/m². FACT=0.99 moved 1e−7 kg/m² to the ground
on each day. Ridge and rill are regional representations of this same
transfer. The control's zero rates cannot establish zero gross transfer.
Needle and fine woody tissue status was also unrepresented. No new
floor or relaxation was added. The path being measured already uses
this cropland rule. Do not transplant this management into the June case.

The [supervisor control](artifacts/paired/shared.rs) checked missing
passes before launch, actual worker completion, generated job output
and the supervisor's fresh pass inventory. The ordinary explicit
selection and supervisor default both selected Direct. Each case's
pass, loss, WAT, plot and water-balance provenance files matched between
the two entry paths. Pass bytes also matched between the two different
management cases. The WAT rows distinguished them. On day two original
minus control soil evaporation was +0.00103438539613 mm and published
storage differed by −0.00103438539614 mm. Independent reconstruction
from pre/post layer stores and day fluxes closed within 1.90e−14 mm
in all four rows. The comparison uses the CLI01 compatibility policy,
including the reported optional groundwater sidecar absence. These
executions qualify neither native activation nor watershed routing.

### Snow boundary results

**Ran.** The [corrected three-clock comparison](artifacts/paired/cut5/linked.log)
used the actual begin/complete cover operations and native litter
readback. Cover rose from 1/64 to 0.99984758421 after prior drainage.
The collapse froze all 0.01 kg/m² of litter liquid. The common offset
was −0.31519756 K. Next-clock snowfall restored a resolved volume at
−3.75109341 K relative to melting. Fresh snow received 5411.535965 J/m²,
and each old stratum gave up 2705.767983 J/m². Their exact rational sum
is zero. Litter energy remained −892.563843 J/m² and the next remap
transferred zero heat. The first check verified aggregate energy while
retaining incompatible source temperatures. Independent review identified
this error. The corrected check redistributes enthalpy at both initial
partition and promotion, retaining source mass, refrozen label and volume.

The [overflow reference](artifacts/paired/reverse.py) compares the
saturated floor to the [linked boundary calculation](artifacts/paired/reverse.rs).
In the cold case 0.005 kg/m² returned as ice carrying −36.58430436 J/m².
The receiver kept that signed value, then equilibrated using its own
specific heat. In the mixed case 0.002 kg/m² left as liquid with 667.2
J/m² and 0.003 kg/m² returned as ice at melting. The last case exported
0.005 kg/m² as liquid with 1668 J/m². The capacity in the Rust check is
1000 × 0.12 × the modeled litter depth. A first run supplied a literal
3.6, one binary64 increment above this computed capacity. The real
seed validator rejected it. The rerun used the defining expression.
The independent inventory retained exact 18/5 kg/m² and unchanged
comparison bounds.

The modeled reference stages material, energy and receipt identities
before commit. It rejects missing, duplicate and corrupt transfers,
including a bad second leg after the first credit, and rejects replay.
The separate Rust check rejects a wrong cover proposal. These checks
isolate the switch under draft common-node rules. They do not join a
live ground-solid owner or hydrology, calculate new reverse-ice optics,
or implement continuous snow integration. The production solid-overflow
guard remains intact.

### Paired intake validation and review

**Static and Ran.** The [52-path cut](artifacts/paired/cut5/model.json)
records the delta over hydraulic cut4 on main, base
94e8cef7c0f52dcf1b60035af2a45af31a7d16e9. The matching model.tar.gz
contains six files. The runner entry module, existing included June test,
native parameter contract, science index and impact map changed. The
runner rme module is new. The other 46 inherited hashes matched. The
[structural red](artifacts/paired/red.log) predates the interface.
Earlier runs recorded target contention, a stale snapshot after import
cleanup and a stop for the reviewer-requested receipt checks. I ran
rustfmt directly on the included June test despite the package's
fragment safeguard. The edition 2024 pass disagreed with the retained
standalone edition 2021 check. Inspection of the cut4 to cut5 archive
difference shows only import order and wrapping of the raw-rain
assertion changed in that correction. The final standalone fixture
and workspace format checks both passed.

[Validation](artifacts/paired/cut5.log) passed source comparison,
fixture regeneration, focused runner execution, A0 (48 contracts,
34 science surfaces), eight binding exposure entries, units, whitespace,
workspace formatting, strict all-target Clippy, anti-evasion, ten
authority tests and 1082 runner/orchestrator tests with six skipped.
The two doc-test harnesses selected zero tests. Both independent
reviewers verified the final receipt assertions, contract scope,
fixture exposure and corrected snow redistribution. Correctness
review requested direct proof of per-hour H&P conversion and convergence
and the modeled rollback witness. QA requested the forcing fixture
binding and traceable execution identities. Both reviewed the CLI01
growth and transfer evidence and the June ledger captures. The
orchestrator owns the full regression. Neither reviewer claimed
managed native admission or production snow readiness.

Ran [full workspace correctness](artifacts/paired/cut5/full.log), run
`5dd34d4a-9e5b-4e5e-9a5b-0c34bf9e22a2`. All 2782 selected tests passed,
three slow and 39 skipped, in 785.471 seconds. The selected full profile
reported 222 binaries and five skipped binaries. This is regression wall
time only. All 52 scoped hashes and the six-file recovery archive matched
before and after execution.

[Final target log](artifacts/paired/final.log),
[reverse transfers](artifacts/paired/final/reverse.log),
[shared execution](artifacts/paired/final/shared.log),
[management](artifacts/paired/final/managed-audit.log) and
[retained controls](artifacts/paired/final/rows/) supersede preliminary
runs. In particular reverse3 predates the stateful reference. Shared1
predates the full provenance comparison and independent WAT audit.
Preliminary diagnostic shell labels differed from the explicitly linked
library target. The final run uses the same target for both.
To reproduce from the checkout, use the established pinned environment,
target and fresh scratch directory. Run `bash "$o/validate.sh" <new-cut>`
where o is the package's artifacts/paired path. Keep the debug binaries
and run the two inventory observations as described above. With the
retained numerical Python packages on PYTHONPATH, pyarrow 22.0.0 and
RME_REFERENCE_LIBRARY_PATH set as for hydraulic replay, run
`bash "$o/after.sh" "$o/<new-cut>" "$o/<fresh-results>"` inside that same
environment. Keep the pinned environment and current build available
through review. The package retains input and source identities, logs
and external reconstruction scripts independently of scratch binaries.

The [rebuilt replay](artifacts/paired/final/replay.log) passed four
remap tests, fifteen optics and composition tests, the late receipt,
two event cases, four limit tests and three escape tests. It reproduced
the earlier June and hydraulic checks and verified the 52-path cut.
The new critical impact-map entries map to the native ground runtime
gate. They select no external A3 suite or assurance watch. The CLI01
fixture and external suites are unchanged. From this package directory
`sha256sum --quiet -c artifacts/paired.sha256` verified 939 retained
evidence and input files excluding bytecode caches. The predecessor
807-entry hydraulic manifest also passed.

### Historical disposition after paired review

Both independent reviewers cleared the corrected intake, isolated
boundary diagnostics and matching-target evidence. Correctness review
also reproduced the final WAT audit and stateful overflow checks.
The qualification is limited to the authenticated external June
input adapter and a guarded Direct candidate. The comparison jobs
are DIAGNOSTIC_ONLY. Empirical calibration remains unclaimed and
identifiability unassessed. No C3 change, limit relaxation, alternate
solver or default activation. Runtime remains non-blocking.

These were the two open decisions at the paired checkpoint. The owner subsequently authorized both bounded studies below.

* Source a bare management and plot prescription for the June job that
  gives the real biological owner its initial state and explicit tissue
  authorities. Authenticate daily carry and zero gross transfers. The
  CLI01 cropland standing-floor result makes that fixture unsuitable
  even with its decay rates zero. If a source has positive transfer,
  the no-transfer path cannot consume it.
* Resolve the [thermal development decision](#thermal-development-decision)
  and the remaining optical and material domains before promoting the
  continuous common node. Retain P-006, P-010 and INV-NATIVEGROUND-017.
  Preserve the actual receiver and event order through depletion,
  restart and reverse transfer. The coupled production join and managed
  RME watershed execution remain open.

### Linked grain-history and optical check intent

Continue at the verified 52-path paired cut on main 94e8cef7c. The
939-entry manifest verified before work. Run a bounded diagnostic of
the approved SNICAR history and finite NIR / conditional grey models
using the actual three-clock cover and enthalpy benchmark. Also check
the management evidence needed for the June bare case. No authorization
for wavelength-dependent thermal development is inferred. For this optical check alone, do not
change production sources, relax bounds or introduce new optical laws.
Use direct checks and two independent reviews. Reuse the paired full
regression only if the frozen source is unchanged.

For the dry benchmark use a single stationary effective optical layer
after each boundary switch. Retain the source labels in the remap and
age the effective radius once per completed 1800 s clock, with initial
100 µm, the pinned lookup, 150 kg/m³, and the fresh contribution only
on clock 1 from 265 K air. The old refrozen label and the newly frozen
litter do not count as newly refrozen snow. Use the CTSM top-layer
temperature and thickness-weighted basal interface with the actual
0.03 m litter in place of soil. Divide the difference by tile depth
f dz. Check the common-node zero gradient and then both post-promotion
gradients against the independent expression |Ts−Tl|/[f(dz+0.03)].
Reject unsupported bins without clipping. This substitution is a
conditional interface test. Density evolution remains outside it.

At each endpoint check 1.3 µm solar beam 90 and diffuse 25 W/m²,
cosine 0.6 and NIR albedo 0.18. Compare the single layer to four equal
optical subdivisions and integrated absorption. For the existing grey
reference check sky 280 and 400 W/m², e=0.96, projected sphere depth,
the actual unequal snow/litter temperatures and independent angular
integration. Require 70-digit calculations with 1e−40 W/m² absolute
closure on common numerical inputs. Check dry-history values to
8 binary64 ULP against independent high-precision replay of the
lookup law. Verify stale/duplicate clock, wrong mass, incorrect heat
or cover and out-of-domain inputs reject before optical carry commits.
Compute instantaneous powers only. No feedback into the prescribed
zero-flux states, no inference of June spectrum or productivity.

For independent replay, read the corrected Flanner NetCDF rather than
the original lookup, select the nearest supported cell using decimal
temperature, density and absolute gradient, and use the algebraically
equivalent dry increment with exponent −1/kappa. Compare actual NIR
powers against a direct two-point analytic solution of the same linear
ODE at the emitted Mie coefficients. Use the signed thermal flux from
the single-layer E3 transmittance. No additional runtime solver.
Distinguish high-precision transport closure at shared optical inputs
from physical uncertainty or binary64 evaluation of Mie data.

### June extrema qualification intent

Examine the matching original GFS 00 UTC cycle for four consecutive
six-hour forecast maximum and minimum 2 m temperature fields, covering
UTC 00–24 on 2024-06-30. Authenticate the retained indexes, source
spans, point, GRIB identifiers, bounds and cell support. Require each
block to enclose all six sampled right endpoints at the printed
precision. Retain the bytes, repeat offline, reject mismatches and
compute the exact day extrema by reduction. Compare PT sensitivity
with the earlier sampled input, retaining the same integrated solar
and explicitly assumed effective albedo. No replacement production
forcing or empirical site claim follows from this source test.

### Owner-adopted RME-only plant-free development

The owner authorized an explicit plant-free prescription for review.
For the closed June 30 UTC singleton only, replace the unsupported
crop/forest assumption with a required, dated, authenticated, no-plant
record. Retain the bare unit plot as an explicit modeled convention,
with the pit slope, no tillage or operations and a fixed dry Napoly
layer. Prescribe no external tissues and no biological material changes.
Construct the packet from immutable authenticated inputs only and run
it through ProductionDirect up to INV-017. No legacy growth surrogate,
closure bypass, successful public native record, default, restart,
thermal-method change or C3 expansion. Runtime remains non-blocking.

Amend SC-PLANT, SC-NATIVEGROUND and SC-NATIVEPARAM and their bindings.
Retain the paired intake API. Require all eight authenticated extrema
messages and the prescribed incident-weighted bare albedo for the
diagnostic PT demand with the existing PT computation and WB14
projection. Test wrong record and every source hash, temporal support,
material and root conflicts, actual runner/Direct execution, independent
PT reconstruction, immutable job rollback, full hourly ledger parity,
and external ordinary callers. Run A0, BEI, units, strict lint and format,
authority and anti-evasion, A1, full correctness, source archive and
reference replay. Two independent reviewers must verify corrections.
No positive transfer, managed crop or active canopy is authorized.

### Qualification of the forcing and bounded exception

**Ran.** The earlier [June PT calculation](#june-runner-and-inventory-results)
used only the instantaneous right endpoints. The retained index also
locates GFS statistical temperatures. The new [eight matched GRIB
messages](artifacts/history/extrema/) come from the same [NOAA GFS
archive](https://registry.opendata.aws/noaa-gfs-bdp-pds/) cycle and
regular Gaussian node. [Acquisition identities](artifacts/history/get1.jsonl)
bind the message SHA-256, byte ranges, exact index lines, grid, units,
packing and coordinates. [Offline reconstruction](artifacts/history/pt.py)
checks these against the dated source and contract. The six-hour
temperature ranges were 291.2–299.1, 286.7–291.6, 286.0–291.7 and
291.9–294.7 K. All six right endpoints in each interval were enclosed.
The 0.1 K lattice follows the GRIB packing. The 299.1 K six-hour
maximum exceeds the largest sampled endpoint by 0.2 K. The minimum
is unchanged. Retain the earlier paired caller as a sampled-extrema
sensitivity only. [Decimal evaluation](artifacts/history/pt1.log)
gives 0.00804664049123703 m for positive potential Eu on this
prescribed bare surface. LAI is zero, so plant demand Etp and actual
Ep are zero. No-crop availability and Ws are one, independently of
the modeled hydraulic coca=1.

The [management record](artifacts/history/management.txt) is a
model-derived June experiment. Its 13.2 degree slope comes from the
pit. Unit dimensions, zero depression storage, an empty plant and
operation set, and no external litter sources are prescriptions.
They do not describe the observed Douglas fir stand. The actual
forest operator requires strictly positive summer foliar biomass
and maximum leaf area, and the pit record lacks a complete GSI and
tissue forcing record. A cropland operation with zero decay still
transfers residue. INV-PLANT-044 and INV-NATIVEGROUND-019 therefore
limit the empty biological identity to the closed, authenticated
unit plot. The ordinary biological requirements remain intact.
Any canopy, transfer, alternate record, later day or additional lane
is outside this experiment.

The [first A0 preflight](artifacts/history/pre-admission.log) exposed
the requirement for one contract per binding. After separating them,
[the next preflight](artifacts/history/pre-admission2.log) rejected
a proposed PT refactor because the same source file is also bound
to the provisional residue contract. Keep that source and its existing
binding unchanged. Use the existing runner PT method on a private
daily projection. The hourly precipitation receipts stay the sole
rain writer. The projection does not authorize a new climate format.

### Three-clock optical results

**Ran.** [The linked trace](artifacts/history/clock.txt) records the
common-node transition, snow addition and subsequent unchanged mass.
[History reconstruction](artifacts/history/optical.py) and the
[independent audit](artifacts/history/audit.py) agree on the following
end-of-clock states and instantaneous absorption. The floor includes
the exposed litter fraction.

| End time (s) | Gradient (K/m) | Radius (µm) | NIR snow (W/m²) | NIR floor (W/m²) | Grey optical depth |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1800 | 0 | 100.054363 | 24.507226 | 37.308683 | 6.131735 |
| 3600 | 89.642224 | 126.069840 | 35.782102 | 26.137193 | 8.110612 |
| 5400 | 89.642224 | 126.740474 | 35.778834 | 26.654507 | 8.067696 |

The [independent power comparison](artifacts/history/audit1.log)
differed by at most 4.31 × 10⁻⁶³ W/m² at shared optical inputs.
[Full precision results](artifacts/history/test.jsonl) retain the two
sky cases and the underlying coefficients. The second clock mixes new
snow, while the last isolates aging. All three have zero wet increment.
The calculation exercises conservation and history order. It does
not establish wet-state carry, broad-band GFS response, thermal
scattering equivalence, or a time-integrated surface energy balance.
The [thermal bounds](#thermal-scattering-and-the-zero-depth-limit)
still apply. The later plant-free authorization changes runner scope
only and requires fresh workspace regression.

### Connected diagnostic entry intent

Use the same closed job in the ordinary hillslope entry and a real
supervised CLI worker. Reserve the explicit .rme-plant-free extension
and a fixed one-line TOML selector. Read the eleven authenticated
files under the request run directory. The supervisor preserves that
directory, validates source and generated selectors, and uses its
normal worker, freshness and failure protocol. Do not admit arbitrary
runfile overrides, sidecar discovery, legacy pass projections, default
native activation, or another publication owner. Require pre-change
rejection, typed post-change rejection at the genuine publication
boundary, conflicting data rejection before execution, no pass or
manifest and the separate successful CLI01 controls. Extend the
critical source cut and rerun the same review and correctness gates.

### Authorized thermal scattering test intent

The owner authorized bounded development and independent review of the
[proposed equations](#thermal-development-decision) on the retained
dry ice grid. The previous open decision is resolved for this test.
Keep the wavelength-specific calculation outside production. Use the
same Mie data, radii, mass, cover and emissivity as the earlier bounds.
Check unit diffuse incremental absorption on the covered fraction
against each retained snow, floor and total first-interaction interval
and the tighter one-scatter ceiling wherever supported. Report all
violations. Reconstruct equilibrium and unequal-temperature net fluxes
independently using per-wavelength Planck exitance. Verify split layers,
exact absence, finite positive mass approaching zero at unchanged cover,
conservative and pure absorbing limits, opaque slabs and domain errors.
Require absolute 1e−40 closure at shared inputs in at least 70-digit
arithmetic. Treat disagreement with transport bounds as a qualification
failure even when the internal fluxes conserve. No new fallback,
tolerance change, spectral weighting or production thermal law.

[The authority test](artifacts/history/cut3/authority.log) found the
new execution binding absent from its expected set. Require all three
authorities on 05_runner_execution_and_outputs.rs, keeping the earlier
two intact. Also require the new plant-free module's three bindings
and retain the existing tests file's original set. Include this test
in the source archive and rerun anti-evasion and the entire suite.

### Angular accuracy check intent

The scalar escape bounds are necessary conditions. Also test the
first derivative at zero depth under unit diffuse incidence with the
retained Mie phase function. Use the uniform incident hemisphere at
first interaction from [the escape proof](artifacts/hydraulic/limit.md).
For a deflection θ, the probability of crossing hemispheres is θ/π
by the spherical lune area. This is the angular average in
[the NOAA-hosted upscatter analysis, Eqs. 3–5](https://repository.library.noaa.gov/view/noaa/22272/noaa_22272_DS1.pdf#page=2).
Integrate that quantity at each of 28 material points rather than
assuming the first cosine moment determines it. Use Gauss–Legendre
in θ at 1536 and 3072 nodes, require normalization, g and refinement
within 1e−8 absolute on the binary64 phase data. No renormalization.
This check concerns the angular approximation, separate from the
1e−40 conservation criterion.

Write β for this crossing fraction, r=1−e, a=1−w. Per unit extinction
depth the downward and reflected beams have first-event weights 2
and 2r. The snow absorption derivative is 2a(1+r), and the floor
derivative is −2e(a+ewβ), accounting for reflected rays scattered
back to the floor. Hence the total derivative is 4ra−2e²wβ. Compare
the proposed closure's β=(1−g)/2 and its small-depth numerical slope
with the independent Mie derivative. A wrong sign precludes a claim
of correct first-order heating even if absolute errors vanish at zero.

[The first workspace attempt](artifacts/history/cut4/full.log)
detected the changed SC-PLANT bytes in the draft canopy report.
Stop the failed run, use the generation-pinned adopt-report-source
check and apply for this declared external source only, verify the
transaction and retain the prior generation chain. Reconcile the
induced locks and new transaction into the source snapshot. Require
fresh gates including full workspace correctness. No assurance report
promotion, ledger edit or assertion of scientific approval.

### Hemispheric projection check intent

The original kernel passed the scalar bounds, yet the [independent
angular check](artifacts/history/angles1.log) showed five opposite
signs. Reject that approximation for first-order absorption. Within
the same authorized dry-grid BVP test the direct hemispheric projection.
For isotropic radiance in each hemisphere the exchange coefficient
is q=2wβ and p=2(1−w)+q. This follows by integrating scattering into
the opposite hemisphere under the same constant-radiance assumption.
Keep physical g for provenance and the one-scatter bound. Store
1−2β separately as the effective exchange parameter for the unchanged
two-stream algebra. No change to the Mie inputs or solver selection.

Use the refined angular integral above and independently reconstruct
β with a different angular quadrature. Require the previous 1e−8
moment and thin secant checks with zero opposite signs. Retain the
same strict bounds and independent flux checks. Test the common node
at 265 K against 250 and 280 K blackbody incident exitance at each
wavelength. Require covered and exposed contributions to equal the
tile sum based on absorptivity, and at zero mass to recover bare litter.
Retain f=0.4 at every positive mass. This diagnostic does not prescribe
a GFS spectrum or prove angular accuracy at finite depth.

### Worker readback intent

Trace the actual child across exec using the same supervisor and CLI
hashes as the terminal route test. Read the private PT carrier before
packet construction and the native inventory before publication.
Reconstruct the seven scalar carrier fields using the original 24 rows,
six-hour extrema and direct inversion of the pressure law. Require
1e−12 absolute agreement in the stated daily units, including the
degree and langley conversions. Require byte-identical inventory,
the existing 1e−9 kg/m² and 1e−6 J/m² closure limits and the same
typed guard. Forbid debugger writes and inferior function calls.

### Connected June results

**Ran.** The [closed library job](../../../crates/openwepp-runner/src/hillslope/rme_plant_free.rs)
requires the dated June column, the 24-row point series, the literal
[management record](artifacts/history/management.txt) and eight GRIB
messages. The [external caller](artifacts/history/caller.rs) deletes,
duplicates and alters every one of the 28 lines, including the format
header. It also truncates and transposes each message. All 100 changes
returned the expected source error. [Two executions](artifacts/history/cut5/job.log)
of the immutable job reached the same guard. The Rust test separately
compares the mutable trial frame to its pre-execution clone after that
late rejection. It checks the actual conductivity, available field
capacity depth and available storage against the paired soil layers.
No new process kernel or PT formula was introduced.

Before the [selector adapter](../../../crates/openwepp-runner/src/hillslope/rme_runfile.rs),
the [ordinary CLI required run_name and the supervisor rejected
the schema](artifacts/history/route-red2.log). This is a behavioral
failure for the selector. Earlier library compilation failures provide
no behavioral baseline. [After integration](artifacts/history/cut5/routes.log)
the CLI returned CLIHILL-E-011 at UnsupportedNativeGroundJoin for
the native daily publication record. The supervisor generated the
same explicit diagnostic selector and launched the real CLI. The
[worker](artifacts/history/worker1/timing.json) exited 1 with the
[same cause](artifacts/history/worker1/stderr.log). The supervisor
reported CLIWAT-E-043. The expected pass and manifest remained absent.
Conflicting management returned CLIHILL-E-010 before integration on
both paths. The CLI rejected legacy sidecar discovery and extra
selector content. The ordinary v1 processing branch stays separate.

[Following the child through exec](artifacts/history/worker1/run.log)
gave a [daily carrier](artifacts/history/worker1.log) with 633.189751434
langley, mean speed 4.50629541 m/s, vector bearing 276.145555 degrees,
mean dew point 4.20152128 °C and precipitation 0.000096768 m. All
seven fields passed independent reconstruction. [At the consumer](artifacts/history/worker1/packet.log),
Eu was 0.008046640491237038 m. LAI, root depth and Ep were zero,
Ws was one, and the inventory contained no plant edges. This explains
why the corrected maximum temperature affects Eu without changing
the plant-free hourly inventory.

The [child](artifacts/history/worker1/inventory.json), [standalone
CLI](artifacts/history/read-cli3/inventory.json), [workspace CLI](artifacts/history/read-cli2/inventory.json)
and [two](artifacts/history/read-3ae006630bd3c314/inventory.json)
[tests](artifacts/history/read-4fb6bf40239f73d2/inventory.json) gave
the same SHA-256 3ff655ae4d68dfc13f96e474b9d77141d625ffe00fc2a61d48bd7a3cbef58e72
as the earlier June readback. [Independent closure](artifacts/history/worker1/check.log)
reconstructed all 24 hours and 2342 accepted steps. Rain brought
0.096768 kg/m² and 36446.302082 J/m². Storage gained 78627.363375 J/m²
of energy overall. Water and energy residuals were 5.55 × 10⁻¹⁷ kg/m²
and −7.74 × 10⁻⁸ J/m². The prescribed dry litter matrix is unchanged.
Liquid storage in that litter is allowed to change. No successful
native output, watershed routing or site calibration is inferred.

### Dry thermal scattering results

**Ran.** [The thermal replay](artifacts/history/thermal1.log) uses
the retained dry independent-sphere optical model for 54.526, 100,
300 and 1000 µm grains. These are numerical Mie phase distributions.
They are not measured snow properties. The prescribed wavelengths
are 8, 10, 12, 15, 20, 30 and 50 µm. Material coefficients enter at
binary64 precision. The boundary calculation uses 80 digits and a
stable decaying form of the [proposed equations](#thermal-development-decision).
Eight [focused tests](artifacts/history/test_scatter.py) passed.
Covered powers are per covered area. Common-node results combine
the covered and exposed terms per horizontal tile area.

[The original calculation](artifacts/history/thermal1/grid.json)
passed 168 first-interaction comparisons, all 84 supported tighter
escape ceilings and the flux checks. Nevertheless the independent
[Mie angular integral](artifacts/history/thermal1/angular.log) showed
that using (1−g)/2 reverses the sign of the initial total absorptance
change at 30 µm for 54.526 µm grains and at 50 µm for all four radii.
For 54.526 µm grains at 50 µm it gives +0.0110511 per unit extinction
depth instead of −0.0354470. This is a negative control. It cannot
serve as a fallback.

[The corrected projection](artifacts/history/hemisphere.py) integrates
the opposite-hemisphere share of scattered power. It keeps the physical
quantity in the optical model, the computed first moment g, separate
from the coefficient 1−2β used to express the exchange term. The latter
enters only the two-stream algebra. The independent [cosine expansion](artifacts/history/moments.py)
starts from the complex Mie multipole coefficients. The angular
intensity is a polynomial of degree at most twice the multipole
count in cos θ. Sample enough points for one additional power,
take the cosine transform, and integrate each term against sin θ and
θ sin θ/π. This checks normalization, physical g and β without using
the Gauss–Legendre weights or the reference intensity routine.

The [projected grid](artifacts/history/thermal1/projected.json) passed
the same 168 cases and 84 ceilings without a bound exception. The
[second solution](artifacts/history/scatter_audit.py) uses the full
matrix exponential with both endpoint conditions. Maximum discrepancy
at shared inputs was 9.74 × 10⁻⁵⁰ across dimensionless absorptances and
spectral powers in W m⁻² µm⁻¹. The maximum independent β difference was
7.31 × 10⁻¹⁴. The 1e−12 kg/m² secant differed from the independent
initial slope by at most 4.47 × 10⁻¹² with zero sign reversals. Upper
and lower half-layer heat integrals matched their own face differences
for the unequal-temperature test.

Let A be covered total absorptance under unit diffuse illumination.
At a shared temperature T, subtract the common blackbody exitance
B(T) from both streams. The shifted problem has zero material source
and incident departure D−B(T). Therefore the signed tile power is
[f A+(1−f)e][D−B(T)]. At zero extinction the transfer matrix is the
identity and the boundary denominator is one. Thus A=e exactly.
Continuity at zero follows for fixed positive cover and finite optical
coefficients without removing the snow area early. The two individual
receiver fluxes also have limits by the same matrix argument. Snow
receives zero and litter receives the bare power. No equality between
snow and litter emissivity was imposed.

| Tile ice kg/m² | Maximum absolute common-node departure from bare litter W m⁻² µm⁻¹ |
| ---: | ---: |
| 0.1 | 0.0673566001 |
| 1e−3 | 0.00885502926 |
| 1e−6 | 9.62333027e−6 |
| 1e−9 | 9.62414241e−9 |
| 1e−12 | 9.62414322e−12 |
| 0 | exactly zero analytically, below 4e−96 in the independent calculation |

These are instantaneous comparisons for f=0.4 with a 265 K common
node, prescribed e=0.96 and two Planck incident spectra at 250 and
280 K. They verify the spectral heat delivered to that node under the
prescription. They do not integrate a new thermal evolution equation.
Finite-depth angular accuracy is separate. Even in the pure-absorption
limit the hemispheric model gives exp(−2τ) where the exact angular
transmittance is 2 E₃(τ). They share the same value and derivative at
zero. They differ at positive depth.

### Spectral identifiability

The hemispheric estimate below is historical. Use the
[ordinates calculation](#seven-line-sensitivity-and-bare-energy)
for the updated seven-line comparison.

The [response envelope](artifacts/history/thermal1/envelope.log)
reconstructs each common heat flux using the absorptance identity.
For 0.1 kg/m² and 100 µm radius, moving 300 W/m² of hypothetical
diffuse illumination from 50 to 10 µm changes the tile input by
4.83763 W/m² at unchanged total incident energy. This is a constructed
nonuniqueness example, not a forecast bias. Moreover even continuous
integration from 8 to 50 µm would omit 11.63–14.56 percent of the
blackbody power at the four tested temperatures. [Independent direct
and dimensionless integration](artifacts/history/envelope.py) checks
both tails. The seven samples carry no implicit quadrature weights.
A scalar GFS flux alone cannot uniquely supply these inputs.

### Decision boundary after the grid check

A possible next experiment would prescribe a diffuse blackbody sky
at T_eff=(LW_down/σ)^(1/4), with Planck exitance at that temperature
and a grey 0.96 litter boundary. The [effective radiative temperature
definition](https://energyplus.net/assets/nrel_custom/pdfs/pdfs_v9.6.0/EngineeringReference.pdf#page=195)
relates temperature to an integrated flux. It does not establish actual
spectral shape. The additional assumption would be the explicit
blackbody spectral prescription. Use σ from the same Planck constants
throughout this calculation. Any difference from kernel radiative
constants must be reconciled before integration. Require passive
bounds on omitted powers at both ends, convergence under independent
wavelength refinement and reconstruction against the supplied total.
No rescaling of samples, assignment of zero tails or substitution
for GFS spectra is authorized by the seven-wavelength test.

The alternative is an actual spectrally resolved irradiance source
with matching area, time and sky support. An empirical sky spectrum
and a prescribed sky represent different data roles. Neither supplies
wet thermal optics, a canopy, a solar spectrum or a finite-depth
angular reference. SC-LANDSURFACEENERGY P-006 and SC-SNOWENERGY
P-010 still govern promotion and the identities of the heat receivers.

### Review and correction record for the connected increment

**Static and Ran.** Independent Rust correctness and QA reviewed the
bounded change. Correctness reproduced the GRIB extractions, PT result
and first three-clock diagnostic. The review identified a needed
distinction between Eu and plant demand, revision-order drift and
the undefined mean wind direction. The corrected contracts and runner
reject a zero wind vector, preserve positive Eu and derive precipitation
from receipts. Rust chains the error sources and distinguishes WB14
from PT errors. The late-failure test now inspects the actual trial.
The reviewer verified the corrections and single PT owner. QA withdrew
a worker-path concern after checking that the assertions already use
the worker directory. QA also verified the child telemetry, seven
carrier comparisons and absence of successful output.

Both reviewers identified or confirmed the first-moment angular defect.
Correctness independently reran the matrix and cosine-moment comparisons
and verified the original five sign reversals and corrected zero.
QA ran the eight scattering tests, regenerated the projected grid
byte for byte and reran the independent audit. The bounded result is
diagnostic only. No review authorizes a new default, spectral forcing
or a general continuous snow solver.

[Attempt 1](artifacts/history/cut1.log) exposed re-export ordering
and line wrap differences. [Attempt 2](artifacts/history/cut2/lint.log)
exposed an excessively precise test literal and three floating-point
equality assertions. The corrected test uses the same binary64 value
and checks the hydraulic fields bitwise. [Attempt 3](artifacts/history/cut3.log)
required the expanded authority expectation above. No old binding was
dropped. Attempt 4 was interrupted after 78 assurance failures, with
2578 tests still unrun. Do not count that result as full regression.
The [dry run](artifacts/history/adopt-check.json) after its shell banner
matched the [applied transaction](artifacts/history/adopt-apply.json).
The tool examined three reports. It changed the generated identity,
draft canopy review lock and one transaction. No approval was invalidated.
The [generation guard](artifacts/history/cut5/generation.log) passed.
The first CLI debugger transcript found the inventory but its shell
check expected a test-thread breakpoint label. The corrected standalone
and workspace CLI traces checked the actual single-thread breakpoint.

### Connected increment validation and reproduction

**Ran.** [The terminal transcript](artifacts/history/cut5.log) covers
the [57-path snapshot](artifacts/history/cut5/model.json) based on
94e8cef7c0f52dcf1b60035af2a45af31a7d16e9 and paired cut5. The
[15-file delta](artifacts/history/cut5/model.tar.gz) contains
SC-NATIVEPARAM v6, SC-PLANT v33, SC-NATIVEGROUND v17, the index,
impact map, binding test, six runner paths and three generated
assurance paths. Prior modifications within these files are preserved.
The authenticated management and GRIB inputs are covered separately
by the package evidence manifest. No adopted thresholds changed.
The common demand owner and kernel are unchanged from the paired cut.

| Check | Terminal outcome |
| --- | --- |
| [Admission](artifacts/history/cut5/admission.log) | 48 contracts and 38 science surfaces admitted |
| Strict exposure and units | 14 NATIVEPARAM, 6 PLANT and 7 NATIVEGROUND rows, no unit findings |
| Format, diff and all-target workspace Clippy | Passed with warnings denied for Clippy |
| [Focused](artifacts/history/cut5/runner.log) | 3 passed, 311 filtered |
| [Two doc-test harnesses](artifacts/history/cut5/docs.log) | Zero tests selected |
| Anti-evasion and [authority guards](artifacts/history/cut5/authority.log) | Passed, 10 tests |
| [Runner and orchestrator](artifacts/history/cut5/a1.log) | 1083 passed, 6 skipped |
| [Full workspace](artifacts/history/cut5/full.log) | 2783 passed, 39 skipped, 790.872 s |
| [Terminal verification](artifacts/history/cut5/terminal.log) | All 57 paths and the delta archive matched |

No external A3 suite is assigned to the changed bindings. No cohort
or protected baseline was changed. The draft assurance source update
received scientific-full validation. The time above measures the
correctness suite. It does not measure model performance or change
the owner's non-blocking runtime disposition.

From the repository root, use the same tools/dev/develop environment,
dedicated target and scratch as the terminal transcript. Set z to
docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/history.
Run `bash "$z/validate.sh" NEW_CUT` with an unused name. The offline
decoder uses /tmp/rme-decoder. For `bash "$z/after.sh" "$z/NEW_CUT" "$z/NEW_RESULTS"`
use the pinned reference libraries and set PYTHONPATH to
/tmp/rme-grey:/tmp/rme-mie and RME_REFERENCE_LIBRARY_PATH to
/usr/lib/x86_64-linux-gnu. These temporary paths describe this host.
[The reference environment](artifacts/hydraulic/environment.json)
retains versions and hashes. Preserve prior logs.

For independent child readback, use system GDB and
`.venv/bin/python -B "$z/audit_worker.py" "$z/NEW_CUT" "$z/NEW_CHILD" SUPERVISOR CLI`.
Use the two executable paths matching NEW_CUT/routes.log hashes. The
workspace build can replace the top-level CLI, so identify the matching
executable under debug/deps by digest. Then run
`.venv/bin/python -B "$z/packet.py" "$z/NEW_CHILD/run.log"` and
`.venv/bin/python -B "$z/../hydraulic/audit_inventory.py" "$z/NEW_CHILD/inventory.json"`.
[observe.sh](artifacts/history/observe.sh) and
[observe_cli.sh](artifacts/history/observe_cli.sh) take a debug test
binary or CLI and a fresh output directory respectively. These checks
observe the private candidate without changing publication behavior.

[The final external replay](artifacts/history/final.log) exited zero.
It rebuilt and compared the [three-clock trace](artifacts/history/final/history.log),
ran 15 solar and four remap tests, and repeated the [eight scattering
tests and both grid audits](artifacts/history/final/thermal.log).
The [overflow](artifacts/history/final/reverse.log), [June routes](artifacts/history/final/routes.log),
[CLI01 WAT comparisons](artifacts/history/final/shared.log) and
[earlier events, limits and controls](artifacts/history/final/replay.log)
all passed. The seven scalar fields, 24 hourly inventories and signed
transfers were verified independently of the reported daily totals.
The earlier 939-entry manifest passed unchanged. From the package
directory, `sha256sum --quiet -c artifacts/history.sha256` verified
all 1201 retained artifact and input entries, excluding the manifest
itself and Python bytecode caches. Failed and interrupted attempts are
kept for attribution. Empty stdout or stderr from an acquisition or
interrupted pilot is never a success predicate.

### Disposition before finite-depth validation

Both independent reviewers verified the terminal source and full
regression. Correctness reran the worker inventory audit. QA confirmed
the final external replay. Neither reported a remaining blocker for
the bounded diagnostic increment.

The authenticated June singleton now has implemented and independently
reviewed input consumption through the ordinary and supervised runner.
It is DIAGNOSTIC_ONLY. The output boundary remains deliberately closed.
The owner-prescribed absence of plants and operations is essential.
It does not change general biological authority, observed canopy data,
or subsequent-day requirements. Calibration evidence remains
NOT_CALIBRATION_READY and empirical parameter identifiability remains
NOT_ASSESSED.

The package as a whole remains open. The dry thermal study establishes
a continuous fixed-cover spectral limit and tests layer heat. Production
zero-snow composition remains AUTHORITY_MISSING for the complete
material and spectral domain and NOT_IMPLEMENTED for the continuously
coupled transaction. The next scientific decision concerns the
[modeled sky experiment](#decision-boundary-after-the-grid-check).
No wider spectral prescription was assumed. Retain the [other holds](#remaining-scientific-and-integration-holds),
existing C3 exclusions, typed rejection and the non-blocking runtime
disposition.

## Finite-depth validation of the dry thermal grid

### Intent

Continue under the bounded thermal scattering authorization at main
94e8cef7c0f52dcf1b60035af2a45af31a7d16e9. Verified all 1201 history
manifest entries and the 57-path connected source cut before starting.
Restrict changes to this record and independent comparison evidence
under artifacts/angular. No solver addition to the model, wider sky
prescription, source or kernel edits. Reuse the exact cut5 full regression
only while every covered source remains unchanged. Run focused controls,
the comparison and reproducibility checks, independent readback, both
review disciplines and final hash verification. Runtime is non-blocking.

Test the retained dry sphere model by counting independent random
histories of a unit diffuse incident photon in covered coordinates.
This is an external falsification test of the existing hemispheric
projection at finite depth. It does not select a simulation method.
Use the [snow photon tracking principle](https://www.nature.com/articles/s41467-023-39671-3)
for the termination categories only. Retain the package's Mie sphere
phase function and the [existing physical assumptions](artifacts/hydraulic/limit.md)
throughout. Draw downward cosine sqrt(U), optical path −log(1−U)
and, at extinction, absorb with probability 1−Qsca/Qext. Otherwise
rotate through the sampled unpolarized Mie deflection with uniform
azimuth. At the floor absorb with probability 0.96 or reflect with
a fresh upward Lambertian cosine. Only top escape, snow absorption
and litter absorption may terminate a history. Require exact totals
and no truncation, clipping, fitted corrections or redirected paths.
Use inverse sampling of a numerical angular CDF. Check unit integral,
first cosine and hemisphere-crossing moment to 1e−8 against the
registered inputs before use. Keep discretization separate from
sampling uncertainty.

Use all 28 radius and wavelength combinations at both 0.1 and 0.001
kg/m² with f=0.4. Use 2^20 independent draws per combination per
pass. Compare two separate seeds and doubled angular resolution.
Check all three terminal fractions against the predicted snow, floor
and escape probabilities. Predeclare a simultaneous Hoeffding
half-width sqrt(log(2×336/0.001)/(2×2^20)) for 336 comparisons.
Count a reproducible discrepancy only when both runs exclude the
prediction on the same side. Report all exclusions. This is a
sampling screen conditional on the discrete distribution, neither
a physical acceptance tolerance nor permission to claim agreement
from lack of resolution. Require no duplicate or missing rows and
exact identity of the retained reference. Test zero depth, pure
absorption, forward scattering, conservative and invalid cases
before measurement. Reconstruct the corresponding tile heat effect
at the common-node test temperatures, retaining the signed floor
term. Preserve both successful and failed evidence. Use one paired
run and a named independent repeat of selected cases for review.

Use 131072 and 262144 equal deflection bins. From the degree ≤2N
Mie intensity for N multipoles, evaluate the cosine polynomial at
the Simpson endpoints and midpoints by discrete cosine transforms.
Require nonnegative density and strictly increasing cumulative
weights, and verify the raw weight sum and the moments of the actual
bin-center distribution. Sample by the cumulative sum in its own
units. Use NumPy PCG64 seed vectors (20261213, refinement, material
ordinal, mass ordinal) ordered by increasing radius, wavelength
and mass. Require exact repetition at radius 100 µm, wavelength
50 µm for both masses and resolutions. Record first and final hashes
and verify the earlier thermal grid independently. Check the
reproducible discrepancy classification with a second calculation.

### Unequal-temperature comparison intent

Before measuring, add a distinct reciprocal illumination control on
the same 56 cases and both resolutions. Launch 2^20 upward Lambertian
histories from the floor using seed prefix 20261214. Count subsequent
snow absorption C, floor return and top escape E. Repeat the same two
selected points as for downward histories. At zero depth E=1. For
unit top incidence let A_s and A_l be the snow and litter shares.
By path reversal A_l=e E for a reciprocal scattering law and diffuse
floor. Use a separate simultaneous 0.001 family risk for the 336
upward terminal shares. Require |A_l−e E|≤(1+e) times the stated
half-width. If this check fails, do not qualify the interpretation.
At the registered 250 K sky, 265 K ice and 270 K litter, let D, B_s
and B_l denote spectral exitances. Equilibrium and linear superposition
give the covered net powers per unit wavelength

    Q_s = A_s (D−B_s) + e C (B_l−B_s)
    Q_l = A_l (D−B_l) − e C (B_l−B_s).

Require 1e−40 absolute internal closure at shared inputs, including
cancellation of the two exchange terms. Compare to the earlier
projected powers using the sum of the absolute coefficient weights
times the terminal-share half-width. Retain both signed outcomes
and the number of same-side exclusions for each recipient and their
sum. The combined risk is bounded by 0.002 under independent sampling
within each ensemble. Include paired controls, exact row count and
repeat checks in the same evidence run. No inference to wet material,
observed atmospheric radiation, or actual stand temperature.

### Finite-depth outcome and bounded discrete-ordinates intent

**Ran.** Both sampling passes independently excluded the projected
hemispheric results on the same side for 34/56 snow shares, 33 litter
shares and 22 escape shares. This rejects the approximation for finite
depth. No thermal solver is activated. The owner authorized development
and review of a discrete-ordinates reference on the same dry grid.
Use only artifacts/ordinates and this record. No production authority,
wet extrapolation, wider spectra, alternate dispatch or tolerance change.

Use [Stamnes et al. (1988)](https://ntrs.nasa.gov/citations/19880058113)
as the plane-parallel discrete-ordinates source. For unit diffuse
incidence, solve the axisymmetric slab with vacuum below, retaining the
full polynomial of the pinned Mie coefficients. This is still scalar,
unpolarized, elastic scattering. With cosine positive down, weights
w on [−1,1], and y_i=sqrt(w_i)πI_i, solve M y′=−H y where M=diag(μ)
and H=Id−ω sqrt(w) K sqrt(w). K is the azimuth average kernel per
unit cosine expanded as Σ_l (2l+1) β_l P_l(μ) P_l(μ′)/2 with β_l the
Legendre moments of the phase density. Require β₀=1 and β₁=g to
1e−8. Use exact-degree quadrature for the registered Mie polynomial.
No delta scaling, coefficient repair or negative truncation.

Order downward directions first. Use Gauss–Legendre on each hemisphere,
n=max(64,N+2) then 2n per hemisphere for N Mie coefficients.
Solve Mv=λHv for positive λ and pair by reflection. Reference the
decaying modes at their respective incoming faces. For downward and
upward blocks D,U of the positive eigenvectors and diagonal
E=exp(−τ/λ), solve D x+U E y=sqrt(w_down), U E x+D y=0.
Use −expm1(−τ/λ) for face differences. Compute reflectance R from
the upward change, absorptance A by analytical integration of
2(1−ω) times the weighted intensity over depth and transmission
T_face from the bottom downward flux. Compare 1−R−A independently with that flux and
the independent net face loss. Require coefficients in the closed passive interval [0,1]
and reject nonconvergence or invalid optics. These static binary64
angular coefficients require absolute phase normalization, boundary,
integral and face residuals ≤1e−8. Also require absorption and
reflection differences in depth-scaled units ≤1e−8 against the face
changes for τ≤1 using min(τ,1) at positive depth. No thresholded
mass or repaired probability.

For the registered isothermal layer over the Lambertian floor solve
the two boundary fluxes in departures from the snow Planck exitance
with at least 70 digits and absolute 1e−40 internal closure on shared
coefficients. Check direct and independent reciprocal reconstructions
for both illumination directions, unequal temperatures and common
temperature, half-layer or equivalent independent split controls,
analytic zero and pure absorption, equilibrium, signs, prior angular
bounds, and thin slope. Require coarse/fine absolute share agreement
within 1e−6, and thin total secants within 1e−5 of the prior Mie
derivative. Require all 112 downward and 112 upward ensembles within
their existing simultaneous intervals, including the existing heat
checks. A discrepancy remains visible even if the other tests pass.
No physical accuracy or deployment tolerance follows from these
evidence predicates. Before the grid run use focused tests including
negative cases. Allow one paired grid comparison for the 168 points,
a selected independent reproduction, numerical correctness and QA
reviews and source verification. Preserve prior failures.

For degree L=2N, compute β_l with a cosine rule at 2L+2 midpoint
angles. The Fejér weights integrate all polynomials through degree
2L against dμ. The unpolarized density is 2π times the pinned
unit-normalized intensity. Independently verify the zeroth, first
and hemisphere-crossing moments and compare the second through
sixteenth Legendre moments against the actual discrete photon CDF
at both resolutions. Require differences ≤1e−8 for those smooth
moments, with no normalization of the kernel. Check a representative
isotropic scattering slab against a separate small matrix boundary
solution. Before a paired full grid, exercise angular setup and
the external matrix and heat checks separately. Reproduce the
100 µm radius and 50 µm wavelength subset exactly after the run.

**Pre-measurement review correction.** The reviewer flagged the
risk of asserting conservation by defining transmission as 1−R−A.
Use the directly evaluated bottom transmission for comparisons to
photon counts. For very thin layers use the cancellation-safe
downward face change d from the modal amplitudes with expm1. Use
T=1−d, R from the upward change and d−R for boundary heat. Retain
the independently integrated absorption A and compare it with d−R.
Check raw faces and transfer differences before any heat calculation.
Only the optical coefficients are binary64. Require [0,1] with
the exact zero and unity endpoints allowed. Scaled errors divide
absolute differences by min(τ,1) for positive τ. Separately test
T_face against 1−d. Use the Fejér rule above for coefficient recovery,
independent of the smaller hemisphere transport quadrature. Require
a reflected eigenbasis constructed by symmetry. The first invocation
of test_optics.py as a script selected no tests. Discovery ran all
three focused optical checks before transport measurement.

### Photon comparison and independent review

**Ran.** The [paired log](artifacts/angular/first.log) records 10 tests,
10 rejected evidence mutations and four exact repeats. The
[raw counts](artifacts/angular/first/grid.jsonl) cover 234,881,024
primary histories excluding repeats. The largest reciprocity gap was
0.001244 or less against 0.004958 (rounded). Maximum phase moment
error was 3.21e−11 or less. With a half-width of 0.00252947 for each
terminal fraction, the largest fine snow absorption difference
was 0.08198 at radius 300 µm, wavelength 10 µm and 0.1 kg/m².
Both resolutions also exclude the same side of 27 snow heat, 33
litter heat and 31 total heat predictions. Each common-temperature
tile check has 22 such exclusions. See the
[second calculation](artifacts/angular/first/audit.json).

Before measurement the [zero-depth control](artifacts/angular/zero-check.log)
caught an unconditional floor absorption at zero depth. The corrected
boundary samples floor absorption and diffuse return at actual emissivity.
The run also checks the distinct floor-launch seeds. Correctness and
QA reviewers independently accepted the negative interpretation.
The new angular setup addresses QA's higher-moment question with the
actual binned distributions. Finite-depth disagreement leaves the
earlier analytical zero-depth identity intact.

### Discrete-ordinates controls

The [initial flux test](artifacts/ordinates/check-flux1.log) exposed
a missing direct transmission output and an absorption slope half
the required value. For unit diffuse irradiance the face integral
uses 2μ sqrt(w) and the depth integral uses 2(1−ω) sqrt(w).
Test both against 2 E₃(τ) for pure transmission in an absorbing
slab and the independently derived isotropic thin-layer slopes.
For Δ=1−E compute d and R by applying the face weights to
D Δ x−U Δ y and U Δ x−D Δ y respectively. This avoids subtracting
nearly equal intensities. Compare these changes to the outgoing
faces and the depth integral separately.

Full discovery initially found names shared with solar evidence
([test module](artifacts/ordinates/focused2.log) and
[slab](artifacts/ordinates/focused3.log)). Restore the search path
after importing the photon helper and distinguish the angular test
filename. The [thin control](artifacts/ordinates/focused4.log) then
caught use of a direct face value inside a depth-scaled difference.
Use the prescribed upward change there and check the direct reflected
flux separately in original units. All thresholds remain as registered.

### Dry grid results

**Ran.** [All 14 controls](artifacts/ordinates/focused5.log) passed.
The [paired run](artifacts/ordinates/first.log) completed with zero
failed comparisons. It covers four radii, seven wavelengths and six
mass loadings at both angular orders. The [raw grid](artifacts/ordinates/first/grid.jsonl)
contains 336 rows. All 12 selected rows reproduced byte for byte.
[Negative readback](artifacts/ordinates/reject1.log) rejected all nine
mutations, including corrupted transmission, integrated absorption
and heat. The [source list](artifacts/ordinates/first/inputs.sha256)
binds the calculation and retained comparison inputs.

| Quantity | Largest absolute difference, rounded up | Registered limit |
| --- | ---: | ---: |
| Phase kernel normalization | 7.027e−9 | 1e−8 |
| Legendre moments vs photon CDF | 3.048e−9 | 1e−8 |
| Face closure | 8.298e−13 | 1e−8 |
| Depth-scaled absorption residual | 2.723e−12 | 1e−8 |
| Heat reconstruction, W m⁻² µm⁻¹, and unit shares | 5.000e−60 | 1e−40 |
| Coarse to fine terminal fractions | 4.223e−9 | 1e−6 |
| Thin secant vs Mie derivative | 2.540e−10 | 1e−5 |
| Downward photon fractions | 0.001032 | 0.00252947 (rounded) |
| Upward photon fractions | 0.000742 | 0.00252947 (rounded) |

Both orders passed all retained first-interaction intervals and
84 escape ceilings each. Both matched all 112 downward and 112
upward photon ensembles within the registered uncertainty. The
unequal-temperature powers and both common-node checks passed
the corresponding propagated bounds. At the largest earlier snow
discrepancy the hemispheric result assigned 74.64% of incident
power to snow. The new result assigns 66.54%. The two independent
samples gave 66.58% and 66.44%. At absence the snow share and
heat are exactly zero and the litter receives the bare exchange.

To reproduce from the checkout root in the verified reference environment,
export PYTHONPATH=/tmp/rme-grey:/tmp/rme-mie and
LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu on this host. Run
the [photon script](artifacts/angular/run.sh) and the
[ordinates script](artifacts/ordinates/run.sh) with a fresh directory
name each. The latter compares against the retained photon file.
For readback alone run the [audit](artifacts/ordinates/audit.py)
and [negative checks](artifacts/ordinates/reject.py) with the path to
the retained ordinates first directory using .venv/bin/python -B.

A separate [split control](artifacts/ordinates/split.py) after the
grid run uses unweighted radiances and an augmented matrix exponential.
This is supplementary evidence only. The pre-grid controls used the
whole-slab small matrix exponential and independent heat tests. The
split script and log are bound separately in the [package manifest](artifacts/angular.sha256)
and have no role in the paired run input hashes.
It solves for the shared interface directions and directly integrates
absorption in each half. Separate net face losses and the whole-slab
ordinates results agree [within 2.23e−16](artifacts/ordinates/split.log)
for a pure absorber, isotropic scattering and positive and negative
first-moment scattering at optical depth 0.2. This check uses two
directions per hemisphere and synthetic phase functions. It makes
no additional claim about the range of ice parameters.

### Independent review of the angular calculations

The two review conversations were separate from the implementation
and numerical evidence authors. The correctness reviewer flagged
the circular transmission test before measurement and verified the
direct-face correction. The selected repeat and audit are in
[the completed run](artifacts/ordinates/first.log).

> **Ran/read back (numerical correctness, `/root/angle_review`):** I independently reviewed the photon phase/path accounting, reciprocal unequal-temperature reconstruction, full Mie/Fejér coefficient recovery, symmetric discrete-ordinates eigensystem, cancellation-safe face differences, analytical absorption integral, Lambertian floor series, grid adapter and audit guards. The corrected 336-row ordinates capture and 12 byte-identical repeats passed my direct audit with zero failed comparisons; all nine corruptions were rejected. Maximum downward/upward photon differences were 0.00103101/0.00074143 versus 0.00252947, coarse/fine share drift was 4.22221e-9, face closure 8.29781e-13 and scaled absorption residual 2.72269e-12. The earlier hemispheric finite-depth projection is therefore falsified on the retained dry grid, while the independently derived discrete-ordinates reference agrees with both photon ensembles and preserves the zero/thin limits. I find no remaining numerical-correctness blocker for this bounded evidence increment. This does not qualify wet, broadband, polarized/dependent-scattering, canopy, calibrated-site, production-runtime, or continuously coupled behavior; existing C3 exclusions and non-blocking runtime disposition remain.

> **Ran/read back (numerical correctness, `/root/angle_review`):** I independently reviewed the post-grid `split.py` control. Its unweighted-radiance matrix exponential propagates two distinct half slabs, resets the absorption accumulator at the midpoint, and independently closes each half’s net face-flux loss to its own absorption integral before comparing their sum with the modal full-slab result. Pure absorption and forward-, isotropic-, and backward-biased scattering cases all produced positive absorption in both halves; midpoint, vacuum-base, face-flux, reflection, transmission and summed-absorption residuals were at most 2.221e-16 against the registered 1e-12 limit. No additional numerical-correctness blocker was found.

The 1e−12 check belongs to the standalone split control. It does
not alter the predeclared grid tests.

> **Ran/read back — QA (`/root/angle_qa`)**
>
> Findings: none consequential.
>
> I independently reran ordinates audit and mutation readback: 336 unique rows, 12 byte-identical repeats, zero failed comparisons, and all nine corruptions rejected. The retained input manifest verified. Photon evidence supports the bounded negative result: same-side exclusions were snow 34 (7 at 0.001, 27 at 0.1), litter 33 (7, 26), and escape 22 (1, 21).
>
> The post-grid split control reran identically; its four synthetic cases close within 2.23e−16. Package text now correctly labels it supplementary post-grid evidence, not a pre-grid gate; its source and log verify in the package manifest. Pre-grid focused evidence contains the independent small-matrix and heat controls.
>
> Non-blocking follow-up: none beyond the stated exclusions—this does not qualify wet, broadband, canopy, production, or calibrated-site behavior.
>
> QA pass for the bounded photon/discrete-ordinates evidence increment. No grid or Cargo rerun performed.

### Disposition after discrete ordinates

**Dry finite-depth reference passed within the declared domain.
Package remains open. Runtime remains non-blocking.** Use this result
only as a comparison for scalar independent scattering by dry ice
spheres at the retained points. The seven wavelengths do not specify
a sky spectrum. The [broader sky decision](#decision-boundary-after-the-grid-check)
remains open. Wet thermal optics, packing, solar forcing and continuous
event integration remain subject to the [existing holds](#remaining-scientific-and-integration-holds).
No branch was added to the runtime. Preserve the C3 exclusions,
DIAGNOSTIC_ONLY June route and typed publication refusal.

The terminal increment changes this record and adds angular and
ordinates evidence plus the [1249-entry manifest](artifacts/angular.sha256).
Rechecked the 1201 predecessor entries, paired input hashes and 57
connected source paths with their archive at the same base.
The [previous full correctness run](artifacts/history/cut5/full.log)
of 2783 passed and 39 skipped and [real June execution](#connected-june-results)
apply to unchanged production sources. Neither workflow was repeated
for this evidence-only increment. Any production integration still
requires its own independent review, actual runner and Direct evidence
and full correctness regression before acceptance.

## Spectral boundary and bare-limit reconciliation

### Scope and protocol

On base 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9, verified all
1249 angular manifest entries and the 57-path history cut. Only this
record, artifacts/spectrum and its digest are in scope for this
check. Reuse the unchanged production regression. Before selecting
a broader illumination law, replace the earlier spectral
nonuniqueness example with a calculation using the reviewed
ordinates results. Evaluate both angular orders, all masses and
radii, f=0.4, e=0.96. Reconstruct the response to two equal-power
monochromatic inputs from the captured heat and separately from
raw reflection and downward loss. Require the shared-coefficient
identities within 1e−40, exact absence, positive spread at the
registered 100 µm and 0.1 kg/m² point and agreement of tile
coefficients within the pre-existing 1e−6 angular limit. Include
the 300 W/m² example and use the actual 24 hourly scalar LW
operands common to the CLI and worker for a conditional daily
sensitivity at this fixed geometry. These extrema apply only to
mixtures of the seven lines. They prescribe no forecast spectrum.

Independently compare the native and snow contractual σ with the
integral of the retained SI Planck law at 250, 265, 270, 273.15 and
280 K. Report the signed daily bare-energy offset at each constant
temperature. Verify both a dimensionless integral and analytic
evaluation with ≥70 digits, agreement within 1e−40 W/m², direct
bare and reciprocal reconstruction, guards for missing, corrupted
and mismatched operands. No hidden rescaling, new acceptance
tolerance or change of kernel constants. Run focused controls, one
readback with independent reconstruction and mutation checks,
two independent reviews and final custody checks. Hold any
extension of the wavelength domain for owner direction.

### Wet grain carry control within approved NIR scope

Exercise the existing [grain law](artifacts/solar/grain.md) and
[finite NIR reference](artifacts/solar/optics.md) without altering
the prior evidence. This is a separate prescribed three-clock trace,
independent of any sky decision. Use a single melting layer, 0.125
kg/m² per tile, initial dry radius 100 µm, cover 0.4, prescribed
density 150 kg/m³, zero gradient, no external mass or drainage.
At the start of each 1800 s clock supply only signed phase heat
333600 times the liquid change per tile, giving endpoint liquid
1/256, 1/128 and zero kg/m² respectively. Hold the phase state
through the clock. Apply the SNICAR update once using that state
and the actual refrozen mass. Require exact material and latent
balance, positive wet increments on the first two clocks, none
on the last and preservation of prior radius. Verify rejection of
wrong heat, wrong refreeze, stale clock, invalid state and out-of-domain
liquid before commit. Reuse 1.3 µm, beam 90, diffuse 25, cosine
0.6, albedo 0.18 and all prior history checks including 8 ULP
independent radius replay and 1e−40 W/m² integrated closure for
one versus four subdivisions and analytic eigenmodes. Use the
corrected NetCDF in the audit. Require accepted optical coefficients
from the actual liquid and ice and reject misuse of a dry-only
reconstruction. Freeze focused controls before one recorded
sequence, review and validate readback in this increment. No
thermal wet optical assumption, elapsed melt trajectory, production
transaction or flux feedback is implied.

### Wet NIR results

**Ran.** The [clock trace](artifacts/spectrum/wet1/wet.jsonl) and
[independent reconstruction](artifacts/spectrum/wet1.log) give
the following endpoint values per tile. Wet growth is the increment
before mixing the refrozen material into the radius history.

| End (s) | Liquid (kg/m²) | Wet growth (µm) | Final radius (µm) | Snow NIR (W/m²) | Floor NIR (W/m²) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1800 | 0.00390625 | 0.184470 | 100.238833 | 4.738913 | 81.215516 |
| 3600 | 0.0078125 | 1.468734 | 101.761390 | 4.565857 | 81.695850 |
| 5400 | 0 | 0 | 157.948702 | 4.572527 | 84.613391 |

Each prescribed melt adds 1303.125 J/m² and the final refreeze
removes 2606.25 J/m². Exact rational receipts recover the original
ice mass and latent inventory. The grain state retains the refreeze
history. The largest independent power residual was below
4.96e−64 W/m². Readback rejected altered history, refrozen mass,
phase heat, dry-only optics and snow power. Both calculations share
the refractive-index readers and Mie implementation. They independently
evaluate the volume mixing arithmetic, history and transport.
This supports conditional wet grain carry at 1.3 µm and prescribed
density. The NIR powers are diagnostic samples and do not supply
the phase heat. The example establishes no wet thermal optical law.

The correctness reviewer requested explicit manifest entries for the
original SNICAR and ice-index tables. Both readers already enforced
the pinned hashes. Preserve the [first script](artifacts/spectrum/wet1/run_wet.sh)
and repeat only the short wet trace with both files in the inventory.
Require byte-identical rows. The [original invocation list](artifacts/spectrum/wet1/invocation.sha256) records the script
at its original invocation path. Its copy in wet1 preserves the original
digest after the script amendment. QA identified the stale invocation
path in the first readback manifest. [The relocated list](artifacts/spectrum/wet1/inputs.sha256)
now points to that preserved copy. Only the first path changed.
The original list is historical and cannot verify against the amended
script at its former path. Use wet2 as the terminal replay.

[The repeated trace](artifacts/spectrum/wet2.log) matched exactly.
[Terminal input custody](artifacts/spectrum/wet2/inputs.sha256)
covers both source tables and the independent companion.

### Line response controls

Before the line readback, the [opaque-limit control](artifacts/spectrum/control.log)
compared two different finite-precision representations of 0.976
for exact equality. The [corrected check](artifacts/spectrum/control2.log)
uses the predeclared 1e−40 identity criterion at positive depth.
Exact absence remains mandatory. Apply cover to the covered flux
coefficient A only once as e+f(A−e). The independent calculation
uses R and stable downward loss d from the raw slab, returning
escape R+(1−e)(1−d)²/[1−(1−e)R]. Check the implied tile response
against both stored common-temperature powers. At the correctness
reviewer's request independently match the two live captures to the
ordered hourly point file, including duration, and reject an altered
hour. The original synthetic test helper tried to hash a missing
worker before the reader could reject it, and binary64 generation of
a decimal fixture perturbed its expected span. Use the literal serialized
endpoints for the expected span and pass the known digest through
the missing-file check.

### Seven-line sensitivity and bare energy

**Ran.** [Seven focused tests and six damaged readbacks](artifacts/spectrum/first.log)
passed. The [48 response rows](artifacts/spectrum/first/lines.jsonl)
agree with the independent reconstruction at both angular orders.
Maximum error against stored common-node powers was 5.00e−60 W/m²/µm
or less. Maximum change in the dimensionless tile coefficient under
refinement was 9.16e−10 or less. All absent cases return 0.96 exactly.

At 100 µm radius, 0.1 kg/m² ice and 40% cover, the fine tile
absorptance is 0.965063185 at 50 µm and 0.974692205 at 10 µm.
Moving the same 300 W/m² of incident power between those lines
changes absorbed power by **2.888706 W/m²**. This supersedes the
4.83763 W/m² estimate from the rejected hemispheric approximation.
The 24 ordered inputs match the CLI, worker and reconstructed point
and give 27.8316 MJ/m² of incident longwave. Applying the two
line allocations to those same hourly totals at fixed geometry
gives a difference of **267.991 kJ/m²** over the day. These are
extrema over mixtures of the seven lines because absorbed incident
power is linear in the nonnegative line weights. June was a bare
diagnostic. This constructed sensitivity estimates neither an actual
June snow state nor the error in a forecast.

[SC-NATIVEGROUND-001](../../specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md)
and [SC-SNOWENERGY-001](../../specifications/science-contracts/contracts/SC-SNOWENERGY-001.md)
both fix σ at 5.670374419e−8 W m⁻² K⁻⁴. For the retained Planck
constants, σ_SI = 2π⁵k⁴/(15h³c²) = 5.67037441918442945e−8
in the same units. At fixed incident power the difference in
bare net power entering litter is e(σ−σ_SI)T⁴. At 273.15 K
this is −9.85613e−9 W/m², or −0.000851569 J/m² over 24 hours.
This is a real boundary mismatch even when the snow coefficient
is exactly zero. The [numerical integral](artifacts/spectrum/check.py)
and analytic SI result agreed within 1e−40 W/m² at all five temperatures.

For any future Planck integration use a single derived constant
on both sides, including sky inversion, material emission, the
native bare receiver and both snow and litter equilibrium tests.
This would require a coordinated canonical change and exact-source
regression before promotion. The current calculation changes no
constant, introduces no spectral weights and adds no correction
at zero snow.

For replay use the [same environment](artifacts/hydraulic/environment.json)
as for the angular checks. From the checkout root run
[run.sh](artifacts/spectrum/run.sh) and [run_wet.sh](artifacts/spectrum/run_wet.sh)
with separate unused directory names. The stored [line input list](artifacts/spectrum/first/inputs.sha256)
binds the two contracts, kernel expression and all three hourly sources.

### Independent review of line and wet-grain evidence

Both reviewers were separate from the producer and audit authors.
The numerical reviewer verified the hourly operand and wet-source
custody changes described above.

> **Ran/read back (numerical correctness, `/root/angle_review`):** I independently reviewed and reran the bounded spectral and wet-NIR readbacks without rerunning the ordinates grid or Cargo. The 48 line-extrema rows have exact zero-mass response, match the raw-reflection/downward-loss reconstruction to 4.997e-60, and differ between angular orders by at most 9.159e-10 against 1e-6. Both retained consumers match the ordered 24-hour point-source LW operands. At 100 µm and 0.1 kg/m², moving the same 300 W/m² line input from 50 to 10 µm changes absorbed tile input by 2.888706 W/m²; the fixed-day seven-line envelope is 267991.03 J/m². The analytic and dimensionless Planck integrals agree within 1e-40; replacing contractual sigma=5.670374419e-8 by the SI evaluation gives only −0.000598 to −0.000940 J/m²/day of bare net-heat change over 250–280 K. All line mutations rejected. The repeated three-clock wet trace is byte-identical with complete source custody; exact mass, latent heat and refreeze ledgers, 8-ULP grain replay, actual ice/water optical mixture, analytic eigenmode powers and four-way split close with a peak independent residual 4.953e-64, and all five wet mutations reject. I find no numerical-correctness blocker for this evidence-only increment. Residual scope is explicit: seven monochromatic lines do not define a forecast or broadband sky spectrum, and the prescribed 1.3 µm endpoint trace does not qualify a melt trajectory, wet thermal optics, independent refractive-index/Mie implementation, flux feedback, canopy/site calibration, production coupling or runtime. Existing C3 exclusions and the non-blocking runtime disposition remain.

> **Ran/read back — QA (`/root/angle_qa`)**
>
> Findings: none remaining. The initial wet1 stale-script manifest finding was corrected: the relocated manifest verifies the preserved script; the historical invocation list is explicitly non-verifying; wet2 is correctly identified as terminal.
>
> Spectral readback passed: all 48 line cases, heat reconstruction residual 4.997e−60, angular refinement 9.159e−10, and six altered-result mutations rejected. Wet-NIR terminal readback passed with 4.953e−64 maximum residual; history, refreeze, heat, dry-only optics, and power corruptions were rejected. Terminal spectrum, wet2, and package custody manifests verify.
>
> QA pass for the bounded spectral-boundary/bare-limit and prescribed wet-NIR diagnostic evidence. It establishes neither a sky-spectrum prescription nor wet thermal optics, production feedback, or runtime adoption.

### Disposition before the broadband experiments

**Both checks passed. Package open. Runtime remains non-blocking.**
This increment touched the record, artifacts/spectrum and the
[1274-entry manifest](artifacts/spectrum.sha256). All predecessor
entries verified, as did the connected 57-path source and archive,
input inventories, local links and whitespace. Reused the unchanged
[June Direct execution](#connected-june-results) and
[2783-pass, 39-skipped regression](artifacts/history/cut5/full.log).
No new production, contract, Cargo or runner execution occurred.
The June route remains diagnostic with typed publication refusal.
Keep C3 exclusions intact. Full correctness regression and real
consumer execution remain necessary for any future production change.

The next decision at that point was whether to develop the [modeled diffuse
sky](#decision-boundary-after-the-grid-check) over broader dry ice
spectral support. At that point the owner had authorized the seven-wavelength
reference. The subsequent dry and wet authorizations below supersede that boundary. Wet
thermal properties, packing, solar group forcing and the continuous
transaction still require the [remaining work](#remaining-scientific-and-integration-holds).

## Authorized dry blackbody sky experiment

The owner authorized the [modeled diffuse sky](#decision-boundary-after-the-grid-check).
This supersedes the earlier seven-line restriction for this dry
experiment. On main 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9
verified the 1274-entry spectrum manifest and 57-path model archive.
Only this record, artifacts/broadband and its digest change. Retain
prior execution and regression for the unchanged production cut.
No adoption of a sky spectrum by GFS, wet thermal optics, canopy,
calibration, coupled event solver, production or C3 extension.
Runtime remains non-blocking.

### Broadband protocol before measurement

Use the reviewed [discrete ordinates](#finite-depth-outcome-and-bounded-discrete-ordinates-intent)
at 100 µm dry sphere radius, density 917 kg/m³, f=0.4, e=0.96 and
tile ice 0, 1e−12, 1e−9, 1e−6, 0.001 and 0.1 kg/m². This isolates
the prior seven-line sensitivity case. Extend the same full angular
law over 2.5–1000 µm by interpolation within the authenticated
Warren–Brandt data. Split at every table knot. On each interval
use equal wavelength panels, subdividing into ceil(Δλ/(0.1 λ_left))
or ceil(Δ(2πr/λ)/2) panels, whichever is greater. Use independent
8 and 16 point Gauss–Legendre rules per panel without recycling
samples. Evaluate both angular orders at every node. Reproduce
the seven original wavelengths as separate unweighted controls.
Keep positive quadrature, material, passivity, exact absence,
modal pairing, first-interaction and independent absorption checks.
Require phase zeroth/first moments, normalization, modal and
face residuals including scaled integral ≤1e−8 as before. Compare
the six terminal shares between angular resolutions within 1e−6
at each node and compare the seven controls with the retained
slab outputs within 1e−12. Reject invalid results without repair.

Use the retained 24 binary64 hourly DLWRF operands, verified against
CLI, worker and June point. Use T_sky=(L/σ_SI)^(1/4) solely as
a prescribed Lambertian Planck source. Require inversion within
1e−40 W/m² using ≥70 digits. Test common temperatures 265 and
273.15 K and controls with 250, 265, 273.15 and 280 K skies.
Evaluate the grey bare exchange e(L−σ_SI T⁴) exactly. In the
covered fraction integrate the departure from bare using the
reviewed common-node boundary. If ρ is covered escape, use

    snow = f ∫ A_s (D−B)
    litter = e(L−σ_SI T⁴) + f ∫ (A_l−e)(D−B)
    total = e(L−σ_SI T⁴) + f ∫ (1−e−ρ)(D−B).

This is an exact decomposition on the full spectrum. For both
omitted tails separately bound snow by [0,1], litter and total
corrections by [−e,1−e] times the signed tail difference and f,
reversing endpoints for cooling. Monotonicity of Planck power in T
fixes the sign pointwise. At exact absence all corrections and
their tail bounds are zero. No optical assumption outside the band.
Use the [first-interaction limit](artifacts/hydraulic/limit.md)
and dominated convergence for continuity. A finite quadrature
cannot measure arbitrarily small signals outside its support.

Require integrated band plus analytic or dimensionless tails to
reconstruct each supplied irradiance within 1e−9 W/m² at both
orders, each tail sum below 0.01 W/m² per spectrum, agreement
of each recipient and total across wavelength orders within
1e−4 W/m² and across angular orders within 1e−6 W/m². These
are diagnostic integration criteria only. Require exact equilibrium,
correct signs, shared-coefficient ledger closure within 1e−40 W/m²,
independent binary64 reconstruction within 1e−8 W/m² including
direct faces and volume absorption, first-interaction bounds on
stable shares, and decreasing in-band snow and absolute total
correction along 1e−6, 1e−9, 1e−12, 0 for nonequilibrium.
Report extrema and signed hourly and daily effects with tail
intervals separate from refinement differences. Check bare
contract offset explicitly. No sample normalization. Focused
and negative controls precede one paired transport capture,
selected exact reproduction, integration, independent readback,
corruption checks, complementary reviews and source verification.
Retain failures. Incomplete convergence remains visible.

### Transport and integration evidence

**Ran.** The [transport capture](artifacts/broadband/first.log)
uses the pinned [ice data](../20261210-native-ground-default-adoption-001/inputs/data-review/thermal-optics-source-acquisition.json)
as a fixed refractive-index model at both temperatures. No temperature
dependence is inferred. Recover 214 knot intervals and 271 panels.
The two grids contain 2168 and 4336 nodes respectively, each with
two angular orders and six mass states. All 84 unweighted slab
controls matched within 2.23e−16. The first, middle and last
wavelengths of each rule reproduced exactly. The
[grid hashes](artifacts/broadband/first/grid.sha256) identify
the two compressed captures. Their array columns are defined in
[transport.py](artifacts/broadband/transport.py), with masses in
ascending order. The [transport manifest](artifacts/broadband/first/inputs.sha256)
includes the original phase, table, slab and seven-line controls.

The original helper invocation from the artifact directory could
not locate a relative repository venv. Run from the checkout root
using the environment recorded above for the angular experiment.
The [Planck controls](artifacts/broadband/controls.log) include
a changed start clock and a direct wavelength integral. Both
retained forcing captures are read in the focused checks.
The implementation reviewer requested an explicit day and
constant check and QA requested running the mutations directly.
Before integration the [measurement script](artifacts/broadband/measure.sh)
bound and invoked both the daily report and rejection test.
The [independent readback](artifacts/broadband/readback.py)
uses a fresh Legendre rule, the point file and separate wavelength
and inverse-wavelength tail integrations. For the latter check
the residual below 0.1 µm is less than 1e−100 W/m² from bounding
1/(exp(x)−1) by 2 exp(−x) at x>470. It uses directly evaluated
outgoing face fluxes and integrated absorption in the geometric
series of floor returns. This comparison is independent of the
stable modal-difference energy calculation and shares the same
scattering solution.

### Dry broadband results

**Ran.** The [measurement log](artifacts/broadband/energy1.log)
records 10 passing controls, 1344 integrated results and eight
rejected corruptions. [Hourly data](artifacts/broadband/energy1/heat.jsonl)
use indices 0–23 for the prescribed day and 24–27 for the four
control skies. Each record carries snow, litter and total in that
order, with additive intervals for each omitted tail. The equivalent
June sky range is 268.4531–284.0616 K. At 273.15 K the net sign
is negative in nine of the 24 hours. Both equilibrium controls
and exact absence passed.

| Maximum absolute check | Result rounded up | Criterion |
| --- | ---: | ---: |
| Reconstructed source (W/m²) | 3.356e−14 | 1e−9 |
| Combined omitted power per spectrum (W/m²) | 0.003291 | <0.01 |
| Angular terminal fractions | 8.624e−9 | 1e−6 |
| Spectral order difference (W/m²) | 8.254e−8 | 1e−4 |
| Angular order difference (W/m²) | 3.853e−8 | 1e−6 |
| Recipient ledger (W/m²) | 5.693e−80 | 1e−40 |
| Independent direct faces (W/m²) | 3.837e−13 | 1e−8 |

[Daily net energies](artifacts/broadband/energy1/daily.txt) for
0.1 kg/m² at fixed temperature follow. The central calculation
contains the full bare term and only the in-band snow correction.
Add the indicated interval to each value. Use the independently
bounded total for the tile because the recipient extrema need
not coincide. Numerical refinement differences are separate.

| Node (K) | Receiver | Central J/m² | Omitted correction J/m², outward rounded |
| ---: | --- | ---: | ---: |
| 265 | Snow | 1383135.479 | [0, 11.233] |
| 265 | Litter | 2185589.210 | [−10.784, 0.450] |
| 265 | Total | 3568724.688 | [−10.784, 0.450] |
| 273.15 | Snow | 210523.275 | [−1.007, 3.438] |
| 273.15 | Litter | 332723.051 | [−3.341, 1.104] |
| 273.15 | Total | 543246.325 | [−3.341, 1.104] |

At 273.15 K and masses 1e−6, 1e−9, 1e−12 and zero, the peak
absolute in-band total correction over the 24 hours fell from
3.51934e−5 through 3.51081e−8 and 3.51080e−11 W/m² to exactly
zero at fixed cover. The passive tail bounds do not shrink with
positive mass. The integrated thin-limit proof uses pointwise
finite extinction almost everywhere and an integrable Planck
envelope. The smallest positive full-spectrum signals remain
unresolved numerically. The SI bare result differs from the
current kernel by −0.000754395 and −0.000851569 J/m²/day at 265
and 273.15 K respectively. Neither kernel nor contract changed.

Replay in the recorded environment with q set to the checkout-relative
artifacts/broadband directory under this package. Run
`bash "$q/run.sh" NEW_GRID` followed by
`bash "$q/measure.sh" NEW_GRID NEW_HEAT`. The
[measurement manifest](artifacts/broadband/energy1/inputs.sha256)
binds both predecessor manifests, hourly captures and calculations.

### Independent review of dry blackbody experiment

> **Ran/read back (numerical correctness, `/root/angle_review`):** I independently reviewed the dry-blackbody transport, Planck integration, floor-coupled recipient reconstruction, signed tail bounds, daily report and mutation guards, then reran the retained 1,344-row direct-face readback without rerunning transport or Cargo. All 84 seven-line controls agreed within 2.221e-16; 2,168/4,336 independent wavelength nodes passed phase, passivity, first-interaction, modal, face and volume-absorption checks. Maximum source reconstruction error was 3.356e-14 W/m², ledger residual 5.693e-80 W/m², wavelength-order difference 8.254e-8 W/m², angular-order difference 3.853e-8 W/m², and independent direct-power residual 3.837e-13 W/m². Both omitted Planck tails total at most 0.003291 W/m² per spectrum, all eight corruptions rejected, exact absence and the contractual-SI bare offset passed, and source/input hashes verify. I find no numerical-correctness blocker for this bounded modeled experiment. The decisive limit is that optics outside 2.5–1000 µm remain unknown: correction-tail intervals are much larger than the central very-thin-snow signals (for 265 K, positive-mass daily snow correction is bounded by 0 to 11.233 J/m² and litter/total by −10.784 to 0.450 J/m²). Therefore only the in-band central calculation plus separately reported full-spectrum intervals is qualified; the run does not identify actual atmospheric spectra, wet/canopy optics, packing, calibration, production coupling, or runtime, and it cannot numerically resolve arbitrarily small positive-mass effects despite the analytical zero-mass continuity result. Existing C3 exclusions and non-blocking runtime disposition remain.

> **Ran/read back — QA (`/root/angle_qa`)**
>
> Findings: none remaining. The earlier corruption-check gap was corrected: terminal measurement binds and runs both `reject.py` and `report.py`.
>
> I independently reran terminal readback and rejection checks without rerunning transport or Cargo. Both capture/input manifests and the terminal measurement manifest verify. The 1,344 result rows passed direct-face reconstruction (3.84e−13 W/m² maximum) and tail readback (2.28e−18 W/m²); all eight corruption mutations rejected. Recorded refinement is 8.25e−8 W/m² spectral and 3.85e−8 W/m² angular, within the respective 1e−4 and 1e−6 criteria; closure is 5.69e−80 W/m².
>
> QA pass for this bounded dry-blackbody diagnostic. Results retain explicit tail intervals and apply only to a prescribed Lambertian dry-sphere experiment; they do not qualify a forecast/GFS spectrum, wet optics, canopy, calibration, coupled solver, production adoption, C3 expansion, or runtime behavior.

## Authorized wet thermal experiment

The owner authorized bounded wet thermal development and review
at 273.15 K using separate equal-radius spheres, scattering weighted
by cross section and checks of dry reduction, conservation and
wavelength convergence. Packing and production remain gated.
Keep the [1297-entry dry manifest](artifacts/broadband.sha256)
and sources unchanged. Only this record, artifacts/wetthermal and
its digest change. Keep runtime non-blocking and C3 unchanged.

### Wet protocol before measurement

Use the same 100 µm radius, six tile mass values now for total
condensed mass M, common melting temperature, clocks, dry solar
exclusions, sky model, floor, coverage, wavelength nodes, checks
and thresholds as the dry experiment. Choose liquid mass fraction
y=1/16, the second melt endpoint fraction of the [wet grain
control](#wet-nir-results). Prescribe radius separately to isolate
mixture effects. Use independent scattering in air, the pinned ice
indices and [Rowe 273.15 K table](inputs/solar/Rowe-273K.yml)
interpolated linearly at every sampled wavelength. The 271 panels
split at ice knots as before. They do not split at every one of
the 4138 interior water records. Verify wavelength convergence on
the actual interpolated mixture. No assumption of fine structure
beyond the tables. No thermal application of the NIR g mixing rule.

Equal radius r gives number per covered area 3 M y_j/(4πr³ f ρ_j)
for component mass fractions (1−y,y) and densities (917,1000).
Multiplying by πr² Q gives the following mixture for the existing
transport interface. With b=(1−y,917y/1000), define effective
extinction X=Σ b_j Qext_j and scattering S=Σ b_j Qsca_j.
Then τ=3 M X/(4·917 r f), ω=S/X and normalized phase density
P=Σ b_j Qsca_j P_j/S. Use the same expansion with the larger
component degree and check the first moment against the
scattering-weighted g. No y cap or fitted phase. Reject outside
the specified melting case. A positive wet fraction is a composition
for the approach to zero. Both masses vanish at exact absence.

Require the dry reduction at the original seven lines with each
angular order and mass within 1e−12 of the dry coefficients, plus
direct checks of the component optical sums across both grids.
Reject invalid states and test omitted or incorrectly mixed liquid.
Keep the exact dry protocol tolerances, both wavelength and angular
resolutions, passivity, first interactions, independent direct-face
readback, signed tails, near-zero checks, reproductions, mutation
and custody checks, two complementary reviews. One paired capture
plus integrated readback. Retain negative results. Only the common
273.15 K receiver is admissible. The four control skies stay unchanged.
Report the daily wet minus dry difference at fixed total mass
with separate conservative uncertainty from both unknown tails.

### Mixture checks and interpretation

The [wet transport](artifacts/wetthermal/mixture.py) uses a
scattering phase density per unit solid angle for each material.
The new weighting follows from summing the scattering rates in
each direction for independent particles. This is an explicit
model prescription. The [Rowe source](inputs/solar/url.txt) supplies
liquid indices at melting. The [ice table](../20261210-native-ground-default-adoption-001/inputs/data-review/warren-brandt-2008-ice-optics.dat)
remains fixed. Neither supplies a packed snow geometry, water film,
connected pore fluid or a dependence on grain contacts.

For every wavelength with positive ice scattering, at y=0 the
water contribution is exactly zero and the expression reduces
to the dry one. As y approaches zero the weights and extinction
are continuous and S remains positive. For a fixed composition
as M approaches zero, τ approaches zero pointwise. The first
interaction probability bounds snow heating and the change in
floor absorption, with an integrable bound from the two Planck
spectra. These arguments require finite material cross sections
almost everywhere. They do not resolve an unknown positive-mass
tail. At exact absence no phase or radius is needed to evaluate
the bare identity. The quadrature tests that endpoint with the
same prescribed optical inputs to isolate the limit.

The [paired comparison](artifacts/wetthermal/compare.py) compares
identical mass, target, incident power, clock and bare terms. For
wet and dry tail intervals [a,b] and [c,d], the unknown change
lies in [a−d,b−c]. Do not count the two tail contributions as
identical or add separate maxima for snow and litter to infer
the total.

The [independent component check](artifacts/wetthermal/components.py)
authenticates and parses both tables separately. It uses the same
Mie library at the same diameter and wavelength in micrometres,
then checks X, S and g from explicit particle counts and geometric
cross sections within 1e−12. Tests reject a dry-only product,
an invalid asymmetry and a naive mass average. This isolates
the mixing arithmetic and material provenance. The Mie library
itself is shared.

To reproduce in the recorded environment set u to the checkout-relative
artifacts/wetthermal directory under the package. Invoke
`bash "$u/run.sh" NEW_GRID` and then
`bash "$u/measure.sh" NEW_GRID NEW_HEAT` from the checkout root.
The [capture script](artifacts/wetthermal/run.sh) verifies the dry
transport manifests first. The [measurement script](artifacts/wetthermal/measure.sh)
checks both captures, reuses the dry boundary and integration helpers,
reads the new component products and compares the paired day.

### Wet thermal results

**Ran.** [Transport](artifacts/wetthermal/first.log) reduced to
the dry solution within 1.111e−16 at all 84 control points. Six
repeated nodes were identical. [Measurement](artifacts/wetthermal/energy1.log)
passed seven focused checks, both component audits, 672 integrated
checks and nine corrupted-record controls. Maximum angular share
difference was 4.900e−9. Source reconstruction, wavelength refinement,
angular refinement, shared ledger and independent power residuals
respectively stayed below 3.356e−14, 7.842e−8, 3.819e−8, 1.350e−79
and 2.274e−13 W/m². Exact absence and equilibrium passed. See the
[grid inventory](artifacts/wetthermal/first/grid.sha256),
[measurement inputs](artifacts/wetthermal/energy1/inputs.sha256),
[hourly powers](artifacts/wetthermal/energy1/heat.jsonl) and
[paired daily results](artifacts/wetthermal/energy1/daily.txt).

Net energy entering each receiver during the prescribed day at
0.1 kg/m² and 273.15 K, in J/m², is shown below. The last column
adds the two independent tail uncertainties to the central difference,
with endpoints rounded outward. It excludes discretization and
material-model uncertainties.

| Receiver | Wet central | Dry central | Wet minus dry | Difference including tails |
| --- | ---: | ---: | ---: | ---: |
| Snow | 210369.646 | 210523.275 | −153.629 | [−158.073, −149.185] |
| Litter | 332875.659 | 332723.051 | +152.608 | [148.164, 157.052] |
| Total | 543245.304 | 543246.325 | −1.021 | [−5.465, 3.423] |

In this model the liquid fraction shifts heat from snow toward
litter. The total change has unresolved sign. At 0.001 kg/m²
the receiver differences also exclude zero but the total spans
−6.934 to +1.954 J/m². At 1e−6 kg/m² and smaller positive masses
the intervals include zero for every receiver. These comparisons
hold temperature, mass and geometry fixed across a prescribed day.
No assertion about actual June snow or a changing melt layer follows.

### Independent review of wet thermal experiment

> **Ran/read back (numerical correctness, `/root/angle_review`):** I independently reviewed the wet-mixture physics, component audit, common-node integration, direct-face readback and wet-minus-dry interval arithmetic, and reran the retained 672-row readback/rejection checks without rerunning transport or Cargo. The prescribed `b=(1−y,917y/1000)` extinction/scattering mixture, scattering-weighted phase/g and explicit particle-count reconstruction agree at every 2,168/4,336 node; focused controls reject dry-only components, invalid g and naive mass-weighted g. All 84 dry reductions agree within 1.111e−16. Maximum source error was 3.356e−14 W/m², ledger residual 1.350e−79 W/m², spectral difference 7.842e−8 W/m², angular difference 3.819e−8 W/m², angular terminal-share difference 4.900e−9, and independent direct-power error 2.274e−13 W/m². All nine result corruptions rejected, exact absence and contractual bare offset passed, and custody hashes verify. I find no numerical-correctness blocker for this bounded wet-thermal diagnostic. At 0.1 kg/m², the central wet-minus-dry daily changes are −153.629 J/m² snow, +152.608 J/m² litter and −1.021 J/m² total; independent unknown-tail subtraction bounds the first two away from zero but leaves total [−5.465, +3.423] J/m². Limits remain decisive: this is only a prescribed 6.25% liquid mass fraction at 273.15 K with equal-radius independent spheres and linearly interpolated tables; it does not qualify packing/dependent scattering, water fine structure beyond the source interpolation, wet history or thermal evolution, atmospheric spectra/canopy, site calibration, production coupling or runtime. Existing C3 exclusions and the non-blocking runtime disposition remain.

> **Ran/read back — QA (`/root/angle_qa`)**
>
> Findings: none remaining.
>
> Without rerunning grid, Mie, or Cargo work, I independently reran wet thermal recipient/tail readback, mutation checks, and dry/wet daily comparison. Capture and measurement manifests verify. The 672 records passed direct reconstruction at 2.274e−13 W/m² and tail-interval verification at 6.031e−19; all nine corruptions rejected. Logged component audit verifies both grids’ source products and particle-count mixture. Refinement is 7.842e−8 W/m² spectral and 3.819e−8 W/m² angular; ledger closure is 1.350e−79 W/m².
>
> QA pass for the bounded y=1/16, equal-radius, 273.15 K independent-sphere diagnostic. Wet-minus-dry central differences retain separately propagated unknown-tail intervals; no packing/contact-fluid physics, wet production optics, calibration, coupled solver, C3 extension, or runtime adoption is qualified.

### Disposition after wet thermal experiments

**Both authorized thermal experiments passed within their declared
domains. Package remains open. Runtime is non-blocking.** The new
evidence consists of this record, the two experiment directories
and their manifests. The [1317-entry inventory](artifacts/wetthermal.sha256)
retains all predecessor entries. No production or contract changes.
The [connected June diagnostic](#connected-june-results) still
rejects publication. Its 57-path archive and the unchanged source
covered by the [full correctness run](artifacts/history/cut5/full.log)
were rechecked. The prior 2783 passes and 39 skips apply to that
source. No new Cargo or runner execution for these diagnostics.

The prescribed longwave boundary now has reviewed reference results
for dry material and one liquid fraction. Real packing, contacts,
history-dependent wet state, spectral group support for solar,
the common σ decision and the [continuous event and receiver
requirements](#remaining-scientific-and-integration-holds) remain
open. The next implementation boundary must define supported
material states and the radiation inputs across a live depletion
event before the reference can enter production. Keep C3
exclusions, typed failure, actual runner/Direct execution, full
regression and independent review for that integration.

## Live receiving transaction

**Partial.** The next unmet dependency is a snow owner that supplies the
actual pre-event ground advance, event time and frozen snow ledger.
The post-event receiver cannot manufacture these inputs. A test prefix
establishes a live cursor in thermal equilibrium for exercising the
receiver. It makes no claim about fluxes under snow.

The declared change was to amend SC-NATIVEGROUND and its index before
orchestrator edits, require structural RED, reconstruct transfers, test
rollback and replay, and run dual review, real routes and full regression.
The Direct integration was separately scoped to borrowing the original
audit under INV-NATIVEGROUND-017. The [seven-file diff](artifacts/depletion/source.patch)
against history/cut5, [source overlay](artifacts/depletion/model.tar.gz)
and [58-path manifest](artifacts/depletion/model.json) include the
previously unchanged snow_cover.rs. No changes to runner inputs, science
tolerances, C3, dependencies or optical code in this increment.

SC-NATIVEGROUND-001 revision 18 binds the separate receiving call.
It checks the unresolved starting inventory against terminal liquid
and prior sublimation, admits only a matching live clock and ground
cursor, and rejects unrepresented drainage or solid return. It credits
supplied material H and distinct signed heat once, inverts the same
litter store and runs the existing bare consumer to the original end.
The ordinary ground advance still rejects terminal flags. Direct borrows
the 24-receipt inventory without cloning it into the rejection path.
There is no new performance claim.

The [missing Rust import](artifacts/depletion/preimplementation-rust-red.log)
was structural RED. The [audit identity assertion](artifacts/depletion/borrow-red.log)
failed behaviorally on the old deep copy. The first all-target lint run
caught two [test style errors](artifacts/depletion/lint-first.log).
After fixes, the [focused run](artifacts/depletion/focus2.log)
6135f35a-b493-4704-bd0e-8e197af4f90b passed all three tests invoked with

```sh
tools/dev/develop tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -E 'test(snow_exhaustion) | test(native_hour23_thermal_failure)'
```

- `native_ground::tests::snow_exhaustion_reconciles_terminal_and_remaining_time`
- `native_ground::tests::snow_exhaustion_rolls_back_every_owner`
- `direct_runtime::cqr_executor_tests::native_hour23_thermal_failure_rolls_back_completed_prefix_and_day_candidate`

For 0.1 kg/m² of starting ice, terminal liquid of 0.1, 0 and
0.06 kg/m² gives intermediate litter enthalpy of 33370, 10 and
20026 J/m² respectively after 10 J/m² of nonmaterial heat. Each
test reconstructs ending litter and soil heat against radiative,
sensible, vapor and drainage terms. Checkpoint restoration rejects
both spent IDs and accepts the next interval. Thirteen rejection
cases include physical domain and numerical failure during the
remaining 900 s. The snow owner remains responsible for the energy
of prior sublimation. No pre-event energy balance follows from this test.

[Validation commands](artifacts/depletion/commands.log) include A0,
strict binding and unit checks, formatting, all-target workspace lint,
doctests, anti-evasion and authority checks. The [domain run](artifacts/depletion/a1.log)
passed 1085 with 6 skipped. [Linked June reconstruction](artifacts/depletion/linked.log)
and [real CLI and worker](artifacts/depletion/routes.log) passed their
diagnostic assertions. Both real routes reached the intentional
`UnsupportedNativeGroundJoin` on the native daily publication record.
No successful native publication, resolved remapping, positive-snow
runner execution or default activation is claimed.

### Independent review of the live receiver

Both reviewers examined the same patch
`ec4ab822fed520954c6a3c0944fa5e776ac39acdad71a015ae74b29f9e707737`.
The implementation began with /root/receiver. The orchestrator completed
the failed handoff, integrated the Direct change and completed the tests.
Correctness required donor balance, authenticated lineage, the live
cursor and rejection of unsupported refreeze. QA required the exact
selector and completed domain evidence. Both reviewed the corrections.

**/root/depletion_correctness**

> Findings: none remaining.
>
> Static: Codex correctness review of `depletion/source.patch` SHA-256 `ec4ab822…` against `history/cut5` and matching live source/model.
>
> Ran: no commands independently. Inspected retained evidence: focused 3/3 pass, strict workspace Clippy pass, format/A0/BEI/unit/anti-evasion/authority checks pass.
>
> Fix verification:
>
> - Exact start-mass split, prescribed lineage, unresolved-liquid/Tf calorics, and live cover/cursor binding are enforced in [native_ground.rs](../../../crates/openwepp-hillslope-orchestrator/src/native_ground.rs#L859).
> - Intermediate litter mass/enthalpy receive supplied `H` and distinct signed `Q` once; closure is reconstructed with uncancelled operands.
> - Unsupported solid return is typed `NG-E-003`.
> - Replay IDs, cover, request donor, ground state, binding, and cursor remain unchanged on guard, late domain, and late numerical failures; successful replay state survives checkpoint restoration.
> - Direct publication borrows the completed 24-receipt inventory by pointer identity and retains the existing typed pre-callback rejection in [01_publication.rs](../../../crates/openwepp-hillslope-orchestrator/src/direct_runtime/01_publication.rs#L475).
>
> Residual risk and missing tests:
>
> - Full-workspace/domain closure gates were still in progress when reviewed.
> - New-snowfall, history-receipt, drainage, and wrong-start-representation guards are statically present but lack individual mutation vectors in the focused tests.
> - No pre-event solver, restart-schema change, production snow activation, publication, or default activation was reviewed or approved.
>
> Verdict: correctness/authority no-blocker for the bounded SC-NATIVEGROUND v18 receiver and Direct borrow, subject to successful required terminal gates and complementary QA review.

**/root/depletion_qa**

> Static/Ran (logs inspected; no commands run by reviewer).
>
> Findings: none.
>
> Non-blocking debt:
>
> - `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`: add a direct `event_id == 0` rejection vector; the guard is present but not explicitly represented in the 13-case rollback table.
>
> QA pass for the reviewed partial receiver increment. The latest snapshot hashes match live touched source. Package.md now supplies the exact focused selector and all three test names; `focus2.log` passes them. A1 completed: 1085 passed, 6 skipped. Current source/lint/format, authority, anti-evasion, linked reconstruction, and real CLI/worker diagnostic routes are attributable and consistent with the intentionally rejected native-publication boundary. The receiver’s conservation reconstruction, rollback/replay behavior, and Direct inventory borrowing are adequately covered for this isolated scope.
>
> Full-workspace evidence remains pending independent parent collection; pre-event localization, positive-snow activation, publication, and default adoption remain explicitly open.

### Terminal regression for the receiver

The [first full run](artifacts/depletion/full.log) passed 2784 and
failed one Unix socket fixture at tests/integration/assurance_v2_source_contract.rs
line 464. The default scratch path exceeded SUN_LEN. A concurrent
focused invocation could not acquire the active target. After the run
finished, the [complete rerun](artifacts/depletion/full-short.log)
74b642cf-525b-481f-95af-56c8e5e380d9 passed 2785 of 2785 selected
tests, with 39 skipped, in 763.509 seconds. Only the scratch directory
changed. Reproduce with

```sh
tools/dev/develop env TMPDIR=/tmp/owp-rme tools/dev/heavy cargo nextest run --workspace --profile full --status-level fail
```

[Source verification](artifacts/depletion/terminal.log) confirmed the
reviewed patch, the seven overlay members and all 58 source hashes.
The [receiver evidence manifest](artifacts/depletion.sha256) covers
this increment. This clears the bounded receiving transaction and
Direct inventory borrowing. The package remains open for production
snow evolution and the continuous thermal boundary. Runtime remains
non-blocking.

## Clock-start thermal contact

Before source edits, extend SC-NATIVEGROUND and its registry for the
instantaneous dry contact operation in native_ground.rs and exports.
Use existing Direct snow strata, cover and live ground, with no prescribed
event time, net heat, source-first interval or second positive-time solver.
Recover the signed tile inventory, jointly project snow and litter and
advance a full bare clock only if actual contact exhausts the snow.
Retain both continuous-snow holds. Require a missing-operation RED,
independent cold, plateau, warm and boundary vectors, rollback, ordered
layer conservation and a real live receiver test. Recheck Direct and
runner routes, authority, formatting, strict lint, domain tests, both
independent reviews and full correctness on the final source. Preserve
the delta from depletion and evidence in artifacts/contact.

The runner integration test in hillslope/tests03/rme.rs will exercise
the same operation with the authenticated June column and first dry
forcing interval, using an explicitly manufactured two-layer contact.
The test-only clock uses provider 2 and tile 1, mapped from a copy of
the first boundary. Use 0.02 and 0.03 kg/m² ice at -2 and -4 °C with
densities 100 and 150 kg/m³ respectively. Original tile cover is 0.4
and age, prior drainage, liquid and new snowfall are zero. Independently
require a 336 J/m² deficit, 16680 J/m² terminal material transfer
and 17016 J/m² paired internal heat. Reconcile final ten-layer inventory
with external terms at the existing absolute 1e-9 kg/m² and 1e-6 J/m²
bounds. This is a manufactured contact with qualified ground and forcing,
not an observed June snowpack. Leave the June job itself unchanged.

Also check a resolved dry start with the same strata on previous
cover 0.001, history equal to the snow mass and positive prior
drainage. The prior covered depth is 0.4 m. Sealed cover becomes
one under SC-SNOWCOVER, so both old volumes collapse at contact.
Require identical tile heat and mass after contact and identical bare
results. No time is integrated in the prior representation.

### Contact results

The [five-file patch](artifacts/contact/source.patch) implements
SC-NATIVEGROUND-001 revision 19 against the depletion overlay. The
[source archive](artifacts/contact/model.tar.gz) and [manifest](artifacts/contact/model.json)
retain the modified files and identify the 58 source paths. The new
entry runs only when called explicitly. Existing bare intervals do
no snow projection work. No dependency, ordinary runner configuration,
optical solver or publication change was introduced.

The [baseline library](artifacts/contact/baseline-red.log) lacked
the operation. Its hash matches the depletion linked run. The first
[focused test build](artifacts/contact/contact-focused-first.log) failed
on a binding and report comparison in tests. The plateau discriminator
then exposed an erroneous full-water threshold and expected liquid
amount. At 0.05 kg/m² snow, 0.02 kg/m² frozen litter and 16680 J/m²
joint energy, exactly 0.05 kg/m² melts. The litter ice remains.
The correction compares energy against the initial liquid plus
snow before division. The implementer handled the initial method and
tests. Integration added a shared material receiver, rollback and
cache tests, mixed and wet cases and the runner test.

The first review reproduced [both failures](artifacts/contact/review-red.log)
with `cargo nextest run -p openwepp-hillslope-orchestrator -E
'test(snow_contact_uses_direct) | test(snow_exhaustion_rolls_back)' --no-fail-fast`.
The Direct layer caches now use the producers' exact division order,
and the interior receiver checks capacity before caloric inversion.
No bounds were relaxed. The [final focused run](artifacts/contact/focus.log)
passed all nine tests under

```sh
tools/dev/develop env TMPDIR=/tmp/owp-rme tools/dev/heavy cargo nextest run -p openwepp-runner -p openwepp-hillslope-orchestrator -E 'test(snow_contact) | test(snow_exhaustion) | test(rme_june_dry_contact)' --status-level pass
```

The two prescribed snow geometries yielded the same final ten-layer
column. The litter supplied 17016 J/m², of which 336 J/m² warmed the
snow and 16680 J/m² returned in the meltwater. Litter and soil then
advanced under the first 1800 s of the June forcing. The test checked
the terminal credit, intermediate enthalpy, sensible and latent storage,
and final water and heat against the external exchanges. The two prior
volumes collapse by summing their original strata. No resolved
positive-time solve or promotion to two volumes follows from this case.

The [terminal command log](artifacts/contact/commands.log) records
checks run in tools/dev/develop with TMPDIR=/tmp/owp-rme. Formatting,
all-target warnings-denied Clippy, SC admission, unit and exposure,
fixture replay, affected doctests, anti-evasion and authority checks
passed. The added lines contain no placeholder or stub markers.
Dependency policy, lockfile and resolution were unchanged. The [domain
run](artifacts/contact/a1.log) passed 1092 tests, 6 skipped. [Linked
reconstruction](artifacts/contact/linked.log) and [CLI and shared
worker](artifacts/contact/routes.log) passed their existing diagnostic
checks, including deliberate rejection before native publication.
An initial gate driver stopped after the authority checks to add
negative tests. The later command log covers the final reviewed cut.

### Independent review of contact

Both reviewers checked patch
`e1d40644ed7d4e6b9b8d1ad0ace0dce9c243b907d6624c5536192b76740850e8`
after correction. Their final responses follow.

**/root/contact_review**

> Static: correctness review of `contact/source.patch` SHA-256 `e1d40644…` against depletion and matching live files. Ran: `git diff --check`; no Cargo commands.
>
> Findings: none remaining.
>
> Fix verification:
>
> - SC-NATIVEGROUND v19 now binds exact Direct quotient-cache direction without introducing tolerances; actual cold-content energy remains authoritative.
> - V18 capacity validation again precedes inversion, preserving NG-E-001/NG-E-004 taxonomy.
> - Surviving equilibrium correctly labels total liquid.
> - New discriminator vectors cover pre-existing litter liquid/ice, plateau ownership, wet warm exhaustion, and binary quotient asymmetry.
> - Clock start, sealed cover, full 1800-s bare remainder, selective resolved-layer collapse, mass/enthalpy reconstruction, replay rejection, and late-failure atomicity remain consistent.
> - `review-red.log` captures both original failures; retained `focus.log` passes 9/9, including the synthetic layered-ice test using qualified June ground and forcing.
>
> Residual risk and missing tests:
>
> - `a1.log` was still in progress and no exact-cut full-workspace result was available during review.
> - No positive-duration snow evolution, public native publication, default activation, or observed June snowpack is established.
>
> Verdict: correctness/authority no-blocker for the bounded SC-NATIVEGROUND v19 clock-start contact increment, subject to successful terminal domain/full-workspace gates and complementary QA review.

**/root/contact_qa**

> Static/Ran (logs inspected; no commands run). Reviewed final `contact/source.patch` SHA-256 `e1d40644…` and matching live hashes.
>
> Findings: none blocking.
>
> The guard-precedence repair is correct: v18 now checks litter capacity before `litter_inverse`, restoring the expected typed capacity rejection. Contact checks capacity before its exhaustion inversion only once snow can actually exhaust. The red evidence demonstrates both prior failures; final `focus.log` passes all 9 targeted tests.
>
> The cache-direction repair correctly validates Direct’s quotient caches as `thickness = mass/density` and `temperature = -cold_content/(m·2100)`, avoiding invalid multiply-back equality. The new quotient regression preserves the actual 275 J m⁻² donor deficit and 16,741 J m⁻² intermediate enthalpy.
>
> Expanded coverage includes cold, plateau, snow-first melt allocation, wet litter start, resolved collapse, zero/still-resolved/capacity/replay rejection, late rollback, v18 preservation, and the independent RME ten-layer mass/energy reconstruction. `commands.log` records fmt, workspace all-target Clippy with `-D warnings`, docs, authority, unit/exposure, and anti-evasion passes. `cargo deny` is not required for this increment’s unchanged dependency surfaces.
>
> Non-blocking debt/follow-up:
>
> - The final full workspace run is still in progress: `a1.log` currently records start of 1,092 tests with 6 skipped, but no terminal summary. Package closure must wait for its completed result.
>
> QA pass for the bounded v19 clock-start dry contact increment, subject to successful terminal workspace evidence. No continuous snow integration, publication, or default activation is established.

### Terminal contact regression

The [full workspace run](artifacts/contact/full.log)
`26c69b6c-918c-4d09-adb5-5b9ee339f2bc` passed 2792 of 2792
selected tests, with 39 skipped, in 775.730 seconds. [Source
verification](artifacts/contact/terminal.log) matched the reviewed
patch, predecessor manifest, five overlay members and all 58 live
source hashes. [Evidence inventory](artifacts/contact.sha256).

**Bounded contact accepted. Package open.** If snow survives,
the live state still needs positive-duration snow energy and material
evolution under a qualified finite-depth boundary. The existing
interior receiver cannot determine its own event time. Snowfall
creation, promotion to resolved volumes, reverse transfers and
production snow activation remain open. The separate native reporting
guard remains in force. Runtime is non-blocking.

## Discrete dry snow arrival

On the reviewed contact cut, admit discrete creation under the existing
Harder–Pomeroy prescription and dry remap authority. No new atmospheric
model, solver or default. Amend SC-PRECIPCALORIC, SC-NATIVEGROUND and the
index before code or contract tests. Implement the timed transfer into
the Direct snow layer, cover and ground in native_ground.rs with lib.rs
exports. Test the production entry with a real sealed producer receipt.
Use a terminal impulse only. Require a complete dry bare 1800 s advance
identical to its control, followed by the receipt at the right endpoint,
one material credit, signed energy preserved across unequal calorics,
one or two resolved volumes, exact cursor and rollback. Require invalid
lineage, phase, geometry, initial snow, replay and late rejection controls.
Include a runner integration test in hillslope/tests03/rme.rs using the
qualified June column and first dry half-hour and a separate manufactured
boundary impulse. Do not edit the actual June job or interpret its forcing
as snowfall. Use structural RED, focused, authority, lint, affected
doctests, runner and orchestrator suites, linked and CLI/worker routes,
two independent reviewers and full workspace regression. Retain source
and results under artifacts/deposition. Runtime remains non-blocking.

Use the frozen SC-PRECIPCALORIC dry vector (268.15 K, 321.37663485394324 Pa)
with 0.125 kg/m² at 1800 s. This prescribed end condition is separate
from June meteorology over the preceding interval. Check the external
temperature against 267.1864960783406 K at the existing solver bound,
the receiver against actual H and 2100 J kg⁻¹ K⁻¹, and whole-column
bitwise equality with a bare control. Require f = tanh(0.0125).
For densities 150 and 25 kg/m³ expect one and two thermal volumes
respectively. Independently reconstruct upper mass as 0.25 f times
density in the split case, and each volume heat from its mass fraction.

### Dry arrival results

**Ran.** The new public `consume_snow_deposition` entry combines the
existing bare advance with an atomic right-endpoint material transfer.
The [six-file patch](artifacts/deposition/source.patch) is relative
to the reviewed contact model. Its [source overlay](artifacts/deposition/model.tar.gz)
and [hashes](artifacts/deposition/model.json) include the two contract
amendments, index, orchestrator exports and implementation, and runner
test. No dependency, dispatch, restart or publication changes. The runner
test calls the production receiver explicitly. The June job supplies
no such snow event.

The [structural check](artifacts/deposition/deposition-structural-red.log)
found the API absent. The [first runner test](artifacts/deposition/focus-red.log)
incorrectly expected immediate melt at the next clock. The new layer
has approximately 10 kg/m² of covered ice, above the common-node
threshold of 1 kg/m². Preserve the rejection and check all surviving
owners instead. The same production guard remains in effect.
[First lint](artifacts/deposition/lint-red.log) and [test lint](artifacts/deposition/lint-second.log)
led to grouped digits, bitwise SWE readback, documented exact clock
casts and a statement terminator. The earlier domain run was stopped
to add the review cases and rerun on the final source.

The [14 focused tests](artifacts/deposition/focus.log) include both
densities, a separate exact equality and subthreshold geometry check,
and the real June bare control. The donor carries about −1569.89 J/m²
and gives a receiving temperature near 267.16946 K. All ten soil
layers and the bare report agree with the no-event control. The
partition is a view of the single credited material layer. Neither
that energy nor the arrival mass is applied to the preceding clock.
A sealed rain receipt fails. QA queried zero interval IDs and
one-ULP SWE conversion loss and withdrew both concerns after checking
the existing advance guard and the lossless requirement. New atomic
tests exercise both failures explicitly. The terminal filter narrows
`deposition` to `snow_deposition` to omit unrelated sediment tests.

### Independent arrival review

The reviewers worked in separate conversations without authorship.
Both reviewed patch `989f76aedacd196402851f15cf26a9d7ba887a21cb6b6ebcb0f474cce0f179f3`
against the live source and checked the new regressions. Their original
responses follow.

> Static review — `/root/arrival_correct`, patch `989f76aedacd196402851f15cf26a9d7ba887a21cb6b6ebcb0f474cce0f179f3`.
>
> Findings: none.
>
> The live files exactly match the patch postimage. SC-NATIVEGROUND v20 and SC-PRECIPCALORIC v3 are preserved across:
>
> - Exact bare 1800-second advance followed by right-endpoint creation.
> - Signed donor enthalpy and 2106→2100 receiving-temperature projection.
> - Exact SWE readback, density/domain checks, and one/two-volume conservation.
> - Clock, interval/event replay identity, packet custody, and late-failure rollback.
> - Unchanged v18/v19 production behavior.
> - No positive-time snow integration, production Direct caller, publication exception, restart expansion, or default activation.
>
> The updated zero-interval, non-roundtrip SWE, and exact split-boundary tests correctly exercise their intended branches. Supplied focused evidence passes 14/14; I ran no Cargo commands.
>
> Residual risk and missing evidence:
>
> - `artifacts/deposition/a1.log` records only the start of 1,136 tests; it has no terminal result.
> - No deposition-cut full-workspace result, linked reconstruction, or CLI/shared-worker route evidence is present yet.
>
> Correctness/authority approval: no blocker for this bounded arrival implementation, subject to completion of those package-required gates and complementary QA review.

**/root/arrival_qa**

> Findings
>
> - High — `artifacts/deposition/commands.log`: missing exact-head full-workspace correctness evidence for this physics/transaction change. Current evidence passes fmt, strict all-target Clippy, focused Nextest (14), doctests, anti-evasion, authority tests, and generation check, but not the required full workspace run.
>
> Non-blocking follow-ups
>
> - The regenerated patch `989f76ae…` correctly tests zero interval rejection, non-lossless SWE roundtrip rejection, and equality at the two-volume threshold.
> - Static call-surface review finds no production runner/default/publication/restart activation; runner use is test-only.
>
> QA pass: source and focused evidence are acceptable for the bounded right-endpoint, bare-1800-s-only entry. Do not claim package closure without the missing full-workspace gate.

### Terminal arrival regression

**Ran.** [Commands and results](artifacts/deposition/commands.log)
used `tools/dev/develop env TMPDIR=/tmp/owp-rme` with the recorded
inner commands. Admission, both strict binding and unit checks,
fixture replay, formatting, workspace all-target Clippy with warnings
denied, focused tests, affected doctests, anti-evasion, authority
and generation checks passed. The [domain run](artifacts/deposition/a1.log)
passed 1136 tests with six skipped. The [independent June replay](artifacts/deposition/linked.log)
and [CLI and worker checks](artifacts/deposition/routes.log) passed.
Both real routes retain the required `UnsupportedNativeGroundJoin`
for native daily publication. The [full workspace regression](artifacts/deposition/full.log)
`0795976e-29d5-452b-b5f8-79ef7b9bf30b` passed all 2797 selected
tests in 775.842 s with 39 skipped. [Terminal verification](artifacts/deposition/terminal.log)
matched 58 live hashes, the six source files, the reviewed patch and
the contact predecessor. [Evidence inventory](artifacts/deposition.sha256).

**/root/arrival_correct, terminal verification**

> Terminal evidence verification on unchanged patch 989f76aedacd196402851f15cf26a9d7ba887a21cb6b6ebcb0f474cce0f179f3: PASS, no findings. Reverse-apply still succeeds. Independently checked all 58 model.json hashes against live source (all OK), all 6 model.tar.gz members byte-match live, and predecessor contact/model.json matches recorded a4b6d6ce…. commands.log records exit=0 for A1 (1136/1136, 6 skipped), linked replay, routes, and full profile (2797/2797, 39 skipped; run 0795976e…, 775.842s). linked.log preserves independent June operands and intentional UnsupportedNativeGroundJoin; routes.log exercises CLI and watershed worker and preserves the same publication guard plus negative controls. terminal.log and deposition.sha256 bind the final artifacts. Previously missing terminal/full/route evidence is resolved; correctness/authority verdict is unconditional no-blocker for this bounded increment.

**/root/arrival_qa, terminal verification and correction**

> No findings.
>
> Static/Ran evidence: frozen patch `989f76ae…` matches `deposition.sha256`; all 29 manifest entries verify. Terminal artifacts show full workspace Nextest passed: 2,797 passed, 39 skipped; A1 passed 1,136 tests; strict all-target Clippy and fmt passed.
>
> `linked.log` and `routes.log` also preserve the required closed-runtime behavior: production/direct joins fail closed, with no publication/default activation.
>
> QA disposition: PASS. The prior missing-full-workspace evidence finding is withdrawn.

> Correction: `deposition.sha256` contains and verifies 31 entries, not 29.
>
> `sha256sum -c artifacts/deposition.sha256 | wc -l` returned 31; the failure scan returned no `FAILED` or warning lines. QA verdict remains PASS.

**Discrete arrival accepted. Package open.** Continuous snow evolution
still lacks qualified solar and thermal inputs for the production
forcing. The endpoint entry cannot convert an hourly accumulation to
an impulse. It cannot authorize positive-duration snow, event localization,
refreeze, reverse remapping, native publication, C3 or default activation.
Runtime remains non-blocking.

## Occupied snow clock custody

The v20 material output is external to the consumer. A caller could
omit that output on the next clock or serialize only the bare column.
This bypasses the explicit occupied-clock exclusion. Amend
SC-NATIVEGROUND and the index before source tests. Keep the public
API and material owner. Retain the nonzero deposit identity in the
consumer until a qualified joint transition exists. Reject all
unjoined advances and incomplete checkpoints before mutation.
Require a behavioral failure on the prior implementation, atomic
rollback and clone tests, unoccupied checkpoint compatibility and the
June runner control. Scope is the orchestrator native_ground.rs and
runner tests03/rme.rs. No new numerical method or activation. Recheck
authority, focused and domain suites, strict lint, independent review,
real routes and full correctness on the exact source. Runtime remains
non-blocking. Retain evidence under artifacts/custody.

### Dry solar continuity across the four supplied groups

Use the existing approved finite-depth solar development and retained
CTSM/SNICAR data to settle whether the zero-mass limit depends on
inventing a spectrum. No new spectrum, angular solver, empirical
factors or production activation. Feed the actual runner export and
the frozen point to the existing slab response. Check the five dry
bands individually for both source types and both June litter
albedos. Treat every nonnegative allocation of each supplied total
among the five bands as a mathematical uncertainty set. This deliberately
contains allocations outside the actual GFS groups. The extremal
receipts bound this table model for the tested angles, without
identifying any one allocation with GFS. Use the same prescribed
100 µm radius, f=0.4, beam cosines 0.01, 0.6 and 1, diffuse quadrature,
tile masses 0.1, 1e-3, 1e-6, 1e-9, 1e-12 and zero kg/m². Require
nonnegative recipients, layer integral and tile closure within 1e-40
at unit power, exact bare absence, split-layer invariance and the
first-interaction bound for each recipient. Compare maxima on the
last three positive masses for decreasing error. Use the resulting
bounds only for continuity. A finite-mass trajectory still needs
a qualified boundary. Include the readback in independent review.

### Delegated project authority

On 2026-12-13 the owner appointed Codex principal and directed full
autonomy to be written into governance. Update root guidance, the
execution standard, package guide, role and prompt guidance and
templates. Check references and conflicting owner handoffs. This
supersedes earlier requests for individual owner adoption of new
scientific methods and follow-on work. As principal I adopt development
and qualification of the existing SNICAR group response and diffuse
blackbody sky as modeled boundary conditions. This decision supplies
authority to proceed. Evidence still determines scientific acceptance.
Runtime remains non-blocking for this work. Retain C3 exclusions.

### Modeled dry boundary selection before measurement

As principal I select the [pinned CTSM five-band coefficients](../20261208-fractional-snow-thin-snow-coupled-feasibility-001/artifacts/primary-sources/SnowSnicarMod.F90)
(lines 432–477, 563–575, 627 and 957–968) for a dry, clean,
100 µm fixed-radius boundary calculation. Apply band 1 response
to each VIS component and the separate normalized direct and diffuse
CTSM weights to the four NIR responses. These are effective model
coefficients applied to the original GFS groups. No claim that GFS
uses those band edges or a midlatitude winter spectrum in June.
Keep the two Napoly floor albedos. Beam direction is a modeled
hourly cosine. For a uniform daylight direct normal irradiance, the
horizontal energy-weighted mean is integral(mu²)/integral(mu) over
positive geometric solar elevations. Use the existing NOAA geometry
on the actual UTC hour. Compare composite midpoint at 1 and 0.5 s
before use, require absolute difference below 1e-7 in cosine and
1e-4 W/m² in recipients. Reject positive beam with no daylight.
Diffuse response is independent of beam angle.

Join the actual four components and exact runner longwave to the
reviewed fine-angle, order-16 diffuse blackbody calculation on its
six dry masses and two node temperatures, with its SI bare baseline.
Keep both tail intervals and expose the native bare constant offset.
Conserve each incident group and independent top, snow and litter
receipts to 1e-40 W/m² at 70 digits. Test empty, split layers,
declining departures, corrupted inputs and UTC support. No scaling
to match an observation. This qualifies only fixed dry states and
their limiting response. It grants no wet, transient or default use.

### Occupied-clock and radiation results

**Ran.** The [behavioral failure](artifacts/custody/occupied-snow-behavioral-red.log)
shows that a bare continuation succeeded after deposit. The first failing
assertion ended the test before a separate checkpoint verdict. The
[four-file implementation](artifacts/custody/source.patch) binds the
existing external material to a nonzero event ID in the committed owner,
including its post-event clones. The consumer stores no duplicate snow
mass. Ground-only serialization and every unjoined advancing entry
return typed unsupported on this trajectory. Empty batches remain
no-ops. A pre-event checkpoint or independent branch remains valid for
rollback. Direct hourly proposals finish on their separate candidate.
The production executor has no intervening deposition or API merging
such a candidate into an occupied trajectory. Sharing a mutable flag
between earlier branches would corrupt rollback. Checkpoint bytes and
the public signature are unchanged.

One attempted focused invocation lacked the shell. An intermediate
test compile failed because two successful report types lack PartialEq.
The corrected tests inspect the failures directly. Those intermediate
logs were overwritten during the edit loop. The [six deposition checks](artifacts/custody/occupied-snow-focused.log)
and [23 focused checks](artifacts/custody/focus.log) passed. The
[domain run](artifacts/custody/a1.log) passed 1138 with six skipped.
[June reconstruction](artifacts/custody/linked.log) and [CLI and
watershed worker](artifacts/custody/routes.log) confirmed the expected
native publication rejection. The [governance changes](artifacts/custody/governance.patch)
and [pointer checks](artifacts/custody/guidance.log) cover eight files
in the active main worktree. The archived worktree was left alone.

The [solar check](artifacts/custody/dry_bands.py) uses the existing
delta-scaled quadrature boundary solution. For scaled depth x, let
p be exp(−x/mu) for beam or exp(−sqrt(3)x) for diffuse. A path that
does not interact before reaching litter and does not interact after
any floor reflection has its bare outcome. Each recipient's absolute
change per incident unit is therefore bounded by
f × [(1−p) + p alpha (1−exp(−sqrt(3)x))]. The bound vanishes for
every fixed positive mu as mass tends to zero. A finite mixture
retains this property. It is not uniform down to zero beam cosine.
[240 checks](artifacts/custody/bands.log) covered both albedos, all
five bands and the prescribed directions. The [preliminary absence
checks](artifacts/custody/solar-red.log) exposed roundoff in expressing
a bare surface as two area products. Exact absence uses the empty
stack. Two zero-depth slabs remain an independent split check.

[Combined dry boundary](artifacts/custody/dry_boundary.py) uses the
[runner export](artifacts/custody/export.log). The [288 records](artifacts/custody/boundary.jsonl)
are hourly powers per horizontal tile area in W/m². Solar fields are
snow, litter and reflected. Central fields are snow, litter and net.
The two thermal tail corrections each carry three signed intervals
in that same recipient order. Interval endpoints bound missing
contributions, not independent samples of a probability distribution.
The [central calculation](artifacts/custody/boundary.log) closes to
1.01e−53 W/m². Halving the solar geometry sampling interval changed
cosine by at most 2.66e−9 and power by 1.99e−8 W/m². Peak central
net departure from SI bare fell from 6.27e−4 to 6.27e−10 W/m² between
1e−6 and 1e−12 kg/m². The [tail bounds](artifacts/custody/tails.log)
are larger than the smallest signals. These finite samples alone
cannot establish full-spectrum convergence. The SI versus native
bare difference remains explicit, up to 9.86e−9 W/m². Neither effect
is silently dropped or folded into the conservation tolerance.

The [independent reconstruction](artifacts/custody/audit.py) solves
for the unknown upward top flux by a direct transfer matrix, then
rebuilds the solar terms from the point series and combines them
with the separately reviewed thermal inventory. It recovers the
reported powers to within 3.30e−54 W/m². QA requested explicit
validation of thermal support and tail intervals. The first audit
control compared a 75-digit temperature key against a 70-digit key
and failed. Parsing the original decimal at the validator's precision
fixed the control. The [final audit](artifacts/custody/check-final.log)
rejects 15 corruptions and unsupported inputs. Recalculation after
the input guards gave byte-identical results and summaries.

Reproduce from the repository root with Python 3.12, mpmath 1.4.1,
netCDF4 1.7.5.1.post1, numpy 2.2.6 and miepython 3.0.2 available to
the repository interpreter. Include artifacts/solar on PYTHONPATH.
Use an unused output path to preserve the captured results.

```bash
p=docs/work-packages/20261212-native-inputs-snow-composition-001
e=$p/artifacts/custody
export PYTHONDONTWRITEBYTECODE=1 PYTHONPATH="$p/artifacts/solar:${PYTHONPATH:-}"
sha256sum -c "$e/support.sha256"
.venv/bin/python "$e/dry_bands.py" "$e/export.log"
out=$(mktemp -d)
.venv/bin/python "$e/dry_boundary.py" "$e/export.log" "$out/result.jsonl"
cmp "$out/result.jsonl" "$e/boundary.jsonl"
.venv/bin/python "$e/audit.py"
```

After full regression, clarify the trajectory-local meaning of cloning
in revision 21 as requested in review. Preserve the tested version
and compare for executable, test, input and authority drift. Recheck
admission, unit and binding exposure, focused regression, authority
guards and same-reviewer verification. No change to any predicate.

### Independent custody and dry boundary reviews

The two reviewers were independent of the authors. Correctness raised a
potential pre-event branch bypass, then withdrew it after tracing the
actual candidate completion and assignment paths. QA verified direct
owner delegation before withdrawing its initial governance objection.
QA identified the missing interval and coordinate validation. Its
original finding and fix verification follow.

**/root/arrival_qa**

> Findings
>
> - High — `artifacts/custody/dry_boundary.py`: required corruption coverage is missing. `tail_bounds` are copied to output without checking shape, finiteness, ordering, or interval semantics; expected 6-mass × 2-node coordinates rely on incidental lookup rather than an explicit audited set. Add fail-closed corruption tests and controlled validation.
>
> Non-blocking debt
>
> - `full.log` is still in progress; terminal full-workspace evidence and a custody manifest/source binding remain pending.
> - Governance patch is acceptable given the explicit owner delegation; it preserves higher-priority safety, validation, review, and explicit-limit constraints.
>
> Static/Ran: v21 guard placement and focused tests are coherent. The supplied dry-band readback passed 240 responses; boundary output has 288 unique states, exact zero-mass behavior, and reported closure near `1e-53`.

> Findings: none.
>
> Static/Ran: verified frozen `dry_boundary.py` `b63510f7…` and independent `audit.py` `2563357e…`. The audit rejects all listed output, thermal-tail, inventory, nighttime, and runner-input corruptions. The 70-dps reconstructed inventory keys resolve the prior precision mismatch. `boundary.jsonl` and `recheck.jsonl` are byte-identical (288 rows; identical SHA-256), with no numerical change.
>
> The full-workspace log remains incomplete (only compile/start lines), so it is not terminal gate evidence yet.

**/root/arrival_correct**

> Static + Ran review — source `c4983361…`, governance `9518b66f…`.
>
> Findings:
>
> - Low — SC-NATIVEGROUND-001.md:3233: v21 should explicitly state that occupancy is local to the committed post-deposition trajectory. Pre-event clones/checkpoints are valid alternate histories; only the committed consumer and its descendants carry the obligation. `package.md` now says this, but package evidence does not replace canonical authority.
>
> No source blocker. There is no API path merging an old candidate into an occupied consumer. `propose_direct_hourly` creates an independent candidate; both completion paths consume it and return a separate `NativeGroundConsumer`. Shared invalidation would incorrectly poison rollback.
>
> Other review results:
>
> - All occupied-trajectory advancing/deposition/contact/exhaustion/checkpoint seams reject before mutation; empty batch remains a no-op.
> - Unoccupied checkpoint compatibility and post-deposition clone custody are preserved.
> - Corrected dry-boundary audit passes; 288-row boundary/recheck JSONL and logs are byte-identical. Independent recipient reconstruction error is `3.29e-54 W/m²`; 15 corruptions/unsupported inputs reject.
> - Five-band June dry readback passes all 240 checks, including exact absence, split invariance, first-interaction bounds, and decreasing thin-mass response.
> - Governance patch matches the direct autonomous-principal delegation while retaining owner limits, correctness gates, evidence requirements, independent review, and C3 exclusions.
>
> Residual scope: dry radiation evidence qualifies only bounded static dry states, not wet/transient evolution, production coupling, publication, restart, or default activation. No Cargo jobs were run.
>
> Disposition: approve the source, governance, and bounded radiation evidence; add the trajectory-local sentence to canonical v21.

### Terminal custody verification

**Ran.** [All gates](artifacts/custody/commands.log) ran under
`tools/dev/develop env TMPDIR=/tmp/owp-rme`, including strict workspace
Clippy, formatting, doctests, authority, anti-evasion, generation, route
and [full-workspace regression](artifacts/custody/full.log).
Run `ae97b325-572b-48d6-872d-aeeefed16043` passed 2799 selected
tests in 780.794 s with 39 skipped. Afterward the [only change](artifacts/custody/terminal.log)
from [tested source](artifacts/custody/tested/source.patch) was an
explanation of the existing trajectory scope in revision 21. No
predicate, code, test, input or fixture changed. The contract file
is not an executable input to the Rust calculation. The pre-existing
branch semantics are unchanged. [Rechecks](artifacts/custody/clarification.log)
passed admission, binding exposure, unit, 23 focused, 10 authority
and one generation test. [Final evidence manifest](artifacts/custody.sha256).

**/root/arrival_qa, terminal verification**

> Findings: none.
>
> Ran/static verification:
>
> - `custody.sha256` verifies all 55 entries.
> - Terminal full workspace: 2,799 passed, 39 skipped.
> - Current `724d95d7…` differs from tested `c4983361…` only by five explanatory v21 contract lines; no Rust, tests, fixtures, or build artifacts changed.
> - The clarification correctly scopes custody to the post-deposition trajectory and its later clones, while pre-event clones/checkpoints remain earlier history.
> - Post-clarification A0/exposure/unit checks, focused 23 tests, authority 10 tests, and generation check all pass.

The initial dependency search respected ignore rules and missed an
integration test that reads the contract directly. Correctness review
caught the gap. Searching crates and tests with `rg --no-ignore`
identified one such test binary. After clarification, ran
`tools/dev/develop env TMPDIR=/tmp/owp-rme tools/dev/heavy cargo nextest run --test land_surface_energy_balance_authority_contract --status-level pass`.
[All 11 passed](artifacts/custody/land-authority.log). This final
log brings the inventory from 55 to 56 verified files.

**/root/arrival_correct, terminal verification**

> Final verification PASS/no findings. `source.patch` is 724d95d7…; tested cut is c4983361…. Their complete diff is only hunk count + blank + the four trajectory-local prose lines in SC-NATIVEGROUND v21. Rust, runner test, index, predicates, fixtures and builds are byte-identical. Final patch reverse-applies. Independently verified all 58 final model hashes live, predecessor hash, and both 4-member archives; tested/final model difference is only SC-NATIVEGROUND-001.md. Full evidence: 2799/2799, 39 skipped. Clarification gates pass (23/23 focused, 10/10 authority, generation/admission/exposure/units/whitespace). The discovered direct contract consumer was rerun: land_surface_energy_balance_authority_contract 11/11 pass. Updated custody.sha256 has 56 entries and all verify from package root. Unconditional correctness/authority approval for final clarification; no Cargo run by reviewer.

**Accepted for occupied-clock custody and bounded fixed-state dry
radiation. Package open.** No production optical solver was added.
The principal owns the remaining transient boundary, material and
integration decisions. No owner reauthorization is pending. Preserve
typed rejection of unsupported states and existing C3 exclusions.

## Positive-time dry common-node melt

The next deliverable is the first actual positive-duration snow clock
through exhaustion and the existing bare receiver. Adopt an explicit
isothermal drainage scenario for unresolved dry ice at 273.15 K over
liquid or dry litter, unchanged 0.4 cover on the snow prefix. Use the
first June hour's authenticated beam, diffuse, longwave and meteorology,
no precipitation, positive vapor input as condensate at melting, and
instantaneous removal of snowmelt to litter. Use real June soil and a
manufactured melting litter surface. No claims about observed June snow.
Require positive melt power, no capacity crossing or reverse transfer
and a strictly interior event. No fallback or unsupported bare advance.
Use SI emission on both sides of the boundary. Amend the owning
contracts before Rust tests and implementation. Keep C3 excluded.

Before implementation verify a numerical tabulation of the reviewed
dry response for S from zero to 0.001 kg/m². Reuse the same 4336
wavelengths, both angular meshes, thermal modes, 100 µm grains,
diffuse blackbody sky, SI bare and five-band solar calculation.
Use 33 Chebyshev extrema in sqrt(S/0.001) with exact endpoints.
Compare whole and alternating-node tables including all odd validation
nodes. Require recipient power convergence within 1e-4 W/m², angular
agreement within 1e-6 W/m², direct vs integrated absorption agreement
within 1e-8 W/m², exact absorption zero at absence and nonnegative
solar shares. Keep the finite optical tail uncertainty separate.
The spectral correction outside the supported ice table is explicitly
zero in the selected model (transparent outside the band). No incident
renormalization. Run one bounded capture and independent readback.
Freeze generation code, source data and results under artifacts/melt.

Expected paths are the three energy and ground contracts, index,
orchestrator native_ground.rs, its melt module and exports, runner
integration tests and affected equilibrium fixtures. Require genuine
red, independent conservation, localization, owner rollback, guard
tests, independent scientific correctness and QA review, real entry
routes, affected suites, authority checks and full workspace regression.
Runtime remains non-blocking. The transport calculation is offline.

## Draining melt results

**Diagnostic only.** The June runner supplies the ten-layer soil,
atmosphere and surface geometry. The separate melt request introduces
dry ice and sets litter to the melting point. The actual authenticated
June day has no snow. This increment covers continuous exhaustion
under positive power for this prescribed start. The ordinary daily
publication guard, occupied resolved store, C3 exclusions and general
promotion holds remain in force. Runtime remains non-blocking.

[Native ground revision 22](../../specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md#revision-22-draining-isothermal-unresolved-ice)
owns the model. Admission rejected my initial attempt to amend two
draft companions. I kept both drafts unchanged and placed the entire
selection under the active native contract. The two new exact paths
in the impact map inherit the existing critical owner and gates.
See the [admission failure](artifacts/melt/admission-red.log),
[rejected draft](artifacts/melt/draft-attempt.patch) and
[admitted source](artifacts/melt/source.patch). The shared native
Stefan–Boltzmann constant changes from the revision 21 value
5.670374419e-8 to the nearest binary64 SI value, including on bare
intervals. At 320 K and unit emissivity the change is under
1.94e-8 W/m². The frozen 250 K equilibrium fixture uses the same
constant. No other historical radiation branch changed.

The [offline calculation](artifacts/melt/response.py) used 4,336
wavelengths, two angular resolutions and 33 fixed mass knots.
[Input hashes](artifacts/melt/support.sha256) include ice indices,
the retained reference grid, authenticated forcing, solar table and
CTSM weights. Thermal angular change was 1.52e-7 W/m², and direct
absorption differed from face loss by at most 3.22e-15 W/m².
[Alternating-node and dense checks](artifacts/melt/table.log) gave
a maximum change of 1.31e-8 W/m². [Readback](artifacts/melt/check_table.log)
checked all 128 installed coefficients against the generated values.
All four knot errors were below 2.78e-16 W/m². The runtime evaluates
four short series. Neither Mie calculations nor spectral solves run
in the engine.

[Planck tail calculation](artifacts/melt/tails.log) bounds the omitted
correction below 2.5 µm and above 1,000 µm separately at 2.009e-4 and
3.784e-5 W/m² of tile. The sum of separate snow and floor absolute
bounds is 4.679e-4 W/m². This uncertainty is outside the selected
transparent-tail model. The warm initial soil and CFL bound keep
the conductive flux toward the melting node. Even withholding all
radiative gains leaves more than 1,674 W/m² of melt power for this
dry start. At the largest ice input the event then takes less than
0.200 s and litter stays below 0.001009 kg/m² against capacity 3.6.
This bound applies to the manufactured dry start only.

### Event comparison

| Initial ice kg/m² | Independent time integration s | Rust mass integration s | Accepted pairs |
|---|---|---|---|
| 0.001 | 0.1561862192170969 | 0.15618622265198334 | 2048 |
| 0.000321 | 0.05013271654027977 | 0.05013271939043289 | 256 |
| 0.000001 | 0.00015617215227684326 | 0.00015617215950196973 | 1 |

The [independent clock](artifacts/melt/clock_reference.py) reconstructs
the soil and rates, uses barycentric interpolation of the retained
response data, advances in time and bisects from the positive side.
It shares the prescribed optical data with production. The initial
[soil failure](artifacts/melt/soil-red.log) exceeded 1e-6 J/m² on
layer one. I budgeted the local face-divergence discrepancy by the
fraction of mass advanced. All ten layers then met the unchanged
reference check. The maximum timing discrepancy is below 3.44e-9 s.
The final [runner test](artifacts/melt/dev.log) also exercises failure
on a constrained bare proposal after the prefix, verifying rollback
of the owner, cover and request. Numerical support below 1e-9 s
fails explicitly. At exactly zero the optical change is zero and
the bare owner advances without an ice donor.

### Independent melt reviews

The implementer handed the initial incomplete single-step code back
to the principal. I replaced the integration and added the conservation
and runner tests. The reviewers had no authorship role. During review
I added the exact June provider, geometry and atmospheric operand checks.
The [negative test](artifacts/melt/column-red.log) failed before those
checks. The earlier source is retained in [first](artifacts/melt/first).
The final lint correction adds one test statement terminator. Review
evidence distinguishes the in-flight source from the final manifest.

**/root/arrival_correct, science review during implementation**

> HIGH scope/arithmetic drift: fixing sigma to `5.6703744191844294e-8` changed live `native_ground.rs::SIGMA` from lower-bit `...429e-8` (0x…179) to nearest-SI 0x…17a. That changes every existing native bare qlw calculation, contradicting v22 “No change to historical radiation branches.” Difference is tiny (~3.54e-14 W/m² at Tf after emissivity) but is real binary arithmetic drift. Either explicitly authorize/test the global one-ULP correction and remove the no-change claim, or preserve the old constant and state the modeled melt convention honestly; do not claim both.
>
> MEDIUM missing required evidence: v22 still says “Report the separate passive bound on the omitted correction,” but melt artifacts have no tail calculation/log and `clock_reference.py` ignores the bound. Add authenticated <2.5/>1000 µm sky-node tail bounds and show they cannot change F>0, interior exhaustion, capacity/reverse-transfer guards; keep them separate from central transparent-outside-band model.

The one-ULP comparison describes intermediate development versions.
The actual predecessor and the larger revision-to-revision bound are
recorded above.

> HIGH finding on current API support seam (independent of late-rollback/tails fixes): `consume_snow_melt` does not bind the canonical first-June initial column or full first-hour meteorology. It accepts any valid NativeGroundConsumer with arbitrary parameters/warm soil and any boundary temperature, wind, pressure, humidity above saturation, roughness/heights, provided only provider/area strings plus the five radiation values/albedos match. `NativeGroundSnowMeltRequest` fields are publicly forgeable. This exceeds v22/package’s explicit “first June runner half hour / initial soil uses validated native column” domain and can run the fixed table/melt method on unreviewed columns/meteorology. Tests only mutate LW/humidity/IDs, not column/parameter or non-radiative forcing conflicts. Bind a sealed June-source capability or exact qualified column+boundary identity/operands, and add negative controls, before approval.

**/root/arrival_qa, source verification**

> Concrete evidence finding (blocker to disposition, not an implementation defect): at 7ffdde… melt/model.json does not bind the actual live v22 cut. It records rme.rs SHA 26bb… and SC-NATIVEGROUND SHA f783…, whereas live are changed (SC is 02a405… after 17:23:56; rme.rs also mismatch). The source/model were generated 17:22:23, before the live contract edit. Regenerate the source patch/model and terminal evidence after your in-flight meteorology/soil corrections; I cannot certify the current artifact as final. Custody predecessor binding itself is exact.

> Corrected final 1a115096… independently verified. The prelint dc1 change is only the test semicolon as stated. `model.json` now matches every present tracked source hash; reverse application of source.patch is clean; custody predecessor SHA remains exact. New `validate_june_melt` is invoked before integration and rejects the fixed provider/site/column/atmosphere drift; tests exercise altered parameter and soil state plus a genuine late bare nonadvancing rollback. Current recorded fmt, clippy -D warnings, focused 32/32, authority 10/10, thermal 17/17, and docs pass. No QA blocker. Only remaining evidence gap is your stated in-progress exact-head terminal/full record; I did not run Cargo per scope.

**/root/arrival_correct, final source verification**

> Final review — no blocking findings. Static: exact source.patch SHA is 1a1150968a119edb6540ec38aca26693d1d6d531ad64b7b28227a468a72570a1; reverse-apply check succeeds. It differs from dc1e prelint only by the required test semicolon. validate_june_melt centrally regenerates the authenticated June column, exact-compares all provider parameters and all 10 soil states, then binds every NativeGroundBoundary/Forcing field (IDs/PAI/canopy, P/wind/z/d/z0m/z0g, albedos/emissivity/neutral, T/q/SW4/LW/rain/snow/terminal); cover checks bind tile/provider/sigma/fraction/drainage/clock, and begin_cover_clock seals the selected regime. Test next_up mutations cover parameters, soil, wind, pressure, radiation and other support with unchanged owner/request; accepted 3-mass vectors are green. Tight profile causes failure only in post-melt bare consume, and candidate/self/cover/request ordering proves late rollback. Model manifest hashes all live files; tar members match manifest; predecessor hash matches. Evidence (not independently rerun Cargo): lint pass, focus 32/32, A1 1140/1140 (6 skipped), authority 10/10, thermal 17/17. Residual only: exact source support is intentionally narrow; no wet/resolved/changing-T/default/publication claim. Approve.

### Draining melt validation and recovery

Ran all 19 [commands](artifacts/melt/commands.log) successfully on
the reviewed source. These included admission, unit and binding
checks, fixture replay, formatting and strict workspace Clippy,
32 focused tests, doc tests, anti-evasion, ten authority and 17
thermal tests, generation recovery and 1,140 affected tests (six
skipped). The [full regression](artifacts/melt/full.log) ran 2,801
tests across 222 binaries. All passed, with 39 skipped by selection.
The [linked June replay](artifacts/melt/linked.log) and
[ordinary CLI and worker routes](artifacts/melt/routes.log) retain
the expected typed rejection of native daily publication. They cover
the authentic snow-free Direct job.

The [separate caller](artifacts/melt/consumer.rs) links the same three
production libraries as the June replay. It exercises the explicit
melt transaction on runner inputs outside the test harness. It does
not introduce a snow record into the CLI or worker. Five transactions
closed, including 1e-9 kg/m² of ice and a wet litter start with
0.1 kg/m² liquid. A sixth would exhaust litter capacity and returned
the required typed failure with all owners intact.
[Independent receipt reconstruction](artifacts/melt/verify.log) from
[the original operands](artifacts/melt/readback.jsonl) checks both
segments, soil layers, phase heat and full clock. Maximum absolute
differences across the balances and reference checks were 6.83e-7
J/m² and 2.26e-18 kg/m². The first attempt to launch a separate
development shell encountered the target lock. The successful replay
used the same target after regression released it.

Local [archive](artifacts/melt/model.tar.gz) and
[manifest](artifacts/melt/model.json) extend the custody predecessor.
[Verification](artifacts/melt/terminal.log) matched 60 source hashes,
nine changed members, predecessor digest and reverse application.
I ran rustfmt directly on the included runner test file despite the
package's formatting instruction. Its complete delta is one additive
222-line hunk with no existing line changed. No commit, branch change,
push or environment cleanup. Retain the active workspace toolchain
for remaining package execution. [Evidence hashes](artifacts/melt.sha256)
are relative to this package.

For replay use the linked build above, then run the following at the
repository root with the pinned environment and the retained numerical
dependencies (NumPy 2.2.6, SciPy 1.15.3 and mpmath).

```bash
p=docs/work-packages/20261212-native-inputs-snow-composition-001
e=$p/artifacts/melt
sha256sum -c "$e/support.sha256"
bash "$e/consumer.sh"
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
export PYTHONPATH="$p/artifacts/broadband:${PYTHONPATH:-}"
.venv/bin/python "$e/check_table.py"
.venv/bin/python "$e/clock_reference.py"
.venv/bin/python "$e/tails.py"
.venv/bin/python "$e/verify.py"
```

**/root/arrival_qa, terminal evidence**

> Closed QA evidence point: PASS. `melt.sha256` verifies all 76 entries; source remains 1a115096…. terminal.log binds 60 current hashes plus 9 members/predecessor/reviewed diff. commands records all required gates and full.log is exact-head full profile: 2801 passed, 39 skipped. I independently reran standalone verify.py with the artifact dependency paths: all 5 readbacks reconstruct ≤6.827e-7 J m^-2 and ≤2.259e-18 kg m^-2 (within 1e-6/1e-9 bounds). consumer.log reports capacity rejection/rollback verified; its preceding lock log is an expected failed concurrent attempt, followed by successful standalone run. No findings.

**/root/arrival_correct, terminal evidence**

> Evidence-only verification complete; no findings. Unchanged source.patch hashes 1a1150968a119edb6540ec38aca26693d1d6d531ad64b7b28227a468a72570a1 and reverse-applies cleanly. artifacts/melt.sha256 verifies all 76 listed artifacts when run from package root (0 failures), including terminal/full/commands/linked/routes, consumer/readback/verify, model/archive, and source. terminal’s claim matches model.json: 60 current hashes, 9 tar members, predecessor f786e39c…; previously/again checked live/archive parity. full.log records workspace full profile 2801/2801 passed, 39 skipped; commands also records focus 32/32, A1 1140/1140, authority 10/10, thermal 17/17, lint and gates clean. Standalone consumer is linked to recorded runner/orchestrator/unit rlib hashes, exercises five successful inventories plus 3.599 kg/m² capacity rejection with atomic rollback. With the retained dependency PYTHONPATH/LD_LIBRARY_PATH, I replayed verify.py read-only and its stdout byte-matched verify.log; five 99-field rows close at max 6.826e-7 J/m² and 2.258e-18 kg/m². linked/routes retain closed-input and publication/default rejection evidence. Final signoff: evidence is complete and attributable to the reviewed cut.

Disposition as principal: accept revision 22 for its specified domain.
Keep the package open. The next connected requirement is the occupied
resolved trajectory. A discrete deposit places at least 10 kg/m² on
covered area since tanh(0.1m) ≤ 0.1m. Revision 22 supports at most
0.0025 kg/m² on covered area and has fixed cover and initial soil.
Do not pass a deposited layer to this entry by changing its fraction,
discarding enthalpy or replacing its ground cursor. Advance the actual
resolved thermal volumes with the matching cover and material owners
and conservative remapping before testing their transition to the
unresolved node. Publication and default rollout remain separate.

## Occupied second half-hour implementation

Principal decision. Continue the existing 0.125 kg/m² point arrival
at 150 kg/m³ on its own June ground and cover into 1800–3600 s.
This is the one-volume resolved case, cold then melting. Preserve the
actual caloric deficit. Retain its live ice and drainage after the
clock. Do not reinterpret this as the revision 22 thin branch. Keep
two volumes guarded until their distinct internal temperatures and
fluxes can be carried. No publication, default, C3 or runtime gate.

Before measurement freeze the finite-depth prescription. Retain
revision 22 sources, optics, hour, bare and geometry conventions.
Use covered mass 4–11 kg/m², 33 Chebyshev extrema, f=tanh(.0125).
Check the same 4336 wavelengths and both angular orders. For a dry
isothermal homogeneous ice slab above diffuse litter let A=1-R-T,
e=.96, u=1-e, d=1-uR. Pairwise net exchange factors from sky to
snow, sky to floor and floor to snow are A(1+uT/d), eT/d and eA/d.
Apply each to the Planck difference of its own temperatures. Keep
transparent tails. Evaluate changes to bare floor separately. Compare
alternating mass knots and temperature orders with fine evaluation
including intermediate points (1e-4 W/m² tile), angular orders
(1e-6 W/m² tile) and direct absorption (1e-8 W/m² tile). Require
passivity and reject out-of-domain stages. Use the same solar group
responses. No transport solver in the simulation.

Change the approved native contract, index, exact impact bindings,
orchestrator and June tests. Bind the actual post-deposit owners,
initial inputs and matching clock. Test swaps, replay, transaction
rollback, heat and mass conservation, independently integrated phase
timing and soil, real runner and Direct replay. Require dual independent
review, all existing critical gates and full correctness regression
before disposition. Evidence belongs in artifacts/resolved.

### Resolved table storage

The dense table and all 38 independently integrated operands passed
the first readback. Only 105 of 1,683 thermal terms exceeded 1e-13
in magnitude. Retain a rectangular low-order expansion to avoid
evaluating unused precision at every Runge–Kutta stage. Require
a uniform omitted-series bound of 1e-12 W/m² per term group by
absolute coefficient sums, with all original comparisons repeated
unchanged. Retain the dense calculation and its original readback.
This is a storage decision for the selected model, without changing
the optical domain, evaluation data or qualification targets.

### Cold inventory scope check

A review question concerned the demonstration versus the admitted
initial temperature range. The prescription binds actual signed
enthalpy, 265 K through the cold side of melting, and the exact
current material witness. The displayed donor is a test input.
Retain a separate independent time-domain sensitivity from 265 K,
266 K, 269 K, 271 K, 273 K and 273.149 K. Require positive warming
time, strictly decreasing time with increasing initial temperature,
positive frost and condensation, melting without exhaustion and
retained mass in the optical domain. Keep the reference refinement
bounds and record these as sensitivity cases only. They do not
issue or replace actual weather receipts.

### Numerical support rollback control

Use the same external caller and libraries with one altered real dry
receipt. Set its air temperature to 273.15 K and pressure one binary64
step below 611.15 Pa. This places the physical dry root just inside the
upper bracket. The canonical bounded bisection should return a tiny
negative enthalpy still inside the receiver domain. Require actual
deposit success, followed by typed failure of the first warming pair
below the unchanged 1e-9 s minimum. Check that ground, cover, snow,
prior receipt and continuation request survive this in-solver failure.
Do not represent the near-zero phase as already melted or change the
numerical support boundary.

As an independent-review follow-up also run the external production
transaction at near-edge dry inputs 265.025 K and 273.149 K under
the caloric producer's ice saturation law. Use the actual returned
heat in the independent time integrator. Require the same 38 checks,
phase timing, per-operand and reconstructed closure limits. Keep this
separate from the six reference-only cases and the nominal June test.

## Occupied second half-hour results

The [June deposit](#dry-arrival-results) with density 150 kg/m³
now advances on its own ground through the second half of the first
forcing hour. [Revision 23](../../specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md#revision-23-one-resolved-volume-after-a-sealed-june-arrival)
binds the entire initial native column, actual first-half advance,
immutable cold donor, matching cover, forcing and clock. The layer
carries 0.125 kg/m² of tile ice with −1,569.892407 J/m² at arrival.
The litter is at 302.603560 K. This snow is prescribed. No snow,
additional solver work or fabricated climate fields were inserted
into the authentic snow-free Direct job.

| Measured quantity | External Rust caller |
|---|---:|
| Melt onset since arrival | 163.965759608346 s |
| Frost input | 0.0000334260024 kg/m² |
| Condensation on melting snow | 0.0001438985775 kg/m² |
| Water drained once to litter | 0.0421316744667 kg/m² |
| Remaining ice | 0.0830456501131 kg/m² |
| End cover fraction | 0.0124993489990 |
| Paired litter to snow heat | 3,735.774919 J/m² |

At 3600 s the material remains resolved at 6.64 kg/m² of covered
area. Its actual remaining ice is separate from the original
precipitation receipt. The ground, cover and material witnesses
commit together. Cover history retains frost and condensation, with
current drainage available for the next clock. Bare continuation,
ground-only serialization, a second application, changed input and
replacement of an owner all remain guarded.

### Numerical evidence

The [earlier attempt](artifacts/resolved/loss-red.log) failed at the
passivity predicate using downward loss. For these large optical
depths subtracting loss from one can lose transmission to roundoff.
The [corrected transfer](artifacts/resolved/resolved_transport.py)
uses the original slab solver's outgoing top and bottom face powers
directly at every node. It checks passivity, face and integrated
absorption. No rejected value is clipped. [Capture](artifacts/resolved/capture.log)
completed 4,336 wavelengths, two angular orders and 33 covered
masses. [Table replay](artifacts/resolved/table.log) bounds the
angular and independent absorption changes at 1.03e-10 and
1.38e-13 W/m² respectively. The largest coarse versus fine
change was 1.37e-11 W/m². [Passive tails](artifacts/resolved/tails.log)
outside the selected ice band contribute at most 0.434 J/m² per
receiver over the clock under the assumed temperatures. This
model uncertainty is separate from numerical closure.
[Installed table readback](artifacts/resolved/check_table.log)
verified 513 coefficients in place of 1,815. The maximum omitted
absolute coefficient sum was 7.48e-14 W/m². Fixed optical data
are only evaluated by the explicit resolved entry.

[External execution](artifacts/resolved/consumer.rs) uses the
production libraries with the June analysis and extracted hour,
a real caloric producer receipt and both owner transitions. The
[initial state](artifacts/resolved/prefix.jsonl) was captured with
the preceding tested libraries and matched exactly on replay.
The [independent reference](artifacts/resolved/reference.py) uses
time-domain DOP853 and an event root, separate reconstruction of
soil properties and heat transfer, raw spectral factors and
25 temperature nodes. It shares the prescribed optical tables,
surface model and initial state. The [comparison](artifacts/resolved/verify.log)
matches 38 operands, including every soil temperature-derived heat
increment and face. Maximum differences were 1.54e-12 s, 2.78e-17
kg/m² and 1.61e-9 J/m². Reconstructed whole and individual energy
and water balances closed within 1.86e-9 J/m² and 1.39e-17 kg/m².
The [six additional reference starts](artifacts/resolved/support_range.log)
gave onset from 216.529 s at 265 K to 0.0306303 s at 273.149 K.
The selected clock used 900 accepted and ten rejected step pairs.
Runtime remains informational. No speed or deployment qualification.

### Implementation and correction record

The implementer authored the initial custody and transfer wiring.
The [predecessor check](artifacts/resolved/ownership-red.log) and
[compiler result](artifacts/resolved/build-red.log) identify the
missing solver and integration defects. As principal I authored the
science, solver, reference, table, readback and expanded tests,
repaired exports and preserved distinct litter eligibility for the
revision 22 and 23 paths. I supplied the missing density argument
to the conductivity primitive, corrected binding exposure, factored
the material refresh and corrected lint findings. The runner test
was formatted on a scratch copy with equality checks on both
untouched portions before applying the scoped change.

### Independent resolved reviews

**/root/arrival_correct, initial science assessment**

> Early v23 science review: no contract-level blocking physics issue found so far. Radiative factors a=A(1+uT/d), b=eT/d, c=eA/d reconstruct exactly the reciprocal slab + reflective floor balances: snow A(Bsky+U-2Bs), and full-bare-plus-change gives covered floor e(D-Bl). table.py’s Tf-centered components reconstruct those two-temperature differences correctly; solar.py’s S=m*f handoff gives covered optical mass while retaining one tile-f weighting. Thermal/vapor signs and units are coherent: G positive litter→snow and paired negative in litter; frost v>=0 adds mass and hv(Ta); at Hs=0, D=Q/Lf, dS=v-D and D-v>0 separates condensate from actual ice melt; litter gets LfD once plus its own native signed vapor/sensible/radiation and unscaled soil faces. Hs then seconds are valid monotone coordinates under Q>0, with one-sided cold endpoint rates. Custody remains atomic and trajectory-scoped. Evidence caveat: expensive corrected capture is still running; capture.log has no completion/thermal.npz/table result yet, so interpolation/angular/passivity claims remain unverified. The prior loss-red is numerical cancellation in derived R<=loss; corrected path uses face R/T/A and independently requires all face/integral/reflection errors <=1e-8, which is scientifically appropriate if the run closes.

**/root/arrival_correct, support question and disposition**

> BLOCKING support finding in exact 02b972…: v23 eligibility is materially broader than the approved prescribed arrival. `native_ground.rs:1292-1316` binds mass/density/one-volume/June column but not the receipt’s actual H0/solved temperature; `resolved.rs:92-100` later accepts any generic dry receipt whose derived receiving temperature is merely in [265,273.15). Thus another revision-20 0.125 kg/m², 150 kg/m³ receipt with different allowed cold enthalpy can enter the fixed v23 response, despite rev23 requiring the actual sealed June arrival / prescribed 268.15 K + 321.376… Pa qualification vector and “bind eligibility at arrival.” Bind exact immutable receipt output at arrival (at least exact H0 and solved receipt temperature/provenance identity; do not regenerate heat) and add a next_up/noncanonical-H rollback control. Current lint evidence also has exit 101 from the unreadable `333600.` test literal, though lint2-red shows a later green local run; source.patch still contains the unseparated literal and commands.log records lint failure, so final cut/evidence is not yet closure-ready.

> Correction to evidence note: live/source.patch already contains `333_600.`; the lint failure in commands.log predates the 18:58 source regeneration. So this is stale/missing final lint evidence, not a defect in 02b972 itself. The receipt-support blocker remains.

> Agreed on reread: I withdraw the receipt-support finding. V23’s normative domain is the explicit derived receiving-temperature interval `[265 K, Tf)`, while the 268.15 K / 321.376… Pa vector is labeled only as the demonstration. `resolved_lineage` enforces that H0-derived interval and exact equality to the arrival-stored material/cover witness; optics depend on current S/f and Ts, not a unique H0. Broader independent time integrations across the declared H0 range are the right evidence. I’m continuing on integration/closure/late rollback only.

> Static review of exact source.patch SHA 02b97296… finds no substantive science/implementation blocker so far. v23 general support is correctly H-derived [265,Tf), with demonstration vector not used as a provenance gate; six support cases span 265–273.149 K and pass. Radiative a/b/c decomposition, f/tile scaling, H-coordinate warmup, time-coordinate drainage, vapor/latent signs, ledger closure, transaction ordering and immutable witness/late rollback are consistent. Generated vs production coefficient numeric-token streams are identical (rustfmt-only layout/trailing commas). Current evidence is green through lint/focus/A1/authority/thermal/generation/linked/routes/readback/verify; full 2803-test profile is still running and underflow late-failure log is not yet present, so those are the only missing terminal items I see.

> One residual (non-blocking): support_range.py is an independent reference-only sweep; the Rust consumer test/readback exercises the prescribed ~267.19 K receiving state, not production executions near 265 K and 273.149 K. The lineage/runtime optical guards do cover the declared interval statically, and the sweep supports the science, so I do not see this as a contract blocker; a small Rust endpoint sensitivity test would reduce future regression risk. Full and external underflow terminal evidence remain pending.

**/root/arrival_qa, source verification**

> Resolved source cut 02b972… static QA: no blocker found. Custody is a three-owner all-or-nothing transaction: immutable eligible deposit/cover witnesses, exact clock/identity/interval/atmosphere checks, candidate commit only, then remains occupied+ineligible. Tests cover missing/wrong witnesses, invalid lineage/forcing/clock, replay/swap and checkpoint rejection; reference.py/verify.py independently reconstructs onset/mass/energy and I reran verify.py successfully (energy closure 1.85e-9 J/m², mass 1.39e-17 kg/m²). Resolved model binds the melt model exactly and all current model source hashes match. Recorded fmt/clippy/focused 34/34/A1 1142/1142 authority/thermal pass. Final full/terminal evidence remains the only open closure point, as expected while gates run.

**Corrective intent after full regression.** The Stage 0 wiring guard caught
a native dependency on the Stage 3 flux namespace. Extract the single shared
SNOBAL conductivity, thermodynamic properties and unit checks into meteorology,
preserve its public surface-energy exports, and retest both consumers without
changing the guard, arithmetic, opt-in rules or acceptance tolerances. Treat
this extraction as critical and repeat independent review and full regression.

### Corrected boundary and independent verification

The [first full run](artifacts/resolved/stage0/full.log) caught a
forbidden dependency on the Stage 3 surface flux module. The correction
moves the existing SNOBAL material law and its checked quantities to
`snow_conduction`. Stage 3 re-exports that API. The native solver uses
the material law directly. The [original output](artifacts/resolved/stage0/readback.jsonl)
and [final output](artifacts/resolved/readback.jsonl) match byte for byte.
The [first admission check](artifacts/resolved/admission-red.log) then
caught two authorities on one entry. I split the module bindings and
connected the existing native ground and snow phase gates. No numerical
limit, guard or test selection changed.

**/root/arrival_qa on the intermediate correction**

> [BLOCKER] Current b5ea109… terminal artifact is not admission-clean: `artifacts/resolved/commands.log` at 19:17 records `admission exit=1` — `crates/openwepp-meteorology/src/lib.rs has non-atomic SC contract bindings: ['precipcaloric-module']`. This follows adding `pub mod snow_conduction` in the same SC-bound lib root, so it requires the correct atomic binding/impact-map disposition before acceptance. Stage0/full.log’s one failure is the pre-correction `surface_energy` import-string gate; b5ea changes solver to `snow_conduction`, so that historical failure does not itself condemn b5ea, but a fresh exact-head full/authority run is still required. Model hashes currently match live and reverse patch applies cleanly.

> Non-blocking: conductivity regression coverage is retained through `surface_energy` tests, though direct invalid-domain tests for the new module would improve locality.

**/root/arrival_qa on the final correction**

> Reverification PASS for the prior blocker: final source is exactly 897f6f6e…, patch reverses cleanly, model matches all live files, and commands records `admission exit=0` (A0 admitted, 46 science surfaces). The impact-map correction creates the native-ground lib-root atomic binding plus separate surface-energy and snow-conduction bindings, all CRITICAL and tied to both existing native-ground/snow-phase A1 gate definitions. Format, strict clippy, focused 34/34, authority 10/10, and thermal 17/17 are recorded. No new QA finding; exact-head full regression remains pending as stated.

**/root/arrival_correct on the final correction**

> Static/read-only review; no Cargo jobs run.
>
> Findings: none.
>
> - Exact patch SHA `897f6f6e…` verified; reverse-apply and model-file hashes pass.
> - Versus archived Stage 0, `native_ground.rs` and `resolved.rs` are byte-identical. `resolved/solver.rs` changes only its import from `surface_energy` to `snow_conduction`; v23 guards and arithmetic are unchanged.
> - Extracted SNOBAL types, constants, equations, validation order, and typed errors match HEAD. `surface_energy` re-exports the same nominal types/functions, preserving existing consumers without duplicated physics.
> - The impact map now keeps the two `lib.rs` authorities atomic and binds shared material files to both executable A1 gates. Admission passed.
> - Existing evidence is green through format, clippy, 34 focused tests, authority/thermal suites, and 15 Stage 0 tests.
>
> Residual: full regression and external controls remain separately in progress.
>
> Disposition: approve; no correctness, science-boundary, API, guard, or duplication blocker found.

### Resolved validation and recovery

The [external controls](artifacts/resolved/bracket.rs) produced actual
receiving states of 265.001786 and 273.148997 K. Both warmed and
drained. [Independent reconstruction](artifacts/resolved/bracket-check.log)
matched all 38 operands at both temperatures. Melting began at
216.487068 and 0.030718 s respectively. A third deposit with heat
−1.77368648e-7 J/m² [failed inside the solver](artifacts/resolved/underflow.log)
with `Numerical("resolved time support")`. The caller confirmed
that ground, cover, material and pending event survived. All three
executables used the runner, orchestrator and unit libraries recorded
by the [June replay](artifacts/resolved/linked.log). The [CLI and
worker](artifacts/resolved/routes.log) still reach the expected
`UnsupportedNativeGroundJoin` for daily publication on the real
snow-free day. The prescribed snow event remains separate.

All 24 [recorded commands](artifacts/resolved/commands.log) passed.
Admission covered 48 contracts and 46 science surfaces. Binding and
unit checks, fixture replay, formatting, strict workspace Clippy,
documentation, anti-evasion, generation recovery, 34 focused tests,
ten authority, 17 thermal, 15 boundary and 1,142 affected tests
passed. The [full profile](artifacts/resolved/full.log) passed
2,803 of 2,803 selected tests across 222 binaries, with 39 skipped.
The earlier failure remains in the archived Stage 0 evidence.

The [reviewed patch](artifacts/resolved/source.patch) has SHA-256
`897f6f6eef2c9cd51bd0aa7f62ea71267f6632312f097ea43b7838e91d32bbb9`.
[Terminal verification](artifacts/resolved/terminal.log) checked
the [manifest](artifacts/resolved/model.json) against 65 live files,
the predecessor digest, the 13 [archived changes](artifacts/resolved/model.tar.gz)
and reverse application. The [evidence hashes](artifacts/resolved.sha256)
are relative to this package. The workspace remains on its original
branch with local changes and the native-default-adoption environment
pin retained for subsequent work.

To replay the external checks in the pinned development environment
after the linked build, use the numerical dependencies above, including
the broadband directory on PYTHONPATH. From the repository root run

```bash
set -e
p=docs/work-packages/20261212-native-inputs-snow-composition-001
e=$p/artifacts/resolved
export TMPDIR=/tmp/owp-rme
mkdir -p "$TMPDIR"
export PYTHONPATH="$p/artifacts/broadband${PYTHONPATH:+:$PYTHONPATH}"
for caller in consumer bracket underflow
do
    bash "$e/$caller.sh"
done
for check in verify bracket check_table support_range tails
do
    .venv/bin/python "$e/$check.py"
done
```

### Final independent verification

**/root/arrival_qa**

> Final resolved evidence PASS. `resolved.sha256` verifies all 117 entries; terminal.log binds 65 current hashes plus 13 members/predecessor/reviewed diff; source remains 897f6f6e…. Exact-head full profile passes 2803/2803 (39 skipped). Stage0 authority gates 15/15, A1 1142/1142, focused 34/34 are recorded. Underflow control returns typed `Numerical("resolved time support")` with all owners intact; bracket checks at 265.025 and 273.149 K show max independent discrepancies 1.24e-9/2.25e-9. No findings.

**/root/arrival_correct**

> No findings.
>
> Final evidence for accepted patch `897f6f6e…` is complete:
>
> - Full profile: 2,803/2,803 passed, 39 skipped.
> - Terminal custody: 65 hashes and 13 archive members verified.
> - `resolved.sha256`: all entries verified.
> - Boundary production checks pass at 265.025 K and 273.149 K with discrepancies ≤2.26e-9.
> - Underflow produces the intended typed failure and preserves all owners.
>
> Final disposition: approved without qualification.

I accept revision 23 for this one occupied interval. The next clock
must start with the live remaining ice, drained water and signed energy
history. The initial arrival cannot be replayed. No generic snow
continuation, C3 change, default activation or daily report is approved
by this result. Runtime remains non-blocking.

## Carry through the forcing boundary

Implementation intent under delegated authority, critical. Advance the actual
revision 23 end state across 3600 s into the next 1800 s cover clock.
Use the second authenticated forcing hour and the existing cover depletion
law with the prior drainage, keeping all tile stores extensive. Reuse the
same resolved solver and transport data only within calibrated numerical
support. Check the independent trajectory before selecting the covered
mass range. Preserve the original donor, unchanged exclusions and typed
rollback. Amend SC-NATIVEGROUND-001 first, then exercise real runner
requests, independent operand and trajectory reconstruction, two reviews
and the full correctness profile. Runtime remains non-blocking.

The independent [support check](artifacts/carry/support-red.log)
found S/f=2.567 kg/m² upon applying SC-SNOWCOVER-001's 2000 kg/m²
denominator cap. The existing 4–11 table correctly refuses this range.
Select 1–3 kg/m² down to the SC-SNOWENERGY-001 thermal suspension
threshold. Use INV-NATIVEGROUND-021 contact at that event and advance
only the bare remainder if exhaustion qualifies. Preserve the exact
source and neutral boundary of revision 23. Scope includes
the new consumer report, runtime export, runner tests, table, solver,
authority registry and evidence. Closure includes the entire event.

### Forcing boundary qualification

[Revision 24](../../specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md#revision-24-resolved-depletion-through-the-next-forcing-boundary)
selects a separate continuation of the live result. A positive prior
drainage causes the area update at 3600 s. With site shape 8, the
working history exceeds the 2000 kg/m² denominator cap. The depleted
fraction is 0.03235097628778. This redistribution conserves tile ice
and heat. It gives 2.56702145 kg/m² of covered area at entry. Ice
remains at melting and drains until 1 kg/m² of covered area remains.
Only at that threshold does the common node replace the resolved
volume. Positive litter energy can melt that last ice immediately.

The [second-hour solar calculation](artifacts/carry/solar.py) uses
the archived forcing, reviewed direct and diffuse weights, and
NOAA geometry with effective cosine 0.33582862332196667.
[Offline transport](artifacts/carry/capture.log) passed 4,336
wavelengths at two angular orders for 33 mass nodes using the
unchanged revision 23 face solver. The [reduction](artifacts/carry/table.log)
uses the original temperature grid. It retains 21 boundary rows and
22 mass rows for each of 11 temperature terms. All 810 installed
numbers are specific to the second-hour response. The production
path does no spectral solves. At the upper area bound 0.04, angular
and integrated absorption changes were at most 3.28e-10 and 4.40e-13
W/m². Grid refinement differences scaled to that fraction were below
4.49e-10 W/m² and omitted sums below 4.29e-13 W/m². The independent
[passive out-of-band envelope](artifacts/carry/tails.log) is 1.423
J/m² per receiver over 1800 s. This models spectral uncertainty
separately from numerical closure. There is no site calibration claim.

The [independent calculation](artifacts/carry/reference.py) uses
DOP853 in descending covered ice, raw face coefficients, barycentric
interpolation and 25 temperature nodes. The nominal calculation
starts with the preceding independent solution. The two sensitivities
use the previous Rust readbacks for the same near-edge arrivals.
These are conditional continuation checks. All three share the
prescribed optical and soil inputs. Refinement from 0.05 to 0.01
kg/m² maximum spacing kept changes below 9.61e-10 across the
38 operands. The [nominal event](artifacts/carry/reference.log)
is predicted at 857.570340039 s after the hour boundary.

### Carry results

Ran the [linked external caller](artifacts/carry/consumer.rs) on the
actual June runner inputs, imposing one point arrival at 1800 s.
The start of hour two used the material, cover and ground produced
by the first hour. The [nominal readback](artifacts/carry/readback.jsonl)
and [independent reconstruction](artifacts/carry/verify.log) give

| Quantity | Result |
|---|---:|
| Tile ice at 3600 s | 0.0830456501131 kg/m² |
| Time from forcing change to suspension | 857.570340039 s |
| Resolved drainage including condensation | 0.0508985819291 kg/m² |
| Terminal ice melted on contact | 0.0323509762878 kg/m² |
| Liquid in litter after contact | 0.125381232684 kg/m² |
| Bare remainder of the cover clock | 942.429659961 s |

Contact transfers the remaining ice to the litter liquid store.
Litter spends the heat of fusion and receives the same energy in
meltwater. Litter enthalpy and soil stores are unchanged at that instant.
The consumer retires the snow, clears cover and history, retains the
clock's resolved drainage and resumes the bare solver. The caller
also completed the following 1800 s to 7200 s on the same owner.

Across the nominal, [cold](artifacts/carry/cold.log) and
[warm](artifacts/carry/warm.log) receipts the largest discrepancies
against the independent resolved calculation were 4.55e-13 s,
7.64e-17 kg/m² and 2.36e-9 J/m². The complete second-hour checks
reconstructed external inputs and losses, ten layer balances, signed
internal exchanges and the bare remainder. Maximum closure errors
were 5.56e-17 kg/m² and 3.50e-8 J/m². The nominal prefix took 1,338
accepted and seven rejected step pairs. Runtime remains non-blocking.

### Integration and recovery

The implementer authored the [initial failing test](artifacts/carry/test-red.log),
custody transition, report and consumer. The initial test also needed
the cover types imported. As principal I authored the contract, optical
calculation, depletion coordinate, linked readback and independent
verification. I edited the solver separately while the implementer
worked on the transaction and test. I took over those files at handoff.
The [first integrated run](artifacts/carry/initial.log) failed material
closure because the receiver referenced the clock start. I bound
reception to the candidate at suspension, retained prefix drainage,
computed the remainder from the absolute endpoint and added combined
column closure before commit. I unified cover begin and completion,
kept the exact geometry witness, expanded controls and corrected lint
and [fixture formatting](artifacts/carry/fixture-red.log) with a scoped
2021 scratch render. The unchanged guards passed.

All 25 [commands](artifacts/carry/commands.log) passed including admission,
binding exposure, units, fixture replay, coefficients, formatting, strict
Clippy, 36 focused, documentation, anti-evasion, authority, thermal,
Stage 0, generation recovery and 1,144 affected tests. The
[full regression](artifacts/carry/full.log) passed all 2,805 selected
tests in 222 binaries, with 39 skipped. The [June job](artifacts/carry/linked.log)
and [CLI and worker](artifacts/carry/routes.log) confirm the existing
typed daily-publication rejection. No default activation, new C3
coverage, empirical calibration or production weather claim.

[Terminal checks](artifacts/carry/terminal.log) verified 65 current
[model hashes](artifacts/carry/model.json), eight [archived files](artifacts/carry/model.tar.gz),
the revision 23 predecessor, reverse application of the
[patch](artifacts/carry/source.patch) with SHA-256
`277d14363816a7702063ddd81d7a7fe722349fdbd5ec3dda432552651708769f`
and the linked libraries. [Evidence hashes](artifacts/carry.sha256)
are package-relative. Retain the native-default-adoption development
pin for continued work. No branch, commit or push.

Reproduce from the checkout root in tools/dev/develop using the
numerical dependencies recorded above and netCDF4. Put the isolated
dependency directories and the broadband, custody, solar and resolved
artifact directories on PYTHONPATH. Verify the input hashes. The
expensive capture is offline and its results are retained. To regenerate
the independent evidence in a separate recovered copy, run

```bash
set -e
p=docs/work-packages/20261212-native-inputs-snow-composition-001
a=$p/artifacts/carry
export TMPDIR=/tmp/owp-rme OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
sha256sum -c "$a/inputs.sha256"
for step in solar capture table tails reference
do
    .venv/bin/python "$a/$step.py"
done
for t in 265.025 273.149
do
    .venv/bin/python "$a/reference.py" "$t"
done
bash "$a/gates.sh"
```

### Independent carry reviews

**/root/arrival_qa**

> Carry cut 277d143… static QA: no blocker found. It admits only the Stage::ResolvedClockOne exact witness, validates clock-2/second-hour inputs, retains event/interval replay protection, executes prefix → common-node exhaustion → bare remainder on a candidate, and clears custody only on commit. The June test exercises three-owner mismatches, six lineage/forcing failures, success, and replay rollback. Model predecessor SHA matches resolved/model.json and all tracked live hashes match. I reran verify.py for real June plus both temperature brackets: independent receipt/closure discrepancies remain well under 1e-6 J/m² and 1e-9 kg/m². commands records fmt/clippy/focused 36/36/A0/authority/thermal/stage0 passes; exact-head final gates remain in progress.

**/root/arrival_correct**

> Revision-24 static/science review currently finds no blocker. Depletion coordinate implements S=f+(S0-f)(1-x), dt/dx=(S0-f)/(Q/Lf-v), uses exact S at every RK stage and the one-sided 1 kg/m² endpoint; thin optics scale only the four covered corrections by f/f0. Prefix ledgers, common-node LF debit/credit, unchanged litter enthalpy/soil stores, candidate-only bare remainder, and final atomic commit all close consistently. Custody stage transition and local replay sets preserve clone/rollback histories. Model/predecessor/live hashes match. Evidence green through 36 focused, 1144 A1, linked/routes, and three production/reference cases; full is still running. Only residual test gap I see is no deliberately late post-contact bare-remainder failure, though candidate ordering proves rollback statically.

> No findings.
>
> Final condition is satisfied for `277d1436…`:
>
> - Full profile: 2,805/2,805 passed, 39 skipped.
> - Terminal custody: 65 live hashes, 8 archive members, predecessor/diff, linked libraries/routes, and 25 commands verified.
> - `carry.sha256`: all entries verified.
>
> Final disposition: approved without qualification.

**/root/arrival_qa final**

> Final carry evidence PASS. `carry.sha256` verifies all 67 manifest entries; source is 277d1436…. terminal.log binds 65 current hashes plus 8 members/predecessor/reviewed diff and runner/orchestrator/unit linkage. Exact-head full passes 2805/2805 (39 skipped); A1 1144/1144, Stage0 15/15, authority 10/10, and all three independent readback variants pass. No findings.

I accept revision 24 for the prescribed one-volume lifecycle through
exhaustion. Post-contact failure in the bare solver has static rollback
evidence only for this entry. The next uncovered lifecycle starts
from the already admitted two-volume arrival, with separate thermal
inventories through remapping. Keep surviving ice, reverse transfer
and refreeze guarded until qualified. Daily publication remains a
separate integration hold under INV-NATIVEGROUND-017.

## Two-volume isothermal remap

Implementation intent, critical. Test the 25 kg/m³, 0.125 kg/m²
two-volume arrival using the caloric producer's exact dry melting
endpoint. Apply INV-SNOWENERGY-020/021/026 geometry and resistance
and the revision 23 and 24 clocks on the same runner inputs. Locate
the strict lower-volume transition, preserve each extensive inventory,
then follow the live survivor to suspension, contact and exhaustion.
Qualify first against raw optical response and an independent event
integration. Amend authority before runtime tests and source. Require
the same independent review, conservation, typed failures, linked
consumer and full regression. Cold two-volume gradients, C3 and
publication remain guarded. Runtime remains non-blocking.

### Two-volume physical support and checks

The [revision 25 contract](../../specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md#revision-25-isothermal-two-volume-arrival-through-exhaustion)
selects the exact ice-saturation endpoint of the same dry producer.
This is a prescribed arrival into the existing June forcing experiment.
The two positive volumes start at the melting point with no liquid,
refrozen subset or cold deficit. The top volume is 0.25 m deep over
covered area. Its mass stays fixed as melting draws ice from below.
The lower mass changes. Replenishment carries no sensible heat in
the melting-point reference. Direct conduction across the interface
vanishes because both temperatures are identical. Litter contact
resistance still depends on the lower volume's changing depth.

For passive equal-temperature ice the two internal radiative transfers
cancel. Both sky temperatures and the litter are above melting, and
the air is warm and supplies vapor. Neither volume has a cooling
source. The aggregate phase ledger therefore determines total
melt without assigning an arbitrary fraction of sunlight to each
volume. The retained transport tables use optical depth from covered
ice mass and identical grain properties. Density changes physical
depth and conductivity. No additional spectral data or runtime
radiative solver are required for this case. A cold gradient would
invalidate that reduction.

The [first calculation](artifacts/remap/first.py) uses DOP853
in time with a downward mass crossing and dense event interpolation.
The two-volume rates stop at equality. The subsequent single-volume
rates start from the same inventories with the whole-pack resistance.
The [second calculation](artifacts/remap/second.py) starts from this
solution and integrates in remaining covered mass. Both reuse the
retained angular solutions, raw optical response, independent soil
properties and measured bare prefix. The air, liquid saturation and
prescribed sphere model are shared assumptions. The two clocks use
different forcing rows. Refinement from 10 to 3 s and from 0.05 to
0.01 kg/m² respects 1e-6 s, 1e-6 J/m² and 1e-9 kg/m² per operand.

The [external caller](artifacts/remap/consumer.rs) checks nominal
remap and exhaustion. Negative controls lower vapor pressure by one
binary64 step at the freezing endpoint and increase density by one
step in separate real receipts. Both must reject with original
ground, cover, snow and continuation intact. The [prior regression
caller](artifacts/remap/regression.sh) must reproduce all three
archived 150 kg/m³ trajectories byte for byte. The earlier
[test failure](artifacts/remap/test-red.log) captures the missing
report before implementation.

### Two-volume results

The [linked runner-input experiment](artifacts/remap/readback.jsonl)
advanced the bare column, accepted the sealed point arrival at 1800 s,
remapped the two melting volumes and finished both forcing hours.
The [independent reconstruction](artifacts/remap/verify.log) used
the signed external transfers and actual before and after states.
It checked both individual clocks and their combined balance from
the original column including the incoming snow.

| Quantity | Measured value |
|---|---:|
| Upper ice at arrival and at remap | 0.078120931244 kg/m² |
| Lower ice at arrival | 0.046879068756 kg/m² |
| Time from arrival to remap | 1369.332536272 s |
| Lower ice at equality | 0.012499348999 kg/m² |
| Net heat received by snow through remap | 11509.253507 J/m² |
| Ice at 3600 s | 0.080576788565 kg/m² |
| Updated cover fraction | 0.031873300127 |
| Time from hour boundary to suspension | 872.436235201 s |
| Ice melted at common-node contact | 0.031873300127 kg/m² |
| Liquid retained by litter at 7200 s | 0.125362700152 kg/m² |

Maximum timing difference from the independent integration was
4.10e-12 s. Maximum energy and water closure errors were 2.57e-8
J/m² and 9.72e-17 kg/m². The [caller log](artifacts/remap/readback.log)
records 1,212 accepted and 12 rejected step pairs in the first
snow clock and 1,337 accepted and seven rejected pairs before
common-node contact. The cold and changed-density cases both
returned a typed lineage error with the three owners and pending
request preserved. The [earlier trajectories](artifacts/remap/regression.log)
reproduced byte for byte. No threshold or solver tolerance changed.

### Integration and validation

The implementer added the red test, report, density propagation,
initial eligibility and solver changes. At handoff I consolidated
eligibility and the two runner test paths. In the arrival arithmetic
the independently partitioned lower mass differs by one binary64
step from subtracting the rounded upper mass. The check uses the
producer's exact geometric fractions. I corrected the cover input to
use both masses, checked the complete ledger at remap and enforced
the warm, passive, condensing regime. The [first focused run](artifacts/remap/integration.log)
passed 11 tests and failed strict lint. I separated stage geometry
and documented the exact density test. The [second run](artifacts/remap/integration2.log)
passed tests, lint and external comparisons. I authored the contract,
independent integrations and external caller.

All 24 [recorded commands](artifacts/remap/commands.log) passed.
Admission covered 48 contracts and 46 science surfaces. Unit and
binding checks, fixture and input checks, formatting, strict Clippy,
37 focused tests, documentation, anti-evasion, authority, thermal,
Stage 0, generation recovery and 1,145 affected tests passed.
The [full workspace profile](artifacts/remap/full.log) passed 2,806
selected tests in 222 binaries with 39 skipped. The [real Direct
job](artifacts/remap/linked.log) remains snow-free. The [CLI and
worker](artifacts/remap/routes.log) retain the expected typed daily
publication failure. This separate snow experiment does not activate
a weather source, C3, default output or downstream routing.

The [reviewed patch](artifacts/remap/source.patch) SHA-256 is
`270800fcf026e9fe415348e0f7030174bdf11023e102c07454d20a0a7d0c7e27`.
[Terminal checks](artifacts/remap/terminal.log) bound 65 current
[hashes](artifacts/remap/model.json), seven [archived changes](artifacts/remap/model.tar.gz),
the carry predecessor and the matching production libraries.
[Evidence hashes](artifacts/remap.sha256) are package-relative.
Retain the workspace toolchain pin for follow-on execution. No
commit, branch change or push.

Use the same pinned environment and numerical dependencies as the
carry replay. In a recovered copy verify the inputs and run the two
independent references before the production checks.

```bash
set -e
p=docs/work-packages/20261212-native-inputs-snow-composition-001
d=$p/artifacts/remap
export TMPDIR=/tmp/owp-rme OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
sha256sum -c "$d/inputs.sha256"
.venv/bin/python "$d/first.py"
.venv/bin/python "$d/second.py"
bash "$d/gates.sh"
```

### Independent remap reviews

**/root/arrival_qa**

> Remap cut 270800fc… QA: no blocking source finding. Exact eligibility distinguishes retained 150-density branch from only the sealed 25-density, zero-enthalpy two-volume arrival; remap checks both generated volume masses and performs prefix/carry on candidate state. Tests cover both trajectories, two-volume remap receipt, invalid cold/density arrivals with inventory rollback, collapse lineage failures and replay. carry predecessor hash and every model-tracked live file match. I independently reran remap verify: both hour references, remap mass/energy, and whole lifecycle closure are within 1e-6 J/m² / 1e-9 kg/m². Recorded A0/fmt/clippy/focused 37/37/authority/thermal/stage0 pass; final gates remain in progress.

**/root/arrival_correct**

> Static/read-only review; no Cargo jobs run.
>
> Findings: none.
>
> V25 correctly:
>
> - Binds only the exact 25 kg/m³, zero-enthalpy two-volume arrival; next-down caloric and density perturbations reject atomically.
> - Holds the active mass at `6.25f`, depletes the lower volume to `f`, and applies the two-volume incoming limit at remap.
> - Performs a zero-time, zero-flux conservative remap, then continues with whole-pack geometry and the accumulated ledger.
> - Uses actual density in KTS/contact resistance and total covered mass for optics.
> - Preserves original receipt provenance, custody, replay protection, and the 150 kg/m³ trajectory unchanged.
>
> Rust/reference timing, rate, remap, and closure discrepancies are within contract tolerances; carry regression readbacks are identical. Model/predecessor/live hashes match.
>
> Disposition: approve `source.patch` SHA `270800fc…`, conditional only on the running terminal gates.

The caller perturbed pressure downward and density upward, each by
one binary64 step. The latter direction corrects the review shorthand.

**/root/arrival_qa final**

> Final remap evidence PASS. `remap.sha256` verifies all 50 entries; source remains 270800fc…. terminal.log binds 65 current hashes plus 7 members/predecessor/reviewed diff and confirms linked library provenance. Exact-head full passes 2806/2806 (39 skipped); A1 1145/1145 and Stage0/authority/thermal/readback/regression controls pass. No findings.

**/root/arrival_correct final**

> No findings.
>
> Final condition is satisfied for `270800fc…`:
>
> - Full profile: 2,806/2,806 passed, 39 skipped.
> - Terminal custody: 65 hashes, 7 archive members, predecessor/diff, linked libraries/routes, and 24 commands verified.
> - `remap.sha256`: all entries verified.
> - Cold next-down caloric and density `next_up` perturbations reject with rollback intact.
>
> Final disposition: approved without qualification.

I accept the melting-point two-volume case through the bare return.
A cold two-volume start requires separate energy balances, including
radiative absorption within each volume and the enthalpy of ice that
crosses the active cut. The isothermal reduction cannot supply them.
The earlier limitation on deliberately forcing a late bare-remainder
failure still applies. Runtime remains non-blocking.
