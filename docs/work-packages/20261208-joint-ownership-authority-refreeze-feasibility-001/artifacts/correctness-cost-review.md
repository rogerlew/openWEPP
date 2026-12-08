# Independent correctness/cost review — v3 refreeze payload elision

Reviewer: `/root/joint_correctness` (independent of author and scientific adviser).

Scope: the retained diagnostic candidate patch and v3 feasibility evidence only, against base `e683bea450a268e48f74c139f8aaf021dbb438bd`. This does not review or accept the still-unwritten joint canonical authority amendments.

Evidence class: **Static + Ran**. Static inspection covered the candidate patch, all three touched production files, the persistent/terminal state definitions, terminal solver/controller equations, frozen protocols, source manifest, probe/harness, all twelve v3 raw results, timing metadata, and retained v1/v2 evidence. Ran evidence comprised independent read-only Python operand extraction from the raw Debug results, hash checks, temporary-index patch reconstruction, `git apply --check`, execution of both retained v3 binaries, and independent timing recomputation. The existing zero-byte `*.state-reconstruction.json` files and `reconstruct_v3_state.py` are not accepted evidence.

## Findings

No blocking correctness or provenance finding for the bounded v3 negative experiment.

Low — `FROZEN_PROTOCOL.json` binds `reconstructor_sha256` `e0a87c…`, which is the interval-only `reconstruct_v2.py`; the later `reconstruct_v3_state.py` is incomplete and the two state-reconstruction outputs are zero bytes. This does not invalidate v3 because the raw results are retained and the independent reconstruction below supplies the missing persistent-state, bracket, and LTE evidence. The package record should link this artifact and must not present the zero-byte files or supplemental state helper as passing evidence.

Low — the diagnostic candidate mirrors five terminal scalar expressions in `TerminalCarrierFlux` alongside the verbose diagnostic population and retains the stale missing-state symbol `snow.stage3_terminal_surface_diagnostics` when checking the new carrier. The branch is unreachable on the reviewed terminal call after successful carrier evaluation, and the patch is not retained in production. If this approach is reconsidered, construct the common scalar carrier once and derive optional verbose diagnostics from it, and give any reachable failure its accurate typed symbol.

## Independent reconstruction

The calculation parsed fields directly from each retained raw `DirectSnowStage3PersistentDayResult` Debug payload. It did not call the producer reconstruction scripts. All twelve outputs (separate correctness baseline/candidate plus ten timed outputs) yielded identical derived operands and exact baseline/candidate non-clock objects, including the typed pressure guard and trial counts. The independent canonicalized non-clock SHA-256 was `2e4621369f95015f4173bc1988acb0a4f1c2c7e52bc1a3dae3df5f5449f7a738` (a different JSON whitespace convention from the harness hash, not different content).

Persistent inventory, using material enthalpy `H = -cold_content + 333600 * liquid_mass` J/m²:

- Warm event start: one layer, ice `0.6 kg/m²`, layer liquid `0`, detached liquid `0`, cold content `0`, `H = 0`.
- Warm event persistent end: no layers, detached liquid `0`, ice/liquid/cold content all `0`, `H = 0`. The terminal ledger routes `0.5998374133098502 kg/m²` liquid to `unresolved_liquid_kg_m2`; it is not persistent storage. Including that routed material, end-plus-outgoing enthalpy is `200105.76108016603 J/m²`, matching `complete_energy - terminal_unallocated_energy = 200105.761080166 J/m²` with residual `2.9103830456733704e-11 J/m²`. Water residual is `-1.1102230246251565e-16 kg/m²`.
- Cold control start: one layer with ice `0.6 kg/m²`, layer liquid `0.1 kg/m²`, detached liquid `0`, cold content `50000 J/m²`, and `H = -16640 J/m²`.
- Cold control end: one layer with ice `0.4904938813310236 kg/m²`, layer liquid `0`, detached liquid `0`, cold content `12584.718059583865 J/m²`, and `H = -12584.718059583865 J/m²`. Persistent enthalpy change is `4055.281940416135 J/m²`; it matches complete energy `4055.281940415583 J/m²` within `5.51608536625281e-10 J/m²`. Water residual is `-5.956346527113965e-14 kg/m²`.

