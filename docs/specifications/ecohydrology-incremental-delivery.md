# Ecohydrology incremental delivery

Status: prospective planning governance for the `ecohydrology-reset` baseline.

This specification orders delivery work; it does not amend any `SC-*` equation,
constitutive law, tolerance, or production interface. The reset source baseline
is `06f7d8041f7d957a803a52db87fb5957461f84df`. Later implementation and
science/evidence on archived main
[`dfd0926b`](https://github.com/rogerlew/openWEPP/blob/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/work-packages/README.md)
remain historical evidence, not reset implementation authority. A later package
must select its applicable canonical contracts before changing runtime behavior;
this document does not silently restore, reject, or authorize later laws or
proxy physics.

## Current delivery boundary

The sole current scope is R0: qualify the reconstructed baseline and the reset
carry-forward. It must establish the exact source/toolchain/input identities,
baseline consumer behavior, existing closure evidence, and measured CPU, wall,
and RSS costs. It may report a failure or missing authority; it must not add
ecohydrology physics, invent inputs, widen a regime, or make deployment claims.

The archived November 22 one-day diagnostic is retained byte-for-byte at
[`20261122-diagnostic`](../work-packages/20261122-ecohydrology-restart-001/artifacts/20261122-diagnostic/package.md).
It is not replayed on the reset and is not a substitute for baseline
qualification or a real trajectory.

## Staged direction, not standing authorization

| Stage | Decision deliverable | Promotion requirement / stop |
| --- | --- | --- |
| R0 | Reset-baseline qualification | Exact baseline and carry-forward identities, actual consumer evidence, and CPU/wall/RSS reported separately. R0 remains pending until actual consumer cost is measured. Stop on baseline/toolchain/input failure; localize before adding ecology. |
| R1 | Domain and feasibility specification | A declared physical regime, real input trajectory, explicit state/receiving-owner boundary, selected contract obligations, and measured primitive/support cost envelope. Stop if authority/input is absent or the lower bound exceeds the remaining budget. |
| R2 | First physically closed slice | A contract-backed, bounded regime that completes a day, repeats/restarts, and conservatively reaches its real consumer. Unsupported inputs fail typed before state mutation. |
| R3 | Representative snow-free operation | Admitted vegetation classes and 1/10/19-OFE behavior followed by season/year evidence. Unsupported regimes remain rejected. |
| R4 | Strictly frozen covered regime | A separately authority-classified, integrated frozen day with chronology, rollback, restart, closure and receiving-owner evidence. |
| R5 | Mixed phase and transitions | The inseparable mixed/terminal/thaw-refreeze regimes and actual receiving handoff. No historical fallback chain. |
| R6 | Deployment qualification | Exact integrated source, representative year, 10-OFE century, scaling/memory and explicit scheduling/I/O projection. |

Each row requires a separately authorized package with concrete authority,
acceptance, owner bounds, and independent review selected under the package
guide. R0 success does not authorize R1; R1 does not authorize implementation.
At the two-unsuccessful-cycle or 60-active-minute reassessment boundary, retain
the measured gap and stop unless a supported in-scope correction remains. An
internal reassessment never renews an owner allowance.

## Non-negotiable delivery constraints

- Preserve one canonical numerical solver per physical regime. Nonconvergence
  follows its contract-authorized adaptive response or typed failure; do not
  reintroduce historical fallback dispatch.
- Add capability only as a physically closed state/ownership boundary. Do not
  split mandatory coupling with fabricated fluxes, default values, or proxy
  physics.
- Every implementation increment retains applicable contract invariants,
  conservation/receiving-owner reconstruction, rollback/restart semantics, and
  real-consumer evidence. Correctness and cost are joint acceptance criteria.
- Baseline provenance describes the baseline only. Archived-main contracts,
  packages and local dirty evidence may inform investigation, but only a
  selected current authority can govern a future production change.

## Cost contract

All figures are ceilings, not measured reset performance. Report process/model
CPU and wall separately from startup, harness and I/O; also report physical
evaluations, completed OFE-days, accepted/rejected supports, RSS, hardware and
uncertainty. Never divide a failed or partial run by a guessed day count.

| Scope | CPU ceiling | Wall ceiling / note |
| --- | ---: | --- |
| Representative 10+-OFE long-run average per completed OFE-day | 500 us | 550 us wall; not a ceiling for every exceptional cold day |
| 10-OFE day | 5 ms | 5.5 ms wall |
| Native ET regime | 250 us | included in completed-day accounting |
| Strictly frozen regime | 750 us | CPU ceiling |
| Mixed regime | 1.5 ms | CPU ceiling |
| Transition regime | 2.5 ms | CPU ceiling |
| Native 1-OFE, 365-day season | 0.182625 s | CPU ceiling |
| Legacy 2-OFE, 365-day season | 0.36525 s | CPU ceiling; no native-performance claim |
| 10-OFE, 365-day year | 1.825 s | CPU ceiling |
| 10-OFE century | 182.625 s | 210 s wall |
| Scaling and memory | `T10 / T1 <= 12`, `T19 / T10 <= 2.2` | RSS <= 128 MiB + 16 MiB per OFE; temporary live allocation returns after each day; no quadratic growth |

The 365-day season and 365.25-days/year century conventions remain distinct.
The per-day and whole-run ceilings are independently accepted; satisfying one
does not establish the other. The exact archived
[performance budget](../work-packages/20261122-ecohydrology-restart-001/artifacts/restart-preservation/performance-budget.md)
also governs evaluation-count and exclusive-envelope attribution; its
[provenance wrapper](../work-packages/20261122-ecohydrology-restart-001/artifacts/restart-preservation/README.md)
maps historical relative paths to the exact archived commit. Report those
counts and reconcile the full envelope rather than silently waiving them. If a
measured lower bound cannot fit the remaining budget, redesign the bounded
capability before authoring another solver.
