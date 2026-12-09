# Zero-snow reference and timestep feasibility

## Objective and retained cost targets

Owner authorizes the next work-package after the tolerance-cost study: investigate
its zero-snow reference failure and test the 60-second timestep cost floor.
Practical production runtime is primary. Retain 500 us CPU/550 us wall per
representative completed OFE-day, native ET 250 us included, strictly frozen
750 us/mixed 1500 us/transition 2500 us CPU, ten-OFE-century 182.625 CPU s/
210 wall s, scaling 12x/2.2x and RSS 128 MiB + 16 MiB/OFE.

Prior same-protocol costs at adaptive multiplier 100000: snow-free 376 us,
persistent snow 1099 us, transition 1048 us CPU/day. All one-day numeric screens
passed; tight chronological references failed near snow exhaustion, so seasonal
accuracy remains unresolved. Relaxed settings completed 90 days but did not
establish seasonal accuracy. Preserve those findings and the original evidence.

## Scope and authority boundary

Entry clean main f67e1ee4a in /workdir/openWEPP-ecohydrology-reset. New package
only, plus active/history navigation. Reuse prior package-local diagnostic and
accepted physical equations, conservative transfers, domain/closure guards,
fixtures and independent evidence. No production/default activation, canonical
contract, dependencies, workspace membership, branch or push changes.

This package may diagnose and correct a demonstrated numerical admission or
boundary-handling defect in the isolated diagnostic, then characterize timestep
cost/error. It may not invent new process physics, clamp state to zero, relax
conservation/domain checks, add a fallback solver chain, or rewrite previous
failed evidence. Any correction requires explicit numerical rationale, frozen
changed admission/event semantics, focused tests and independent review before
result-bearing comparisons. A changed adaptive norm is not an unchanged-reference
claim; identify every numerical change and retain old-control provenance.

## Execution sequence and prospective bounds

1. Reproduce and localize the first chronological minimum-step failure with a
bounded trace of full/two-half states and every normalized error operand,
source preparation, accepted/rejected time support and zero-store history.
Instrumentation must reproduce the unchanged old failure and one-day controls.
Freeze its source/input and diagnostic trace protocol before this focused run.
Seek a named science/numerics advisory decision if the evidence implicates a
singular history coordinate or boundary topology; advice is not acceptance.
2. Implement only an evidence-backed, scientifically justified bounded correction
within the same physical solver, if available; otherwise report the exact
unresolved defect and still characterize independent supported timestep cells.
Do not solve an unbounded model redesign to manufacture a passing reference.
3. Freeze one timestep study after source/protocol checks: retained three one-day
fixtures and exact 90-day carried chronology; candidate adaptive multipliers
10000,100000,1000000 with maximum steps 60,300,900,3600 seconds. References
use tighter admission and/or support refinement chosen with a stated convergence
criterion before measurement. Exact reference matrix and cost replicate order
must be recorded before the sweep, not chosen after seeing which result passes.
4. Reuse prior exploratory numeric panels: water storage 0.01/0.1/1 mm, common/
soil temperature 0.01/0.1/1 K, cover 0.001/0.01/0.1, cumulative signed/gross
phase transfer 0.1/1/10 mm; reference discrepancy <=10% of each corresponding
panel. Include event topology/bracket uncertainty, source-separated phase/mass/
enthalpy and time-dependent water-normalized percentages. Missing reference or
incomplete/truncated event evidence is unresolved, never silently passing.
No panel automatically becomes production accuracy authority.
5. Report cost versus meaningful outputs, actual completed support, controller
work and cap saturation. Keep CPU and internal/process wall separate, all
samples retained, three-regime cost vectors without invented population weights.
Independent reconstruction and two independent reviewers verify corrections and
final evidence. A valid negative/limited experiment may close as a study, not as
production or seasonal qualification.

One bounded failure trace, focused correction tests/reproductions, then one frozen
result-bearing matrix with predeclared repeats/references. Preserve scientific
failures per cell and continue independent cells; no result-driven retuning.
Infrastructure-only retry at most once with original cause retained. No explicit
owner elapsed-time stop. Two failed correction cycles/60 active minutes prompts
internal evidence-based reassessment, not a voluntary partial handoff.

