# Independent correctness review — zero-snow reference/timestep feasibility

Reviewer: `/root/regime_correctness`. Scope: frozen failure-trace causality,
mathematical equivalence and error consequences of the adviser-owned bounded
correction, reference adequacy, result protocol, and eventual conservation/cost
arithmetic. This reviewer does not own the numerical design. Evidence class at
this checkpoint: **Static + independent trace reconstruction**. No result-bearing
132-cell sweep has run.

## Findings

### HIGH — same-equation correction requires actual-target closure evidence

The advised reduced-enthalpy projection is mathematically equivalent to the old
caloric map in exact arithmetic: with `H=B+Lf*Lold`, reduced
`z=Htarget-Lf*Lold` gives the phase increment `d=z/Lf`, with boundaries
`z=-Lf*Lold` and `z=Lf*(S+I)`. The snowfall expression correctly uses sensible
enthalpy before crediting new snow plus native-ice source enthalpy, while the
projection label state contains the credited mass.

Implementation acceptance still requires closure against the independently
formed actual target `old_actual_H + credited_heat`, not merely a target rebuilt
from `z`. Preserve fixed mass/enthalpy closure, domain checks, exact phase order,
and exact-zero behavior. Test both sides and exact values of the frozen/mixed and
mixed/liquid boundaries, tiny positive/negative heat, unequal-caloric snowfall,
and a well-conditioned grid against the old real-arithmetic map. A roundoff-driven
negative store may fail typed validation; it may not be hidden by an epsilon floor
or state clamp. This finding remains open until the concrete source and focused
evidence are reviewed.

### HIGH — changed history admission must remain a bounded consequence norm

Raw `Wmax` is a persistent geometry coordinate, but comparing its full magnitude
at the current mass tolerance over-weights history close to snow exhaustion. The
advised comparison uses `r*=min(Sa/Wa,Sb/Wb)` and compares `Wa*r*` with `Wb*r*`.
For the shared reachable depletion interval its maximum remaining-mass displacement
is exactly `|Wa-Wb|r*`; each operand is bounded by its candidate's current snow.
Current phase mass and cover remain separately mandatory, and new accumulation
recalibrates history from current snow and cover. This is a defensible bounded
physical-consequence norm, not omission of history.

Acceptance requires the exact formula, positive/finite history guards, explicit
zero-pair behavior when either snow store is exactly zero, retained current-cover
admission, and raw `Wmax` reporting. Focused evidence must include materially
different future depletion curves at near-saturated cover and the one-positive/
one-zero boundary. The package must label this as changed admission semantics;
post-correction trajectories are not unchanged old references.

### MEDIUM — draft runner does not yet validate typed failure taxonomy

`artifacts/run_study.py` currently accepts any return code 1 containing the word
`error` as a retained typed cell failure. Before freeze it must parse the terminal
`error day_index=... typed_error=...`, require the failing day to equal the number
of completed daily rows, and distinguish the allowed numerical error taxonomy
from CLI/infrastructure or malformed-output failures. Otherwise a wrong command,
domain regression, or serialization failure could be silently counted as an
expected scientific cell failure.

### MEDIUM — reference triangle supports declared panel stability, not truth

The prospective reference triangle `R0=(0.1,60s)`, `R1=(0.01,60s)`, and
`R2=(0.01,30s)` independently perturbs admission and maximum support. Requiring
both `R0-R1` and `R1-R2` below 10% of each panel is a valid predeclared exploratory
stability screen. It is not a proof that R2 is asymptotically converged or that
its outputs are physical truth; the two legs can also accumulate in the R0-R2
difference. Analysis and narrative must retain the exact two leg results and use
screen-specific `UNRESOLVED` when either leg is missing or exceeds its budget.
No additional reference is required for this bounded study, but no production
or universal convergence claim may be derived from the triangle.

### MEDIUM — protocol remains deliberately unfreezable pending correction identity

