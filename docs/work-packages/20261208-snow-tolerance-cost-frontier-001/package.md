# Snow integration tolerance versus cost

## Measured outcome

The completed98-cell study produced91successful cells and7retained typed
failures, totaling1692completed diagnostic days. Tighter integration settings
were not necessary to retain the declared one-day output agreement in these
fixtures. At multiplier100000, transition CPU fell from80.655ms to1.048ms
(about77x faster), persistent cold snow from24.620ms to1.099ms (about22x),
and snow-free from0.797ms to0.376ms. These comparisons use this same
observation-enabled16-day protocol; do not substitute the preceding off-mode
32-day baseline. Fixed conservation/domain checks and physical equations did
not change.

| Admission multiplier | Snow-free CPU ms/day | Persistent CPU ms/day | Transition CPU ms/day | Carried days completed /90 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.796 | 24.620 | 80.655 | 0 |
| 10 | 0.554 | 8.143 | 27.066 | 0 |
| 100 | 0.314 | 3.229 | 8.550 | 0 |
| 1000 | 0.408 | 1.703 | 2.965 | 0 |
| 10000 | 0.310 | 1.138 | 1.635 | 30 |
| 100000 | 0.376 | 1.099 | 1.048 | 90 |
| 1000000 | 0.299 | 1.143 | 1.058 | 90 |
| 10000000 | 0.353 | 1.368 | 1.042 | 90 |
| 100000000 | 0.286 | 1.155 | 1.066 | 90 |

All nine candidate multipliers passed the tightest numeric one-day screen
(0.01mm snow/liquid storage,0.01K temperatures,0.001cover fraction,0.1mm
cumulative phase-transfer differences); the tighter one-day references resolved
that screen. At multiplier100000 the maximum across three fixtures was
6.13e-8mm snow/liquid storage difference,5.39e-5K temperature difference,
1.46e-5cover-fraction difference and6.13e-8mm cumulative phase difference
relative to multiplier0.01. These are numerical differences in synthetic
fixtures, not observational accuracy or production thresholds.

Both tighter90-day references failed on day0 near snow disappearance. Candidate
10000 completed30days before a minimum-step failure;100000 through1e8
completed90days. Therefore every full90-day accuracy screen is UNRESOLVED.
Successful looser trajectories are conservation/completion evidence, not a
substitute refined reference. There is no full-season accepted frontier and
no production precision setting is adopted.

## Owner direction and targets

Owner authorizes scaffolding and executing the next study: previous diagnostic
accuracy was not justified as a production requirement. Characterize accuracy
versus cost across several orders of magnitude before solver redesign. Separate
integration error from conservative transfers and domain guards. This explicitly
authorizes changing diagnostic adaptive tolerances, not production authority.

Retain representative500µs CPU/550µs wall per OFE-day; frozen750µs,
mixed1500µs, transition2500µs CPU allocations; ten-OFE-century182.625CPU s/
210wall s, native ET250µs included; scaling12x/2.2x and RSS128MiB+16MiB/OFE.
Prior component medians: snow-free669.44µs, persistent24304.63µs,
transition79560.28µs CPU. These are isolated synthetic costs, not actual
representative production cost. Practical production runtime is primary.

## Scope and prospective experiment

Entry main b64a3af38; clean /workdir/openWEPP-ecohydrology-reset. Work only
in this new package plus active/history navigation. Copy prior reviewed regime
diagnostic; preserve all physical equations, transfers, domain checks and typed
failures. Separate adaptive comparison tolerances from unchanged closure/guard
thresholds and observational phase thresholds. Do not alter old evidence.
No production/default, canonical contract, solver algorithm, dependencies or
workspace changes. No new branch/worktree or push.

Freeze source, binary, exact fixtures, analysis, protocol and output-error
criteria before result-bearing execution. Sweep adaptive multiplier
1,10,100,1000,1e4,1e5,1e6,1e7,1e8 on existing absolute and relative operands.
Original values mass1e-9kg/m², energy1e-6J/m², relative1e-8, cover1e-10,
history1e-9; multiplier affects integration admission only. Preserve60s maximum
step so tolerance effects are isolated; report any resulting step-size cost
floor. Refined references use0.1 and0.01 multiplier; assess reference convergence
rather than call either exact truth. Reference differences must be within10%
of each screen to label that screen resolved. All state/history/error operands retained.

