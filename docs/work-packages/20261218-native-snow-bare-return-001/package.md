# Complete the frozen snowy two-day job through cold snow depletion

## Principal decision, 2026-12-18

**Ready for execution. Implementation NOT RUN.** Deliver both days of the
existing modeled job through uninterrupted Direct, ordinary CLI and a
fresh-process restart. Require 96 accepted clocks, independent physical
reconstruction, readable daily balances and safe failure recovery. Resolve
the transition from resolved snow to snow–litter contact. Whether the
snow disappears is an outcome of the energy balance. No forcing changes.

### Review of the previous execution

**Static evidence review at main 804e40964.** The
[restart implementation](../20261217-native-snow-restart-001/package.md#executed-disposition-2026-12-18-utc)
passed [correctness](../20261217-native-snow-restart-001/artifacts/review-correctness/review.md)
and [QA](../20261217-native-snow-restart-001/artifacts/review-qa/review.md)
for restart mechanics. The dry job completes, seven interruption boundaries
work and the two snowy arms preserve identical day-one bytes. The
[full regression](../20261217-native-snow-restart-001/artifacts/validation-final/full.log)
passed 3,025 with 41 skips. The snowy resume failed after 2.862 s wall
and 2.859 s user CPU. That is prefix cost. Runtime remains non-blocking.

The [independent 10 s and 3 s arms](../20261217-native-snow-restart-001/artifacts/independent-audit/composite-thermal-support-failure.md)
agree on the first unsupported clock, ordinal 52. After 51, tile ice S is
0.02035088571133243 kg/m² and cover f is 0.019367890952278866. S/f is
1.0507538358965152 kg/m². The first rejected samples are just below 1,
with snow near 269.70 K and litter near 274.13 K. Those samples do not
locate the event. The existing resolved solver's `collapse` requires zero
initial snow enthalpy. This cold trajectory cannot inherit that draining
solution. Preserve restart mechanics and the optical lower bound. Locate
the first physical transition and carry the actual signed heat through it.

## Execution budget and direction

The [prior ledger](../20261217-native-snow-restart-001/package.md#published-result--101723-utc)
closed at 3.8899 active hours, 39.5667 cumulative. No rollover. Proposed
ceiling when commissioned is **eight additional active hours** inclusive
of implementation, independent work, correction and validation. This is
an effort limit, with no dollar estimate or automatic extension.

| Active hours | Required progress |
| --- | --- |
| 0–1 | Verify controls, freeze predicates, reproduce and independently bracket the event. Determine the receiving energy budget. |
| 1–3 | Amend and review authority, derive failing tests and implement the cold transition. |
| 3–6 | Run the actual second day early. Complete the required continuation, publication, independent trajectory and rollback checks. |
| 6–8 | Reserve for corrections, regression, reviewer verification and disposition. |

Follow [bounded execution](../../standards/bounded-agent-execution.md).
Record UTC start/end, active increments, waits, assignments, cumulative
effort, remaining hours and next decision here. Count concurrent time once.
Reassess after two unsuccessful cycles or 60 active minutes. At four hours
without a new end-to-end result record the first failure and revised
approach. At eight stop implementation and preserve recoverable work.
Start the independent reference immediately. Use bounded writers on
disjoint surfaces. Begin review as soon as a coherent change is available.

## Start here

Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md),
[solver standard](../../standards/numerical-solver-architecture.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Discover
nearest instructions before edits. Use the reset worktree. Preserve unrelated
work, the retained environment pins, inputs, controls and failed references.
Start from committed code. Record actual base, touched paths, asset and
binary hashes, authority and scientific predicates before measurement.

```bash
cd /workdir/openWEPP-ecohydrology-reset
git status --short --branch --untracked-files=no
git rev-parse HEAD
old=docs/work-packages/20261217-native-snow-restart-001
(cd "$old/artifacts/final-cli" && sha256sum --quiet -c SHA256SUMS.txt)
(cd "$old/inputs" && sha256sum -c <<'SUMS'
77a92e57783fb6d44542d2c622d5bc1848eaccecd9ec7ee76afa22d603fa56a3  case.run
d8b9a3a554e513ba73308418f36c455d3ee9c6601af65e7865cc8e7f4b6d4012  two-day-modeled-v2.json
SUMS
)
```

Run in the same shell after verifying checksums. Use a fresh root per
candidate. Capture exit codes and both streams even on expected failure.

```bash
(
  set -eu
  run=$(mktemp -d)
  echo "$run"
  cp "$old/inputs/"{case.run,two-day-modeled-v2.json} "$run/"
  tools/dev/develop bash -eu -c '
    tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
    bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
    sha256sum "$bin"
    "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
  ' bash "$run" >"$run/cli.log" 2>&1
)
```

Expect CLIHILL-E-021 / NG-E-003 on the baseline with day one intact.
Use the [stop and resume instructions](../20261217-native-snow-restart-001/package.md#reproduce-without-editing-rust)
in a separate root with these same snowy files and run ID 20240501.
Trust only the separately retained checkpoint-ready receipt. Preserve
the historical failure. Allow one baseline, one execution per distinct
corrected candidate plus required comparison, refinement and fault arms.
Record the cause before repeating unchanged work.

## Scientific scope and acceptance

1. **Authority before code.** Review SC-NATIVEGROUND-001 revisions 18–19,
   24, 36–44, SC-SNOWENERGY-001 suspension, SC-SNOWCOVER-001 history,
   SC-LANDSURFACEENERGY-001, SC-NATIVEPARAM-001 and affected litter,
   caloric, hydraulic and publication contracts. Inventory reachable
   regimes and writers. Author necessary bounded amendments for cold
   suspension, receiver, remaining time and reporting. Trace new equations
   and guards to sources. Review predicates and freeze the independent
   protocol. Add derived failing tests and capture pre-edit gate evidence.
2. **Resolve the crossing.** Trace `native_ground/resolved.rs`,
   `resolved/solver.rs` and `resolved/raw_optics.rs`. Independently find
   the first time S = f × 1 kg/m² using accepted elapsed geometry.
   Distinguish a rejected trial from a physical event. Check competing
   melt, deposition and clock boundaries. Keep one adaptive controller.
   Establish the one-sided endpoint without positive-duration optical
   exchange at or below suspension. No extrapolation, clipping, temperature
   reset, mass deletion, tolerance changes or fallback solver. Cover
   above/equal/below, no crossing, interior and exact-boundary vectors.
3. **Account for residual snow.** At contact reconstruct litter water,
   ice, liquid, capacity and signed enthalpy together with snow mass,
   cold content and history. Apply the reviewed common-node balance.
   Compare available combined heat against the full melt requirement
   before division. If exhausted, pair the heat debit including cold
   content with meltwater and enthalpy credit exactly once. Advance bare
   ground only over the remaining duration. If ice survives, no bare
   interval is admissible. Develop and independently qualify the minimum
   source-backed unresolved continuation needed by this job, including
   refreeze or later exhaustion if reached. Until qualified, reject
   atomically and retain HOLD. Preserve distinct ice heat capacities,
   vapor direction, contact signs, age, cover completion and next-clock
   drainage. Admit the right endpoint exactly once. Check capacity,
   insufficient heat, zero duration and failed receiver rollback.
4. **Finish the job.** Integrate through the Direct owner, daily sink,
   supplied runner and public reader. Preserve issued V1/V2/V3 schemas
   and golden bytes. Version any incompatible event representation before
   emitting it. Keep day-one SHA-256
   `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.
   Require identical uninterrupted/resumed daily bytes and day manifests,
   final-manifest comparison under the existing exclusions, zero replay,
   correct final cursor and one complete run. Exercise interruption and
   late failure after the transition, retry from the trusted checkpoint,
   orphan checks, completed replay rejection and the prior dry control.
5. **Independent physical proof.** Extend the [frozen protocol](../20261217-native-snow-restart-001/artifacts/independent-audit/protocol.md)
   and [reference](../20261217-native-snow-restart-001/artifacts/independent-audit/two_day_carried_reference.py)
   in a new working copy. Propagate both arms from supplied initial state,
   without checkpoint, production trajectory or published state seeds.
   Verify event time independently to 1e−6 s, carry through clock 95 and
   retain all canonical refinement, scale, 1e−9 kg/m² and 1e−6 J/m²
   predicates on their applicable supports. Freeze field lineage, units,
   signs, denominators, area, source and diagnostic status before edits.
   Reconstruct layers, transfers, each day and the two-day balance from
   independent operands. Reject wrong area, cancellation, duplicate
   contact, skipped time, rates as totals and stale history. Report worst
   discrepancies, final stores, fluxes and the user's reproduction commands.

This is a modeled continuation. No empirical calibration, new forcing
search, broader optics campaign, arbitrary exact-end search, C3 expansion,
performance campaign, multi-OFE routing or default switch. General refreeze
and full-cover claims require separate evidence. If another regime blocks
completion, retain the first failure, complete independent in-scope work
and report the two-day objective on HOLD.

## Validation and handoff

Critical increment. Use the [existing commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with actual base and affected contracts. Run focused physical, mutation,
Direct, output and restart tests, A0/A1/A3, binding, unit, schema, authority,
anti-evasion and auth11 checks, fmt, strict workspace Clippy, doctests,
applicable security checks and immediate full workspace correctness. Freeze
source, HEAD and index during each full run. Keep ten inherited dependency
findings visible as adoption/release holds until verified resolved.

Require independent Rust/science and QA reviewers separate from authors
and designers, with same-reviewer fix verification. Retain identities,
commands, results, findings, raw evidence and terminal diff reconciliation.
No PASS with unmet requirements. Commit and push qualified work. On HOLD
preserve a verified recoverable candidate and the next decisive test.
Update the [roadmap](../../ROADMAP.md#functional-model-recovery) from results.

**First action** is source and input verification followed by the unchanged
baseline and independent contact-energy assessment.
