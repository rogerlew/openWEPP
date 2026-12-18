# Resume a supplied hillslope job across a snowy midnight

## Executed disposition, 2026-12-18 UTC

**Restart mechanics qualified; original full snowy two-day objective HOLD.**
The complete dry, plant-free V2 control finishes through the real CLI both
uninterrupted and after a new-process day-one restart. Daily sink and day
manifest bytes match exactly; final-manifest differences are restricted to
invocation, invocation time and run-root paths. The supplied snowy job commits
the original May day unchanged, resumes without day-one replay, and fails at
the same existing covered-mass support boundary on day two. No forcing was
tuned after that physical result, no optical support was expanded, and no
default was switched. Adoption/release also remains HOLD on the ten inherited
dependency findings. Runtime remains non-blocking for this recovery scope.

The final executable is SHA-256
`1072eaf9dc736b5f0cbacd06b775e698162eac6ba8fdb2c16a284b34a1608ef9`.
The validated substantive source/authority/test cut, before these documentation-only disposition edits, is `5ea2a782cfbea4e3a2d7946cebf15f9add1fb3f4c755a290a6a5c7dd73518d65`
on base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d`.
[Exact commands/results](artifacts/final-cli/commands-results.json),
[comparison](artifacts/final-cli/comparison.json), and
[checksums](artifacts/final-cli/SHA256SUMS.txt) retain all final CLI arms.
Dry two-day uninterrupted execution took 0.505 s wall / 0.452 s user CPU;
fresh-process day-two resume took 0.400 s wall / 0.371 s user CPU. Snow day-one
stop took 16.581 s wall / 16.556 s user CPU; the resumed failing prefix took
2.862 s wall / 2.859 s user CPU. These are process measurements, not a claim
that the snowy two-day job completed.

| Acceptance | Disposition and evidence |
| --- | --- |
| Complete in-domain restart mechanics | PASS: dry control; real Direct/RME compatibility and standalone CLI continuation; exact daily bytes and protected prefix. |
| Process interruption and trust | PASS: seven real child-abort boundaries, separately captured pre-envelope digest, fresh-process recovery; day/clock and endpoint observers; canonical semantic tampering and no-write checks. |
| Returned failure/retry and finalization | PASS: same-checkpoint snowy typed failure twice; resumed final-manifest stage/install faults, exact retry, and completed-run replay rejection before solver calls. |
| Original snowy 96-clock completion | HOLD: independent 10 s / 3 s propagation and production reach the existing strict covered-mass >1 kg/m² boundary at clock 52. No complete day-two snowy state or balance is claimed. |
| Full snowy independent science | HOLD: the retained reference is failure characterization, not completed two-day closure or alias/cancellation qualification. |
| Terminal correctness | PASS: 3,025 tests, 41 inherited skips; strict workspace Clippy, fmt, doctests, A0, binding exposure, units, anti-evasion and auth11. |
| Security/adoption/default | HOLD: cargo-deny retains ten inherited advisory/yank findings; bans/licenses/sources pass. No release or default promotion. |

[Primary review](artifacts/review-correctness/review.md) and
[secondary QA](artifacts/review-qa/review.md) record independent findings and
same-reviewer fix verification. [Final validation](artifacts/validation-final/)
retains commands, exits, logs and the exact source seal. The first full run
(3,022 pass, one ordinary-orphan regression, 41 skips) and first Clippy failure
remain under [validation](artifacts/validation/); both were corrected without
weakening the old publication assertion.

### Reproduce without editing Rust

Use a new empty run directory. The example below is the qualified completing
dry control. Keep `stop.stderr` outside the publication directory: its flushed
`openwepp.supplied-native-checkpoint-ready-v1` record is the independently
retained trust receipt. Never derive the expected digest from the checkpoint,
marker or envelope that is being admitted. A missing receipt is not permission
to bypass trust validation.

```bash
cd /workdir/openWEPP-ecohydrology-reset
export OPENWEPP_TASK_ID=restart-prefix
tools/dev/develop tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
bin=/workdir/.cache/openwepp/targets/restart-prefix/release/openwepp-cli-hill
pkg=docs/work-packages/20261217-native-snow-restart-001
run="$PWD/$pkg/runs/dry-restart-example"
mkdir -p "$(dirname "$run")"
mkdir "$run"
cp "$pkg/inputs/in-domain-control/case.run" "$pkg/inputs/in-domain-control/input.json" "$run/"
"$bin" --run-dir "$run" --run-file case.run --output-dir "$run/output" --policy compat --supplied-native-stop-after-commit > "$run.stop.stdout" 2> "$run.stop.stderr"
checkpoint="$run/native-days/2026121701/lane-000/day-1.restart.json"
digest=$(.venv/bin/python -c 'import json,sys; print(next(json.loads(s)["checkpoint_sha256"] for s in open(sys.argv[1]) if s.startswith("{") and "checkpoint-ready-v1" in s))' "$run.stop.stderr")
"$bin" --run-dir "$run" --run-file case.run --output-dir "$run/output" --policy compat --supplied-native-resume "$checkpoint" --supplied-native-checkpoint-sha256 "$digest" > "$run.resume.stdout" 2> "$run.resume.stderr"
```

The partial stop has no successful final run manifest. After resume, read
`native-days/2026121701/lane-000/day-{1,2}.json` and
`output/openwepp_hillslope_run_manifest.json`. Keep all checkpoint, envelope,
stage, marker, input and committed-prefix files together. Recovery after
process loss uses the same command and independently retained receipt even if
a component checkpoint file is absent; the envelope contains its exact bytes.
A completed run rejects a further resume. The supported threat model includes
malformed/foreign/symlink records and process loss; it does not claim hostile
concurrent filesystem mutation resistance or machine power-loss qualification.

For the snowy experiment use the frozen `inputs/case.run` and
`inputs/two-day-modeled-v2.json` instead, and checkpoint run ID `20240501`.
Resume and one retry intentionally return `CLIHILL-E-021` / `NG-E-003 generic
cold optical response`; the original day-one sink remains SHA-256
`8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.
The exact baseline, stop, resume, retry and completed-replay commands are in
the retained command record above. The final comparison script is
[cli_compare.py](artifacts/validation-final/cli_compare.py).