Reuse three exact one-day fixtures (snow-free, persistent cold snow, transition).
Add one90-day chronological synthetic forcing sequence with carried physical
state and history, no daily reset; exact sequence frozen before measurement.
Use balanced prescribed cold/warm forcing to exercise accumulation, melting and
refreezing without claiming real climate representativeness. Track daily and
season-total mass/heat, snow and liquid storage, common/soil temperature, cover,
phase transfer, and snow-exhaustion time brackets where observed. This diagnostic
has no runoff/drainage; report liquid production/storage, never label it routed
meltwater or watershed discharge. No empirical accuracy claim.

Output sensitivity panels are diagnostic candidate screens, NOT adopted release
requirements: max daily snow/liquid storage difference0.01/0.1/1mm water
equivalent, max daily common/soil temperature difference0.01/0.1/1K, cover
fraction0.001/0.01/0.1 and daily/seasonal phase-transfer differences reported
separately. Corresponding terminal/cumulative phase-error screens are0.1/1/10mm;
also report water errors as percentages of initial plus input mass because the
fixtures contain very little snow. Report all metrics even when a screen passes. Assess tighter-reference
differences and unresolved event brackets; insufficient reference precision
means UNRESOLVED for that screen, not a pass. No setting is automatically
production-adopted. Report passing candidates as three-regime cost vectors and their Pareto frontier;
no unique least-cost aggregate is claimed without actual workload weights.

One planned frozen sweep after focused tests/reviews: references once per
fixture/chronology, candidates once for chronological accuracy and three timed
16-reset-day processes per multiplier/regime, fixed rotating order, no warmup.
Keep CPU user+system per completed diagnostic day, internal and process wall,
all samples, full counters and completed-day evidence. Reference and chronology
costs separate from repeated one-day costs. Observation/diagnostic output scope
must be identical across candidates. No benchmark-driven retuning. Record typed
failures per cell and continue independent cells; no scientific retry into PASS.
One declared independent reconstruction of retained evidence; focused functional
checks before freeze. Infrastructure retry at most once with retained cause.

Compare baseline Fortran semantics only where provenance, forcing, geometry,
outputs and process boundaries align. Investigate available baseline artifacts
and code for timestep/precision context. If no authentic matched comparator
exists, report comparison NOT_COMPARABLE and the exact mismatch; never infer
4–5 orders better/worse from precision type or output digits. Do not invent
Fortran-equivalent physics to manufacture comparison.

## Execution and validation

Read common package, applicable science/solver/testing instructions; reuse
unchanged prior scientific evidence. Isolated consequential numerical experiment:
focused rustfmt, warnings-denied build/Clippy/tests, multiplier1 exact prior
control, closure independence test, chronology carry/rollback/source checks,
independent dimensional mass/energy reconstruction and arithmetic review.
Two independent reviewers (correctness and QA) verify their own findings.
No full workspace/release run required for this package-only executable scope.

Parent owns integration/protocol/disposition; one implementer owns source and
runner; read-only extractor checks Fortran comparability. At most two children,
no nested agents. Two failed corrections/60active minutes prompts internal
reassessment with concrete next action, not premature owner handoff. No explicit
owner time stop. Execute through truthful study disposition. Do not redesign the
solver or start successor implementation to rescue a negative result.

Current state: COMPLETE — independently accepted diagnostic sensitivity study;
resolved one-day comparisons, unresolved seasonal accuracy, no production adoption.

### Prospective chronological fixture and comparator disposition

Before measurement, parent selected90days as three identical30-day forcing
cycles: first15days qcovered=qexposed=+3W/m², next15days both=-3W/m².
Each day has four6h supports with identical prescribed flux. Snowfall is
1e-8kg/m²/s at Tf-5K continuously, all90days. Start from the exact transition
initial state. Carry all physical state/history/ledgers across day boundaries.
External surface heat is analytically zero per30-day cycle; source mass over
90days is0.07776kg/m². Total possible snow .32776kg/m² remains below the
1kg/m² unresolved-volume boundary. This is synthetic seasonal cycling; actual
phase/exhaustion coverage will be reported without retuning. A proposed always
positive exposed heat chronology was rejected before implementation/execution
because it could not provide the stated balanced cooling/warming experiment.

