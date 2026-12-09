# QA/evidence review — snow-regime production cost accounting

Reviewer: `/root/regime_qa`, independent QA/evidence review.  Scope is the
new observational instrumentation and accounting only; unchanged physical
method, tolerances, and accepted accuracy operands are deliberately reused from
`20261208-fractional-snow-thin-snow-coupled-feasibility-001` and are not
re-reviewed here.

Evidence class: **Static.** Inspected `package.md`,
`artifacts/timing-protocol.json`, `artifacts/workload-evidence.json`, and the
current package-local diagnostic source. `jq -e .` accepts both JSON artifacts.
No frozen executable, fixture/input identity, raw samples, measurement run, or
source-quality gate evidence exists. The diagnostic source is explicitly still
being extended; this is a pre-freeze checkpoint, not a final source review.

## Findings

### Blocker — protocol invocation is not a runnable, frozen diagnostic contract

`artifacts/timing-protocol.json` declares
`snow-regime-diagnostic --regime REGIME --iterations 32`, but the current
`probes/thin_snow_regime_cost_diagnostic.rs` parser accepts only an optional
`--iterations`/positional count, and its current `main` does not select a
regime. The current file also remains an in-progress cut rather than a
demonstrably buildable frozen source. Consequently the five-by-three matrix
cannot yet be tied to the named executable, command, source, binary, build
command, or toolchain required by the protocol's own `integrity.freeze` rule.

Before freeze, make the executable CLI/schema and protocol agree, then retain
the exact build/check commands, source/binary/runner/toolchain identities and
their successful focused format, warnings-denied Clippy, and test results. A
frozen compile failure or an ignored `--regime` must fail the run before timing.

### High — observation-overhead control must replace, not silently supplement, the frozen campaign definition

The authorized pre-measurement direction adds one default/off executable and
one `--cfg cost_observations` executable, with a fixed alternating paired
order: 5 cycles × 3 regimes × 2 modes = 30 processes, each with 32 days. The
current protocol still declares 15 processes and has no mode identity,
primary-cost rule, paired-order definition, or equivalence predicate.

Before freeze, update the protocol and custody schema to identify both builds
and their mode for every sample; define default/off as the primary component
CPU/wall result and observation-on as accounting validation only. For every
regime, require exact equality of physical non-clock output and the original
adaptive counts between its paired modes; record any additional observation
counters separately. The comparison must fail closed on a mismatch and must
not select a mode, fixture, or result after seeing timings. Preserve all 30 raw
process records and the fixed on/off pair order.

### Blocker — regime fixtures and observed predicates are not yet freezeable

`package.md` gives useful semantic descriptions, but
`artifacts/timing-protocol.json` supplies only the three regime names. It does
not bind exact initial state, forcing intervals, expected/forbidden source and
snow-surface branch work, or machine-checkable accepted-path predicates.
Further, its required result counters contain only adaptive trial counts; they
cannot establish the package-required actual snowfall, accepted-path snow
occupancy, creation/exhaustion, or phase changes. The current source has
observation fields, but its current normal output does not yet constitute a
frozen per-regime evidence record for those predicates.

Before measurement, add a hashable regime/scenario matrix (or equivalent
strictly versioned fixture record) and require each raw result to retain the
regime ID, fixture fingerprint, exact completed seconds, accepted-path
occupancy, min/max snow, snowfall/source amount, phase and
creation/exhaustion counts, plus attempted branch-work counters. Require
snow-free zero source/snow-surface work, persistent positive snow throughout,
and transition classification from observations—not its label. Preserve the
unchanged old-transition non-clock output as the exact control separately.

### High — two retained per-regime allocation comparisons have no acceptance rule

`package.md` retains strict/mixed/transition CPU allocations of
750/1500/2500 µs, while `artifacts/timing-protocol.json` specifies only
`transition_cpu_ceiling_us: 2500`. This leaves snow-free and persistent-snow
results without a declared budget comparison/disposition and makes the promised
three-regime accounting non-deterministic at reporting time.

Freeze an explicit regime-to-allocation mapping and state that each is a
diagnostic component comparison only. Keep the 500/550 µs and century targets
as conditional accounting comparisons, never a representative production
qualification absent authentic native workload/state/cost evidence.