Interval and day-ledger reconstruction:

- Warm event: one terminal interval. Ice/liquid/cold-content start continuity is exact. Solid, liquid, energy, component-sum, and time residual magnitudes are respectively `1.1102230246251565e-16 kg/m²`, `0`, `3.8198777474462986e-11 J/m²`, `2.9103830456733704e-11 J/m²`, and `0 s`. The interval sums reproduce every corresponding day/evaluation ledger operand exactly.
- Cold control: 24 ordered terminal intervals. Every interval's start ice, liquid, and cold content equals the previous end exactly; the first equals the persistent start and the last equals the persistent end exactly. Maximum independently reconstructed residual magnitudes are `2.731148640577885e-14 kg/m²` solid, `0` liquid, `1.6007106751203537e-10 J/m²` energy, `1.6757439880166203e-10 J/m²` component sum, and `0 s` time. Interval totals are 76,765 accepted and 33 rejected trials, refrozen mass `0.1 kg/m²`, sublimation `0.20950611866905194 kg/m²`, and complete energy `4055.281940415584 J/m²`; they reproduce the day/evaluation ledgers within summation roundoff. In particular, `sum(cold_change) - 333600 * sum(refrozen) = 4055.28194041636 J/m²`, matching the day cold-energy ledger.

Event bracket and LTE witnesses:

- The event bracket is `[4.014667868614197, 4.014668762683868] s`, width `8.940696716308594e-7 s <= 1e-6 s`. Lower solid mass is positive (`1.4942260331829438e-8 kg/m²`) and upper solid mass is zero.
- Recomputing the source-defined maximum of the five coarse/fine scaled errors (ice, liquid, cold content, complete energy, unallocated energy; `1e-8` relative with `1e-9 kg/m²` or `1e-6 J/m²` absolute terms) reproduced every stored `maximum_scaled_error` exactly. Maxima were `1.673896032622734e-8` for the event and `0.8931453058641727` across the control intervals, both admitted (`<= 1`). Non-event bracket widths were zero.

## Provenance, recoverability, and cost claim

- The base commit exists. The current versions of all three production files byte-match that base; production source is restored.
- The retained patch SHA-256 is `787175fd…`, applies cleanly to the base, and a temporary Git-index reconstruction produced all three candidate source SHA-256 values in `source-manifest.json`: `5375985b…`, `f11293bd…`, and `f406726f…`.
- The probe source, Cargo manifest/lock, original runner, corrected v3 harness, source manifest, patch, and both binaries match their frozen hashes. The exact v2 binaries/source manifest are the exact v3 binaries/source manifest. Both retained ELF binaries execute successfully in the current pinned environment.
- File times corroborate the corrected order: v3 harness then frozen protocol, separate correctness outputs, five alternating timing pairs, and only afterward host metadata. V1 remains visibly failed/incomplete; v2 remains visibly lacking the separately ordered correctness pair. V3 does not rewrite either history.
- Independent timing recomputation matches `timing-analysis.json`: control medians `87.972025 ms` baseline versus `87.700027 ms` candidate (delta `-0.271998 ms`); combined child CPU medians `89.822 ms` versus `89.876 ms` (delta `+0.054 ms`). Control ranges overlap. The warm terminal event median decreases by about `0.021588 ms`, but this micro-case does not change the completed-day/process conclusion. With unchanged 76,798 control trials and 230,394 carrier evaluations, “no material cost improvement established” is honest. No isolated RSS or deployability claim is supported or made.

## Residual risk and verdict

The experiment covers its frozen synthetic warm-event, cold-control, and pressure-guard cases; it does not prove general input-domain equivalence, allocation dominance, representative OFE-day cost, or deployability. Exact artifacts are currently local and untracked, so durable commit/publication custody remains required before final package closure.

**Verdict: PASS / no blocker for the bounded v3 payload-elision negative experiment.** The candidate remains diagnostic-only and should stay out of production. Overall package acceptance remains open pending actual canonical authority amendments, their independent scientific reconstruction, applicable validation, QA/evidence review, and durable artifact custody.
