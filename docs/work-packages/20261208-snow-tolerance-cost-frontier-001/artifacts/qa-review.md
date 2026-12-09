# QA/evidence review — snow tolerance cost frontier

Reviewer: `/root/regime_qa`, independent QA/evidence reviewer. Scope is the
new diagnostic tolerance/cost instrumentation, frozen study protocol, and
evidence workflow. Unchanged physical equations and accepted prior controls are
reused rather than re-reviewed as new science authority.

Evidence class: **Static + supplied focused gate records.** Inspected
`package.md`, `protocol.json`, source, runner and analysis scripts,
`prior-controls.json`, build identity, and focused logs. The 98-cell sweep has
not run and no custody record exists at this checkpoint.

## Findings

### Blocker — runner does not validate chronology carry-state semantics

`run_study.py:validate` parses each `daily_state` row, including its emitted
`carried_state` field, but never checks it. The sole chronology acceptance
claim depends on physical state/history carrying across all 90 days; accepting
a reset-day implementation would invalidate the seasonal comparison while
leaving day count, duration, finite fields, and controller identities valid.

Before freeze, require `carried_state=true` on every chronology row and
`false` on every reference/timing reset-day row. Add malformed guard coverage
for each polarity. Retain the existing scale-1 day-0 `MinStep` typed failure as
an incomplete chronology cell; do not convert it into a passing seasonal
comparison.

### Blocker — custody/build identity is incomplete at this checkpoint

The runner requires `artifacts/custody.json`, but it is not yet present. The
build identity records the intended exact `codegen-units=1` and
`overflow-checks=on` flags, while the parent reports an earlier `-O` output is
being replaced. No result-bearing execution can use an unbound binary.

After the exact rebuild, freeze and hash source, both binaries, protocol,
runner, analysis, controls, comparator disposition, host/toolchain/build
identity and relevant pinned dev inputs. Verify every hash before/between/after
cells in both runner and analysis; explicitly exclude the prior non-identical
binary from study custody.

## Non-blocking observations

- The declared inventory is internally consistent: six one-day references,
  81 timed cells (9 multipliers × 3 regimes × 3 repeats), and 11 carried
  chronology cells, totaling 98.
- The 0.1/0.01 reference-resolution rule, separate phase gross/percent/event
  treatment, 64-event cap, and `UNRESOLVED` behavior for missing references or
  event truncation are appropriate evidence safeguards.
- Supplied focused records show 14 default and 15 observed tests, rustfmt and
  warnings-denied Clippy passes, exact scale-1 prior controls, and Python-`-O`
  runner/analysis guard exercises. They are not sweep evidence.

## Prefreeze verdict

**HOLD.** Correct the carry-state validation, complete exact-build custody, and
obtain same-reviewer verification before the sweep. The predeclared day-0
chronology `MinStep` typed failure may remain a retained independent failed
cell; its resulting missing seasonal reference requires `UNRESOLVED`, never
PASS. No production precision adoption or representative cost claim is
authorized.

## Same-reviewer custody verification

Evidence class: **Static + supplied guard record.** `custody.json` now binds
15 identities; direct SHA-256 recomputation matches current source, protocol,
runner, analysis, and both exact-build binaries. It records the required
`codegen-units=1` and overflow-check settings. The supplied Python-`-O` final
control record reports exact prior physical/count/checksum controls and rejects
12 malformed records.

### Remaining blocker — carry-state fix is absent from the frozen runner

Despite the completed custody record, the frozen `run_study.py` still has no
reference to `day['carried_state']`: its reset-drift branch applies only to
non-chronology cells. Therefore the blocker above remains unresolved. Hashing
this runner makes the omission reproducible; it does not make a reset daily
chronology detectable.

Do not execute the 98 cells. Correct the runner, add both true/false malformed
polarity guards, rebuild the affected custody cut, and return it to this same
review before timing. The current custody must not be used after that source or
runner change.

## Same-reviewer carry-state fix verification

Evidence class: **Static + supplied Python-`-O` guard record.** The frozen
runner now requires every daily row's `carried_state` to be true exactly for
the chronology regime and false for reset lanes. It additionally verifies the
terminal header's `requested_days` and `chronology` identity against the
protocol cell. `carry-guard-check.log` retains a valid reset acceptance and a
malformed carry-identity rejection under optimized Python; its synthetic
metadata probe also accepts chronology=true and rejects chronology=false. Direct
SHA-256 recomputation finds all 15 custody identities unchanged from the current
frozen cut.

