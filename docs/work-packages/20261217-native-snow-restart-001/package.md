# Resume a supplied hillslope job across a snowy midnight

## Principal decision, 2026-12-17 Pacific

**Proposed for execution. NOT RUN.** Deliver one supported two-day job with
snow present at the first midnight. Stop after the committed first day,
exit, resume in a new CLI process and finish day two without recomputing
day one. Compare with uninterrupted real Direct and CLI execution. Deliver
the inputs, exact commands, checkpoint location, trust procedure, daily
results and restart instructions a user can reproduce without editing Rust.

**Static review of 7b2579033.** [May qualification](../20261217-native-snow-depletion-001/package.md#final-bounded-disposition)
and both [correctness](../20261217-native-snow-depletion-001/artifacts/review-correctness/terminal-bounded-disposition.md)
and [QA](../20261217-native-snow-depletion-001/artifacts/review-qa/r8-complementary-review.md)
reviews support this starting point. The [terminal run](../20261217-native-snow-depletion-001/artifacts/may-candidate-r9/cli-result.json)
completed one OFE-day in 16.75 s wall and 16.71 s user CPU. The final clock
is a phase clock whose endpoint leaves cold snow. The
[day](../20261217-native-snow-depletion-001/artifacts/may-candidate-r9/run/native-days/20240501/lane-000/day-1.json)
ends at 0.029421908169882743 kg/m² and −1.465084826560739 J/m². Final
regression passed 3,012 with 41 skips. Strict lint is clear. Preserve the
committed source. Earlier recovery patches are obsolete.

The supplied V2 runner preflights all days, creates an initial frame and
loops from zero. Its run seal uses Arc pointer identity. The existing Direct
checkpoint is scoped to a separate RME case. Successful retry of identical
output does not establish fresh-process continuation. Closing that gap is
useful across every subsequent snow regime. Runtime remains non-blocking.

## Budget and working order

The [last ledger](../20261217-native-snow-depletion-001/package.md#published-result--061345-utc)
closed at 5.0794 active hours and 35.6768 cumulative. No unused hours roll
forward. Proposed new ceiling on execution is **eight active hours** including
review, correction and validation. This is an effort limit, with no billing
estimate. Apply [bounded execution](../../standards/bounded-agent-execution.md).
Record UTC start/end, active deltas, waits, assignments, cumulative effort,
remaining hours, results and next decision here. Count parallel wall time once.
Reassess every 60 active minutes or two failed cycles. At four hours without
functional progress record feasibility and change approach. At eight stop
implementation, preserve source and evidence, and report remaining work.

| Active hours | Outcome |
| --- | --- |
| 0–1 | Freeze the continuation, exercise uninterrupted execution and expose the missing restart path |
| 1–4 | Amend authority, implement checkpoint and fresh-process restore, demonstrate no replay |
| 4–6 | Complete transaction, independent trajectory, corruption, interrupted write and retry checks |
| 6–8 | Reserve for independent fix verification, full regression and disposition |

Start independent numerical work in the first interval. Allow one baseline
per case and one run per distinct corrected candidate plus required
refinement, restart, compatibility and negative controls. Document any
evidence failure before repeating unchanged work.

## First execution

Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Check nearest
instructions before edits. Preserve unrelated changes and the previous
environment pin. Record actual HEAD, input and executable hashes, intended
surfaces and scientific protocol before measurement.

```bash
cd /workdir/openWEPP-ecohydrology-reset
git status --short --branch --untracked-files=no
git rev-parse HEAD
old=docs/work-packages/20261217-native-snow-depletion-001/artifacts
may=$old/may-candidate-r9/run
(cd "$may" && sha256sum -c <<'SUMS'
a2ebbbd73023d27fd8251c2056cd70439d799a0a818b80775fc82961ed78eaa0  case.run
9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75  full-may-control-v2.json
8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc  native-days/20240501/lane-000/day-1.json
SUMS
)
```

Create a new complete supplied V2 input in a separate directory. Preserve
the May 1 seed, weather, dates, receipts and all physical operands. The
two-day file and its manifest necessarily have new input digests. Freeze
the full sequence before either arm starts. Never append to a qualified
one-day run or import its output as initial state.

No matching May 2 file was identified in the tracked inputs. Check available
sources first. Use validated consecutive forcing where available. Otherwise
authorize an explicitly modeled, plant-free cold continuation for the restart
experiment under the existing forcing and caloric rules. Predeclare its
source, assumptions, physical rationale, calendar, identities and expected
domain before running. Generate all requests, receipts and radiation under
canonical checks. No relabeling old receipts, tuning after results, or claim
of observed May 2 conditions. Keep unsupported real weather failures visible.
The contract and implementation must work by regime, without date branches.

Set `case_dir` to the new clean directory with case.run and its supplied
input. Use separate empty publication roots for each arm. Run the baseline
before changing the execution path.

```bash
tools/dev/develop bash -eu -c '
  tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
  bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
  sha256sum "$bin"
  "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
' bash "${case_dir:?set case_dir to the independent two-day run directory}"
```

## Implementation and acceptance

1. **Authority and failure first.** Trace SC-NATIVEGROUND-001 revisions
   27–28 and the current occupied cold and phase amendments, SC-NATIVEPARAM-001
   all-days admission, SC-SNOWCOVER-001 and affected hydraulic, caloric,
   publication and plant-free contracts. Extend canonical authority for
   supplied restart before production changes. Specify schema, trust source,
   commit point, rollback and errors. Add derived failing tests and record
   pre-edit gates. Keep dry RME and ordinary no-restart interfaces compatible.
2. **Export actual committed state.** Inspect orchestrator
   `direct_runtime/00_core_frames.rs`, `03_executor.rs`, the consumer codec
   and `supplied_native_contract.rs`. Inventory every future-read field.
   Preserve exact soil, litter, snow mass, heat, age, cover/history, prior
   drainage, hydraulic references, stress, cursors, consumed receipts and
   pending obligations. Bind the complete qualified job, lane, versions,
   optical assets and prior output. Exclude transient solver trials.
3. **Restore safely.** In runner `hillslope/supplied_native_runfile.rs` and
   publication code expose documented stop-after-commit and resume operations.
   Require an independently retained digest and verify the committed prefix,
   runfile and entire supplied input including future days. Requalify all
   days and bind restored state to the fresh private run seal only after
   every check passes. Never serialize pointer identity, bypass seal checks,
   trust embedded hashes alone or fall back to initialization. Keep existing
   snapshot checks and final manifest completeness. Partial runs must not
   advertise successful completion.
4. **Prove equivalence.** Exercise the real library and standalone CLI.
   Require two days, 96 ordered clocks, identical authoritative state and
   daily bytes across uninterrupted and fresh-process arms. Compare manifest
   semantics with predeclared path or invocation differences. Verify day one
   remains untouched. Instrument a test observer to prove zero replayed day-one
   solver calls, correct first resumed interval and exact single consumption
   of the last endpoint. Check all prior protected outputs and original May
   standalone bytes. Test a second distinct qualified binding.
5. **Failure and retry.** Mutate digest, schema, state, cursor, history,
   profile, area, future forcing, seals and publication inventory. Reject
   stale, skipped, duplicate, foreign and malformed records before mutation.
   Exercise interruption around checkpoint, day and manifest visibility,
   late day-two failure, retry from the same checkpoint and completed-run
   replay. Preserve prior committed bytes. No orphan, duplicate transfer,
   lost progress or silent restart. Distinguish an interrupted process from
   an ordinary returned error in the evidence.
6. **Independent science.** Freeze field lineage, units, signs, areas,
   denominators, authoritative and diagnostic roles before edits. Extend
   the [independent reference](../20261217-native-snow-depletion-001/artifacts/independent-audit/)
   from its own carried state. Reuse verified day-one evidence only after
   matching physical inputs and results. Independently propagate day two
   and reconstruct receiver, layer, daily and two-day balances, gross fluxes,
   paired heat and water and history. Include alias and cancellation mutations.
   Retain all canonical tolerances, refinement and magnitude checks. Neither
   agreement between runs nor a producer-seeded audit can establish correctness.

Preserve the qualified 0 < f ≤ 0.1 occupied domain and all C3 exclusions.
No new physics, arbitrary clipping, relaxed tolerances, fallback chains,
fixture selectors, forced disappearance, exact-end search or default switch.
If new physics blocks the sequence, preserve the typed failure, qualify
independent in-domain restart work and report unmet criteria separately.
No empirical calibration or general forcing claim.

## Review, validation and disposition

Critical change. Execute [applicable commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
against the actual base and contract paths. Include A0/A1/A3, units, binding,
schema, authority, anti-evasion and auth11 checks, focused codec, Direct,
reader and CLI tests, fmt, strict Clippy, doctests, applicable security
checks and immediate full workspace correctness. Freeze HEAD, index and
source throughout each full run. Retain the ten inherited dependency
findings as adoption/release holds until verified closed.

Use independent primary Rust/science and secondary QA reviewers, distinct
from designers and implementers. Require reviewer verification of fixes,
including trust boundaries, physical equivalence and failure recovery.
Record exact source, inputs, commands, results, findings and dispositions.
Reconcile terminal diff. No PASS with missing required evidence. Commit
and push qualified work. On HOLD preserve recoverable source and first
failure. Report ordinary restart, physical coverage and adoption separately.
Update the [roadmap](../../ROADMAP.md#functional-model-recovery) from evidence.

**First action on execution** is verifying May and freezing the two-day job.
