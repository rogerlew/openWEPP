# openWEPP Engine Roadmap

Status: reset-era prospective queue. Historical package narratives remain
evidence in the archived main catalog; they are not a live implementation queue.

## Current priority

| Priority | State | Advancement gate |
| --- | --- | --- |
| [Ecohydrology reset and incremental restart](work-packages/20261122-ecohydrology-restart-001/package.md) | `active / R0 baseline-reset qualification` | Review the reset carry-forward, establish exact baseline/toolchain/input identity, and run selected baseline compatibility and consumer checks. Runtime qualification remains separate. |
| [R1 domain and feasibility specification](specifications/ecohydrology-incremental-delivery.md#staged-direction-not-standing-authorization) | `held` | Owner adoption of a concrete package after R0 identifies the physical domain, real trajectory, state ownership, canonical authority, and plausible measured cost envelope. |
| R2--R6 implementation and qualification | `held` | Sequential decision gates in the incremental-delivery specification; no successor is authorized by this row. |

## Retired prospective direction

The former indivisible `OPENWEPP_C3_WOODY_V1` / coupled-C3 implementation plan,
its default-off shadows, and the associated queued land-surface/vegetation
cutover sequence are **retired as prospective work**. They may be inspected
only as archived evidence at
[main `dfd0926b`](https://github.com/rogerlew/openWEPP/blob/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/ROADMAP.md).
They do not authorize code restoration, solver repair, proxy physics, or runtime
activation on the reset baseline.

## Operating rules

- The reset baseline is `06f7d8041f7d957a803a52db87fb5957461f84df`; current
  governance/tooling is a reviewed carry-forward, not later process physics.
- Keep CPU and wall-time claims separate and retain all stated stop-losses and
  numeric ceilings in the active package and incremental-delivery specification.
- Work-package records own current scope and disposition. A historical record
  cannot resume itself; a new package needs owner adoption.
- TESTGATE and its planner remain historical tooling. Select validation
  manually under the current testing strategy.