The draft protocol has the correct prospective count: 12 reference cells,
108 timing cells, and 12 carried-chronology cells, totaling 132. Its three
candidate multipliers, four exact caps, three regimes, three timing repeats, and
reference triangle are recorded. However, status and `history_admission` still
say pending, and no final corrected source/binary/custody exists. Those fields,
the correction semantics, exact changed controls, and source/binary hashes must be
frozen before any result-bearing process. This is expected checkpoint state, not
authorization to run the matrix now.

## Independent trace causality

`independent_trace_reconstruction.py` re-parses all 12 raw terminal trials and
recomputes 12 of 13 normalized operands directly from printed full/two-half
states; `snow_surface_h` cannot be reconstructed because the trace prints only
its already-computed ratio. All reconstructed values and rejection classifications
match `trace/summary.json` exactly. Accepted/rejected time support is coherent:
the final sequence is reject/accept repeated four times, followed by four rejects.

The last attempted step is `1.7462298274040222e-9 s`; halving produces
`8.731149137020111e-10 s`, below the unchanged `1e-9 s` minimum. At
`S=1.1330035231308507e-11 kg m^-2`, full and two-half snow differ by
`5.551115123125783e-17 kg m^-2`. The resulting cover difference is
`1.0287906868777655e-10` against a `1.0041961216745779e-10` admission budget,
giving normalized error `1.0244917946527958`; it is the only final rejected
operand. Final raw-history error is only `0.03239845059330449`, while earlier
raw-history rejection ratios are 2.020–2.083. Thus the frozen causal claim is
correct: history-only replacement cannot repair the terminal failure, and
cover amplification of caloric cancellation must be addressed separately.

## Residual risk and missing tests

No corrected source has yet been reviewed, no post-correction chronology has been
claimed complete, and no reference or cost cell has run. Stable algebra can alter
floating trajectories and controller counts even when real-arithmetic physics is
unchanged; before/after controls must report those changes rather than claim bitwise
parity. The single 30-second cap refinement and single admission refinement bound
only this exploratory panel test. Event truncation/mismatch remains independent
unresolved evidence and cannot be converted into numeric event-time accuracy.

## Checkpoint verdict

**HOLD FOR CONCRETE CORRECTION AND PREFREEZE VERIFICATION.** The frozen trace
causality and adviser-owned mathematical direction are sound within the stated
bounds. The draft 132-cell study must not start until the two high-severity
implementation obligations and typed-failure guard are verified on the final
source/protocol/custody.

## Same-reviewer prefreeze verification

Evidence class: **Static + Ran + independent endpoint reconstruction**. Reviewed
final source SHA-256
`5392bc1b27508ca189255424c9b47c1e95543fda4ace38d8b7c144fdc812e7a3`,
the parent-final exact-flag binaries and gate logs, frozen protocol, runner,
analyzer, build identity, and refreshed 19-file custody. No result-bearing
132-cell study had run.

### Finding disposition

- **Actual-target closure resolved.** `project_reduced` receives `z` and a
  separately formed `target_h`. Snowfall passes sensible enthalpy before mass
  credit plus native-ice source heat as `z`, while closure targets old actual
  enthalpy plus source heat. The carrier passes current sensible enthalpy plus
  exposed heat minus conducted heat, while closure targets current actual
  enthalpy plus the same transfer. Fixed caloric closure and the encompassing
  joint-plus-soil carrier closure remain unchanged.
- **Boundary precedence resolved.** Exact `z <= -Lf*L` uses the all-frozen
  representation and exact `z >= Lf*(S+I)` uses all-liquid; the mixed branch is
  strictly between them. This prevents division rounding at the upper equality
  from producing a negative residual ice store, without an epsilon or clamp.
  The concrete `(S,I,L)=(0.1,0.2,0.3)` regression asserts exact upper/lower
  states, and `+/-Lf*1e-12` tests assert the signed phase outcomes. The broader
  boundary array now includes the exact upper tie.