## Checks, roles and custody

Consequential isolated numerical experiment: focused warnings-denied builds,
Clippy, rustfmt and tests; unchanged-control and regression repro where applicable;
independent dimensional closure and comparison arithmetic; frozen source/binary/
fixture/scripts/build identity; same-reviewer fix verification. No workspace or
release run is implied by this package-only diagnostic change. Production science
and A0/A1/A3 authority remain unmodified and binding.

Parent owns integration, protocol, analysis and disposition; assigned implementer
owns one Rust diagnostic source and focused verification. At most two children,
one source writer, no nested delegation. Science adviser may resolve the named
zero-store numerical issue but cannot independently accept its own design.
Independent correctness and QA review follow once the scientific cut is concrete.
Pinned environment through tools/dev/develop; durable required artifacts in this
package; no new environment pin unless needed and recorded.

Current state: COMPLETE as a bounded diagnostic study. All132 cells executed,
analyzed and independently reviewed. Seasonal accuracy and production/default
qualification remain unresolved. Old packages remain immutable evidence.

## Failure localization (before correction or cost sweep)

The frozen bounded trace reproduces the old day0 minimum-step failure and
retains the original one-day controls. Last trial has roughly1.13e-11kg/m²
snow and4.20e-5cover. Full versus two-half snow masses differ by5.55e-17kg/m²;
cover error is1.02449times its admission budget, while the last history-coordinate
error is0.0324times budget. Earlier nearby trials also reject raw Wmax (about
2times budget). Thus raw history conditioning is not the sole failure: the
last obstruction is cover sensitivity to tiny caloric arithmetic differences.
[Trace](artifacts/trace/chronology.stderr) and [summary](artifacts/trace/summary.json)
preserve all12bounded trials. No numerical correction is yet adopted.

The adviser is assessing a mass-consequence history norm and the separately
exposed cover-roundoff limitation. Neither a history-only change nor tighter
reference labels may be claimed to solve the observed cover rejection. The
reference/cap study protocol remains a draft until this decision is explicit.

## Adopted bounded numerical correction (before measurement)

Parent adopts the explicitly diagnostic recommendation from
/root/zero_snow_advisor in [attributed advice](artifacts/science-advice.md),
subject to independent correctness/QA acceptance. Stable reduced-enthalpy
projection computes phase increments directly from sensible energy plus credited
heat, avoiding subtraction of O(0.25kg/m²) liquid amounts to recover O(1e-11)
snow changes. It is algebraically the same caloric map; source credit and actual
old-enthalpy-plus-heat closure remain mandatory. No arbitrary tolerance floor,
state normalization or physics change is introduced.

Separately, replace raw Wmax admission by comparison of Wa*r* and Wb*r*,
r*=min(Sa/Wa,Sb/Wb), on positive stores, using the same mass tolerances.
If either store is empty the common remaining-depletion range is empty; current
phase mass and cover comparisons still apply. Wmax state is retained and raw
history differences remain reported. This is explicitly changed numerical
admission semantics, justified by maximum horizontal mass displacement over
the shared reachable depletion curves, not omission of history accountability.

Frozen reference design will use R0=(multiplier0.1,cap60s), R1=(0.01,60s),
R2=(0.01,30s) on all three one-day fixtures and90-day chronology. BOTH R0-R1
and R1-R2 must resolve each panel to within10%; candidates compare to R2.
Timestep caps refer to full trial supports; accepted fine paths consist of two
half supports, so their largest individual support is half the reported cap.
The132-cell draft comprises12reference cells,108timing cells (12configurations
×3regimes×3repeats×16reset days) and12candidate90-day chronologies. No scientific
retry or later reference substitution will erase an unresolved comparison.

Initial independent correctness review confirmed trace causality and found the
inherited runner's failure classification too broad. Before freeze, it now
accepts only explicit minimum-step or consecutive-rejection numerical stops,
with matching failed-day/completed-row identity and finite valid time support.
Domain, nonfinite, closure, CLI and malformed/infrastructure errors halt with
evidence preserved. This prevents an unrelated executable failure from being
misreported as an ordinary reference limitation.