### High — wall-time mixture/accounting omits the separately required process wall

The protocol rightly distinguishes internal compute wall from launch-inclusive
process wall, but `mixture_accounting` defines a weighted projection only for
`median_internal_wall_us_regime`. CPU is launch-inclusive, and the package
requires component CPU/wall accounting; therefore a reader cannot reproduce a
conditional launch-inclusive wall mixture or identify which wall definition is
being compared to the retained 550 µs/210 s production targets.

For every conditional weight case, report both weighted internal-compute wall
and weighted launch-inclusive process wall (with matching ten-OFE-century
projections), label their scopes, and state which, if either, is merely compared
with the retained production wall target. Neither admits production
qualification or scaling/RSS qualification.

### Medium — aggregate divisibility cannot prove fresh-day execution or retain all day evidence

`timing-protocol.json` requires fresh initial state for each of 32 days, exact
completed seconds, and retention of all counters, yet its validation permits
only aggregate totals divisible by 32. Divisibility cannot prove 32 successful
fresh resets, nor preserve the first failing/partial day or distinguish one
abnormal day hidden by the aggregate.

Retain one structured non-clock row per completed day (or an equivalently
lossless per-day record) with reset identity, completed seconds, counters,
predicate observations, and deterministic result fingerprint; derive process
totals from those rows. Timing aggregation may remain process-level.

## Non-blocking debt / follow-ups

- `artifacts/workload-evidence.json` appropriately reports `UNESTABLISHED`
  production weights. Its 73-day all-snow legacy/diagnostic trace and selected
  39.961-µs inactive single-OFE result must remain provenance-only: neither is
  a representative frequency, additive baseline cost, or available headroom.
- The declared 15-process fixed rotation (five repetitions of the three
  regimes) has been superseded pre-measurement by the proposed 30-process
  paired observation-overhead control. The fixed 32 completed 86,400-s days,
  zero warmup, and conditional mixture-only policy remain suitable once the
  blockers are corrected.
- After the frozen source exists, this reviewer must verify the actual source,
  build/gate evidence, raw per-process/per-day records, first-failure custody,
  exact transition-control comparison, and independent mixture arithmetic.
  No raw measurement verification has occurred in this checkpoint.

## QA checkpoint verdict

**HOLD for source/protocol freeze and timing.** The accounting intent is
truthful about diagnostic limits and missing representative weights, but the
identified pre-freeze findings prevent reliable regime measurement and
reproducible conditional cost accounting. No production-runtime, full-model,
scaling, RSS, or representative workload claim is accepted.

## Same-reviewer prefrozen correction verification

Evidence class: **Static + supplied focused gate/guard records.** Inspected the
updated source, protocol, scenario matrix, runner, accounting script, build
identity/custody records, final focused logs, and runner guard log. I did not
run a timing process. No raw timing rows or cost-accounting result exists.

### Verified resolutions

- Source now requires the protocol's `--regime ... --iterations N` interface,
  resets from the named fixture per iteration, and emits 32 indexed day rows.
- The scenario matrix freezes each fixture/forcing/predicate. The runner
  fail-closes on per-day reset/duration/counter invariants; its supplied
  Python-`-O` guard run accepted six valid functional outputs and rejected all
  18 malformed missing-day/wrong-reset/wrong-duration cases.
- Paired on/off execution is now 30 processes in fixed alternating pairs.
  Off is the sole primary cost mode; exact physical/ledger/original-counter
  equivalence is required before on-mode branch/committed-time accounting is
  accepted. Supplied functional records show that equivalence for all regimes.
- The allocation mapping is corrected to the cost contract: persistent snow
  750 us, transition 2,500 us, unbenchmarked mixed 1,500 us, snow-free 500 us
  descriptive only. CPU is explicitly launch-inclusive, not model-only.
- Accounting reports conditional CPU, internal-wall, and process-wall mixtures;
  weights remain assumed and output remains non-qualifying for production.
- `experiment-custody.json` now binds 13 source/input/script/build/binary files.
  Direct SHA-256 recomputation matched the listed source, protocol, scenario,
  runner, accounting script, and both exact-build binaries. The build identity
  records `codegen-units=1` and overflow checks for both modes.