- **History consequence norm resolved.** `shared_history_mass` implements the
  advised positive-snow `r*` formula exactly and returns the declared zero pair
  when either snow store is exactly zero. Phase mass, current cover, all
  enthalpy/ledger operands, fixed domain guards, and raw endpoint `Wmax` reporting
  remain. A materially different future-depletion fixture is rejected by the
  consequence operand.
- **Typed failure validation resolved.** The runner accepts only the exact
  `MinStep` or 64-rejection terminal forms, binds failure day to completed rows,
  checks finite within-day support, and verifies a `MinStep` value is below the
  frozen minimum. Optimized-Python poisons accept the real completed chronology
  and retained numerical failure, and reject wrong day, domain/CLI substitution,
  nonfinite support, wrong cap, carry/reset corruption, missing day, and false
  completion.
- **Reference qualification and custody resolved.** Protocol status is
  `FROZEN_FOR_REVIEW`; the exact matrix contains 12 reference, 108 timing, and 12
  chronology cells. Both predeclared reference-triangle legs must independently
  resolve each numeric panel. Narrative remains limited to exploratory panel
  stability, not truth or production convergence. All 19 custody hashes,
  including final source, observed/default binaries, protocol, runner, analyzer,
  build identity, and immutable old trace evidence, verify independently.

The source diff from the frozen failing diagnostic is bounded to same-equation
reduced caloric arithmetic, the changed history admission operand, configurable
maximum-step plumbing/output, and focused tests. There is no new physical process,
fallback solver, tolerance floor, conservation relaxation, or state canonicalization.

Parent-final evidence passes warnings-denied observed/default builds, rustfmt,
Clippy, 18 observed tests, and 17 default tests. The corrected multiplier-1,
60-second-cap chronology completes all 90 carried days with empty stderr; this is
a focused correction check, not accuracy or cost measurement.

`independent_corrected_chronology_reconstruction.py` re-parses that final parent
smoke. Across all 90 endpoints, maximum absolute residuals are
`7.253e-12 kg m^-2` total mass, `1.351e-13 kg m^-2` daily source mass,
`2.103e-9 J m^-2` daily source heat, `5.821e-7 J m^-2` daily prescribed heat,
`1.704e-5 J m^-2` joint-plus-soil energy, `2.686e-6 J m^-2` soil ledger,
`8.346e-13 kg m^-2` source-separated phase, and
`2.665e-15 kg m^-2` gross-liquid reconstruction. Terminal source mass and heat
are `0.07775999999972436 kg m^-2` and `-818.8127999991004 J m^-2`.

The smoke observes 139,835 creation and 139,835 exhaustion boundaries. Only 387
brackets are retained and 279,283 omitted across six truncated days. Those event
topology/time comparisons must remain unresolved; successful physical completion
does not repair event observability or prove reference convergence.

### Residual risk before results

Stable algebra and the justified history norm deliberately change floating
trajectories and controller work, so the old scale-1 checksum/counts are provenance,
not post-correction equality requirements. The corrected chronology success does
not predict whether all tight reference cells will complete or resolve, and the
single refinement per reference axis remains bounded exploratory evidence. The
fixed panels still lack empirical field-accuracy authority. Result review must
independently reconstruct every completed/partial endpoint and recompute CPU,
internal/process wall, reference legs, screens, and the unweighted cost frontier.

### Prefreeze verdict

**APPROVED FOR THE EXACT FROZEN 132-CELL RESULT-BEARING STUDY.** All blocking
source, boundary, history, failure-taxonomy, protocol, and custody findings are
resolved. Approval remains diagnostic-only and does not authorize production
tolerance/cap adoption, seasonal accuracy claims, or numeric event-time acceptance.

## Parser-only continuation checkpoint

Evidence class: **Static + Ran guards; no scientific rerun**. The first campaign
invocation executed cells 0–3 and stopped while parsing cell 3. The corrected
binary emits one fixed metadata line before every typed numerical failure:
`trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax`.
The original validator expected only the following typed-error line. This was an
infrastructure parser omission; the source, binary, protocol, reference, and
cell-3 numerical result did not change.

