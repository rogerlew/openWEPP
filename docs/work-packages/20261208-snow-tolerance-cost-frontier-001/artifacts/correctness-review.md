# Independent correctness review — snow tolerance/cost frontier

Reviewer: `/root/regime_correctness`, independent correctness reviewer retained
from the preceding regime-cost package. Scope: numerical-control separation,
reference adequacy, physical error operands, chronological conservation/event
evidence, and cost-frontier arithmetic. Unchanged diagnostic physics reuses the
accepted prior review and will not be re-adjudicated. Evidence class at this
checkpoint: **Static plan review**. No result-bearing sweep has run.

## Prefreeze findings and accepted requirements

### HIGH — scaled admission must not loosen closure or observation thresholds

The copied source initially has shared `MA`, `HA`, and `REL` values in both
adaptive agreement and caloric/carrier closure, while `MA` also defines the
phase-observation threshold. Applying a sweep multiplier to those shared values
would make the experiment incapable of distinguishing integration admission from
conservation/guard weakening.

Accepted requirement: introduce distinct adaptive mass/energy/relative/cover/
history thresholds. Scale only those thresholds. Keep caloric projection and
carrier mass/enthalpy closure criteria, finite/domain guards, exact-zero behavior,
maximum step, rejection policy, and the `1e-9 kg m^-2` observational phase
threshold fixed. Multiplier 1 must reproduce all three prior state/ledger,
checksum, and carrier/accepted/rejected controls exactly.

### HIGH — phase transfer and gross events need physical operands

The inherited `phase_events` value counts carrier suboperations whose phase-mass
change exceeds a threshold. It depends on timestep partition and is not phase
mass, a unique physical event count, or an exhaustion-time record. It cannot by
itself support daily/seasonal phase-error panels.

Accepted requirement: retain source-separated signed accepted-path changes in
snow, litter ice, and liquid by day and season, with explicitly defined terminal
and cumulative phase operands. Separately report gross positive/zero creation and
exhaustion topology and `[t_before,t_after]` brackets where observed. Missing,
extra, or unmatched events are `EVENT_MISMATCH`/`UNRESOLVED`, never numeric zero
error. These observations are diagnostic evidence, not a production gate.

### HIGH — reference convergence is screen-specific, not truth

The `0.1` and `0.01` multiplier references are both numerical trajectories.
Agreement between them cannot be relabeled exact truth, and a single generic
reference verdict would obscure the three different screen magnitudes.

Accepted requirement: compare candidate errors with the `0.01` trajectory.
For every exact tight/medium/coarse threshold and operand, label that screen
resolved only when the corresponding `0.1` versus `0.01` discrepancy is no more
than 10% of that threshold. Resolution may differ by screen. Reference event-
existence mismatch or unmatched brackets leaves event evidence unresolved.

### HIGH — no fabricated scalar “least cost” across regimes

The experiment has three regime-specific CPU medians and no representative
workload weights. Collapsing those costs to select a winner would invent the
production distribution that the preceding package found unestablished.

Accepted requirement: a candidate must first pass the full declared one-day and
90-day screen. Report its three-cost vector. Call a candidate least-cost only
when it Pareto-dominates other passing candidates; otherwise report the Pareto
set and `NO_UNIQUE_LEAST_COST`. No screen implies production adoption.

### MEDIUM — chronology and normalization must be frozen analytically

The original prospective prose did not yet contain exact 90-day forcing or a
water-percentage denominator. Both affect scientific interpretation and must not
be selected after seeing the frontier.

Accepted design: three identical 30-day cycles; days 0–14 of each cycle use
`qex=qcov=+3 W m^-2`, days 15–29 use `qex=qcov=-3 W m^-2`, constant within each
day with four six-hour boundaries. Snowfall is `1e-8 kg m^-2 s^-1` every day at
`Tf-5 K`; initial state is the exact transition fixture and all physical/history/
ledger state is carried without daily reset. This gives zero prescribed surface-
heat integral per 30-day cycle, `0.07776 kg m^-2` seasonal source mass,
`-818.8128 J m^-2` source enthalpy, final total modeled water
`0.87776 kg m^-2`, and a conservative unresolved-snow upper bound
`S<=0.32776 kg m^-2 <1 kg m^-2`. The combined external-enthalpy ledger includes
the source enthalpy and therefore is not zero.

Normalize water error at each comparison time by initial modeled water plus
cumulative snowfall, `0.8 kg m^-2 + input(t)`. Report the denominator with every
percentage; the absolute 0.01/0.1/1-mm panels are large relative to the small
stores and are not empirical accuracy requirements. Report litter ice and
`Wmax` errors even though they have no adopted panel threshold. Actual phase/
zero-event coverage must be derived from results; the sequence may not be retuned
after execution to manufacture coverage.

### MEDIUM — timing scope and frontier selection must remain like-for-like