The source, inputs and compact evidence are retained in this worktree for
scoped publication. The executable remains under the package-owned
`restart-prefix` target; principal retains it and package pin
`native-snow-restart-20261217` on environment
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`.
The existing `native-snow-depletion-20261217` pin is preserved. Retention lasts until a fresh-checkout
reproduction or successor qualification supersedes this custody. No cleanup
or cache deletion was performed.

## Preparation decision, 2026-12-17 Pacific (historical)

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

## Execution ledger

**2026-12-18T06:24Z–06:31Z (active 0.1167 h; cumulative 35.7935 h; remaining 7.8833 h).**
Implementation began from `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` (clean tracked
tree) with normative baseline `/workdir/wepp-forest_260430_baseline` at
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70`.  The frozen May r9 inputs verify:
`case.run` `a2ebbbd73023d27fd8251c2056cd70439d799a0a818b80775fc82961ed78eaa0`,
`full-may-control-v2.json` `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`,
and committed day one `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.

Intent is implementation of supplied V2 cold-state restart, not calibration;
`science_implementation_status=NOT_IMPLEMENTED`,
`calibration_evidence_status=NOT_APPLICABLE`, and
`identifiability_status=NOT_APPLICABLE`.  The frozen protocol requires the
complete two-day V2 document, independent runfile and supplied-input SHA-256
expectations, no-replay continuation at interval 49, and the existing
`1e-9 kg m^-2` / `1e-6 J m^-2` closure bounds.  No two-day result has run.

Static pre-edit finding: the V2 runner preflights all days but constructs a new
frame and loops from zero; the only existing midnight codec is deliberately
RME-scoped, while its V2 qualification uses an in-memory `Arc` pointer seal.
Thus a fresh process cannot restore the qualified cold owner without replay or
trust-boundary violation.  May-1 GFS reaches 2024-05-02T00:00Z, but no matching
supplied May-2 packet was found; the continuation remains an explicitly
modeled, plant-free `ASSUMED_FOR_EXECUTION` candidate pending authority and
input freeze.  Next: amend canonical supplied-restart authority, then construct
and hash the complete two-day input before baseline execution.  Independent
reference work is assigned separately under
`../20261217-native-snow-depletion-001/artifacts/independent-audit/`.

**2026-12-18T06:31Z–06:44Z (active 0.2167 h; cumulative 36.0102 h; remaining 7.6665 h; reassessment).**
The first modeled input candidate (`169e08387ef214ca15d75f08f11d4fdc9e5969f86251164fd3ac4be20aab0f6a`) is retained at
`artifacts/failed-input-wb14-identity.json`: independent admission correctly
rejected its stale day-zero WB14 identity before propagation. The next candidate
(`b9d33316dfc9f381365fbaf77c2c5f6e2909a88a64c09fc28cd6438e7e7549a9`) is retained at
`artifacts/failed-input-rain-consistency.json`: runner preflight rejected an
invalid `terminal_packet:true` day-two request, also before physics. An earlier
CLI attempt independently caught the case-run schema typo (`CLIHILL-E-010`).
These are construction/admission defects, not scientific feasibility failures;
no production source changed and no unchanged candidate was rerun. Corrected
generator semantics now keep day-two endpoint receipts null, all `terminal_packet`
values false, day-two WB14/root identities current, and change only diffuse VIS
shortwave by `+0.1 W m^-2`; the modeled continuation remains plant-free
`ASSUMED_FOR_EXECUTION`, not observed weather. The independent reference is
assigned in this package's `artifacts/independent-audit/` (prior-package audit
is source-only). Next: freeze/re-preflight the corrected input, then execute
the changed uninterrupted baseline.

**2026-12-18T06:44Z–06:49Z (active 0.0833 h; cumulative 36.0935 h; remaining 7.5832 h).**
Final input `inputs/two-day-modeled-v2.json` is frozen at SHA-256
`d5fab49612edf6e8a993b0a0e3389460f90a4af1d44e414393f34e44bd5c3058`.
Its local input preflight and independent canonical V2 admission PASS (96
clocks, ordinals 0--95 and correct 47→48 midnight succession). The exact
pre-edit release binary is
`/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3/release/openwepp-cli-hill`,
SHA-256 `dcc2107a378b6cdbde3a05c7e23e5987ed47b48ebb030fc82820dc8d3ad6fb67`.
The prescribed uninterrupted CLI baseline from
`/tmp/openwepp-native-snow-restart-baseline-final` fails before restart work at
day two: `CLIHILL-E-021 ... native-ground initial-column admission failed:
NG-E-003 generic cold optical response`. This is a production optical/domain
failure, not checkpoint/schema/fresh-process failure. The independent
carried-state 10-s/3-s calculation is in progress and reads no checkpoint or
publication. Bounded diagnosis continues; required restart implementation and
all equivalence/retry/review acceptance remain open.

**2026-12-18T06:49Z–07:12Z (active 0.3833 h; cumulative 36.4768 h; remaining 7.1832 h).**
Final copied-forcing input is SHA-256 `d8b9a3a554e513ba73308418f36c455d3ee9c6601af65e7865cc8e7f4b6d4012`;
independent V2/radiation admission PASS. Its unmodified production baseline
commits day one then fails day two with the existing typed generic-cold optical
failure. A temporary diagnostic rebuild located the inner cause as covered-mass
support; that diagnostic source was restored exactly (no persistent runtime
instrumentation). Independent 10-s/3-s reference likewise stops at clock 52
after clock 51, at `S=0.02035088571133243 kg m^-2`,
`f=0.019367890952278866`, `m=S/f=1.0507538358965152 kg m^-2`, and
`H=-85.06466249097059 J m^-2`, with no drainage/rain/root flow. It is an
unresolved low-mass phase/support boundary, not a restart result. The principal
directed that forcing remain frozen; no tuning or physics extension was made.

Codec inventory confirms why a real fresh-process restart remains pending:
`NativeGroundConsumer::serialize_checkpoint` currently rejects both
`generic_cold_cover` and `occupied_snow_event`; the RME-only Direct codec also
rejects supplied binding/GenericCold seal. A correct V2 codec must add canonical
serialization/restore of exact cover/history cursor, occupied material/heat and
receipt lineage, plus whole-input requalification and fresh seal installation;
it cannot use the existing bare/RME checkpoint or reconstruct from a sink.

**2026-12-18T07:12Z–07:13Z (active 0.0167 h; cumulative 36.4935 h; remaining 7.1665 h).**
Consumer checkpoint milestone: `NativeGroundConsumer` now emits V2 custody and
continues to accept V1 bare records. It carries generic endpoint lineage,
complete selected-regime cover including exact `N`, and only a `GenericCold`
occupied event. Restore rebuilds the cover through its constructor and snow
through the sealed external receipt re-admission gate, then compares every
derived layer/partition coordinate before owner construction. Unsupported cover
export, altered `N`, receipt witness, and material fields reject. The new
public meteorology receipt checkpoint is mapped by SC-PRECIPCALORIC-001
revision 6. Focused check/round-trip/mutation tests PASS; full strict Clippy is
not yet PASS because `NativeGroundGenericColdEndpointSeal` now exceeds the
large-variant threshold and needs a scoped layout correction. Rev44 now defines
a marker-last staged commit/recovery order and requires resumed day-two/final
manifest equivalence plus the frozen d8 typed-failure/prefix proof. Next:
independent consumer review, then Direct/runner integration.

**2026-12-18T07:13Z–07:17Z (active 0.0667 h; cumulative 36.5602 h; remaining 7.0998 h).**
The independent consumer review found and the implementation corrected three
blocking custody defects: bare V1 reserializes as canonical V1 (so the RME
byte comparison remains valid), V2 rejects omission of any V2 custody field
despite serde defaults, and an occupied event requires its exact event and
receipt lineage members. Evolved GenericCold snow is reconstructed as checked
current custody after separately re-admitting the original receipt; it no
longer replays the arrival constructor. Focused `cargo check` and V2 occupied
round-trip plus bare-V1 compatibility tests PASS. The reviewer still requires
later-clock/day-terminal round-trip and broader endpoint/omission mutation
coverage; Direct/runner integration remains open.

**2026-12-18T07:17Z–07:34Z (active 0.2833 h; cumulative 36.8435 h; remaining 6.8165 h).**
Implemented supplied-V2 Direct checkpoint/export/restore and runner stop/resume
operations. Resume requires an independently passed canonical checkpoint
SHA-256, marker/prefix hash checks, complete V2 requalification and fresh seal
installation; it preserves receipt lineage and binds the restored cover cursor.
Release execution stopped after actual day one and a new CLI process resumed to
the frozen day-two `CLIHILL-E-021` / `NG-E-003 generic cold optical response`
at the expected physical boundary, without writing a second day-one file.
Runner check PASS. Separate Direct optical-asset identity projection and
remaining review/test coverage are still required before acceptance.

**2026-12-18T07:34Z–08:02Z (active 0.4667 h; cumulative 37.3102 h; remaining 6.3498 h).**
The independent copied mechanics control is frozen at
`inputs/in-domain-control/input.json`
`6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47`
and `case.run`
`1374d4163104d724487ea36f48b7b5d85b170465337746a55009906e66b11146`.
Independent source preflight reports 96 V2 clocks (`0..95`). The release CLI
binary was built at
`/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3/release/openwepp-cli-hill`
(final SHA-256 `b692ea808441b062243fa6a52207819595f476af0aafd07e9c76b128591028c1`).
Uninterrupted and stop/new-process-resume arms completed the two supplied days;
all four authoritative daily files are byte-identical (day 1 result
`4849770a...c215`, day 1 manifest `14856218...5667`, day 2 result
`e4d50644...c9b9`, day 2 manifest `8845e604...1a67`). Final-manifest checksum
values and semantic fields agree; invocation/path metadata differs as
predeclared.

The first completing resume exposed `NG-E-001 native-ground checkpoint v2
custody fields`: V2 had omitted canonical empty/null custody fields under
serde skip rules. The correction serializes all three V2 fields and removes
them only for canonical V1; restore now rejects V2 omission and V1 field
injection. Added focused runner regressions for full stop/fresh-frame resume,
markerless transaction recovery, foreign checkpoint digest rejection before
day-two mutation, and injected test-only interruption after staging, after
sink link, and before marker. All focused runner tests PASS. A broad native
ground unit selection has one pre-existing/unrelated current-cut failure:
`snow_deposition_blocks_every_unjoined_owner_entry_and_preserves_custody`
expects `Unsupported("occupied snow clock")` but receives
`Unsupported("occupied snow checkpoint scope")`; it is retained visible.
The direct optical-asset identity and exact independently-derived
endpoint/rain-prefix binding findings remain open, as do required critical
full regression, clippy and reviewer fix verification; overall package remains
HOLD.

**2026-12-18T08:02Z–08:18Z (active 0.2667 h; cumulative 37.5769 h; remaining 6.0831 h).**
Direct restart custody now serializes and rechecks both engine optical asset
identities (V1/V2 basis id, SHA-256 and byte length), derives the exact
committed endpoint event/receipt prefix from the requalified cold run, and
compares it against restored consumer lineage. The runner derives the prior
rain-receipt set from the freshly qualified envelopes and Direct rejects a
checkpoint whose sorted custody set differs. `cargo check -p openwepp-runner`
and the stop/fresh-frame/markerless regression PASS. Restored non-GenericCold
occupied-clock guard precedence makes
`snow_deposition_blocks_every_unjoined_owner_entry_and_preserves_custody`
PASS without widening checkpoint scope. Real CLI arm files are retained at
`artifacts/dry-cli-control/` with SHA list
`653bbf9725e548bf231a3564f9cd6ad1ad4d20c296af5fd836ba4d88a5f9ce6c`.
The present interruption hooks return a typed error in-process; they are not
yet a genuine subprocess abort proof. Expanded mutation matrix, true process
loss/no-replay observer, critical gates and reviewer re-verification remain
required; HOLD remains.

**2026-12-18T06:24Z–08:38Z (active 2.2333 h; cumulative 37.9101 h; remaining 5.7667 h; reconciled).**
Hardening on dirty source based at
`24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` added an export-side binding of
the committed qualified-day identity (`day_interval_id = ordinal + 1`), so a
caller cannot mint a checkpoint whose cursor is valid but whose day identity
cannot restore. The frozen historical consumer V1 wire at
`artifacts/legacy-v1/native-ground-checkpoint-v1-rme-midnight.json`
(`57181f46945a149578b43678532d3a3fc55c7ed2229f768c39c218480401623b`)
now traverses real Direct/RME restore and day-two continuation, PASS.

The seven true subprocess-abort boundaries now retain one uninterrupted control
and assert protected pre-resume bytes, both daily result/manifest bytes, and
permitted final-manifest semantics after each fresh-child recovery. A
post-success endpoint observer records the two real endpoint consumptions
(47 then 95), not just daily dispatch. Focused runner abort matrix PASS; the
frozen V1 Direct/RME restore PASS; `cargo fmt` and focused strict Clippy for
runner/orchestrator PASS. A0 admission is PASS after adding the missing atomic
authority bindings for the meteorology manifest and restart CLI. Remaining
mandatory evidence is the full negative mutation matrix (schema/state/cursor/
history/profile/area/future forcing/seals/inventory and poisoned stages,
envelopes, symlinks, all with no-write proof), shared prefix reconstruction
deduplication, and the one final common-binary CLI arm/reproducible checksum
receipt. Full workspace gates and dual fix verification remain orchestrator
work; snowy d8 remains HOLD at the retained covered-mass domain failure.

**2026-12-18T08:38Z–08:52Z (active 0.2333 h; cumulative 38.1434 h; remaining 5.5334 h).**
Marker-present and markerless recovery now call one
`qualified_restart_prefix_ids` reconstruction over the freshly qualified
common document. The new retained mutation evidence exercises re-sealed
checkpoint schema, cursor, area binding, stress/profile, optical seal, receipt
inventory, and consumer-byte mutations; each rejects before day two/final
manifest publication while retaining the committed day-one pair. Separate
negative controls PASS for changed future supplied bytes, a poisoned markerless
sink stage, and a marker symlink, again with no day-two/final write. Focused
negative-path tests PASS and focused strict Clippy for runner/orchestrator
PASS after the final source cut. The full final CLI same-binary receipt,
critical workspace gates, and required independent fix verification remain
open; the frozen d8 physical result remains HOLD.

**2026-12-18T08:52Z–09:21Z (active 0.4833 h; cumulative 38.6267 h; remaining 5.0501 h).**
The frozen full-correctness first failure (`3,022 pass; 1 fail; 41 skip`) and
full-Clippy findings remain retained under `artifacts/validation/` unchanged.
Post-freeze correction began: ordinary `publish_native_day` again rejects an
orphan result/manifest pair, while only the markerless restart branch invokes
the new explicit authenticated orphan-recovery entry after Direct custody
restore. Existing ordinary-orphan and markerless-recovery focused tests PASS.
Resume now rejects a present regular final manifest before checkpoint restore or solver dispatch
or solver dispatch. This is an in-progress correction cut: canonical semantic
mutation probes, late-failure/retry rows, resumed-final-manifest fault rows,
and the meteorology test refactor remain open; do not treat this paragraph as
a new source freeze or supersede the retained full-run first failure.

**2026-12-18T09:21Z–09:47Z (active 0.4333 h; cumulative 39.0600 h; remaining 4.6168 h).**
The correction cut is source-freeze ready. The completed-run pre-solver guard,
authenticated-only orphan recovery, same-checkpoint late-failure and
final-publication retry rows, and the meteorology receipt-checkpoint test split
are present. The canonical mutation matrix now changes raw checkpoint tokens
without changing outer field order; for consumer state it rewrites only the
encoded `consumer_checkpoint` byte-vector value. It re-seals the marker digest
and proves no day-two/final writes after rejections for schema, cursor, area,
context ordinal, receipt inventory, hydraulic profile, actual consumed-history
lineage, plant stress, the optical asset seal, and a syntactically valid but
calorically inconsistent consumer thermal state. Each case asserts its observed
typed rejection boundary. `cargo fmt`, the focused matrix test, and workspace
strict Clippy PASS in
`artifacts/focused-canonical-semantic-mutations-freeze-2.log`; `git diff --check`
also PASS. The retained 3,022/1/41 frozen full-correctness first failure is not
replaced by these focused checks; broad exact-head validation and independent
re-review remain orchestrator work.

## Terminal validation and publication ledger

**2026-12-18T06:24Z–10:16:19Z: 3.8720 active hours; cumulative 39.5488; 4.1280 hours remaining.**
Conservatively charged elapsed wall time once, including parallel agents and all waits; no excluded pure wait is claimed. Implementer assignments were sequential sole-writer blocks; independent numerical extraction and the two distinct reviewers ran in parallel where useful. Root retained integration, validation and publication authority.

Final full correctness is 3,025/3,025 PASS with 41 inherited skips (1,294.566 s). All terminal source-quality/contract checks pass; ten inherited dependency advisory/yank findings remain adoption/release holds. Both reviewers verified the same frozen source and final one-binary CLI/checksum evidence. Subsequent package/roadmap prose only records these outcomes and reproduction instructions; no executable, authority, test, input or numerical predicate changed after the validated cut. Scoped publication completed as recorded below.

The final source/document staged whitespace check excludes raw `artifacts/` bytes: preserved command output and patch context intentionally contain trailing whitespace or blank EOF lines. No raw evidence was normalized to make a formatting check pass; implementation/document whitespace checks pass. The scoped staged set excludes all unrelated pre-existing untracked work.

### Published result — 10:17:23 UTC

Implementation and required compact evidence are committed as
`23c19f5c410a45078394778eb726c66551828c20` and pushed to `origin/main`.
`git ls-remote origin refs/heads/main` independently returned that exact commit.
All package inputs, legacy V1 wire fixture, independent references, raw failure
and passing validation records, final CLI arms and checksum receipts are in
the published commit. No LFS objects are required by this package. The tracked
worktree was clean after that push; unrelated pre-existing untracked files were
not staged or removed.

The substantive source/authority/test diff remains identical to the validated
cut; only outcome/roadmap/reproduction/ledger prose was added afterward, checked
by the same independent reviewers. See
[terminal diff reconciliation](artifacts/validation-final/terminal-diff-reconciliation.json).
This publication record changes no executable or acceptance predicate and
requires no repeat of unchanged runtime evidence.

Conservative total through 2026-12-18T10:17:23Z: **3.8899 active hours**
from 06:24Z, **39.5667 cumulative recovery hours**,
**4.1101 hours unused** under the owner's eight-hour ceiling. The allowance
is not renewed. Restart mechanics is qualified and published; the original
snowy two-day scientific objective remains HOLD at the existing covered-mass
support boundary. Subsequent physics work must preserve that failure and use
its own authority-led qualification, without retuning this frozen experiment.