Cell 3 is the multiplier-0.1, 60-second-cap chronological reference. Its immutable
raw record has zero completed days and a valid `MinStep` at
`t=68688.923114329227 s`, `dt=8.73e-10 s`. It is a scientific reference failure,
not an infrastructure retry candidate. Because the R0 chronological leg is
missing, every full-90-day numeric reference screen is already `UNRESOLVED`
regardless of later cell completion; remaining cells may still supply one-day,
cost, controller, and feasibility evidence.

The repaired runner requires exactly the fixed metadata line immediately followed
by exactly a `MinStep` or 64-rejection line. It retains all existing failure-day,
support, cap, state, event, and taxonomy guards. Ten optimized-Python poisons use
the real retained failure and reject missing/wrong metadata, wrong failure day,
domain/CLI substitution, nonfinite support, wrong cap, carry corruption, missing
day, and false completion.

The one-time continuation is hash-bound by a 35-file custody. It archives the old
runner/custody/log and all 12 cell-000–003 files, binds the 12-file resume manifest,
and proves every old/new non-runner custody input identical. The runner requires
the live prefix to equal the archive byte-for-byte, revalidates cells 0–3 without
launching a process, derives the completed cell-3 JSON only from its archived raw
streams and original clocks, refuses overwrites, and begins subprocess execution
at cell 4. Independent verification found all 35 custody hashes valid and no
non-runner difference between epochs.

**APPROVED FOR THE SINGLE PARSER-ONLY CONTINUATION AT CELL 4.** Cells 0–3 must not
be rerun, no further numerical repair or reference change is authorized, and the
final result must retain both custody epochs and classify full-season accuracy as
unresolved.

## Interrupted-process finish checkpoint

Evidence class: **Static + read-only prefix validation; no reviewer simulation**.
The approved continuation was executed and then externally interrupted after
cell 122. No study process remained. A 369-entry identity manifest freezes the
JSON/stdout/stderr triplet for every cell 0–122.

The bounded `finish_interrupted_study.py` verifies the 37-file custody, requires
the exact 369-file prefix set and every manifest hash, then re-runs the frozen
schema/physics parser over all retained rows and requires byte-derived equality.
It launches no process for that prefix, refuses target overwrites, and reuses the
unchanged frozen execution/enrichment loop only for cells 123–131. Both the
finisher and prefix manifest are custody-bound; all 37 custody hashes and all 369
prefix hashes verify independently.

Independent read-only revalidation finds 123 retained cells: 120 complete, three
typed failures, and 2,007 completed days. Every derived row matches its retained
JSON. All timing cells ended at index 119; the nine unexecuted cells 123–131 are
chronology-only. Thus the second scheduling epoch cannot alter the already
recorded timing sample cohort.

**APPROVED FOR THE ONE-SHOT FINISH OF CELLS 123–131.** Cells 0–122 must remain
byte-identical to the manifest, no scientific inputs or reference definitions may
change, and final review must retain both interruption provenance records.

## Terminal correctness review

Evidence class: **Static + Ran retained-evidence reconstruction; no simulation
rerun**. Reviewed the final 37-file custody, 369-file interrupted-prefix identity,
all 132 raw cell triplets, results index, analysis, and measured package narrative.
The independent checker does not import either the study runner or analyzer.

### Findings

No blocking numerical, science-contract, taxonomy, serialization, comparison, or
cost-accounting finding remains. The sole low-severity editorial observation—the
package current-state sentence still described this review as pending—was updated
to `COMPLETE` before disposition and is resolved.

### Independent result and physical reconstruction

`independent_final_reconstruction.py` verifies every final custody hash and every
retained prefix hash, independently parses stdout/stderr and the per-cell headers,
and reconstructs 132 cells: 129 complete, three typed numerical failures, and
2,817 completed daily rows. The only failures are the predeclared chronological
references 003/007/011, each on day 0 with the exact `MinStep` taxonomy and
`dt=8.73e-10 s`. All one-day references, all 108 timing cells, and all 12
candidate chronologies complete. Both interruption epochs and their retained
byte identities remain represented in the final index.