Focused corrected smoke: the unchanged90-day chronology now completes at
multiplier1/cap60 (previously failed on day0). This is focused completion
evidence only; the frozen tighter reference triangle has not yet run. Source
correction tests, exact build identity and independent acceptance remain pending
before the132-cell campaign. Physics and closure/domain thresholds are retained.

Pre-freeze arithmetic edge case: exact upper caloric boundary at S=0.1,I=0.2,
L=0.3 can produce a tiny negative ice store if evaluated through mixed-phase
subtraction. Exact upper/lower equality is therefore assigned to the analytically
equivalent all-liquid/all-frozen branch with zero residual energy. No tolerance
band or state clamp is introduced. Focused boundary tests and independent review
cover these ties before result-bearing execution.

## Execution custody and interruption record

Final source passed 18 observation-enabled and 17 default tests, warnings-denied
optimized builds and Clippy in both modes, and rustfmt. Exact commands and source/
binary identities are in [build identity](artifacts/build-identity.json). The
corrected multiplier1/cap60 smoke completes90days; independent reconstruction
retains conservation evidence. This does not substitute for tighter references.

The initial frozen study stopped after cell003: its real minimum-step failure
included a diagnostic metadata line the collector had not admitted. The parser
was corrected to require that exact line plus the exact typed numerical failure;
unknown/CLI/domain/closure failures still halt. Both independent reviewers cleared
this parser-only correction. All original four cells and original runner/custody/
log are immutable under [first-parser-failure](artifacts/first-parser-failure/).
The updated35-file custody binds both epochs; all non-runner scientific inputs
are unchanged. Real successful/failed samples and ten negative parser checks pass.

During QA verification, /root/regime_qa inadvertently launched the approved
`--resume-retained` continuation, then interrupted it. It preserved cells000–003
and executed004–122; no runner stdout log was returned. All123 raw records and
streams are complete and retained; no process remains. The three reference
chronologies003/007/011 are typed failures, not missing runs. Parent snapshots
all369 prefix-file hashes in [interrupted prefix](artifacts/interrupted-prefix-identity.json)
and prepares a separate one-shot continuation that revalidates every stored row
without rewriting it, then uses the unchanged frozen loop for123–131 only.
This resumes unexecuted cells; no scientific cell is retried or discarded.

## Measured result and interpretation

The one-shot finish executed123–131 only after both reviewers verified the
37-file custody and369-file retained prefix. All retained bytes still match.
[Results index](artifacts/results/index.json):132 executed cells,129 complete,
3 typed numerical failures,2817 completed days. All108 timing cells and all12
candidate90-day chronologies complete. All three tight reference chronologies
fail on day0 with minimum timestep, preserved as003/007/011. Nine one-day
reference cells complete. [Analysis](artifacts/analysis.json) retains every
comparison and raw timing sample; no reference or acceptance was retuned.

Selected median CPU costs (microseconds/completed synthetic diagnostic day):

| Adaptive multiplier | Trial cap (s) | Snow-free | Persistent snow | Transition | One-day panels |
| --- | --- | --- | --- | --- | --- |
| 100000 | 60 | 378.63 | 1152.19 | 1077.06 | All pass |
| 100000 | 900 | 77.37 | 233.25 | 433.13 | All pass |
| 100000 | 3600 | 62.87 | 171.50 | 489.62 | All pass |
| 1000000 | 900 | 82.19 | 176.56 | 263.69 | All pass |
| 1000000 | 3600 | 64.44 | 122.37 | 286.94 | Medium/coarse pass; tight transition fails |

At multiplier1000000/cap900, median internal wall costs are27.70/128.88/202.86us;
process wall costs90.32/195.07/282.28us. CPU includes startup and observation
formatting, internal wall excludes formatting; neither is a full production
OFE-day. Three serial replicates on a shared host are observed costs, not a
statistical optimum or release timing guarantee. Transition CPU falls about3.8x
versus the same multiplier's60-second cap. Larger caps do not monotonically
improve every regime because adaptive rejection work and host variation remain.
Snow-free900-second cases reach96accepted trials/day with no rejects; the
multiplier1000000/cap3600 case reaches24. Persistent/transition remain adaptive.