Accuracy instrumentation and timed instrumentation must be identical across all
candidates within their respective lanes. If the accuracy and timing lanes have
different observation scope, preserve and label both; do not transfer overhead
between them. Sixteen-day launch-amortized timing samples are directly comparable
within this sweep, but not byte-for-byte equivalent to the preceding 32-day cost
protocol. Candidate errors and costs may be nonmonotonic with multiplier; select
from measured results, not assumed ordering.

## Checkpoint verdict

**HOLD pending implementation/source/protocol review.** The experimental question
and balanced chronology are legitimate diagnostic work, and explicit loosening of
adaptive precision is not itself a defect. Freeze requires concrete source and
machine-readable protocol satisfying the accepted separations and operands above,
plus focused controls, before any result-bearing reference or candidate run.

## Same-reviewer prefreeze verification

Evidence class: **Static + Ran**. Reviewed frozen source SHA-256
`d3009cc36deddc97d21f2e9abe9be15f8ecc50750b4daae45d8ff065f19b35c4`,
the exact 98-cell protocol, runner, analysis, pinned observed/default binaries,
prior controls, build identity, and 15-file custody. No result-bearing sweep had
started.

All prefreeze findings are resolved:

- `Tol` is used only by full-versus-two-half admission. Caloric projection and
  carrier closure continue through fixed `MA=1e-9 kg m^-2`,
  `HA=1e-6 J m^-2`, and `REL=1e-8`; finite/domain guards, exact-zero handling,
  60-second maximum step, `1e-9` minimum step, 64-rejection response, and the
  `MA` phase-observation threshold are unchanged.
- Multiplier 1 exactly reproduces snow-free, persistent-snow, and transition
  physical state, every material/heat ledger, checksum, and original adaptive
  counts from the prior package. Independent parsing of the final controls found
  no differing required field. Transition remains
  `(391650,65512,65038)` with checksum `6521398806942098498`.
- Phase mass is source-separated per accepted fine substep:
  `dS_phase=dS-source`, `dI_phase=dI`, `dL_phase=dL`. The runner rejects a daily
  sum outside fixed `1e-9 + 1e-8*sum(abs(operands))`. Gross melt/refreeze sums
  positive liquid changes separately across source projection and heat
  projection, so opposing suboperations cannot cancel.
- Only accepted two-half observations commit to daily phase/gross/event records;
  rejected candidates remain attempted work. Daily records retain S/I/L,
  common/soil temperature, cover/history, source/external/snow-surface/soil heat,
  original counts, checksum, phase increments, and gross transfer.
- Gross snow creation/exhaustion retains ordered accepted-step brackets. The
  64-record cap is now explicit: each day reports total creation/exhaustion,
  retained records, omitted records, and truncation. The runner checks those
  identities; analysis returns `EVENT_TRUNCATED` with unresolved event time
  instead of falsely claiming topology agreement.
- Minimum-step failure and 64-consecutive-rejection failure now have distinct
  typed messages without changing either numerical response. The balanced
  chronology multiplier-1 functional check reaches no completed day and reports
  `MinStep` at day 0, `t=68689.319945736788 s`,
  `dt=8.73e-10 s`. This is an inherited exact-zero/topology limitation, not an
  instrumentation defect. It is preserved as a typed cell failure; seasonal
  panels become unavailable/unresolved when their required references fail.
- Protocol v2 freezes all six one-day references, 81 observation-enabled timing
  cells, and 11 chronological cells in exact order. Source, source controls,
  binaries, protocol, runner, analysis, toolchain, and comparator evidence are
  hash-bound. The runner verifies custody before and after every process, refuses
  an existing result directory, records CPU/internal/process wall separately,
  retains typed failures, and derives no cost from partial days.
- Analysis compares candidates with multiplier `0.01`, checks multiplier
  `0.1` convergence against 10% of each screen independently, reports per-field
  absolute and percent water errors using `0.8 + cumulative source`, keeps event
  evidence separate, and selects only a three-regime CPU Pareto frontier without
  workload weights. It verifies custody at start and end.
- Optimized-Python guard poisons accepted the three valid controls plus the
  retained zero-day typed failure and rejected 12 missing-day, wrong-duration,
  wrong-scale, and event-count corruptions. Analysis poisons cover dimensions,
  per-field percentages, absent/truncated events, missing/unconverged references,
  numeric failure, and Pareto tradeoff.

Ran independently on the frozen source: warnings-denied observation-enabled
test build passed 15/15. Inspected successful frozen rustfmt and warnings-denied
Clippy/default-test evidence. The observed primary binary is consistently used
for every study cell; its diagnostic overhead is included and is not comparable
as a bit-identical cost protocol to the prior observations-off 32-day campaign.

### Prefreeze verdict

