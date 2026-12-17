# Publish and verify a mixed cold and melting snow day

## Principal decision, 2026-12-17

**Planned. Implementation NOT RUN.** Execute this record on the next
instruction to run this package within the proposed eight active hours.
The deliverable is a reproducible ordinary supplied-input hillslope run
whose Direct owner crosses from cold snow to melt and drainage, commits
one complete V3 day and survives independent physical and output checks.
Give the user the run command, output path and a readback of snow, melt,
drainage and whole-day water and energy balances with units.

### Review of the previous delivery

**Static review.** At main `552762aa2` I checked the
[terminal assessment](../20261210-native-ground-default-adoption-001/package.md#terminal-disposition-and-continuation-boundary-173325z),
[integrated QA](../20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-phase-continuation-r1/phase-integrated-qa-r1.md)
and the actual renderer. The tracked Rust diff matches the preserved patch.
The [last regression](../20261210-native-ground-default-adoption-001/artifacts/functional-recovery/phase-full-correctness-r3.json)
passed 2,977 tests with 40 skipped. The ordinary cold dark and daylight
controls work. The earlier May run hit a cold optics boundary. The recovered
phase code has never run that whole input. Even if the solver finishes,
`render_native_daily_sink_v3` always rejects with `native_daily_v3.incomplete`.
The reference component checks do not establish a mixed trajectory.
Strict Clippy failed with 27 findings. Ten earlier cargo-deny failures remain.

The preceding 24-hour forecast missed functional delivery. The last
accepted milestone was the prescribed cold daylight day at 12:41:15 UTC.
Prioritize one usable state transition through the public reader. First
determine whether the real input reaches the renderer. Avoid spending
another interval validating components while the actual job goes untried.

## Effort and decision points

The [old ledger](../20261210-native-ground-default-adoption-001/package.md#recovery-effort-ledger)
ends at 23.9806 of 24 active hours. Retire the unusable balance for planning.
This package proposes **8 additional active engineering hours** including
review and correction. The allocation is a cost ceiling for a bounded
attempt, with substantial risk if the trajectory exits the approved domain.
It requires an execution instruction covering that allowance. This document
does not renew the previous budget or authorize purchases. Actual billing
is unknown. Runtime remains non-blocking.

| Active hours from start | Deliverable |
| --- | --- |
| 0–1 | Verify recovery, freeze predicates, run unchanged May and isolate the first failure |
| 1–4 | Correct the first in-domain failure and complete the mixed-day transaction and independent reconstruction |
| 4–6 | Exercise the physical matrix, compatibility and failure controls, resolve lint and review findings |
| 6–8 | Reserve for final corrections, regression, independent verification and disposition |

Start review as soon as a coherent change is available. Apply the
[time and custody rules](../../standards/bounded-agent-execution.md#package-scope-and-checkpoints).
Record UTC start/end, active increment, package and project totals, pure
waits, delegated effort, evidence and next action here across sessions.
Charge overlapping wall time once. Carry forward 23.9806 h without
subtracting the prior outage again. At two unsuccessful cycles or 60 active
minutes reassess the next test. At four active hours without a functional
milestone record feasibility and change approach. At eight stop implementation,
preserve recoverable work, report cost and unmet gates. No automatic extension.

## Recover and run first

Read root and nearest instructions, [package guidance](../AGENTS.md),
[orchestration](../role-orchestration.md), [science obligations](../science-obligations.md),
the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Use the
reset worktree on main. Check for other writers. Preserve unrelated changes.

```bash
cd /workdir/openWEPP-ecohydrology-reset
git status --short --branch --untracked-files=no
git rev-parse HEAD
d=docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery
f=$d/native-b-phase-continuation-r1/phase-source-freeze-r4
.venv/bin/python - "$f" <<'PY'
import hashlib, json, pathlib, sys
root = pathlib.Path(sys.argv[1])
manifest = json.loads((root/'source.json').read_text())
def digest(path):
    return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
assert digest(root/'unaccepted-source.patch') == manifest['patch_sha256']
assert len(manifest['files_sha256']) == 11
for path, expected in manifest['files_sha256'].items():
    assert digest(path) == expected, path
PY
```

A match means the candidate is already present. On a clean checkout missing
the candidate, verify the eleven paths against the manifest base
`c1d11f02b`, inspect the patch and applicable guides, then use
`git apply --check "$f/unaccepted-source.patch"` before applying it once
and repeating verification. Reconcile divergent paths manually. Never reset
or double-apply. On resumption use the recorded successor identities.

Before measurement record the actual base, source, input, executable,
dependency environment, authority, predicates and expected negative controls.
Use the following in the same shell with a fresh directory on every attempt.
Retain exit, stderr and output inventory even on failure.

```bash
(
  set -eu
  run=$(mktemp -d)
  echo "$run"
  cp "$d/native-b-full-may-frontier-r1/run/case.run" "$run/"
  cp "$d/native-b-full-may-control-r1/full-may-control-v2.json" "$run/"
  (cd "$run" && sha256sum -c <<'SUMS'
a2ebbbd73023d27fd8251c2056cd70439d799a0a818b80775fc82961ed78eaa0  case.run
9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75  full-may-control-v2.json
SUMS
  )
  tools/dev/develop bash -eu -c '
    tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
    bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
    sha256sum "$bin"
    "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
  ' bash "$run" >"$run/cli.log" 2>&1
)
```

Allow one baseline, one result run per distinct corrected candidate and
required control, refinement and rollback runs. Repeat a failed invocation
after identifying the cause. Keep the prescribed May 1 input unchanged,
including its twelve endpoint witnesses. A rejected trial never establishes
onset. Check for the first unsupported physical state separately from a
programming error. If May genuinely exits revision 40, require independent
confirmation and atomic rejection. Exercise the same ordinary path on a
separately justified, predeclared in-domain mixed case. Report that result
separately and keep May and overall delivery on HOLD. Do not tune forcing
to pass. Continue independent in-scope corrections within the ceiling.

## Implementation and acceptance

Bind [SC-NATIVEGROUND-001](../../specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md)
revisions 36, 39 and 40, SC-SNOWCOVER-001 revision 3, SC-NATIVEPARAM-001
revision 20 and their precipitation, thermal and hydraulic dependencies.
Before production edits inventory reachable regimes and writers, confirm
authority, freeze the operand map and add failing contract-derived tests.
Record pre-edit gate evidence. Apply the [solver standard](../../standards/numerical-solver-architecture.md).
Restrict edits to the recovered orchestrator, output and runner paths,
their actual consumers, tests and independent audit. Preserve existing
canonical bounds. No new physics, clipping, fallback, selector, C3 expansion,
tolerance change, optical study, performance campaign or default switch.

1. **Direct trajectory.** Trace the supplied request through resolved solver,
   receiver, snow cover, hydraulic state and committed cursor. Execute every
   revision 40 vector, including exact endpoint, already-isothermal entry,
   recooling, inward/outward/zero vapor and late second-clock failure.
   Independently locate onset within 1e-6 s and carry coarse and fine states
   through prefix and remainder. Check gross fluxes, history and endpoint
   receipts at their proper supports under the existing 1e-9 kg/m² and
   1e-6 J/m² limits and all applicable scale rules. Require typed rejection
   for wrong power, exhausted ice, cold recipient, capacity or optical exit.
2. **Complete V3.** In `native_daily_sink.rs` finish inherited body, daily and
   combined closure across all 48 ordered clocks before replacing the final
   guard with validated success. Check phase subset identity and cold
   continuity. In `supplied_native_publication.rs` and the runfile dispatch
   prove strict header-first readback, nonzero day ordinal, unknown-field,
   duplicate, foreign, omitted, reordered and compensating-error rejection.
   Inject write, link, manifest and late failures. Verify identical pre-state,
   no visible bytes or orphan, then exactly one successful retry.
3. **Independent proof.** Extend the retained `native_b_phase_reference.py`
   and `native_b_phase_v3_audit.py` in a new working copy with dependency
   custody. Use independent input and carried state, never producer totals
   as expected values. Map field, unit, sign, receiver, interval, area,
   denominator, authority and diagnostic role. Rebuild hourly requests,
   rain, cold and phase clocks, hydraulic edges, ground scales and daily
   balances from produced operands. Verify paired contact, drainage and
   next-clock history once. Separate gross vapor directions and exclude
   diagnostic latent heat from double counting. Mutate aliases, rates,
   scales and cancellation pairs. Test valid null snow and cold conservation.
   Require actual physical runs and a two-sided magnitude audit.
4. **User workflow.** Require unchanged May success through real Direct and
   CLI, a nonempty phase subset with actual melt and drainage, agreement
   with independent reconstruction, committed reader output and unchanged
   V1/V2 golden bytes including dark and daylight. Record exact reproduction
   and observations. No empirical calibration claim.

## Verification and disposition

Treat this as critical. Use the [existing check commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with the actual base and affected contracts. Include pre/post A0, A1, A3,
exposure, units, schema, authority and anti-evasion, auth11, focused affected
crates, formatting, strict workspace Clippy, doctests and immediate full
workspace correctness. Resolve all increment lint findings without suppressions.
Run applicable security checks and retain the prior cargo-deny failure
until verified resolved. Separate package results from adoption/security.
Freeze source, HEAD and index until each full run exits. Do not stage or
commit during validation. Reconcile final diff including recovered Rust.

Assign independent primary Rust/science and secondary QA reviewers across
the full candidate including inherited findings. Require fresh inspection
of any inherited unresolved item whose reviewer is unavailable. Return fixes
to their reviewers for verification. Retain findings, identities, command
results and dispositions. No PASS with an unmet requirement. Commit and
push scoped qualified changes under standing authorization. On HOLD preserve
exact recoverable source and first failing evidence without activating it.

**Next action** on execution is source verification and the unchanged May
run. Report first failure or published day, evidence, remaining effort and
revised forecast. The [roadmap](../../ROADMAP.md#functional-model-recovery)
owns later work. This package cannot close all snow, restart or adoption.
