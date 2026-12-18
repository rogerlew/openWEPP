# Carry ordinary snow through depletion and publish the unchanged May day

## Principal decision, 2026-12-17 Pacific

**Ready for a fresh agent. Implementation NOT RUN.** Execute from this
record when commissioned. The first user-visible target is the unchanged
May 1 supplied job completing all 48 clocks through real Direct and the
ordinary CLI with a conserved, readable daily result. Prove the trajectory
independently. Retain the actual first failure if a further regime is
unsupported. Advancing a clock alone cannot close this package.

### Review and choice of scope

**Static review of retained runs at c4a8681fd.** The
[previous package](../20261217-native-phase-publication-001/package.md#terminal-executed-result-and-bounded-disposition)
ended on HOLD. Three mixed controls publish V3, including recooling.
The R3 day 2 residuals were −1.82e−14 kg/m² and 9.85e−8 J/m².
The [full run](../20261217-native-phase-publication-001/artifacts/validation-terminal-r11/full-workspace.log)
passed 3,002 with 41 skips. Preserve this working reader and transaction.
The [May CLI](../20261217-native-phase-publication-001/artifacts/may-terminal-r11/cli.log)
exits with NG-E-003 and publishes nothing. The earlier
[debugger observation](../20261217-native-phase-publication-001/package.md#endpoint-localization-and-separate-control-authority-decision)
at ordinal 35 gives (0.045769227138582863 + 0.03456) / 0.027676284124843353
= 2.902457092008103 kg/m² of covered area. These are producer operands.
Independently check them before deciding whether the cause is incorrect
state evolution, a genuine domain exit, or both.

**Checked during planning.** The twelve Rust files match the retained
candidate. The two thermal mass arrays have 33 nodes each spanning 1–3
and 4–11 kg/m². Neither covers the open 3–4 interval. The 1–3 experiment
was qualified for a narrower draining case. Reusing it for ordinary cold
snow without new evidence would violate the current contract. The highest
value work is to resolve that gap and follow the same job through depletion.
No new prescribed success case, general optics campaign or random search
for a binary64 exact-end event.

## Effort and decisions

The [prior ledger](../20261217-native-phase-publication-001/package.md#final-independent-qa-and-publication-ledger)
last reports 6.6168 h in that package and 30.5974 h cumulative at 01:06 UTC.
Preserve any subsequent recorded time. Retire the old interval without
transferring its remaining 1.3832 h. Proposed ceiling on execution is
**eight additional active hours**, including review, fixes and checks.
This is a bounded attempt with uncertain completion, especially for the
independent bare-ground solve. No dollar estimate or automatic renewal.

| Active time | Decision or deliverable |
| --- | --- |
| 0–1 h | Verify candidate, reproduce rejection, trace operands and independently check cover chronology. Assess reference feasibility. |
| 1–3 h | Correct proven lineage defects. If support is genuinely missing, qualify the continuous material response and freeze its authority. |
| 3–6 h | Integrate and run unchanged May early. Complete independent state propagation, event handling and publication checks. |
| 6–8 h | Reserve for regression, review fixes, final readback and disposition. |

Start independent reference work in the first interval. Assign one bounded
writer per surface. Start review when the first complete change is ready.
Apply [delegated authority and time accounting](../../standards/bounded-agent-execution.md).
Log UTC, work, active delta, waits, concurrent assignments, cumulative effort,
remaining hours and evidence here. Count concurrent wall time once. Reassess
after two failed cycles or 60 active minutes. At four active hours without a
new end-to-end result record feasibility, first failing operation and changed
approach. At eight stop implementation and preserve evidence. Dates grant
no extra time. Runtime remains non-blocking.

## Recover the exact source

Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Check nearest
instructions with tools/agents/find-agents before edits. Preserve unrelated work.

```bash
cd /workdir/openWEPP-ecohydrology-reset
git status --short --branch --untracked-files=no
git rev-parse HEAD
old=docs/work-packages/20261217-native-phase-publication-001/artifacts
.venv/bin/python - "$old" <<'PY'
import hashlib, json, pathlib, sys
root = pathlib.Path(sys.argv[1])
def sha(p):
    return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
m = json.loads((root/'recovery/source.json').read_text())
assert sha(root/'recovery/source.patch') == m['patch_sha256'] == 'ac94e18dd7eec25c458c176456a08feb8b3e0b3db36a510b9903d14a114ce9a9'
assert len(m['files_sha256']) == 12
for path, expected in m['files_sha256'].items():
    assert sha(path) == expected, path
may = root/'may-terminal-r11'
for name, expected in json.loads((may/'result.json').read_text())['input_sha256'].items():
    assert sha(may/'run'/name) == expected, name
PY
```

On a match leave the files in place. On a clean checkout with the candidate
absent verify those paths match c3c55c615, then use
`git apply --check "$old/recovery/source.patch"` and apply that patch once.
Repeat verification. Never stack the older eleven-file patch. Reconcile
divergent files manually. On resume use the latest recorded successor hashes.
Retain the seven compile-time fixtures and the
[environment pin](../20261217-native-phase-publication-001/package.md#reproduction-and-source-recovery).
Use the recorded numerical environment for NumPy and SciPy. The bare local
venv lacked libstdc++.so.6 during planning. Verify loaded dependencies.

Record base, candidate diff, intended surfaces, inputs, environment, binary
identity and scientific protocol before measurements. From the same shell
run the following for baseline and each distinct corrected candidate.

```bash
(
  set -eu
  run=$(mktemp -d)
  echo "$run"
  cp "$old/may-terminal-r11/run/"{case.run,full-may-control-v2.json} "$run/"
  tools/dev/develop bash -eu -c '
    tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
    bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
    sha256sum "$bin"
    "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
  ' bash "$run" >"$run/cli.log" 2>&1
)
```

Record exit, log, output inventory and manifests. Preserve the first
failure. Allow required refinement, compatibility, mutation and rollback
runs. Repeat an unchanged run only for a documented evidence defect.

## Engineering decisions and acceptance

1. **Test the denominator and survivor first.** Trace the resolved owner
   in `native_ground/resolved.rs`, its solver, `snow_cover.rs` and the
   hydraulic receiver. Reconstruct each cover begin and completion from
   SC-SNOWCOVER-001 revisions 2–3. Check elapsed fraction versus next
   geometry, endpoint receipt, history cap, process frost/condensation,
   previous drainage and mass/enthalpy exactly once. Keep tile and covered
   units distinct. Exercise unequal fractions and nonzero drainage. Treat
   a replay with producer values only as localization. If a corrected
   trajectory lies inside existing support, omit unnecessary basis work.
2. **Extend only proven missing support.** For a real exit, authorize bounded
   source-backed development of one continuous resolved dry response for
   1 < S/f <= 11 kg/m² with a one-sided limit at 1. Use the existing
   methods and sources in the [resolved](../20261212-native-inputs-snow-composition-001/artifacts/resolved/)
   and [carry](../20261212-native-inputs-snow-composition-001/artifacts/carry/)
   experiments. Generate missing response from underlying transport.
   Independently verify angular, spectral, interpolation and omitted-series
   bounds, passivity, reciprocal exchange, actual forcing and both sides of
   1, 3, 4 and 11. Preserve qualified 4–11 behavior. No extrapolation,
   nearest-node substitution or guard-only fix. Amend SC-NATIVEGROUND-001
   revisions 36–40 and SC-NATIVEPARAM-001 revisions 16–20 as needed before
   production edits. Preserve the frozen V1 digest in the supplied input.
   Bind any additional engine asset separately by version, provenance, hash
   and layout. Reject missing, foreign or corrupt data atomically. Audit
   `resolved/raw_optics.rs`, stage, endpoint, readback and reader guards.
3. **Follow the actual physical transition.** If reached, derive ordinary
   suspension, common-node contact and bare remainder from SC-SNOWENERGY-001,
   SC-LANDSURFACEENERGY-001 and SC-NATIVEGROUND-001 revisions 19, 23–24
   and 40. The June special transaction carries no general permission.
   Amend applicable cover, phase, receiver and publication contracts first.
   Test first arrival, cold and melting approaches, exact threshold, interior
   exhaustion, right-end receipt, recooling, insufficient heat and capacity.
   Never force complete melt. Account for remaining mass, phase, energy and
   elapsed time exactly once. Support the physically justified case needed
   by May. Reject unresolved states without state loss. Preserve the issued
   V1/V2/V3 grammars. Version any necessary incompatible publication change.
4. **Independent result.** Start from supplied inputs, reproduce the ten
   bare clocks including the first endpoint, then independently propagate
   hydraulic state, ground heat, snow and cover through all 48 clocks.
   Extend the [independent audit](../20261217-native-phase-publication-001/artifacts/independent-audit/)
   in a new working copy. No producer state seeds, shared solver, replayed
   totals or diagnostic-as-authority. Carry independent coarse/fine solutions.
   Check event timing to 1e−6 s and existing 1e−9 kg/m² and 1e−6 J/m²
   limits on their specified supports plus every canonical scale predicate.
   Publish the worst discrepancies and actual time, mass and heat budgets.
5. **Workflow.** Require the frozen May input to complete through Direct,
   CLI and public reader with one committed day and no duplicate receipts.
   Independently reconstruct daily water and energy from produced operands.
   Verify R3, two-phase, recooling, late failure, V1 day 2 and both V2 golden
   controls. Inject invalid chronology, wrong area, double-counted contact,
   altered scales, late write and retry. Verify unchanged prior state and
   no orphan. Give reproducible input, command, output paths and readback.

Before each increment freeze the operand table with field, units, support,
sign, area, source, receiver and diagnostic role. Require alias-separating
and two-sided magnitude tests. Confirm or amend canonical authority, write
derived tests, capture pre-edit failures, then implement. Apply the
[solver standard](../../standards/numerical-solver-architecture.md) and
ADR-0042. Preserve C3 exclusions and typed rejection. No fallback chains,
snapping, clipping, input tuning, date selectors or tolerance changes.
No new empirical claims, dependency migration, watershed or default switch.

## Validation and handoff

Treat changes as critical. Use the [check commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
on the actual source. Require A0/A1/A3, binding, unit, schema, fixture and
anti-evasion checks, auth11, focused affected crates, fmt, strict workspace
Clippy, doctests and immediate full workspace correctness. Run applicable
cargo-deny checks. Keep HEAD, index and source frozen throughout each full
run. Fix touched lint without suppressions. Report inherited 46 lint findings,
ten dependency failures and the unresolved exact-end case separately.
Preserve all three adoption holds until verified resolved. No repeat of
the failed exact-end search. Include exact-end negative and boundary tests.

Assign independent Rust/science and QA reviewers. Require review of the
authority, numerical evidence, independent reconstruction, real workflow
and terminal diff including recovered code. Return findings to their
reviewers for fix verification. Record authors, reviewers, commands,
identities, results and dispositions here. No PASS with missing required
evidence. Distinguish a supported response, completed workflow and scientific
acceptance. Preserve unqualified source as a verified recoverable patch
with fixtures and environment. Commit and push scoped evidence and only
qualified production changes. Leave legacy default intact.

**Next action** is verifying recovery and reproducing unchanged May.
Update the [roadmap](../../ROADMAP.md#functional-model-recovery) from the
first verified remaining boundary and remaining effort.