For multiplier1000000/cap900 transition, differences againstR2 are9.12e-7mm
storage,0.001704K temperature,0.000391cover,9.12e-7mm cumulative phase transfer,
and0.000114% maximum water-normalized error. Both one-day reference pairs
resolve the tested numeric panels. This is numerical sensitivity, not legacy
accuracy or scientific validation. No event-time acceptance threshold is adopted;
truncated/incomparable seasonal event evidence remains unresolved.

The strictest one-day panels were diagnostic comparisons, not newly adopted
production requirements. All seasonal reference-based screens remain unresolved
(or already fail a one-day component); no full90-day frontier is qualified.
The algebraic correction fixes completion at the previous multiplier1 setting,
but does not eliminate the tighter-reference zero-store limitation.

The best observed costs are encouraging relative to500us representative CPU,
750/1500/2500us regime ceilings, but nativeET250us and other production processes
are not included in these diagnostic component measurements. Whole-run costs,
real forcing/state coverage, scaling and RSS remain unqualified. Production
source and defaults are unchanged; ownership/default cutover remains held.

Recommended next direction, requiring owner adoption: establish seasonal output
stability around practical settings using predeclared refinement and meaningful
output budgets, with explicit zero-store/event treatment. Do not require an
arbitrarily tight reference merely because this study used it. Then measure the
accepted coupled path with nativeET and authentic hillslope/whole-run overhead
before default activation. This package does not authorize that successor.

## Terminal validation and retention

Ran:18 observed/17 default Rust tests, warnings-denied optimized builds and
Clippy in both modes, rustfmt; real90-day smoke;132-cell frozen study; analysis;
optimized-Python negative parser/comparison checks. The initial parser failure
and QA interruption are retained above. No production workspace/campaign or
release qualification was run: terminal changes are this package's isolated
Rust diagnostic, its evidence/analysis, and two navigation entries. No production
kernel, authority, dependencies or default path changed; this is not a waiver
of those gates for future activation.

Required diagnostic sources, optimized binaries, raw measurements, build identity,
protocols and independent evidence reside in this package. Repository owner
retains them as study provenance until explicitly superseded under storage policy.
No new Nix environment pin was created; transient Python bytecode is ignored.

## Independent acceptance and disposition

Ran: /root/regime_correctness independently reconstructed all132 raw cells and
2817 day rows without importing the producer runner/analyzer. Maximum residuals:
water1.0461e-11kg/m², system enthalpy9.3965e-6J/m², source enthalpy increment
7.6478e-11J/m², soil ledger3.5343e-6J/m², phase5.7376e-12kg/m². Costs,
reference/candidate differences, refusals and Pareto sets match analysis.
[Independent reconstruction](artifacts/independent_final_reconstruction.json)
and [correctness review](artifacts/correctness-review.md) retain evidence.
The same reviewer verified original classifier and continuation integrity fixes.

Ran: /root/regime_qa independently accepted final132-record completeness,
all108 timing normalization formulas and36 regime/configuration median sets,
369 retained-prefix hashes,37 input custody hashes, and restricted final claims.
[QA review](artifacts/qa-review.md) retains findings, fix verification and the
reviewer's inadvertent continuation invocation. Both reviewers are independent
of the source implementer, parent and science adviser. No blocking finding remains.

Disposition: COMPLETE — bounded numerical correction and timestep feasibility
study, with negative seasonal-reference evidence retained. The scientific
reference failures are not resolved by administrative closure. No full-season
accuracy, event qualification, production speed or default cutover is accepted.
All authorized cells/checks/reviews are complete; successor scope awaits owner
adoption. Scoped local commit preserves the source/evidence; no push performed.

Terminal diff check: authored source/docs pass whitespace validation. The full
staged check reports only trailing blank lines in five retained raw Rust test
logs; those original logs remain byte-preserved rather than edited cosmetically.