Static baseline extraction (/root/tolerance_legacy) and parent verification
found hourly Fortran snow/melt and different soil-layer freeze/thaw semantics,
with no matched prescribed-flux common snow/litter/finite-soil interface.
[Comparator evidence](artifacts/legacy-comparability.json) records pinned source
hashes and line references. Comparison is NOT_COMPARABLE; no new Fortran model
run selected or claimed. Default REAL declarations and F6.1 output formatting
do not quantify numerical accuracy or establish an orders-of-magnitude gap.

### Prefreeze correctness review requirements

/root/regime_correctness identified concrete prospective requirements: exact
multiplier1 preservation across all three prior fixtures; fixed closure/guard
and observation thresholds independent of admission scale; source-separated
committed phase transfers instead of timestep-dependent event-count proxies;
reference-resolution checks per screen; unmatched event topology reported as
unresolved/mismatch; no assumed aggregate cost weights. Parent accepted these
and assigned implementation before freeze. Normalize water differences by
initial modeled water0.8kg/m² plus cumulative snowfall at each output time.
Report litter-ice and Wmax errors even where no screen threshold is adopted.
Timing16-day launch amortization differs from prior32-day samples and must be
labeled rather than treated as a bit-identical benchmark setup.

### Implementation reassessment and retained focused failure

Initial implementer returned incomplete checkpoints without a completed
source/runner. Parent reassigned bounded Rust completion to /root/regime_cost_impl
and took runner/analysis integration; no scientific or owner boundary changed.
Only one Rust source writer remains active. No frozen sweep has run.

Focused original-scale chronological smoke failed on first warm day near snow
exhaustion at t=68689.319945736788s, dt=8.73e-10s. The inherited error label
said64consecutive rejections; source inspection instead identifies the dt<MIN
branch. A distinct MinStep reporting variant corrects that label without changing
any numerical branch or threshold; original failed output remains retained.
First failure is retained. Independent static review classified this as inherited
adaptive/exact-zero topology behavior, not a new tolerance/observation mutation.
Do not repair the solver or tune the fixture to erase this failure. The declared
cell-failure policy continues independent references/candidates. Missing complete
references make seasonal error panels UNRESOLVED, never passing by omission.
One-day panels and their cost frontier are explicitly separate from full90-day
acceptance. If necessary, the study closes with seasonal limitation visible.

The exact prospective protocol now has98cells:6single-day reference cells,
81timing cells (9multipliers×3regimes×3repeats×16reset days), and11carried
chronologies (2references+9candidates). All use observation-enabled diagnostics
consistently; cost includes that overhead and is not identical to the prior
observation-disabled32-day benchmark. CPU includes startup/output; model-only
CPU is not separately measured. Internal wall excludes record formatting.
No empirical weights or production precision adoption are inferred.

Review fixes before freeze: gross phase transfer sums source-projection and
heat-projection changes separately rather than canceling them within a carrier;
only accepted fine substeps contribute. Event records are capped at64per day,
with total/retained/omitted counts and an explicit truncation flag. Any truncation
makes event topology/timing comparison UNRESOLVED. Numeric output screens do
not adopt an event-time threshold. Per-field water percentages use the declared
reference inventory denominator. Both sweep and analysis verify frozen hashes.
Observed median Pareto frontiers are descriptive; three samples on a shared
host cannot establish statistical superiority or a unique production optimum.

## Cost interpretation, evidence and next direction

[Analysis](artifacts/analysis.json) retains every numerical error operand,
reference-resolution result, per-field water percentage, sample vector, cost
median and observed Pareto frontier. [Raw index](artifacts/results/index.json)
links all98process records with stdout/stderr and completed-day evidence.
[Protocol](artifacts/protocol.json) and [custody](artifacts/custody.json) bind
source, exact pinned builds, scripts, fixture lineage and host before timing.

At multiplier100000, the measured frozen-day cost is still1.47x its750µs
allocation; transition is within2500µs and snow-free within the descriptive
500µs representative mean comparison. This does not allocate the rest of the
whole-model budget or establish representative workload weights. Native ET
250µs remains included in the500µs full-OFE-day target; scaling, RSS and
full-model runtime remain unqualified. CPU is launch/output-inclusive, internal
wall excludes formatting, and observation overhead is present at every setting.