**APPROVED FOR THE FROZEN 98-CELL RESULT-BEARING STUDY.** The experiment varies
only adaptive admission precision, preserves conservation/guards and prior scale-1
physics, and fails closed on unavailable chronology, incomplete cells, reference
inadequacy, and event truncation. Approval is diagnostic-only: the declared
screens are candidate sensitivity panels, not production accuracy requirements or
authority to adopt a tolerance.

## Terminal result review

Evidence class: **Ran + independent reconstruction**. Findings are listed first.

### Findings

No blocking correctness finding remains in the frozen result set or its reported
interpretation. The retained failures, unavailable seasonal reference, and event
truncation are represented fail-closed rather than converted into accuracy passes.

Independent evidence is in `independent_reconstruction.py` and its generated
`independent_reconstruction.json`. The checker does not import the study runner or
analyzer. It re-parses every raw stdout/stderr stream, verifies frozen custody and
the exact protocol/result identity, reconstructs endpoint physics, and recomputes
errors, all three cost measures, screens, and CPU Pareto membership.

### Result and physical-ledger reconstruction

- Exact study accounting is 98 cells, 91 complete cells, seven typed `MinStep`
  failures, and 1,692 completed days. Both chronological references and candidate
  multipliers 1, 10, 100, and 1,000 fail on day 0. Multiplier 10,000 completes 30
  carried days and then fails on day 30. Multipliers 100,000 through 100,000,000
  complete all 90 days. No partial cell contributes a timing cost or a seasonal
  accuracy comparison.
- All 1,692 emitted endpoints were reconstructed, including the 30 retained days
  before the multiplier-10,000 failure. Maximum absolute residuals were
  `1.079e-11 kg m^-2` for total mass, `1.512e-14 kg m^-2` for prescribed source-
  mass increments, `7.648e-11 J m^-2` for source-enthalpy increments,
  `9.267e-6 J m^-2` for joint-plus-soil energy against cumulative external heat,
  and `1.700e-6 J m^-2` for the soil-transfer ledger. These are reconstruction
  residuals from printed endpoints under the unchanged fixed closure checks, not
  loosened candidate tolerances.
- Signed source-separated phase increments reconstruct from consecutive physical
  states to `2.770e-12 kg m^-2` maximum absolute residual, including daily phase-
  sum closure. Gross melt minus gross refreeze reconstructs liquid change to
  `1.777e-15 kg m^-2`. Observed snow spans 0 to
  `0.25064800000276943 kg m^-2`, within the frozen unresolved-snow domain.
- Daily total/retained/omitted event identities hold. There are 26 truncated daily
  records and 1,677 retained brackets across the study. This prevents complete
  topology/time comparison for affected trajectories; the analyzer correctly
  keeps event evidence separate and unresolved. It does not affect the independently
  reconstructed numeric conservation operands.

### Error, timing, and frontier reconstruction

- The three one-day `0.1` versus `0.01` reference comparisons are available and
  resolve the declared panels. The chronological comparison is unavailable because
  both references fail before completing day 0. Independent per-field absolute
  differences, water percentages using `0.8 + reference cumulative source`, and
  cumulative phase differences match `analysis.json`.
- Every candidate passes the tightest one-day numeric screen in all three regimes;
  medium and coarse consequently pass too. Every full-90-day screen is
  `UNRESOLVED`, including for candidates that finish, because no complete seasonal
  reference exists. This is one-day sensitivity evidence only and supplies no
  seasonal accuracy or production-adoption claim.
- For all 81 timing cells, CPU is independently recomputed as
  `(user+system)/16`, and internal/process wall time from their respective elapsed
  counters divided by 16. All 27 CPU, internal-wall, and process-wall medians
  exactly match the reported values (within floating serialization). Replicate
  physical outputs are exact within each regime/multiplier triplet.
- Independent three-coordinate CPU dominance gives the same observed one-day
  Pareto set for all panels: `{10000, 100000, 1000000, 10000000, 100000000}`.
  The full-90-day set is empty. No scalar workload weighting or unique optimum is
  inferred, and shared-host three-sample variation remains observational.

### Residual risk and missing tests

The synthetic chronology does not provide a converged seasonal reference: its
tighter trajectories encounter the inherited exact-zero/topology minimum-step
failure. Consequently seasonal accuracy, seasonal event timing/topology, and a
production tolerance remain unestablished. Twenty-six truncated event days also
preclude complete event-bracket claims. The fixed one-day panels are exploratory,
not empirical field-accuracy requirements, and the timing samples do not establish
deployment workload weights or statistically stable dominance. No additional run
was needed to verify the frozen package's deliberately bounded claims.

### Terminal verdict

**APPROVED WITH NO CORRECTNESS BLOCKER FOR DIAGNOSTIC PACKAGE CLOSURE.** The frozen
study and package narrative correctly support a resolved one-day accuracy/cost
frontier and an unresolved 90-day frontier. They do not support loosening the
production tolerance, a seasonal accuracy claim, or a unique least-cost setting.