Across every successful daily row, independently reconstructed maximum absolute
residuals are:

- total mass: `1.0461e-11 kg m^-2`;
- daily source mass: `1.5124e-14 kg m^-2`;
- daily source heat: `7.6478e-11 J m^-2`;
- prescribed chronological heat: `2.0917e-7 J m^-2`;
- joint-plus-soil system energy: `9.3965e-6 J m^-2`;
- soil ledger: `3.5343e-6 J m^-2`;
- source-separated phase: `5.7376e-12 kg m^-2`; and
- gross-liquid reconstruction: `1.2213e-15 kg m^-2`.

These agree with the fixed closure checks and show no mass, enthalpy, source,
soil, or phase-accounting regression from the stable projection/history change.
Raw event metadata total 48,691 creation and 48,691 exhaustion boundaries, with
4,562 retained records, 92,820 omitted records, and 70 truncated days. Completion
therefore does not qualify event timing or topology; the analysis correctly keeps
that evidence observational and unresolved.

### Reference, screen, and refusal arithmetic

Both one-day reference legs are available for snow-free, persistent-snow, and
transition fixtures. The independent recomputation matches every per-field
difference, time-dependent water denominator/percentage, reference-resolution
predicate, and tight/medium/coarse candidate screen. In particular,
`m1000000-c900` transition differs from R2 by `9.1163e-7 mm` storage,
`0.00170359 K` temperature, `0.000390864` cover, `9.1163e-7 mm` cumulative
phase transfer, and `0.0001138615%` maximum water-normalized error, as reported.

All three chronological references fail before a retained day, so both seasonal
reference legs are unavailable. Every full-90-day screen is consequently
`UNRESOLVED`, except that the known tight one-day failure for
`m1000000-c3600` remains `FAIL` rather than being hidden by the seasonal
unavailability. No full-90-day candidate is accepted. This refusal precedence,
and the narrative distinction between exploratory numerical sensitivity and
physical/legacy truth, are correct.

### Cost and frontier arithmetic

Independent reconstruction from raw process clocks, child CPU values, internal
elapsed values, completed support, and all retained replicates matches every CPU,
internal-wall, and process-wall per-day sample, range, and median in analysis.
The selected package table and the three costs quoted for
`m1000000-c900` match. No population weights or cross-regime scalar score are
introduced.

The independently recomputed one-day Pareto sets are exact:

- tight: `m10000-c3600`, `m100000-c900`, `m100000-c3600`,
  `m1000000-c900`;
- medium/coarse: `m10000-c3600`, `m100000-c3600`,
  `m1000000-c900`, `m1000000-c3600`.

All full-90-day frontiers are empty. The package correctly treats the observed
component costs as encouraging but incomplete relative to production targets:
native ET, coupled processes, authentic forcing/state coverage, whole-run scaling,
and RSS were not measured here. The recommended next step—predeclared practical
seasonal output refinement followed by coupled-path measurement—does not convert
an arbitrarily tighter diagnostic reference into production authority.

### Residual risk and missing tests

Seasonal accuracy and event-time accuracy remain unqualified because no
chronological reference leg completed and event records are heavily truncated.
The reference triangle has only one refinement per axis and establishes panel
stability, not asymptotic convergence or empirical truth. Timing has three serial
replicates on a shared host and covers an isolated diagnostic, not production.
Real forcing, coupled native ET, hillslope/whole-run costs, scaling, and RSS still
require a separately authorized package before any default or production cap/
tolerance adoption. No additional simulation is required to close this bounded
negative/limited experiment.

### Terminal verdict

**APPROVED FOR DIAGNOSTIC STUDY CLOSURE.** The bounded correction, retained
failures, raw evidence, physical reconstruction, comparison/refusal logic, cost
vectors, and Pareto frontiers are internally correct. This approval does not
authorize production activation, a timestep/tolerance default, seasonal scientific
accuracy, event-time acceptance, or release qualification.