The unchanged60s step cap becomes the work floor: snow-free and persistent
fixtures reach1440accepted trials/day, zero rejections and4320carrier calls.
Transition reaches the same floor at the loosest settings. Further tolerance
loosening alone cannot reduce that fixed work. Median noise on this shared
host makes a unique cheapest multiplier unsupported; all samples and equal-work
plateaus remain visible. The numeric one-day Pareto set is10000 through1e8
under each exploratory screen, not an adopted production optimum.

Four successful90-day trajectories cost about505–550µs CPU/day (one measured
process each); these are synthetic carried runs with actual regime evolution,
not population-weighted production estimates. Bounded event storage omitted
about23831–23833 gross boundary records in each complete chronology; exact
totals remain available. Event timing/topology therefore remains unresolved,
independently of the missing refined reference. No truncated event list is
accepted as a complete match.

Next direction: retain practical output-error budgeting, investigate the
zero-snow reference/admission failure, and test the60s maximum-step cost floor
under separately frozen output comparisons before considering solver redesign.
Do not turn the lowest measured cost or broad screen into automatic production
adoption. Fortran comparison remains NOT_COMPARABLE for these equations; no
4–5orders accuracy claim is supported. No successor implementation starts here.

## Terminal scope and validation

Ran focused default14/observed15Rust tests, rustfmt, warnings-denied standalone
Clippy in both modes, exact multiplier1 prior physical/ledger/count/checksum
controls for all three fixtures, optimized-Python schema/admission guard probes
and analysis dimension/reference/Pareto checks. Parent restored exact prior
optimized compiler flags (codegen-units1, overflow checks on) before freeze;
[build identity](artifacts/build-identity.json) records executable commands.
Correctness independently reran15observed tests. The final98-cell study and
analysis ran once after both reviewers cleared the prefreeze cut. First failed
compile/chronology evidence remains retained, not rerun into a success.

QA found missing carry/reset-row verification before timing; parent added
explicit carried_state, chronology-header and requested-day guards, checked
both malformed polarities under Python-O, and refreshed custody before any
measurement. Same-reviewer QA verified the fix. All raw CPU, internal/process
wall medians and phase/error/frontier arithmetic are subject to independent
post-run verification in the retained reviews.

Final write set: this isolated package plus active/history navigation. No
production crate, canonical contract, physical equation, conservative transfer,
closure/domain threshold, production default, dependency or workspace membership
changed. Full-workspace regression, release/scaling/RSS qualification and a new
Fortran run were NOT RUN: this is package-local numerical sensitivity evidence,
with Fortran comparison explicitly not equivalent. Shared pinned dev flake used;
no new GC root. Temporary root Clippy metadata was removed. Repository owner
retains source, binaries, protocol and raw outputs through a future explicit
superseding-reproducibility retention review. No push or new branch requested.

Independent reviewers /root/regime_correctness and /root/regime_qa are distinct
from the source/analysis authors; their findings, same-reviewer fix verification
and terminal verdicts are retained in [correctness review](artifacts/correctness-review.md)
and [QA review](artifacts/qa-review.md). Narrative precision settings remain
exploratory; this package does not change production science authority.

Independent [reconstruction](artifacts/independent_reconstruction.json) checked
all1692completed daily rows, including the retained30-day partial trajectory:
maximum mass residual1.079e-11kg/m², source increment residual1.513e-14kg/m²,
phase reconstruction residual2.770e-12kg/m² and system-energy residual
9.267e-6J/m², within the unchanged absolute-plus-relative closure checks.
This confirms that the measured speed gains did not depend on relaxing the
conservative transfer checks. It does not establish missing seasonal accuracy.

Maintained source/record whitespace checks pass. Full diff whitespace check
reports only trailing blank lines emitted in three unmodified raw test logs;
those logs remain verbatim evidence. Final frozen identities and JSON integrity
were rechecked after execution.

## Disposition

COMPLETE for the owner-authorized tolerance-versus-cost study. Both independent
reviewers approved terminal closure with no remaining implementation/evidence
blocker. The98-cell sweep, all selected focused checks, independent1692-row
conservation reconstruction, timing/error/frontier arithmetic and same-reviewer
fix verification are complete. Seven scientific typed failures remain visible
and limit seasonal conclusions; they are not relabeled successful trajectories.
The study demonstrates substantial avoidable one-day computational cost at the
original tolerances, while production tolerance selection and seasonal numerical
accuracy remain unqualified. Preserve the measured source/evidence locally;
no push, cutover or successor solver change is included.
