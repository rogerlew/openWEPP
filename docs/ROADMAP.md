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
remapping cases. A complete snowy job remains unproven.

## Delivery order

| Priority | Deliverable | Evidence required to advance |
| --- | --- | --- |
| 1. Published June day | Run the existing June case successfully through both real entry points with native execution selected explicitly. | Read the daily result back from each sink. Match dated lane identity, units, fluxes and storage changes to independent water and enthalpy reconstructions. A failed write leaves no committed day or partial output. |
| 2. Next — continue and restart | Qualify a contiguous forcing window at the same site. Carry the first day's actual soil, litter, thermal and management state into the next day without reinitializing. | Compare uninterrupted execution with a restart at midnight. Require equivalent state, cursors, transfers and outputs under the existing contracts. Fail late on day two, preserve day one and retry without duplicates. |
| 3. Close snow transitions | Use the same runner, state and publication path for an admitted forcing sequence spanning bare ground, accumulation, persistent cover, refreeze, melt and bare return. | Pass the [composition requirements](work-packages/20261212-native-inputs-snow-composition-001/package.md#connected-execution-review-and-acceptance), including independent balances across changing area, remapping, transfer and restart. Force failure after melt during the bare remainder and verify rollback. |
| 4. Qualify the release domain | Integrate supported vegetation, growth, root demand, tissue transfers, soil water and downstream routing. Exercise multiple connected OFEs and both runners. | Show prior stress drives next-day growth. Trace each transfer to exactly one receiver. Verify dry, rainy, frozen, snow-covered and disappearance days, including restart and rejected inputs. The plant-free singleton cannot establish this coverage. |
| 5. Switch the default | Amend activation authority and remove superseded ownership in the same change. | Run ordinary jobs without a native override. Verify native dispatch, output compatibility, restart and conservation across the release matrix. Unsupported inputs fail explicitly. Complete [adoption acceptance](work-packages/20261210-native-ground-default-adoption-001/package.md#execution-sequence-and-acceptance) on the final source. |

### Next implementation decision

The [expanded precision screen](work-packages/20261210-native-ground-default-adoption-001/package.md#extended-screen-and-restart-boundary)
found no adjacent passing dates among 1,843 forecasts. Prioritize a source
with independently integrated hourly radiation at RME. Test two consecutive days
with a qualified first-day analysis and verify both days against the same
source, precision, phase and management requirements. Keep June 30 as a regression case. Never infer
missing hours or replace carried state with another initial analysis.

Amend the one-day restriction only for a verified sequence. Exercise actual
day-two consumption and fail it after the final hourly update. Require
published day one to remain unchanged, no day-two manifest, then one
successful retry. Compare against restart from the same boundary. Keep the
native manifest separate from legacy PASS and LOSS.

The [first midnight](work-packages/20261210-native-ground-default-adoption-001/package.md#first-midnight-and-continuation-evidence)
is recoverable in a fresh process for June 30. Day-two equivalence and
retry have separate Direct fixture coverage. Priority 2 stays open until
the real two-day job produces both dated results. For snow, first connect the forcing
producer to the occupied clock and reproduce the first unsupported transition
in a real job. Cold two-volume remapping requires separate energy balances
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