### Non-blocking evidence debt

The protocol's `all_five_samples_retained` is interpretable as five samples per
regime/mode, but its RSS prose still says “all five sequential children” despite
the 30-child paired campaign. Correct that wording in the final evidence
description; it does not affect the runner's actual all-child maximum or the
already explicit non-qualification of RSS.

## Updated QA checkpoint verdict

**APPROVED FOR FROZEN DIAGNOSTIC TIMING.** The initial pre-freeze blockers are
resolved for the custody cut. This clearance authorizes only the declared
30-process synthetic paired campaign. Raw process/day records, first-failure
custody, final accounting arithmetic, and same-reviewer post-run verification
remain required; no production, representative-workload, full-model, scaling,
or RSS qualification is granted.

## Same-reviewer final timing and accounting verification

Evidence class: **Ran (retained raw records, independently recomputed).** I
inspected all 30 `*.measurement.json` records and associated stdout/stderr,
`timing/summary.json`, and `conditional-accounting.json`. I independently
recomputed CPU denominators, medians, on/off equality, weighted mixtures, and
century CPU projections from raw records. I did not rerun the campaign.

### Findings

No QA/evidence defect found in the frozen campaign. All 13 custody-file
SHA-256 values still match after timing; all 30 processes exited zero with
empty stderr; each has 32 valid 86,400-s reset-day records, for **960 completed
diagnostic days**. CPU recomputation from `(ru_utime + ru_stime) * 1e6 / 32`
matches every raw row and summary median.

Primary off-mode median launch-inclusive CPU per completed diagnostic day is:

- snow-free: **669.4375 us** (descriptively 1.339× the 500-us representative
  mean, not a separate snow-free ceiling);
- persistent cold snow: **24,304.625 us** (**32.406×** the 750-us
  strictly-frozen allocation);
- transition: **79,560.28125 us** (**31.824×** the 2,500-us transition
  allocation).

All 15 rotating off/on pairs have exactly equal final physical/ledger fields,
original carrier/accepted/rejected counts, and each day's checksum. Thus the
reported primary results exclude observation instrumentation while on-mode
results validly establish the declared attempted-branch and accepted-path
regime predicates. The observed transition has phase events; persistent snow
remains snow-covered with no phase events; snow-free has zero source and
snow-surface work.

Independent mixture recomputation exactly matches all six reported conditional
means and century CPU projections. Even the all-snow-free assumed case is
669.4375 us CPU/day and 244.512046875 CPU s/ten-OFE-century, above the retained
500-us and 182.625-s comparisons. Every other declared assumed mixture is also
above them. These are conditional synthetic-component results only: workload
frequencies remain `UNESTABLISHED`, model-only CPU is not measured, and no
representative completed-run/full-model/scaling/RSS qualification follows. The
23,256-KiB cumulative child high-water remains expressly non-representative.

## Final QA verdict

**COMPLETE — negative isolated regime-component cost accounting accepted.**
The frozen diagnostic establishes that its measured primary off-mode persistent
and transition cases miss their retained diagnostic allocation comparisons, and
the declared conditional mixtures miss the retained representative CPU/century
comparisons. It does not establish real-regime frequencies, add or subtract the
historical 39.961-us value, qualify production runtime, or authorize any
science/default/production change.

## Terminal package-claim reconciliation

Evidence class: **Static + retained-run evidence.** Re-inspected the terminal
`package.md` against `timing/summary.json` and `conditional-accounting.json`.
The measured table, six conditional projections, counter/phase descriptions,
observation-overhead medians, 30-process/960-day scope, and non-qualification
statements agree with the retained records and the independently recomputed
values above. In particular, the package correctly treats the 500-us snow-free
comparison as descriptive, does not invent frequency weights, and does not add
or subtract the historical inactive-run measurement.

The explicit stale “five children” RSS-protocol wording is transparently
corrected in package narrative to the actual 30-child maximum and remains
non-qualifying. It is documentation debt in the frozen protocol, not evidence
that the campaign omitted children.

**Terminal QA pass:** package claims are evidence-aligned and the bounded
negative diagnostic disposition is acceptable. No new blocker found.