**Prefreeze clearance: APPROVED FOR THE DECLARED 98-CELL DIAGNOSTIC STUDY.**
The prior blocker is resolved. This clearance preserves the predeclared
original-scale chronology typed failure and requires missing seasonal reference
screens to remain `UNRESOLVED`. It does not approve a production tolerance,
representative runtime conclusion, or any source/physics change. Same-reviewer
raw-cell and final arithmetic review remains required after execution.

## Same-reviewer final campaign and arithmetic verification

Evidence class: **Ran (retained raw records, independently recomputed).**
Inspected all 98 `results/cell-*.json` records and their stdout/stderr,
`results/index.json`, `analysis.json`, and frozen custody. I recomputed cell
inventory, completed-day denominators, CPU normalization, timing medians,
event accounting, and Pareto dominance from raw rows. I did not rerun cells.

### Findings

No QA/evidence defect found. All 15 frozen custody identities still hash-match.
The index's **98 cells = 91 COMPLETE + 7 TYPED_FAILURE** and **1,692 completed
days** reconcile exactly. Every complete cell has its requested completed days
and CPU `(ru_utime + ru_stime) * 1e6 / completed_days`; all 81 timing cells
have three complete 16-day replicates per multiplier/regime, and independently
recomputed medians match `analysis.json`.

The seven failures are the declared carried-chronology cells only: references
0.1/0.01 and multipliers 1/10/100/1000 complete zero days; multiplier 10,000
retains 30 days then reports the typed minimum-step failure on day 30. Each has
the required return code and retained minimum-step stderr. Thus the chronology
reference is genuinely unavailable and every full-90-day screen is correctly
**UNRESOLVED**, not PASS.

All nine multipliers pass the numeric one-day panels against the converged
one-day references. The observed one-day Pareto front for tight, medium, and
coarse screens is exactly `{10^4, 10^5, 10^6, 10^7, 10^8}`: each excluded
scale is dominated by 10^4, while each retained scale trades at least one of
the three regime CPU medians. This is a descriptive three-sample frontier, not
a unique optimum or weighted production selection.

Raw records contain 1,677 retained event records and 26 truncated day records,
all in chronology cells (including completed high-multiplier chronologies).
The output preserves retained/omitted/truncation accounting with no arithmetic
inconsistency. Chronology event topology/timing is therefore unavailable rather
than silently zero-error; one-day event comparisons are `ABSENT_BOTH` and
explicitly `NOT_ASSESSED`, not event-time acceptance evidence.

## Final QA verdict

**COMPLETE — bounded synthetic tolerance/cost study accepted.** The retained
evidence supports its one-day numerical sensitivity panels and descriptive
cost frontier, while seasonal accuracy remains unresolved due to the retained
typed failures and missing reference. It does not select a production
tolerance, establish a real-climate/production runtime, qualify full-model
cost or RSS, or authorize a source/physics/default change.

## Terminal package-claim reconciliation

Evidence class: **Static + retained-run evidence.** Re-inspected terminal
`package.md` against raw cells and `analysis.json`. Independently recomputed
all 27 timing-group medians for CPU, internal wall, and launch-inclusive
process wall; every reported median matches, and every raw internal/process
wall normalization respectively equals `internal_wall_ns / 1000 / completed
days` and `process_wall_ns / 1000 / completed days`.

The terminal claims are evidence-aligned: the multiplier-100,000 CPU ratios
are approximately 77× transition and 22× persistent improvement versus scale
1 in this same observation-enabled 16-day protocol; all nine one-day numeric
screens pass; all full-season screens remain unresolved; and the descriptive
Pareto/cap-floor language does not adopt a threshold. The four completed
90-day cells are 504.64–549.72 us CPU/day, and their 23,831–23,833 omitted
boundary records are retained as explicit event-topology limitation, not
silently ignored.

**Terminal QA pass:** no new finding. The package correctly limits the result
to exploratory numerical admission thresholds and preserves all production,
frequency, full-model, scaling, RSS, and seasonal-accuracy qualifications.
