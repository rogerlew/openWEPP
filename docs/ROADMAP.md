# openWEPP Engine Roadmap

## Native ground cutover

**Principal decision, 2026-12-14.** Make the retained V2 native ground
consumer the default for the qualified release domain. An ordinary hillslope
or watershed job must produce usable daily results, resume from committed
state, and conserve water and energy through snow arrival and disappearance.
Legacy Direct remains the default today. Runtime is **non-blocking** for this
cutover. Keep [cost measurements and their limits](work-packages/20261210-native-ground-default-adoption-001/package.md#cost-and-evidence-limits-carried-forward)
visible. No further optimization campaign is planned.

The [June 30 RME job](work-packages/20261212-native-inputs-snow-composition-001/package.md#connected-june-results)
publishes a [native daily result](work-packages/20261210-native-ground-default-adoption-001/package.md#native-daily-result)
after 24 snow-free hours. The standalone CLI and the controller-launched
worker agree. Watershed routing still requires a PASS file and rejects
this case at the inventory check.
The [two-hour snow tests](work-packages/20261212-native-inputs-snow-composition-001/package.md#two-volume-results)
use a separately prescribed deposit. They demonstrate specific melt and
remapping cases. The prescribed cold daylight job now completes. Three prescribed
mixed cold and melting controls now publish V3. The unchanged May candidate
also completes and has bounded scientific/workflow qualification.

## Functional model recovery

**Qualified delivery, 2026-12-19 UTC.** The
[cold snow depletion package](work-packages/20261218-native-snow-bare-return-001/package.md)
completes the unchanged 96-clock snowy job through bare return. Independent
mass/energy reconstruction and fresh-process restart comparisons pass, including
V4 chained checkpoints and atomic failure recovery. Full critical regression
passes 3,105 tests with 42 documented skips and strict workspace lint on exact
source commit `2814d1370`. Source publication and all 14 remote LFS objects are
verified; the package records the final evidence-only follow-up.
Legacy defaults and the ten inherited dependency adoption/release holds remain.

**Vegetated functional checkpoint, 2026-12-19 UTC; implementation HOLD.** The
[vegetated hillslope package](work-packages/20261218-native-vegetated-hillslope-001/package.md)
completes both frozen two-day annual-wheat cases and trusted first-midnight
fresh-process restarts with identical daily outputs. Independent reconstruction
passes growth, two-layer uptake, prior-day stress feedback, Plant heat, all nine
day-three seed values and mass/energy closure. Private material replay and typed
history comparison are accepted; standalone public reconstruction remains open.
Whole two-day
wall/user/system CPU is 0.41/0.33/0.07 seconds limited and 0.66/0.61/0.04 seconds
sufficient; broader deployment qualification remains open. The fresh release CLI
passes 31 admission and 20 restart-custody negatives, and preserves protected dry
and 96-clock snow daily bytes. Terminal full regression passes 3,152 tests with
42 unchanged skips; all 21 selected checks, including A0 and strict lint, pass.

Standalone public material-history reconstruction, exact original demand-stage
and pre-uptake operand custody, ordinary final-publication retry without replay,
and duplicated V2/V3 transaction state machines still block qualification.
The authorized continuation preserves reviewed evidence and exact recoverable
unqualified source; no vegetated runtime implementation is activated. Publication
and source-recovery receipts are maintained in the package.

**Principal decision, 2026-12-19 UTC.** Recovery entered this package at 53.2167
active hours. The initial eight-hour attempt and additional bounded six-hour
window are charged in the package, including review and publication. Qualified
snow delivery and the bounded wheat functional checkpoint remain distinct from
full vegetated qualification.

1. Continue the [vegetated hillslope ExecPlan](work-packages/20261218-native-vegetated-hillslope-001/package.md)
   from its latest verified recovery when a subsequent window is authorized.
   Complete strict public material reconstruction and original demand/uptake
   custody, then safe ordinary final retry and protocol consolidation. Preserve
   scientific acceptance and rerun affected validation before qualification.

2. Close remaining management and residue transfers. Connect multiple OFEs
   with verified water and heat transfers, daily user outputs and restart
   through the CLI and supervised worker. Reforecast from the crop result.
3. Retain refreeze, exact-boundary, wider forcing and cover qualification
   for affected domains. Reopen snow work on a demonstrated required gap.
   Resolve admission and the ten dependency findings before adoption.
4. Produce and route watershed PASS. Require independent release validation
   before switching the proven domain. Retain the [original acceptance criteria](work-packages/20261210-native-ground-default-adoption-001/package.md#implementation-and-exit-tests).

### Original recovery decision

**Principal decision, 2026-12-15.** Deliver a usable native hillslope
model first. This plan supersedes instructions to deliver another
date-specific or hour-specific execution path. The release criteria
[below](#delivery-order) still apply.

**Definition of done.** A user can submit an ordinary supported hillslope
job, run multiple consecutive days across connected overland flow elements
(OFEs), read daily water and energy balances, runoff, soil water,
evapotranspiration and snow storage, and resume from a committed day.
Verify the uninterrupted and restarted results through the real runner.
The job must require no fixture-specific date, hour or diagnostic selector.
Qualify the native path before changing the default.

**Baseline at `c20d5f4af`.** Since delegation on December 13, twelve commits
changed 986 files with 158,398 insertions relative to `b8da27543`.
Six May commits advanced one case to 16 UTC. Their recorded full test
runs alone took about 78 minutes of elapsed test time. The June pair
restarts, but no native snowy day has completed. These counts measure
activity and elapsed time. Actual billing is unavailable.

### Delivery targets

These December 2026 targets record the original forecast for comparison.
Dates never waive acceptance or authorize extra spending.

| Target | Demonstration |
| --- | --- |
| Dec 16 | Drive the continuous native state from supplied forcing and state. Exercise different dates through one path without adding selectors. |
| Dec 17 | Complete accumulation, persistent snow, refreeze, melt, drainage and bare return through that path with conserved water and energy. |
| Dec 18 | Run consecutive days from ordinary supported inputs, publish daily results and demonstrate restart, rollback and retry. |
| Dec 19 | Connect supported vegetation, management, growth, evapotranspiration, root demand and hydraulic transfers within the existing domain. |
| Dec 20 | Demonstrate the functional hillslope model defined above, including multiple connected OFEs and usable daily outputs. |
| Dec 21–23 | Integrate watershed routing and PASS output, complete release regression and independent review, then switch the default only for the qualified domain. |

### Effort and scope controls

- Maintain one [recovery effort ledger](work-packages/20261210-native-ground-default-adoption-001/package.md#recovery-effort-ledger)
  across sessions and packages. Apply the [active-time rules](standards/bounded-agent-execution.md#package-scope-and-checkpoints).
  Count implementation, reasoning, orchestration and review. Record pure waits
  separately, count concurrent wall time once and track delegated effort separately.
- Reassess after **4 active hours without a functional milestone**. Record
  the failing operation, evidence, corrective decision and revised forecast.
  Keep the earlier 60-minute or two-failed-cycle review. A new fixture,
  diagnostic or intermediate clock cannot reset the milestone counter.
- Budget **24 cumulative active engineering hours** for the first functional
  hillslope delivery. At that limit pause further implementation for a
  mandatory cost and feasibility assessment. Report what runs, remaining
  blockers and estimated effort to finish. Do not silently renew the budget.
  This is an effort budget. It supplies no dollar estimate or spending authority.
- No new individual-hour packages, public diagnostic selectors or
  fixture-specific production branches. Keep prior cases as regression controls.
  Group changes by functional outcome and reuse verified evidence. Retain
  necessary proof and failure records without duplicating unchanged output.
- No further optics research unless a required execution demonstrates a
  specific gap. No performance campaign. Runtime remains non-blocking.
  Preserve scientific qualification, independent reviews, conservation,
  typed failures, full correctness requirements, C3 exclusions and existing
  tolerances. No arbitrary clipping or fallback chains.

## Delivery order

| Priority | Deliverable | Evidence required to advance |
| --- | --- | --- |
| 1. Published June day | Run the existing June case successfully through both real entry points with native execution selected explicitly. | Read the daily result back from each sink. Match dated lane identity, units, fluxes and storage changes to independent water and enthalpy reconstructions. A failed write leaves no committed day or partial output. |
| 2. Published dry pair and restart | Qualify a contiguous forcing window at the same site. Carry the first day's actual soil, litter, thermal and management state into the next day without reinitializing. | Compare uninterrupted execution with a restart at midnight. Require equivalent state, cursors, transfers and outputs under the existing contracts. Fail late on day two, preserve day one and retry without duplicates. |
| 3. Continuous runner and snow transitions | Use the same runner, state and publication path for an admitted forcing sequence spanning bare ground, accumulation, persistent cover, refreeze, melt and bare return. | Pass the [composition requirements](work-packages/20261212-native-inputs-snow-composition-001/package.md#connected-execution-review-and-acceptance), including independent balances across changing area, remapping, transfer and restart. Force failure after melt during the bare remainder and verify rollback. |
| 4. Qualify the release domain | Integrate supported vegetation, growth, root demand, tissue transfers, soil water and downstream routing. Exercise multiple connected OFEs and both runners. | Show prior stress drives next-day growth. Trace each transfer to exactly one receiver. Verify dry, rainy, frozen, snow-covered and disappearance days, including restart and rejected inputs. The plant-free singleton cannot establish this coverage. |
| 5. Switch the default | Amend activation authority and remove superseded ownership in the same change. | Run ordinary jobs without a native override. Verify native dispatch, output compatibility, restart and conservation across the release matrix. Unsupported inputs fail explicitly. Complete [adoption acceptance](work-packages/20261210-native-ground-default-adoption-001/package.md#execution-sequence-and-acceptance) on the final source. |

### Next implementation decision

The [June 22–23 RME job](work-packages/20261210-native-ground-default-adoption-001/package.md#june-2223-continuation-and-recovery)
publishes two consecutive dry days. The CLI, supervised worker and
library agree. After an injected failure linking the second manifest,
a fresh library process authenticated the first commit and reproduced
all second-day receipts and output bytes. Keep the June 30 rain control.

The [May 1 run](work-packages/20261212-native-inputs-snow-composition-001/package.md#may-daylight-results)
reaches 16 UTC through Direct, the CLI and the supervised worker.
It retains six deposits, the return to sublimation and cold snow over
dry litter above freezing. Use this case to exercise the continuous
runner at the first melt transition. A conditional trial leaves the
cold range in hour 18. Verify the event, material balances and heat
transfer within the shared path. Keep earlier May and June controls.

Cold two-volume remapping requires separate energy balances
for each volume, including absorbed radiation and enthalpy crossing the cut.
Exercise surviving common-node ice and reverse transfer before accepting
refreeze. Extend optical or numerical methods only when a required trajectory
or contract test demonstrates a gap. Keep reference experiments outside the
production time step.

### How progress is judged

- Report the last successful ordinary job, the first failing operation and
  the next test that would demonstrate its correction. Distinguish modeled
  inputs, imposed test events and observations. Empirical calibration is
  outside this cutover.
- For each critical change, freeze scientific predicates before measurement,
  run applicable A0/A1/A3 and consumer checks, formatting, strict lint and
  full workspace correctness. Require independent correctness and QA review
  with verified fixes. Preserve typed rejection, conservation and atomicity.
  No arbitrary clipping, tolerance relaxation, fallback chains or C3 expansion.
- The [active records](work-packages/active.md) own execution and evidence.
  The [project principal](standards/bounded-agent-execution.md#delegated-project-authority)
  resolves dependencies and opens necessary successor work. This roadmap
  changes sequencing only. Canonical science contracts govern production.

## After cutover

Expand from connected days to representative seasons and years, then measure
the [deployment workloads](specifications/ecohydrology-incremental-delivery.md#staged-direction-not-standing-authorization)
including 1, 10 and 19 OFEs and the 10-OFE century run. Report CPU, wall time,
memory and I/O separately. Use those results to prioritize deployment work.
Broader ecohydrology stays deferred through native adoption.

## Retired prospective direction

The former indivisible `OPENWEPP_C3_WOODY_V1` / coupled-C3 implementation plan,
its default-off shadows, and the associated queued land-surface/vegetation
cutover sequence are **retired as prospective work**. They may be inspected
only as archived evidence at
[main `dfd0926b`](https://github.com/rogerlew/openWEPP/blob/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/ROADMAP.md).
They do not authorize code restoration, solver repair, proxy physics, or runtime
activation on the reset baseline.

The reset baseline is `06f7d8041f7d957a803a52db87fb5957461f84df`.
TESTGATE and its planner remain historical tooling. Select validation
directly under the current testing strategy.
