# Publish and verify a mixed cold and melting snow day

## Principal decision, 2026-12-17

**Terminal disposition: HOLD; no production activation.** The ordinary R3,
sequential two-phase and recooling controls execute through real CLI/Direct and
V3 publication. Their final daily bytes match the independently audited controls.
The final full profile passes **3,002 tests, 41 skipped**; doctests, formatting,
authority checks and V1/V2 byte compatibility pass. Independent correctness finds
no remaining behavioral defect within the declared bounded physical scope.

Unchanged May still fails its snow-support guard and lacks independent complete
trajectory acceptance. The bounded exact-end search found no qualifying fixture.
Strict workspace Clippy remains **FAIL (46 runner lib-test errors, including eight
production-target findings)**; dependency security remains **FAIL (ten errors)**.
These required gates are not waived. Commit/push scope is documentation, evidence
and the exact recoverable source patch only; the twelve Rust files stay uncommitted.
Runtime is non-blocking for this package. The eight-hour ceiling ends02:29 UTC;
see the final ledger and reproduction instructions below.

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

## Execution ledger — 2026-12-17

Execution authorized by the owner under eight additional active hours, including
independent review, validation, scoped commit and push. Start: 18:29:00 UTC
(conservative rounded start). Carried project effort: 23.9806 h. Runtime remains
non-blocking; no performance acceptance or default change is claimed.

Base: `c3c55c615f78c4477ed8cbe9621fdb7b881ab766` on main. The eleven inherited
Rust files and retained patch match the phase-source-freeze-r4 SHA-256 manifest.
No active Cargo/model run was found in process inspection. Unrelated untracked
historical evidence is preserved. This session owns new candidate source writes.

Intent: implement only the authorized phase trajectory/publication corrections,
contract-derived tests and independent reconstruction under revisions 36/39/40;
retain every scientific predicate and negative control declared above. Initial
measurement is the unchanged May input, before production edits. Baseline, one
result per distinct corrected candidate and required control/refinement/rollback
runs are allowed. Critical validation includes the specified pre/post authority
checks, focused affected crates, physical and consumer matrix, strict lint,
doctests, security, and frozen full-workspace correctness. Two independent
reviewers will cover correctness/science and QA/evidence with reviewer-owned fix
verification. Stop implementation at eight active hours; unmet gates force HOLD.

Science implementation: NOT_IMPLEMENTED (complete V3 acceptance pending).
Calibration evidence: NOT_APPLICABLE; identifiability: NOT_APPLICABLE.

### Baseline and pre-edit authority

**Ran:** unchanged May CLI exit 1, `NG-E-003 generic endpoint snow support`,
before publication. Output directory contains no files. Raw log:
[baseline-may/cli.log](artifacts/baseline-may/cli.log). Input hashes match the
prescribed runfile and JSON; release executable SHA-256
`57671b06d3767ae155a4fca09ac8e69c5fe93f5f0a0a6fc2265c035e6500a79e`.
This is first-failure evidence, not a proven unsupported physical trajectory.
Next action is discriminating the endpoint guard's mass/enthalpy/fraction
operands before selecting a correction.

**Ran:** pre-edit admission against `c1d11f02b` (includes recovered candidate),
strict exposure and units for NG/SNOWCOVER/NATIVEPARAM, and source anti-evasion
all PASS; raw logs in [pre-gates](artifacts/pre-gates/). Base of this execution
remains `c3c55c615`; the earlier comparison base includes inherited changes.

Pre-edit operand map confirmed from NG revisions 36/39/40: snow pre/onset/post
mass (tile-horizontal kg/m²) and enthalpy (J/m²) are authoritative stores;
endpoint P/HP are one right-endpoint material credit; F/S are disjoint cold
prefix integrals; C/E/m/D are disjoint isothermal remainder integrals. Four
vapor energies remain directional, SW/LW/sensible/contact signed into snow;
contact pairs with ground's outward debit. D and HD=333600*D are integrated
litter receipts, never rates. Phase heat=333600*m is diagnostic only. Each
clock has 1800 s support; daily sums preserve all 48 clock and 24 hydraulic
supports, area basis and uncancelled absolute scales. History carries only
accepted frost/condensation once, with drainage supplied to the next clock.
Mass residual is ΔI−(P+F−S−m); energy residual is
ΔH−(HP+HF−HS+HC−HE+SW+LW+sensible+contact−HD). Limits remain 1e-9 kg/m²
and 1e-6 J/m² on their required supports, plus existing scale checks.

Reachable path: supplied runfile → Direct V2 daily packet → accepted phase
capability → V3 renderer → native create-only publication → header-first
reader. Physical regimes are bare, cold RK4 step-doubling, warming enthalpy
coordinate, and isothermal remainder, with existing rejection behavior and no
superseded/fallback solver addition. Detailed author inventories and expected-red
vectors are pending before source corrections. Existing V1/V2 bytes stay protected.

Assignments: `/root/implementation` is sole Rust/test writer;
`/root/independent_audit` owns copied independent Python reconstruction and
mutation fixtures. Both use repository-requested gpt-5.6-terra/medium routing.
Neither author will count as an independent acceptance reviewer. Parent owns
integration, package record, full validation and publication disposition.

**Ran:** current cargo-deny check exits 1 with ten failures (nine advisory
findings and one yanked crate); bans, licenses and sources pass. See
[security/cargo-deny.log](artifacts/security/cargo-deny.log). This package does
not alter dependency resolution; security/adoption remains separately HOLD.

### Endpoint localization and separate-control authority decision

**Ran (diagnostic, independent trajectory pending):** debugger localized May's
first support rejection to endpoint clock 35. Survivor mass
0.045769227138582863 kg/m² plus prescribed endpoint 0.03456 gives
0.08032922713858287 kg/m²; enthalpy is −139.651009103701 J/m²;
proposal fraction is 0.027676284124843353, giving covered mass
2.902457092008103 kg/m². Independent arithmetic confirms below 4; independent
regeneration of the survivor is still pending. No acceptance or physical-domain
expansion follows from this diagnostic.

Principal decision: the package's expressly authorized separate in-domain mixed
control may use fresh `ASSUMED_FOR_EXECUTION` forcing and a freshly generated
canonical external caloric receipt under NP16/18 and PC4/5, with complete valid
identity/witness/provenance. NP20 freezes the named May artifact only; it does
not prohibit other ordinary prescribed controls. Do not relocate or rescale its
sealed witnesses. This interpretation introduces no physics or tolerance and
preserves unchanged May/overall HOLD if its domain exit is confirmed. The
concrete alternate input and analytical bounds must be frozen before execution;
no forcing search or retrospective tuning is authorized.

### Separate synthetic control — prospective design

Before generation/execution the principal selects one fixed control, separate
from immutable May: two-day ordinary warm-null V2 fixture, existing dry warm
ground and hydraulic input, all hourly Ta=274 K, actual vapor pressure=550 Pa
converted once to q at the input pressure, LW=330 W/m², four SW groups=0,
rain=0 and wind=0.2 m/s. A new canonical external caloric producer creates
0.160 kg/m² dry snow at day 1 half-clock 46 (global ordinal 94), with complete
fresh identity/provenance/witness; only final clock 47 is occupied. Sigma=25 m
implies arrival fraction tanh(0.016), covered mass approximately10 kg/m².
Nominal expectations: a slightly subfreezing receipt, warm capable litter,
weak positive snow warming power, cold-to-isothermal onset, positive integrated
melt/drainage and surviving supported ice. These are prospective expectations,
not measured bounds or guaranteed success. Freeze generated input/hash before
one physical attempt. A failed root or physical-domain check stays failure;
no forcing sweep or retrospective tuning. This synthetic control carries no
empirical calibration claim and cannot replace May acceptance.

Independent audit found a real evidence gap: retained occupied DOP853 replay
seeds ground from an output state. Its new operand/alias mutation audit passes,
but input-initial bare-ground carry is unimplemented and must not be called
independent numerical trajectory evidence. A primary independent reviewer is
assessing physical/custody gaps while the implementer continues the concrete
control, discriminating tests and lint correction.

Frozen separate control before first CLI attempt: `artifacts/mixed-control/ng40-late-arrival-v2.json`,
SHA256 `7c793c05a23eb10d2516f5c9ae201ae5228c5c98c814ff0105b7dc5473aaa64a`.
Canonical producer generated receipt `ng40-late-arrival-94`, day1/global94,
[169200,171000] s, P=0.160 kg/m², HP=−64.67890598000234 J/m²,
T=272.9580516797839 K, Ta=274 K/e=550 Pa,34 evaluations. Input pressure90kPa
maps e to q=0.003809912007849243 kg/kg. Generator is retained ignored Rust test
`write_ng40_late_arrival_control` (explicit generation PASS, not physical run).
Runfile selects that immutable JSON. Source writes pause for release build and
one ordinary CLI execution. The terminal renderer guard removal is still
unqualified pending real functional, physical, mutation and review evidence.

Nix pin `native-phase-publication-20261217` retains toolchain
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`;
package executor owns it until evidence/recovery obligations are closed.

### Initial independent primary review and synthetic attempt

Reviewer `/root/primary_review` (repository-requested gpt-5.6-sol/high), independent
of implementation and audit authors; **Static**, no concurrent Cargo or source
edits. Initial findings accepted for correction:

1. May endpoint guard correctly enforces NG36/40 on diagnostic operands;
   independent trajectory remains unproved and May remains FAIL/HOLD.
2. Fresh synthetic control is permitted by NP16/18 and PC4/5; NP20 freezes May
   only. No synthetic success replaces May acceptance.
3. V3 clock/prefix checks improperly add relative tolerance to absolute limits;
   require strict 1e-9 kg/m² and 1e-6 J/m² there, daily checks additional.
4. V3 sink does not yet validate all phase-subset totals, onset/time partition,
   HD=Lf*D, phase heat, gross signs, exact-end zeros and history/next drainage.
5. Independent raw-receipt folding can establish input-derived ground-seed
   custody/conservation/caloric consistency, but cannot be represented as an
   independent bare numerical trajectory. Independent phase onset remains required.
6. Reader longitude bound [-180,180] conflicts with NP16's [0,360); supplied
   controls with longitude243 must be accepted under the canonical bound.
7. Reader daily values and ordered phase subset are insufficiently reconstructed;
   shape/count checks permit wrong totals and identities.
8. Reader omits paired phase/ground/age/history/drainage consistency and some
   closed-object keys; require compensating-value mutations, not just single fields.

Writer owns correction; same reviewer verifies fixes. Full candidate review
continues. Guard removal is explicitly UNQUALIFIED pending these findings.

**Ran:** frozen synthetic attempt r1 exited1 before physical execution with
`supplied_native_v2.preflight`; no files published. Log:
[cli-r1.log](artifacts/mixed-control/cli-r1.log). Release executable SHA256
`e4feb9c01621c8dd61d239386eb9dc4b3b462b7ed1fa270ef13ed5bc4017c9a5`.
Input structural/custody correction is allowed; fixed forcing remains frozen.
A successful producer generation alone did not establish input admission.

Effort checkpoint18:49:22 UTC: 0.3394h conservatively charged since18:29;
project24.3200h; no pure waits deducted; concurrent delegated wall counted once.
Delegated billing/tokens unobserved. Approximately7.6606h remain. Next action:
correct actual preflight failure, execute fixed synthetic control, then complete
review-driven sink/reader corrections and independent physical checks.

Synthetic r2 before execution: input SHA256
`81aee4da945eef2fc5ea04286edaa3ec53a5c9aa5e2d24b9b4d6681e6e360a9f`,
`artifacts/mixed-control/ng40-late-arrival-v2-r2.json`. Only coherent binding
repairs from r1; forcing and canonical receipt unchanged. Generator now passes
decode/header admission. Reader canonical longitude correction is included.
Source frozen for result build/run with `case-r2.run` and fresh `output-r2`.

Primary full initial review adds a HIGH anti-tautology defect: kernel
`generic_phase_report` derives total melt from drainage/condensation/evaporation,
not independently integrated melt. Writer must carry actual integral(m dt) and
check the mass identity independently. Physical NG40 matrix and strict lint
remain incomplete. Review verdict HOLD; same-review verification retained.

**Ran:** synthetic r2 exited1 at day2 `NG-E-003 generic cold support`, elapsed
0.25s wall/0.23s user CPU, no visible output files. Binary SHA256
`4f23819aa60eb9a65f00e9e08a52153745b2d3144e30b5db202971e01c11644b`;
raw log [cli-r2.log](artifacts/mixed-control/cli-r2.log). Static localization:
request NIR albedo .1 conflicts with canonical fixed floor [.10,.18,.96].

Two-unsuccessful-cycle reassessment: both attempts exposed concrete fixture
preparation defects, not an unsupported evaluated phase trajectory. Correct
NIR metadata to canonical .18; all SW remains zero, so this does not tune
absorbed forcing. Keep every weather/mass/caloric operand fixed and preserve r2.
R3 will use the identical binary (input-only correction) after input freeze.
Required generator checks expand to complete occupied optical admission.

R3 input freeze: `ng40-late-arrival-v2-r3.json` SHA256
`6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47`.
Parent JSON comparison confirms exactly NIR albedo .1→.18 in all requests;
no other input changed. Run once using unchanged r2 executable SHA4f23819a…,
`case-r3.run`, fresh `output-r3`; no rebuild or source freeze needed.

**Ran:** r3 reaches the publication consumer, then rejects with
`native daily publication conflict: result bytes differ from candidate`;
exit1,0.09s wall/0.08s user CPU, no files. Log
[cli-r3.log](artifacts/mixed-control/cli-r3.log). This is progress beyond
physical support admission, not published-day or independent-physics success.
Writer will capture the uncommitted candidate for diagnosis/audit; fixed r3
input remains unchanged for code-correction result runs.

Secondary QA `/root/qa_review` (repository-requested gpt-5.6-terra/medium)
has begun independent source/evidence inspection. Parent clarified that the
required nonzero-day-ordinal vector means exercise day>0, not reject lawful
zero-based firstday. No acceptance narrowing or chronology change is authorized.

Correction to r2/r3 inventory and classification: `native_daily` resolves
relative to the RUN directory, independently of CLI `--output-dir`. R2 did
commit the lawful first bare day at
`artifacts/mixed-control/native-days/2026121701/lane-000/day-1.json` and its
manifest; only the failed second day is absent. R3 reused that run directory,
so it correctly rejected changed NIR metadata against committed r2 bytes.
The prior “no files” and “publication consumer defect” statements above are
superseded: r3 is invocation error plus successful create-only conflict
protection, not evidence of a renderer/reader defect. QA independently confirmed
manifest binds r2 input SHA81aee4…; no old bytes are removed or overwritten.
R4 uses genuinely fresh `artifacts/mixed-control/run-r4`, exact unchanged r3
input and binary, with all relative paths isolated. This repeats a failed
invocation only after its concrete cause is identified.

**Ran:** correctly isolated r4 exits1 at day2
`native_daily_inventory.independent_closure`,0.34s wall/0.32s user CPU.
The first bare day is committed in `run-r4/native-days/2026121701/lane-000`;
the second day has no result/manifest. Log [cli-r4.log](artifacts/mixed-control/cli-r4.log).
This is the current true functional failure. Writer will diagnose the actual
inventory operands and atomic owner state before code correction; immutable
r3 input is retained for subsequent corrected-candidate runs.

### Initial secondary QA

Reviewer `/root/qa_review`, independent of both authors and primary;
**Static only**, no Cargo/model execution. Verdict HOLD. Accepted HIGH findings:
reader daily totals lack ordered integral/residual/scale reconstruction and
multi-phase/mixed compensation tests; phase ground validation lacks receiver
water/energy closure, face/contact pairing and exactly-once drainage checks.
Audit scripts' claimed receipt-custody scope is appropriate but physical V3
reference comparison remains NOT RUN. Reviewer independently verified r3's
create-only conflict was expected safety behavior. Preliminary ordinal-zero
and empty-directory concerns were withdrawn after authority inspection.
Writer owns accepted fixes; this same QA reviewer will verify the corrected
candidate and terminal evidence.

**Ran, independently authored audit:**
`artifacts/independent-audit/run-day0-v2-audit-r4.sh` passes the two-day
local-hour discriminator and actual published day0 receipt reconstruction:
48 bare clocks,24 hourly hydraulic transactions, signed/contact absolute sum0,
litter energy residual−1.8189894035458565e-12 J/m². Parent inspected raw
[day0-v2-audit-r4.log](artifacts/independent-audit/day0-v2-audit-r4.log).
This establishes input/receipt/caloric/conservation custody only, not independent
bare numerical trajectory or phase proof. Copied audit parsers were corrected
to canonical local rain-hour ordinals and global half-clock ordinals; original
retained scripts are unchanged, with amendment custody in the new dependency
manifest. The preliminary claim that supplied local hours were invalid was
withdrawn after checking NP13's explicit `hour_ordinal=h`.

Expected-red real Direct regression is recorded at
[red-green/r3-inventory-closure-red.md](artifacts/red-green/r3-inventory-closure-red.md).
It checks frame rollback before the expected day2 independent-closure failure.
Candidate correction adds the existing paired inward snow-drainage receipts to
daily ground residuals/scales; no physics/forcing/tolerance alteration. Same
primary reviewer is inspecting this correction while focused green runs.

### Uncommitted mixed candidate and time-receipt correction

After the daily drainage correction the real Direct regression constructs
`artifacts/mixed-control/uncommitted-r4/r3-day-two-v3-uncommitted.json`, SHA256
`ceaf5b2ae253e7dc4a0c63cc1eb2704c377bd8793f0ff0c82f31bbb25bb6b80c`.
It is UNCOMMITTED/UNQUALIFIED. Producer diagnostics report one phase clock95,
melt0.0025139146315837804 kg/m², drainage0.0025051647822689612 kg/m²,
snow residual−5.684341886080801e-13 J/m² and combined energy residual
7.763060239085462e-08 J/m². These are not independent expected values.

Primary same-review **Static PASS** for daily inward D/HD correction, reviewed
core_frames SHA256 `023109cfe6b2a14c45b38e650faeab646d731946e08199cd82b8e4a752b19fb8`:
correct receiver sign, exactly once, no rain/vapor/hydraulic alias, scales valid
because D/HD nonnegative, V1 zero-gated. Focused full-positive result still pending.

Candidate prefix123.52501576288591 s plus remainder1676.4749842370998 s
sums1799.9999999999857 s and strict reader rejects. Primary independently
confirmed producer defect: report uses `tail.seconds-warm.seconds` rather than
NG40's `end-event_time`, and caller uses differently associated subtraction.
Proposed serializer1e-9 tolerant normalization was REJECTED, not implemented.
Author is correcting the producer to carry one event time and calculate the
same draining span/report remainder directly from end−event_time. No tolerance,
physics, or normalization amendment. Independent audit will assess physical
onset/gross trajectories from input plus verified raw carry; this candidate's
time-schema rejection remains visible until a corrected committed run.

### Functional milestone — real CLI r5

**Ran:** ordinary CLI exits0 and commits both days, including V3 day ordinal1,
in `artifacts/mixed-control/run-r5/native-days/2026121701/lane-000`.
Raw log [cli-r5.log](artifacts/mixed-control/cli-r5.log); runtime0.39s wall,
0.36s user CPU,0.02s system CPU for the complete synthetic two-day run.
This is a functional milestone, not overall qualification or a May success.
Source12-file hashes rechecked after run against functional-r5-freeze/source.json;
patch SHA256 `b3bb7c8450edd2cffeb7e794f2689fbeef6d1e921b56c2d2e70250ea7efc083d`.
Binary SHA256 `9eec7b9206e1f0b179b433db358d0930c4c41533cecbda726122c996d450f5be`
is retained locally at `artifacts/binaries/openwepp-cli-hill-r5`.
Primary same-review PASS closes daily drain accounting and event-time producer
findings only; all broader HIGH findings, independent phase proof and full
validation remain open. Audit now operates on actually committed V3 bytes.

### r5 compatibility and independent scientific discrepancy

**Ran:** retained r5 binary executes unchanged dark/daylight V2 and two-day V1
controls in isolated run directories. All exit0. Dark/daylight output SHA256s
exactly match retained goldens `b984bfe3…` / `55fe76be…`; retained V1 day2 bytes
also match exactly. Comparison evidence:
[compatibility-r5/comparisons.json](artifacts/compatibility-r5/comparisons.json).
Historical V1 day1 path is a directory from prior failure injection, not a valid
golden; no byte-equivalence claim is made for that missing golden. The initial
comparison-preparation script encountered that directory, then explicit regular
file selection repaired evidence collection; no output was copied as an input.
These are r5 compatibility results, not terminal-current-source qualification.

**Ran, independent reference:** actual committed r5 phase disagreement FAIL.
Production onset123.52501576288591 s versus independent123.52496691828128 s,
delta4.884460463472351e-5 s exceeds1e-6 s. Melt delta9.716488875207568e-9 kg/m²
and drainage delta9.716743807133832e-9 kg/m² exceed1e-9. Independent coarse/fine
physical states/gross values are stable; residual diagnostics are now assessed
against their unit-specific contract bounds rather than a mass tolerance.
Raw evidence in [r5-production-vs-independent.log](artifacts/independent-audit/r5-production-vs-independent.log)
and coarse/fine logs. No waiver or acceptance claim.

Named scientific escalation `/root/phase_discrepancy` (repository science role,
requested gpt-6-astra/high) will distinguish input/seed/constitutive disagreement
from canonical numerical error. Adviser is not an acceptance reviewer. Writer
continues independent-melt integration and conservation/reader corrections;
no forcing, bounds, solver fallback, or tolerance change is authorized.

### Discrepancy cause isolation

Science adviser **Static + Ran**, no production edits, isolates three defects:
production GenericCold Warming incorrectly uses isothermal radiation at all
subfreezing stages; independent snow–litter contact retains dry resistance after
wetting; independent soil output inverse omits the Lf*water reference offset.
Native snow cp2100 and external receipt cp2106 are both correct and unchanged.
A tentative snow-cp concern was withdrawn on authority inspection.

Same-input wet-contact diagnostic reduces melt/drain mass differences to about
7.3e-11 kg/m², within1e-9, but onset still fails. Separate H-coordinate DOP853
onset123.52496691827238 s agrees with independent time-domain123.52496691828128 s
within8.9e-12 s. Evidence: `artifacts/discrepancy/diagnose.py`, wet-diagnostic.log,
wet-result.json, onset-diagnostic.py/log. Thermal source is the resolved NPZ
SHAa6900d2e…, not the different carry NPZ. This corroborates the reference onset;
corrected production execution remains required.

Audit author corrected wet snow–litter contact in both wet-cold and isothermal
paths to depth/kl, preserving already-correct litter–soil faces; kl follows
NG base equation `.1+.03W/(1000dz_l)`. Soil mapping subtracts Lf*water before
its caloric inverse. r5-wet-contact-fine.log retains the corrected-reference run.
The remaining production defect is premature isothermal radiation during
subfreezing Warming, not a demonstrated flaw in the canonical event algorithm.
No alternate time-root solver, forcing adjustment or tolerance change is adopted.

Writer reports focused PASS for independent melt accumulation and strict
clock/prefix closure. Files `r3-independent-phase-melt-green.log` and
`v3-strict-clock-prefix-green.log` are execution summaries, not raw stdout;
terminal direct focused/full runs must supply raw evidence. The earlier
r3-inventory-closure-green.log is actual captured Nextest stdout. Warming-stage
red/green execution will capture stdout/stderr directly.

### One-hour reassessment — 19:29 UTC

Package elapsed allowance charged conservatively: 1.0000 h; project total
24.9806 h; remaining ceiling 7.0000 h. Concurrent delegated work is counted
once, with no pure-wait deduction. Functional r5 publication was achieved;
scientific qualification, complete validation and review remain open. Continue
the bounded correction and independent reconstruction, then the physical and
failure matrix. No allowance extension or acceptance change.

**Ran:** corrected warming dispatch has a discriminating raw red/green stage
test, normalizing the H-coordinate ledger derivative by its time derivative.
Old dispatch emitted isothermal longwave −1.2022563449401575 W/m² instead of
the actual cold −0.350959186047428 W/m². Corrected dispatch and exact-zero
boundary tests pass (Nextest a79b20e4). Logs are
`artifacts/red-green/generic-cold-warming-stage-{red,green}.log`.
The subsequent immutable-r3 regression FAILS at the exact warming endpoint:
raw optics excludes Ts==Tf, although NG40 expressly permits that endpoint.
The writer subsequently overwrote `r3-warming-radiation-green.log` with the
successful endpoint-corrected run: the preceding endpoint rejection is now
author-reported evidence only, and its raw log is missing. No reconstruction of
that missing log is claimed. Writer has been directed to use unique,
create-exclusive result paths for all subsequent attempts.

**Ran:** exact Tf admission and next-representable-above-Tf rejection, warming
dispatch and zero-boundary tests PASS (3 tests, Nextest90260a1c); immutable-r3
Direct-to-V3 test PASS (Nextest71aedb6b). The ordinary Cold Hs>=0 guard remains.
Source is frozen in `artifacts/mixed-control/functional-r6-freeze`; patch SHA256
`31194ad007a590757c8dd72a3c4c0bc8a61412ca9ad5509b713cb9c62f4d94f1`.
Release build and ordinary CLI on identical r3 bytes are in progress in fresh
`run-r6`. Independent audit wet-contact/latent-offset discriminators also PASS;
raw `artifacts/independent-audit/wet-contact-latent-selfcheck.log` is retained.

### r6 physical execution and comparison

**Ran:** frozen r6 release CLI exits0 and commits both days in fresh `run-r6`.
Binary SHA256 `ecbf45e1b0a4e1b10d217fd245cc23cf86a31d86ed8b4663439dbf5f6703339f`;
day2 SHA256 `e4d5064491b9844fa7cbf0e227e542c3836590396df9186ff2777298e216c9b9`.
All12 source hashes rechecked; elapsed0.38s wall/0.34s user/0.02s system for
two days. Log `artifacts/mixed-control/cli-r6.log`. Source writer resumed
sink/reader hardening only after the build and hash verification finished.

Published onset123.52496691827446s, melt0.0025139147046963684kg/m²,
drainage0.0025051648551266117kg/m², drainage enthalpy835.7229956702377J/m².
Whole-day combined mass residual−1.817903466649895e-14kg/m² and energy
residual9.85360202321317e-08J/m² (ground alone9.853647497948259e-08J/m²). These remain producer diagnostics pending
complete independent current-output audit and final qualification.

**Ran:** independent r6 coarse10s and fine3s arms execute and refine PASS.
Strict all-field comparison currently FAILS at `pre_cover` schema: the
reference omits `next_clock`. Parent's diagnostic recursive scan found no
other schema or common-field numerical mismatch at the existing tolerances;
this does not replace closed-schema acceptance. Onset difference is about
6.8e-12s, below1e-6s. Preserve raw
`artifacts/independent-audit/r6-physical-comparison-attempt2.log` and both
`r6-{coarse,fine}.json` results. First `r6-physical-comparison.log` is INVALID:
the development wrapper did not pass Python stdin, so no calculation ran.
The corrected invocation uses retained `artifacts/mixed-control/r6-reference-run.py`.
Primary reviewer is checking r6 numerical fixes and independent-reference fixes;
full sink/reader and physical-matrix findings remain open.

### Immediate critical-increment regression

At19:34UTC pause source authoring for immediate full-workspace correctness of
the r6 numerical correction. The sole post-r6 Rust delta is a test fixture's
longitude−120→240, conforming to existing NP16 `[0,360)`; no production change.
Publication baseline8V3 tests PASS after that correction; preceding5 failures
are retained in distinct `publication-tranche-baseline-{01,02}.log` files.
Source, HEAD and index remain frozen for the full run; no staging/commit or
tracked package-record writes until exit. Reviews and author investigation
continue read-only. Full regression does not close the known V3 semantic gaps.

**Ran, frozen validation r6:** Nextest efe934b4, 2,982 tests: 2,979 PASS,
3 FAIL, 41 SKIP,907.616s test time. Raw `artifacts/validation-r6/full-workspace.log`
and full-junit.xml. Source/HEAD/index matched the freeze after execution.
Failures: public cold `ColdThermalForcing::new` wrongly admits Tf; cap telemetry
test assumes cold-only outcome for a now-crossing fixture; timing regression's
chosen rounded operands are nondiscriminating. The public cold-bound finding is
reopened: both cold constructors must retain their strict domain, with exact Tf
optics confined to the typed Warming endpoint coordinate, not rounded temperature.
Do not weaken the cold contract test. Writer owns fixes and same-review verification.

Strict workspace/all-target Clippy FAIL:27 orchestrator findings (19 library,
8 additional test), before remaining crate lint could finish. Raw clippy.log.
No suppressions or per-stage heap-allocation workaround is authorized merely
to silence lint. Doctests PASS. A0 admission, three affected contract exposure/
unit checks, source anti-evasion, whitespace and touched-source placeholder scan
PASS. Format first attempt BLOCKED by shared target ownership; isolated attempt2
ran and FAILS mechanical formatting. All logs and commands are in validation-r6.
Source remained frozen through these checks and was then unlocked for correction.

### r6 independent reconstruction and custody

The original primary reviewer cleared r6 independent melt accumulation,
warming radiation, exact event-time subtraction, absolute clock/prefix limits
and daily drain accounting on the frozen patch. The subsequently exposed public
cold-constructor regression reopens that part of the endpoint review. Reviewer
ran no Cargo. Independent-melt/strict-limit historical focused logs are author
execution summaries; the full run above supplies raw current execution.

**Ran:** independent saved coarse/fine phase comparisons PASS after restoring
cursor fields from frozen control support and validated seed tile/provider.
No saved physical numerical values changed. Reproducible driver:
`artifacts/independent-audit/run-r6-saved-comparison.py`.
Copied audit source initially had stale hashes/paths; those were corrected,
and exact manifest positive plus content/source/dependency/import negatives ran.
Actual manifest-gated reference CLI subsequently executes both arms successfully
(`r6-real-cli-manifest-execute-20261217T1223.log`). Earlier real CLI attempts
1217/1218/1219 FAIL on binding/import-path issues and remain retained.
Artifact suffixes are labels, not independently verified execution timestamps;
the active-effort ledger uses the clock tool, never filename inference.

**Ran:** `run-r6-global95-prearrival.py` verifies day0 V2's48 clocks/24 hydraulic
receipts, day-boundary state, day1 V3 hourly ground transitions, frozen endpoint94
and phase-clock95 prestate. Green log `r6-global95-prearrival-20261217T1210.log`;
initial1205 FAIL is retained. The copied daylight fold needed explicit V3 paired
drainage accounting; primary reviewer is checking that callback and all joins.
Claim is input+raw-receipt caloric/closure/custody, not independent bare numerical
trajectory. Day2 snow mass residual3.469446951953614e-18kg/m², scale0.32kg/m²;
snow energy residual−4.689582056016661e-13J/m², scale1853.7764440477374J/m²;
drainage0.0025051648551266117kg/m²; paired contact293.98861128604767J/m².

Audit compensation tests now assert a valid baseline, typed rejection and two
changed operands. Single-field r5/r6 mutations remain separate evidence. Stronger
tests exposed a missing exact onset=prefix identity, now corrected; independent
energy scales now sum individual absolute operands before cancellation. All
audit-source/custody corrections remain subject to same-primary review; these
tests do not replace production reader validation or the remaining physical matrix.

**Ran, unchanged May on r6:** EXIT1, same `NG-E-003 generic endpoint snow support`,
no output files;8.867s elapsed under concurrent full regression, not a performance
qualification. `artifacts/may-r6/{cli.log,result.json}` binds unchanged inputs and
retained r6 executable. May/overall delivery remain HOLD; no complete independent
May trajectory or default activation is claimed.

Primary same-review audit inspection: custody, manifest execution and the
global95 raw-receipt seed scope PASS; complete audit acceptance remains HOLD.
Two accepted findings return to the audit author: phase GroundClock validation
must include all litter/soil W/L/I/H and phase-ledger balances, not just liquid
and energy; cover cursors must bind tile/provider to their owning clock.
Compensated total-water/ice/soil-phase and foreign-cursor mutations are required.
The production writer received the same completeness checklist for sink/reader
validation. Parent does not promote the current audit PASS logs to full physical
acceptance while these reconstruction gaps remain.

**Ran, regression corrections:** `r6-regression-repair-03.log` records4 focused
PASS (Nextest79ef4c1e); prior01/02 attempts remain. Both public cold constructors
again require Ts<Tf. Warming uses endpoint optics only at exact x=1; ordinary
subfreezing stages retain cold optics. Cap telemetry test now asserts the actual
phase-crossing outcome; timing test uses a discriminating retained-tail rounding
witness. Immutable-r3 Direct→V3 workflow also PASS in `r3-endpoint-math-01.log`
(stage c048f04f, runner594a66f9). These are focused fixes, not a replacement for
the failed frozen full run or final same-review/full-regression obligations.

Primary same-review bounded PASS now closes the endpoint repair and audit-specific
findings. Endpoint source is preserved in `red-green/endpoint-repair-source.json`
and .patch; next-down(1) test explicitly rejects a rounded-Tf temperature before
the exact endpoint. Audit final hash `9a0b17d714128d5de12563cad402d1a62471969d016239efda7c854366032023`;
copied daylight dependency `f2f609876c1f52a15cf87dc3c2c7cb81560550914cb3539e675bf7b1bc1f230a`;
manifest `2f9c9019173bfc4d21ac2e69a62f520d917a2c9b6ee1347cd45caf125775a46f`.
Full W/L/I/H, cursor identity and negative gross melt/freeze pair findings are
closed without restricting signed enthalpy/heat operands. Primary inspected
T1250 mutations, T1251 receipt seed, T1252 manifest controls and T1253 actual
two-arm CLI evidence; reviewer ran no Python/Cargo. Secondary QA is inspecting
this frozen functional/audit evidence. Broader production sink/reader, physical
matrix, terminal lint/full regression and overall qualification remain open.

Secondary QA confirmed the retained r6 outputs, phase comparison and manifest
evidence, but raised a new HIGH input-origin finding: day0 raw-receipt folding
starts from the producer's initial ground state without comparing it to the
control's `initial.mass_temperature_seed` and `native_parameters`. Existing
receipt evidence is therefore conditional on producer ground initialization.
Audit author is adding independent canonical W/L/I/H/T initialization and
seed-divergence mutations; the same QA reviewer will verify. This neither
invalidates the completed receipt calculations nor supplies the missing anchor.

New production GroundClock checks exposed a reader sign bug on real r3
(`v3-ground-clock-r3-02.log`, FAIL). Parent reconstructed retained r6 operands:
GroundClock sensible heat is outward-positive (NG table at line111), but new
reader code added it. Wrong-sign residual−49515.5867862376J/m²; canonical
minus-sensible residual−2.2737367544323206e-12J/m². Raw operand/hash evidence:
`red-green/reader-litter-sensible-diagnostic.json`. Writer is correcting the
reader and adding the discriminating sign test; no tolerance change.

GroundClock reader corrections now pass real r3 and focused checks
(`v3-ground-complete-03.log`,54c4b970). A second sign mismatch was corrected:
soil deltaH is minus incoming receiver-credit minus outgoing owner-debit,
because receiver credits already carry the reciprocal sign. All10 retained r6
layer residuals satisfy1e-6J/m²; operand evidence is
`red-green/reader-soil-face-sign-diagnostic.json`. The completed GroundClock
tranche is preserved in `artifacts/reader-ground-freeze` for primary review.

Detailed publication completion transfers to `/root/publication_completion`
(repository-pinned Terra/medium) after repeated incomplete author handoffs.
`/root/implementation` is paused with no Rust write ownership. There remains one
Rust writer. Scope is unchanged: finish daily/sink semantics and tests, then
physical/failure matrix and lint; same primary and QA reviewers remain assigned.

Secondary QA same-review PASS closes initial-ground anchoring for the declared
r6 dry/thawed fixture: input-derived W/L/I/H/T precedes receipt folding and
seed/output/caloric-compensation mutations reject. Audit hash now
`b6996ad74e458e77c4985b508a345bebac24fe52a6e466f7c5d4f31445888f9d`;
manifest `8d325609fa4bce1dfe38bd52c5dd17dcaebb83710b3ddc093c5fbc582c74f213`.
T1310–T1313 bind these corrected runs; unsupported initial frozen/capacity-active
regimes reject. This is not independent integration of the bare-ground trajectory.

### Prospective physical-matrix construction

Science adviser `/root/phase_discrepancy`, not an acceptance reviewer, is defining
the remaining actual NG40 vectors. Principal adopts a bounded manufactured
exact-end fixture protocol before measurement: fixed synthetic forcing/materials,
independently inverse-solved initial snow enthalpy for onset1800s (<=48 evaluations),
then fixture-only production search within H*±2e-6J/m² (<=48 bisections plus
<=256 neighboring binary64 states), followed by independent onset certification
within1e-6s. Forcing is Ta274K, e550Pa/P90kPa, LW330W/m², SW0, wind0.2m/s;
snowM0.16kg/m²/f=tanh(.016), initial litter274.8K, soils280K/W50kg/m².
This constructs a boundary test; it adds no production search, event snap,
tolerance or physics. May/r3 remain unchanged. Failure to find an exactly
representable ordinary1800s endpoint remains an explicit fixture/acceptance gap;
a variable-support component result cannot silently replace it.

### Near-two-hour reassessment — 2026-12-17 20:28:03 UTC

Charged package effort 1.9842h; project total 25.9648h;
remaining owner ceiling 6.0158h. Concurrent work counted once,
no pure-wait deductions. Functional r6 milestone and bounded phase/reference
proof exist; complete scientific/publication acceptance remains HOLD.

Primary review accepts PhaseDaily's exact ordered phase-subset fold and the
all48 snow/prefix reconstruction. Remaining reader findings: cold GroundClock
W/L/I/H/face checks, vapor diagnostics, full cursor support, top summary endpoint
joins, and independent ground-daily reconstruction before combining with snow.
Paired ground+combined footer mutations currently evade checks that trust the
published ground residual; production and independent audit authors now own
separate raw-clock/hydraulic reconstructions. No finding is waived.

Sink preflight and actual r3 focused runs pass, but do not close these reader
gaps. The publication-completion author's initial19-reader/r3/13-output tests and blocked
lint attempt had no filesystem stdout captures; they remain author execution
reports. Later raw logs were written under repository `artifacts/red-green`;
parent preserved copies in this package's red-green directory with `publication-`
prefixes. Future logs use the package path and unique attempt labels.

Physical-matrix review accepts inverse-initial-H manufacture as a kernel test,
not an ordinary supplied-input history. Production bit-exact1800s and ordinary
exact-end coverage remain unproved. Independent inverse used8 root evaluations
plus2 post-root certifications. Translated ground enthalpy has an algebraically
equivalent ODE but stricter adaptive error weighting; it is not numerically
identical merely because tolerance constants are unchanged. Design custody still
needs the translated log and numerical environment. No solver-family independence
claim is made for two DOP853 coordinate formulations. Fresh positive multi-clock
sigma100/arrival92 and physical negative sigma25/arrival93 controls are
prospectively adopted; original May/r3 remain frozen. Exact capacity is rejected
only on actual attempted positive drainage into an incapable receiver; guard
preemption and injected-versus-physical failure claims remain distinct.

Next decisions: close reader/sink and whole-day audit gaps, execute a coherent
ordinary candidate, then physical/failure matrix, lint and terminal frozen full
regression with same-review verification. Remaining fit is not yet established;
the eight-hour ceiling and May/overall HOLD are unchanged.

### Whole-day audit and cold-fixture correction

**Ran:** independent raw48-ground/24-hydraulic reconstruction now executes in
`artifacts/independent-audit/r6-whole-daily-audit-20261217T1346.log`.
Ground mass/liquid residual is −1.817903466649895e-14kg/m² and energy
6.882874004077166e-8J/m²; reconstructed combined energy is
6.882828529342078e-8J/m². The difference from the producer's approximately
9.85e-8J/m² is under review as arithmetic-order disagreement, not silently
replaced with the producer value. Paired footer, scale and owner/receiver
mutations reject in T1345. Source is retained under `fixtures/final-source`
with its manifest. Primary same-review inspection is pending; the earlier
manifest-gated reference CLI is stale after this audit dependency change.

Production author corrected its earlier completion report: the full common
cold GroundClock validator was rolled back after exposing invalid synthetic
fixture states. Failed attempts4/5 and rollback evidence remain. Signed
enthalpy admission, cursor end and first/last summary joins remain implemented.
The sole Rust writer is directed to repair those fixtures, activate complete
physical checks, and finish independent ground-daily/combined reconstruction.
Passing the reduced suite does not close cold-clock validation. No tolerance
or acceptance change is authorized.

Primary same-review **Static HOLD** found the audit's local clock checks and
daily hydraulic fold were not joined: `audit_v2_ground` does not perform the
48-clock/24-hour bridge provided by `v2_ground_fold`. Audit author now adds
that bridge and an internally closed, detached-clock mutation. Scalar footer
comparisons were cleared: the approximately2.97e-8J/m² ordering difference
is below absolute1e-6J/m², and the large daily scale is not used to admit
footer disagreement. Full transitive source and mutation-driver custody must
also be bound and verified before audit closure.

### Predeclared matrix execution exposes another publication blocker

**Ran:** parent prepared separate frozen controls under
`artifacts/physical-matrix-execution/inputs-freeze.json`, regenerating canonical
PC5 dry receipts with fixed Ta274K/e550Pa and proper new clock support. No May
or r3 bytes changed. The retained r6 binary executed each once; commands,
input/binary hashes, exits and inventories are retained in each `r6-*` run.

Sigma100 multi-clock and recooling controls reject before execution at
`supplied_native_v2.cold_run`: the runtime qualifier still requires sigma25.
NP17 grants other sigma values schema/static-law authority but explicitly
retains numerical/trajectory HOLD. The planned sigma100 ordinary trajectory
is therefore blocked, not demonstrated; no guard widening has been authorized.

Sigma25/arrival93 reaches publication and fails
`native_daily.inward_snow_drain`, not the predicted optical guard. The sink
compares an ordered hourly sum of individual drainage enthalpies bitwise to
Lf times the hourly sum of masses. Binary64 multiplication does not distribute
over summation. The writer is assigned receipt-level identity validation plus
preservation of ordered aggregate operands, with a discriminating two-clock
regression. This execution does not establish the expected physical negative;
the adviser prediction remains unconfirmed. Day1 is committed, day2 absent.

After further incomplete author returns, sole Rust ownership transfers to fresh
`/root/reader_repair` (pinned Terra/medium); both prior authors are paused.
It owns the synthetic fixture correction first, then this actual multi-clock
publication failure and remaining raw-ground reader reconstruction. Primary
and QA reviewer identities remain unchanged. At20:39:13UTC charged effort is
2.1703h, project26.1509h, remaining5.8297h; no pure-wait deduction.

Primary same-review **bounded PASS** closes whole-day audit bridge and custody.
Audit SHA `4f49086e750be2802692be29196eb12711f6b9150c0e91e21e0c1203eaa22457`
calls the unmodified-clock bridge before inserting D/HD into its private daily
adapter. T1405 mutations, T1407 whole-day evidence, T1408 manifest controls and
actual two-arm execution bind the final transitive sources. Reviewer inspected
logged execution, did not independently rerun. Broader package HOLD remains.

Parent and adviser corrected the physical timing prediction against NG1825–1836
and SnowCover RightEndpoint authority: exchange uses carried old f; updated
proposal f is the post-clock geometry. Thus arrival93 permits phase94 and95,
with the changed geometry applying to96. New separate timing controls were
frozen before measurement in `physical-matrix-execution/timing-inputs-freeze.json`;
original predictions, controls and failed results remain intact.

**Ran, retained r6:** sigma25 arrival93 plus a fresh canonical0.001kg/m² dry
receipt at endpoint94 commits both days. Input SHA
`05e93a2a891f0fbc8abb75ca65331d893c387d5b8f215e952bbe265cb92a2a5f`;
day2 SHA `a5e3fa6ae6764ab5cb8287a7493906c44167c473869f5d60699508cbe271c06d`.
Phase94 onset123.51888270781497s, post-endpoint H−0.4042431623750147J/m²;
phase95 begins from that exact negative H, warms0.8048293554911401s and ends
H0. Gross melt amounts0.0025147470499183753 and0.002719628851227757kg/m²;
drainage0.0025059971685939494 and0.002710180745709673kg/m². This is an actual
recooling/re-entry milestone, pending independent refinement/current-source
publication qualification. The bitwise hourly guard happens to pass these
particular values; the distinct no-recooling case remains its discriminator.

Timing-corrected sigma25 arrival92 rejects at `NG-E-001 generic cold clock
custody`, day1 committed/day2 absent. Static inspection suggests the optical
fraction bound0.04 preempts covered-mass support at clock95; precise independent
operand confirmation and transaction-state regression remain open. No successful
physical second crossing or exhausted-ice trajectory is claimed.

### r7 source and actual multi-phase CLI

**Ran:** fresh writer corrected missing synthetic top-level summary fields;
the earlier assertion that its GroundClock balances were invalid was inaccurate.
Reader19/19 and immutable-r3 workflow pass. The shared validator now guards
array cardinalities before indexing, includes rain/drain energy and derived
vapor diagnostics. Output40/40 passes. Current-source two-phase workflow
explicitly demonstrates `sum(HD_i) != Lf*sum(D_i)` in binary64 while each
individual receipt satisfies exact HD=LfD, then successfully publishes.

All12 Rust paths are preserved in `artifacts/reader-sink-r7-freeze/source`, with
patch SHA `56360c8e88ddc92f9e71fc3a3f547735e82d1338118505e66301b109e75b42ea`
against c3c55c615f78c4477ed8cbe9621fdb7b881ab766. Release build succeeded;
all source hashes rechecked before authoring resumed. Retained binary SHA
`15ee9b1593686ab576b718f4599a43b463fbbcd57e7cfed89237f3ff6cb40a23`.

Ordinary CLI evidence in `artifacts/functional-r7`: r3 PASS with identical
day2 bytes; two-phase arrival93 PASS, day2 SHA
`60dc22fc48fa65e57fd6158351ad3a976afe958ad92324bc9216649022e32bd5`;
late negative rejects with day1 only. Recooling FAILS at
`native_daily_v3.clock_bind`: new sink preflight incorrectly compares the
post-endpoint material mass/age to the earlier pre-receipt phase endpoint.
Writer must reconstruct the separate P/H/age endpoint join; this finding reopens
sink acceptance despite the passing no-receipt case.

Independent recooling coarse/fine sequential phase94→endpoint→phase95
comparison passes, but whole-day audit FAILS strict combined energy scale:
published394813479.2508138 versus rebuilt394813479.2508137J/m² (one ULP),
preserved in `recooling-timing-audit-20261217T1427.log`. Audit author is tracing
canonical addition order and whether inserting HD into an existing liquid
energy operand before taking absolute values loses uncancelled scale custody.
Earlier bounded r3 audit PASS does not close this newly exposed multi-clock
scale gap. No tolerance change or broad daily-scale comparison is adopted.

Recooling preflight correction now passes the current debug CLI and reproduces
the retained r6 day2 bytes exactly. It reconstructs post-endpoint mass, H and
diluted age from the phase survivor and separate sealed receipt. Source snapshot,
patch and execution hashes are retained in `artifacts/recooling-preflight-fix`;
same-review acceptance remains pending.

Execution ownership is now bounded explicitly: `/root/raw_ground_reader` is the
sole Rust writer for the 48→24 ground bridge and raw daily/combined reader;
`/root/audit_scale_order` owns the independent Python scale correction and
three-case evidence. Earlier authors are paused. Both new authors use the
repository-pinned Terra/medium route, with the same primary and QA reviewers
retained. This addresses repeated diagnosis-only/partial returns without
renewing scope, budget or scientific acceptance.

The audit scale correction reports recooling whole-day PASS with canonical
ground394809762.2908512 and combined394813479.2508138J/m². The remaining
discrepancy was compensated `math.fsum` versus ordered canonical additions;
separate D/HD accounting was necessary but insufficient. Final mutation,
three-case source custody and same-review verification are still in progress;
the earlier strict failures remain preserved.

### Coherent raw-reader checkpoint and immediate regression

**Ran:** raw-ground reader author reports runner check,19 reader tests and
all three real Direct→renderer→reader/publication controls PASS, including
the new recooling regression with frozen input and output hashes. Raw 48→24
ground aggregation, daily authoritative/diagnostic totals and ground/combined
footer reconstruction are implemented; required paired-mutation completeness
and exact operand ordering are under primary same-review inspection. Long
function decomposition/formatting and strict lint remain open, with no new
suppression added.

All12 Rust files are frozen in `artifacts/raw-ground-reader-freeze/source`;
patch SHA `1dca72e660c3fd4b4ff54f1b15370ed0716fb9062664826ee1d012685c48d834`,
base c3c55c615f78c4477ed8cbe9621fdb7b881ab766. Rust authoring is paused for
immediate full-workspace correctness, covering the earlier three regression
repairs and current publication changes. Source, HEAD and index remain frozen
until exit; no tracked record edits, staging or commit during the run. Reviews
and independent artifact-only calculations may continue. This is not final
qualification; physical matrix, lint, fix verification and terminal reconciliation
remain required.

**Ran, frozen r8 regression:** Nextest75799e15,2,984 tests:2,979 PASS,
5 FAIL,41 SKIP,918.410s. All five failures are the synthetic V3 fixture
baselines (ground, mixed clocks, history, integrals and radiation); the three
real workflow tests pass. Raw stdout and full JUnit are retained in
`artifacts/validation-r8`; source/HEAD/index hashes matched before and after.
The earlier19-test PASS is an author report without a source-bound raw log
identified for this exact candidate; it does not override this direct failure.
Source authoring is now unfrozen for correction.

Primary same-review clears common GroundClock physical checks, signed energy,
rain/drain/vapor diagnostics, cursor and top summary joins, separate ordered
D/HD with individual HD=LfD, and endpoint recooling M/H/age chronology.
It retains HIGH on the raw daily bridge: missing face/thermal-phase aggregation,
hydraulic edge totals/topology/per-layer effects, transport phase and hourly
vapor joins. The requested paired-footer, cancellation, detached-clock,
nonzero-edge and vapor mutations were absent. Sole Rust ownership now belongs
to `/root/hydraulic_bridge_fix` (implementer role, Terra/medium), which prepared
an unapplied draft during the full run and is authorized to apply, complete
the tests and repair fixtures after unfreeze. Actual V3 includes24 WB14 partition
records; their absence in a synthetic fixture is not a schema/scope blocker.
Gross ingress must also retain its canonical WB14 receipt custody.

Custody correction: the earlier reader author overwrote the parent's full
twelve-file freeze patch with a two-file patch. Parent preserved the latter as
`raw-ground-reader-freeze/author-two-file-source.patch` and restored the exact
full patch1dca72e… from the unchanged live diff, verifying its original hash.
The two-file manifest now references its distinct patch. No source under test
changed and neither patch was lost.

### Independent audit ordering — same-review closure

Primary rejected an intermediate audit that selected between two expected
scale trees using the published result. Its T2119/T2120 footer PASS statuses
are **nonqualifying**; physical trajectory comparisons remain separate evidence.
The fixed sink has one deterministic addition tree: hourly ledger, face and
contact operands form one RHS, followed by one grouped endpoint RHS. A second
review found flat clock drainage accumulation where the sink first joins each
clock pair, then folds24 hourly tuples. Both defects were corrected without
changing tolerance or forcing.

Primary **Static + Ran bounded PASS** closes these findings at audit SHA
`a33e13b37d751362cc8e25f0c0444cb80c7e97817d1873920a16eef28687f215`.
Fresh T2145/T2146 evidence binds R3, recooling and sequential two-phase R7,
all mutation controls, final source snapshot and executed manifests. The
reviewer independently ran `fixtures/inward-hour-fold-arithmetic.py` with the
recorded library path: PASS. Its four-receipt/two-hour discriminator is explicitly
nonphysical arithmetic evidence, not an ordinary trajectory. An initial bare
shell attempt lacked libstdc++; no numerical assertion executed in that attempt.
The one-ULP alternative footer now rejects. Separate D/HD and exact HD=LfD
receipt validation remain intact.

Secondary QA is reviewing the updated three-case audit custody and the new
adviser physical-matrix evidence. One named evidence question is whether the
10s/3s DOP853 caps actually refine accepted supports when adaptive steps are much
shorter; no additional refinement or acceptance waiver is presumed. Production
matrix execution, strict lint, final full regression and all remaining review
fixes are still open.

### Three-hour reassessment — 2026-12-17 21:31:10 UTC

Charged package effort3.0361h; project27.0167h; remaining ceiling4.9639h.
All elapsed wall time is charged once, including concurrent work and waits.
The functional milestone is established for R3, two-phase and recooling controls;
May/overall delivery remains HOLD. The next test is now the complete reader
mutation/workflow batch, followed by production physical vectors, strict lint
and terminal frozen regression. Broad assignments repeatedly returned partial
increments; the current implementer is completing bounded code/test steps.
No scope or acceptance requirement has been removed.

The implementer has now applied edge authoritative/posting reconstruction,
per-layer edge and transport-phase bridges, thermal vector sums, WB14 equations
and ingress tie, and hourly vapor diagnostics. The five frozen baseline failures
were traced to missing hourly top/face fields in the synthetic fixture; adding
the required zero fields/partitions makes all five V3 tests pass under libtest.
The required Nextest module+three-workflow+new-mutation batch remains to run.
Draft files were initially written under repository `artifacts/hydraulic-bridge-fix`;
parent retained copies and hashes in this package's
`artifacts/hydraulic-bridge-draft-custody`, leaving originals intact.

Secondary QA **Ran** an unchanged-driver instrument for the six physical vapor
arms: coarse accepted maximum dt is exactly10s, fine exactly3s in every arm.
The caps bind beyond initialization despite many shorter adaptive steps;
coarse/fine full-field differences remain below2.5e-4 of allowed magnitude.
The concern that these arms did not actually refine support is cleared.
Sequential recooling accepted-step telemetry is being checked separately;
its existing all-field comparison and current audit ordering remain valid
within their stated evidence scope.

### Reader hydraulic positive and audit custody correction

**Ran:** focused Nextest25/25 PASS, including three ordinary NG40 workflows,
against publication reader SHA
`8e71a8f1433a4e5224a4ea58a959066b0b6c765b2efd16828c0962e8c534c80f`;
log [hydraulic-positive-custody](artifacts/red-green/hydraulic-positive-custody-20261217T2146Z.log).
The new independently constructed analytic wire fixture transfers0.25kg/m² and
100080J/m² internally, melting0.05kg/m² in the receiving layer. Positive
admission, detached bridge, gross-side and paired-footer mutations execute.
The generator and frozen JSON are in [hydraulic-positive-fixture](artifacts/hydraulic-positive-fixture/).
This is conservation/admission evidence, not an integrated NG40 trajectory.
Primary is independently reviewing this reader increment, including closed
shapes, lineage, hourly WB14 ties, transport phases and uncancelled scales.

Secondary QA found a missing hourly external-ingress to WB14 partition tie in
the independent audit. The author added the actual whole-day helper invocation,
canonical donor lineage and gross receiver-side identity. QA **Static + Ran
bounded PASS** verifies the corrected implementation and nonzero component,
wrong-lineage and partition-compensation controls at audit SHA
`76549f8b7d7742e6fe981e731167406986b2d93fe3c30cc9cc542fd6c0c13d96`.
Fresh T2200/T2201 R3, recooling and two-phase evidence/custody is retained.
Root additionally executed separate receiver-credit M and H mutations, both
REJECT, without altering the audited source or existing frozen manifests;
[raw log](artifacts/qa-evidence-r8/wb14-gross-credit-mutations.log) binds source,
base component and mutation-script hashes. Same QA verification of this added
coverage remains pending.

QA also verified recooling step telemetry: coarse accepted maximum steps
4.5376s and4.1653s versus fine3s in the two remainders, with differing accepted
histories. The refinement-support concern is cleared. Physical production
vectors, exact-end trajectory, complete failure/retry evidence, strict lint and
terminal full regression remain open. The sole writer now owns bounded solver
physical-matrix tests; the reader is frozen for primary review. May and overall
package remain HOLD, with no acceptance reduction or production activation.

The hydraulic implementer twice returned inspection-only for the next physical
fixture task without a compiler or scientific blocker. Principal reassessment:
reuse the completed reader work, revoke that writer assignment, and assign a
fresh implementer (`physical_vectors`) the smaller actual zero-vapor kernel
trajectory plus full oracle comparison. Only solver test code is writable;
reader review continues independently. This changes execution approach, not
scope, acceptance or the owner ceiling.

### Primary reader review — six accepted blockers

Primary `/root/primary_review` **Static: HOLD** at reader SHA8e71a8f…c534c80f
(inspected retained25/25 log, no reviewer test execution) found:

- Endpoint energy scales use absolute total H rather than ownerwise absolute H.
- Raw posting algebra and tolerant footer comparisons do not reproduce the
  renderer's exact hourly scale/contact tree, hourly D/HD fold and endpoint RHS.
- WB14 reused one enlarged scale instead of the two canonical three-term scales.
- Recursive map grammar and hourly ordinal/interval/receipt identity are open;
  egress sink enums and null endpoint fields are insufficiently constrained.
- Plant egress authoritative debit/credit custody is not reconstructed.
- A duplicate phase-ground check still rejects legitimate negative signed energy.

All six are accepted. Fix intent: reconstruct the single canonical renderer
fold directly, retain ownerwise scales and per-equation bounds, close each
nested wire shape/identity and reconstruct Plant postings. Add mixed-sign owner,
one-ULP scale, boundary-discriminating WB14, recursive unknown/missing/identity,
nonzero Plant and negative signed-energy controls. No footer-driven choice of
expected arithmetic, new tolerance or physics is authorized. Positive internal
transfer coverage alone does not qualify this reader. Same primary verifies
these fixes after the solver's currently assigned bounded test increment.

Secondary QA corrected its initial failure-matrix search after inspecting the
actual runner tests: V1 day-publication/final-manifest stage/install retry and
V2 snapshot mutation/retry are already exercised by the existing runfile suite;
low-level publication covers header grammar, late cleanup and races. The
remaining specific gap is the mixed V3 path with injected day publication and
final-manifest stage/install failures followed by identical retry. V3 body
mutation tests and positive CLI runs do not by themselves close that gap.
QA independently verified the separate WB14 gross-credit mutation log/source
hashes: positive PASS followed by M-only and H-only REJECT. That added coverage
is now closed without changing the previously reviewed audit source.

### First production physical vapor arm

**Ran:** actual `generic_cold_clock` zero-vapor isothermal test PASS1
(885 skipped), solver SHA
`93c757c964031beb02737a7c07935d023423ea72221ed98397d3742e85beec51`;
[log](artifacts/red-green/ng40-zero-vapor-focused.log). The fixture uses the
predeclared physical state/parameter set and independent cap3 oracle; onset and
prefix are exactly0s, remainder1800s, zero vapor directions and unchanged input
owner are asserted. No production physics changed. First run rejected an
inconsistent litter fixture because unrelated RME parameters were retained;
parameter mapping was corrected. The implementer overwrote that red log during
the green run. Only its reported stderr (`Invalid("litter caloric consistency")`)
remains in the agent transcript: this is a retention failure, not full raw red
custody.

**Qualification pending:** the new test helper adds a two-operand relative
allowance to scalar comparisons. The existing independent comparison protocol
uses field-specific absolute limits. Primary is adjudicating this explicit
mismatch; the focused PASS does not waive the stricter protocol or qualify the
new physical matrix. Existing ordinary trajectory audit evidence is unchanged.
Reader exact-fold correction now owns sole Rust writes; solver tests are frozen.

Primary **Static HOLD/HIGH** confirms the zero-arm helper's relative allowance
is unauthorized for independent trajectory comparisons: use absolute-only
1e-9kg/m²/1e-6J/m² and the existing temperature tolerance. It also identifies
missing carried temperatures, litter SW/LW/sensible, litter condensation and
evaporation M/H, and soil-face energy vectors. Both findings are accepted;
exact zero/support and immutable-owner checks are sound. The physical author
is preparing the complete mapping read-only while the reader author retains
sole Rust write ownership. No new physical-arm qualification is claimed yet.

### May independent-reference feasibility

Science adviser `/root/phase_discrepancy` **Ran + Static: NOT ESTABLISHED**.
The immutable May input parses48 clocks and needs ten bare clocks (18000s)
before endpoint9/first occupied clock10. Current cold reference rejects its
actual zero-snow/zero-cover entry (`cold RHS material/cover domain`); this is a
reference capability boundary, not a May physical failure. Existing bare-prefix
helpers use input plus producer receipt reconstruction, not an independent bare
numerical solve. Occupied drivers also require producer ground/radiation seeds;
hydraulic helpers audit transfers rather than independently generating them.

Input-only endpoint9 is0.0036kg/m², −17.540609330314524J/m²,
fraction0.0003599999844480008. That fold cannot supply evolved ground state.
The GDB endpoint35 quotient is2.902457092008103kg/m², below4: correct guard
arithmetic conditional on producer operands, not independent trajectory proof.
No coarse/fine May run was dispatched and no approximation or seed substitution
was introduced. [Feasibility probes and custody](artifacts/may-feasibility/)
preserve the exact boundary. Independent May trajectory remains a qualification
gap requiring a bare numerical reference plus input-driven hydraulic chronology.

For the planned physical capacity-negative test, principal clarifies that no
regime change is needed: begin at capacity−1e-9kg/m² with a canonical warm liquid
state and positive phase drainage, then require typed rejection of the crossing
trial and unchanged owner. An initially over-capacity state alone is insufficient;
exact-capacity entry remains outside the strict phase-clock domain. The existing
W<capacity guard is preserved.

### Reader exact-fold first tranche

Reader author paused at SHA
`770d96d76c10d726d9a22560ed718dfb802b5a0edf8cfbc6ee2b4e4dcdbbc8bf`.
Applied renderer-order receipt/scales and endpoint RHS, ownerwise energy scales,
hour-paired D/HD folded over24 hours, exact footer bit comparisons, separate
WB14 three-term bounds and signed phase-ledger energy admission. The original
analytic JSON79b1… is preserved; regenerated02622f… derives floating-point
liquid residual/scale explicitly from the analytic operands and canonical order.
The initial attempted energy-scale simplification omitted post-litter H and
inward HD; root rejected it, and the original mathematical2H+1134240 sum was
restored before testing. Contact scale is precomputed as a grouped operand.

**Ran:** author libtest9V3 and3ordinary workflows passed; parent then executed
required Nextest directly: **25/25 PASS**, [log](artifacts/red-green/reader-exact-fold-nextest-r1.log).
Clippy remains blocked by19 orchestrator lib findings before reaching runner.
Primary is reviewing fixed HIGH1–3/6; HIGH4–5 grammar/Plant and explicit
melt/freeze grouping/discriminators remain open. No full reader qualification.
Solver author now owns only the strict full-vector three-arm test increment;
reader source is frozen for same-review verification.

Primary same-review **partial PASS / HOLD** at770d96d… closes the hourly
scale/contact tree, pair-then24-hour drainage fold, strict footer bit comparison,
separate WB14 bounds and signed ledger-energy admission. Remaining endpoint
energy tree incorrectly groups full endpoints and folds litter with soils;
canonical order is one RHS `initial_litter + sum(initial_soil) + final_litter +
sum(final_soil) + abs(inward_HD)` using zero-seeded soil sums. Mixed-sign owner
and canonical-versus-broadened WB14 discriminators are still missing. Retained
Nextest25/25 is valid but nondiscriminating for those gaps. All remaining
findings are accepted; reader author prepares corrections read-only during the
strict physical-arm writer window.

### Strict full-vector three-arm production execution

**Ran:** `ng40_physical_isothermal_vapor_arms_match_independent_oracle`
Nextest PASS1 (885 skipped), actual canonical `generic_cold_clock` for fixed
outward/zero/inward vapor cases. Solver SHA
`4255edd1f7e5ffee9ff81e7493420c3558681b76cbb04b878d0ae127cdf25759`.
The test replaces the unauthorized relative allowance with absolute-only
comparison: mass/age1e-9, energy1e-6, carried temperature1e-9K, matching the
retained field comparator. It compares all46 independent coordinates, report
litter and soil-face fields, carried stores and temperatures; vector cardinality,
0/0/1800s support and unchanged owner/deposit are asserted.

[Green raw log](artifacts/red-green/ng40-three-vapor-arms-attempt-002.log)
reports maximum absolute differences (mass kg/m², energy J/m², temperature K):
outward3.0358e-17/1.2006e-10/0; zero1.3878e-15/1.8918e-10/0;
inward2.4981e-16/9.2744e-11/0. First compile attempt had47 inward literals
where46 were required; [red log](artifacts/red-green/ng40-three-vapor-arms-attempt-001.log)
is retained. No production physics or tolerance changed. Primary is verifying
the complete mapping and prior HIGH fix. Physical negatives/exact-end remain
open; reader author now owns the remaining full correction tranche.

Primary same-review **partial PASS** at4255edd1… closes absolute tolerance,
all46 oracle-coordinate mappings, carried temperature/water, exact support,
cardinality and immutable inputs. A narrow remaining assertion gap is accepted:
check report HD=LfD and phase heat=Lfm, duplicate report post-mass against the
returned/independent mass, direct post-age within1e-9days and exact returned
snow H=0. The executed46-coordinate result is valid; full arm acceptance awaits
these explicit derived/custody checks. Same reviewer will verify the added
assertions after the current reader writer window.

### Reader test-first reassignment

Reader author applied hourly exact shape/ordinal/request joins, production
request/rain/hour/partition ID joins, nonnegative edge/partition mass and typed
metadata/provenance deserialization through existing deny-unknown wire types.
Reported25/25 Nextest evidence is retained in the reader-grammar, wire-binding
and typed-wire logs. Last reported source SHA4c9c0199… . Those positive cases do
not prove recursive closure. Two subsequent explicit mutation-test assignments
returned without completing the matrix. Principal changes execution approach:
pause `reader_exact_fold` and assign `physical_vectors` the bounded actual
public-header mutation test first, followed by correction of exposed missing
key/type checks. It owns only publication.rs during this window. No unqualified
reader acceptance or production activation is inferred from the positive runs.

The reassigned test-first increment now retains an actual public-header red:
`diagnostics extra: Ok(())` in
[actual-header-core-attempt001](artifacts/red-green/v3-actual-header-core-attempt-001-red.log).
This directly demonstrates the open accounting-map grammar; prior happy-path
runs did not discriminate it. The author is fixing against this test.

Secondary QA independently verifies the new Plant analytic fixture SHA
`9453d6b3e91a352bdb52bcaa7a8541b694f2adf93a0e5a552878c7925dbd64e8`:
M2→2.25, liquid1.9→2.15, ice0.1→0.1kg/m²;
H2282352.3186344216→2349072.3186344216J/m². Exactly one0.5/166800
D/HD credit and one0.25/100080 Plant egress produce zero four-axis residuals,
scales5/4.8/0.2/4898304.637268843, Plant debit-only authority and null external
receiver credits. This is wire-conservation evidence only. QA also confirms
May feasibility input/audit custody and its correctly bounded NOT_ESTABLISHED
independent-trajectory claim; the zero-snow reference rejection is not being
reported as a May physical failure.

### Public grammar review and remaining semantic admission

The public accounting/metadata mutation batch now passes27/27; final raw log
is [actual-header-focused004](artifacts/red-green/v3-actual-header-focused-attempt-004.log).
Metadata attempt001 was a test mistake: replacing a string by another string
was not a type mutation; Bool is used in the green case. The original accounting
unknown-field red remains genuine. Parent froze publication reader SHA-256
`c522ea28e420c3d35b7ec22a5028c7a767294bf816fd437bcdfe647a065aed9b`
in [reader-grammar-review-r1](artifacts/reader-grammar-review-r1/).
The implementer reported a40-character Git blob hash; this SHA-256 is the
parent-verified file identity used for review.

Primary **Static + retained Ran partial PASS** closes exact accounting maps,
cardinalities and typed recursive metadata grammar, plus the existing hourly
joins. HIGH4 still requires complete Binding/sink/day/request/rain identity and
support joins, deterministic24*d+h+1 intervals and canonical Revision15 semantic
domains. The required canopy-provider key must be present and null, not merely
an Option accepted by serde. These findings are accepted; use canonical shared
admission predicates, not a divergent hand-written domain checklist. Existing
`SuppliedNativeDayEnvelope` admission contains most relevant checks; no missing
provenance may be fabricated to reuse it. The current writer first completes
Plant and arithmetic discriminators, then closes semantic admission.

QA's independent Plant recomputation is now reproducible in
[script](artifacts/qa-evidence-r8/plant-closure-recompute.py) and
[raw log](artifacts/qa-evidence-r8/plant-closure-recompute.log), which bind the
fixture/script hashes and count the D/HD credit and Plant egress exactly once.

### Four-hour principal reassessment — 2026-12-17 22:29:23 UTC

Package charged4.0064h; carried project total27.9870h; remaining3.9936h.
All elapsed wall time is charged once, with no pure-wait deductions. The
functional milestone is established by three ordinary published controls and
strict independent three-vapor-arm execution. Overall qualification remains
HOLD because May fails and independent May carry is unavailable.

The last hour exposed real reader acceptance gaps through independent review
and actual public-header red tests. Partial implementation-only returns were
reassigned to a test-first implementer; this now produces retained red/green
results. Continue that approach. Priority remains closing reader semantic and
arithmetic findings, then physical/atomic negatives and exact-end search,
followed by strict lint, frozen full regression and same-review verification.
Reserve the final portion for source recovery and scoped qualified commit/push;
no automatic budget extension or scientific acceptance reduction is permitted.

### Plant and arithmetic discriminator execution

**Ran:** focused31/31 PASS at publication SHA
`9d9c28481daa30130418f3174996433ce4409099e66a6a4a681e7119289e990b`;
[green](artifacts/red-green/v3-plant-arithmetic-focused-attempt-003.log).
A literal-type compile red is retained separately as attempt002. Added
production-used tagged-edge exact key/null checks, valid independent Plant
fixture with debit/credit/gross/lineage/missing/extra mutations, ownerwise H
component checks, nonzero WB14 baseline and the1e12-runoff bound discriminator,
and arithmetic grouping checks. Parent froze
[reader-arithmetic-review-r2](artifacts/reader-arithmetic-review-r2/) for primary.
The reviewer must still distinguish ownerwise-absolute and binary regrouping
coverage and confirm the M/F test reaches the production fold; no blanket PASS.

Principal expands the sole writer's next unit to publication.rs plus the
already-touched orchestrator supplied_native_contract.rs for pure shared
admission extraction. Existing full-input forcing-source validation remains;
the published-parts helper must not fabricate the absent day-level provenance.
Use canonical NP15 identity/domain predicates and existing qualified plant-free
admission, add coordinated metadata/domain/required-null mutations, and preserve
all numerical bounds. Physical negatives/transaction tests/exact-end, lint and
terminal full regression remain queued within the unchanged ceiling.

### Shared semantic admission and arithmetic corrections — 22:51 UTC

**Ran:** the expanded runner admission/publication batch passes 52/52,
including the occupied hydraulic bridge and all three ordinary V3 workflows;
[raw log](artifacts/red-green/v3-semantic-admission-attempt-010.log).
The constructor now validates forcing-source provenance, then delegates to the
same published-parts admission used by the reader. No day-level provenance is
fabricated. Publication joins binding, sink, day, requests, qualified plant-free
support and hourly rain custody, and requires the nullable canopy key.
Two old tests intentionally constructed invalid envelopes; they now exercise
earlier admission rejection or a bad packet paired with a valid original
envelope. This is not claimed as the genuine late physical rollback test.

The production-used endpoint RHS and nonnegative gross M/F grouping helpers
now have binary64 discriminators; [focused green](artifacts/red-green/v3-arithmetic-corrections-attempt-002.log).
Primary reviewer `/root/primary_review` independently checks these fixes at
publication SHA `9b62e628573516168322f6a2b2a0617133d45e94fb00d65256e09a3d5f42180e`,
contract SHA `695a012af8150441457de6f7c7c8618aa8cfbbea838013967629739f06b39f93`
and supplied-native tests SHA `dc82370bc95f496ab121a9cfd4769f38c7b0cbb3f13cc5bfc15a3191802993fb`.
Those files are frozen for that review. Sole writer `/root/physical_vectors`
now owns solver.rs for the missing derived phase assertions and actual physical
negative controls. Whole-package HOLD and the 02:29 UTC ceiling are unchanged.

### Same-review semantic verdict and physical negative falsification

Primary `/root/primary_review`, **Static + retained Ran**, closes both arithmetic
findings and the binding/identity/support/domain portions of HIGH4 at the frozen
semantic-r3 source. It finds no unsupported common-constructor tightening.
HIGH4 remains open because shared rain admission checks finite H/T but omits
`NativeGroundHourlyRainReceipt::validate_for_duration`: T in [250,320] K,
zero mass with zero H, and the positive-mass liquid caloric equation/tolerance.
Changing only actual baseline rain temperature to 200 K discriminates this
omission; ledger detachment mutations do not. The writer must call the canonical
validator and test these three cases. No duplicated tolerance is authorized.

**Ran:** solver negative attempts003–005 preserve the first mismatches with
predicted errors. Reverse forcing first rejects at `resolved snow phase`,
before the predicted reverse-rate guard; optical exit rejects at
`generic cold optical response`. These observations must not be reported as
execution of a later guard. The warm near-capacity fixture W=2.4−1e-9 kg/m²
succeeds with final W=2.3894076842853944 kg/m²: litter evaporation exceeds
positive snow drainage. Positive D alone was an insufficient premise.

Principal prospectively authorizes one corrected synthetic capacity fixture:
retain W=capacity−1e-9 and the same forcing/soil, set litter T=Tf+0.01 K with
canonical liquid H, and first require a positive actual net litter-water
rate (drainage minus evaporation plus condensation). Then test the canonical
capacity rejection and unchanged owner/deposit. This is a physical fixture
correction, not a production guard change or forcing search. If the premise
fails, retain the unestablished result. The failed warm fixture stays visible.

Parent inspection caught that reverse attempt003 also changed humidity to
zero, contrary to the prepared fixture. Its `resolved snow phase` failure is
therefore not evidence for the declared zero-vapor-humidity case. With the
canonical q=0.00423503058597626 restored, the declared LW0/litter320 case
rejects at `resolved reverse melt`. Attempt008 passes the negative and full
three-arm tests, but its capacity premise still used an assumed component
power/vapor pair rather than the actual stage derivative. That green is partial
and nonqualifying for the net-filling premise. The writer must replace that
probe before handoff. The corrected cool capacity case does reject at
`resolved litter water`; the earlier warm successful case remains retained.
QA's interim inventory saying the capacity case rejects was ahead of executed
evidence and was corrected by the principal; it is not a signoff.

### Physical negative correction and canonical rain fix

**Ran:** [negative attempt009](artifacts/red-green/ng40-negatives-attempt-009.log)
replaces the invented component premise with the actual initial `Clock::stage`
using the real prepared thermal/solar response. Both drainage and net litter
water rate are positive at the corrected near-capacity state; the actual clock
then rejects at `resolved litter water` with unchanged owner/deposit.
The full three-arm derived assertions and the declared reverse/optical/entry
negative batch passed in attempt008; no-ice remains an entry rejection, not
an observed trajectory reaching exhaustion. Frozen solver for primary review:
[physical-r4](artifacts/solver-physical-review-r4/), SHA
`1dbe1da6d27749156ed5f57e93ed89ead5788b1fef55341438c7e99c38dac28c`.

Published rain now invokes the canonical hourly receipt validator. The actual
header T=200 K mutation rejects; a direct shared-helper test independently of
sink-ledger checks admits M=1 kg/m², T=273.15 K, H=333600 J/m², rejects matched-rate
wrong H, and rejects zero mass/nonzero H. [Helper green](artifacts/red-green/rain-helper-attempt-001.log)
and [combined green](artifacts/red-green/rain-and-capacity-attempt-002.log)
are retained, including the preceding compile red. Primary checks frozen
[rain-admission-r4](artifacts/rain-admission-review-r4/) contract SHA
`2a66a5f4c08c6f35a08c6e1e4e92d165aedb9ce3d75db03d2e280cdf6794a8c9`
and publication SHA
`6f74766e736206226230207a50c136e79bf76c316ec4ec951face3bab57ae8f2`.
The sole writer begins the already-frozen bounded exact-end H search; no
forcing, guard, tolerance or production selector change is authorized.

Primary `/root/primary_review` **Static PASS + retained Ran** closes the frozen
physical-r4 derived assertions/negative cases and rain-admission-r4 HIGH4 fix.
It confirms the actual-stage capacity premise and canonical rain validator,
and explicitly preserves the zero-ice entry-only limit. No reviewer Cargo run.

During the fixed exact-end experiment, parent inspection found harness defects:
a bisection hit is stored then ignored, candidate trace/counts are not emitted,
and the terminal assertion incorrectly requires zero remaining ice at onset.
Exact-end onset retains positive ice and zero liquid-facing remainder. The
running source/output must be preserved and cannot qualify exact-end acceptance.
The protocol permits two endpoints plus 256 adjacent neighbors; that count is
not itself a bound violation. No automatic retry or search-bound reset is
authorized; reassess the retained outcome first.

The exact-end attempt also used q=0.00423503058597626, whereas the retained
inverse-boundary-result's fixed weather is q=0.003809912007849243. The bracket
was therefore applied to different forcing. Principal stopped the flawed
experiment; author reports SIGINT after 262.537 s, with
[interrupted raw log](artifacts/red-green/ng40-exact-end-attempt-001.log).
Actual evaluation count is unknown because the required trace was absent;
code bounded at most 48 bisections plus two endpoints and 256 neighbors.
There is no qualified candidate or physical exact-end claim. The exploratory
test was removed after process exit. Source-retention verification is pending.
This is an invalid experiment, not proof that an exact-end fixture is impossible.

Principal transfers sole Rust ownership to `/root/transaction_completion` for
runner publication/runfile/Direct tests. It will implement QA's V3 write/link,
day-manifest and final-manifest failures with clean identical retries and the
real frozen late-clock rollback. No numerical behavior changes are authorized.
The old exact-end writer has no further Rust ownership. Strict lint, coherent
release workflows, final regression and same-review verification remain queued.

Exact-end custody verification: author did **not** save the executed exploratory
source before removal. This is a retention failure; only the interrupted log
and conversation/tool transcript remain for that diagnostic. No post-hoc source
reconstruction is represented as an executed frozen snapshot. Current solver
is restored exactly to reviewed SHA
`1dbe1da6d27749156ed5f57e93ed89ead5788b1fef55341438c7e99c38dac28c`;
its durable physical-r4 snapshot is intact. No Cargo/nextest process remained
at the transaction ownership transfer.

Secondary QA confirms retained actual-stage/rain-helper runs and the frozen
solver/contract hashes. Publication changes now belong to transaction test hooks;
terminal review must reconcile those deltas. Package evidence is still untracked
pending the scoped HOLD commit: compile-time fixture JSON, snapshots, audit
fixtures and logs must be included before claiming clean-clone recovery.
Core basis/May input/thermal NPZ dependencies are already tracked.

Historical custody limitation: the r6 execution manifest names audit source
`4f49086e…2457`, which QA could not find among retained Python source files.
That historical r6 replay is not exactly reproducible; no later source is
silently substituted for it. Current accepted audit claims bind retained source
`76549f8b7d7742e6fe981e731167406986b2d93fe3c30cc9cc542fd6c0c13d96`
and the later R3/recooling/two-phase executions. Final recovery must distinguish
this old provenance gap from reproducibility of the current candidate.

### Prospective corrected exact-end experiment

Science adviser `/root/phase_discrepancy`, **Static only**, verifies that H*
−1947.5293364973418 J/m² belongs to outward q=0.003809912007849243 with the
existing physical material/ground fixture. Independent time-domain onset was
1799.999999999995 s, receiver residual at most 1.9573e-9 J/m², and residual ice
about 0.16000638735 kg/m². Local sensitivity gives a rational binary64 search,
not guaranteed feasibility. Tiny positive remainders can reject minimum time
support before producing a report; arbitrary errors cannot serve as root signs.

Principal explicitly adopts **one corrected diagnostic**, after the transaction
tranche, with at most **32 bracket evaluations including endpoints, plus 16
adjacent candidates**, at most 300 s of diagnostic execution. This is a new
bounded correction after the invalid attempt, not a claim that attempt001 left
its original allowance unused. Its actual unknown count and 262.537 s stay visible.
The eight-hour owner ceiling is unchanged.

Use H*±2e-6 J/m² and exactly the independent fixed weather/materials. Snapshot
formatted executed source and complete input identity before running; flush each
candidate H/bits, index, canonical onset observation and full outcome/error.
A cfg(test)-only observer immediately after canonical warming integration and
before the onset-support guard may record prefix/warm elapsed support and heat
closure. It must not change operands, accepted steps, stage caps or solver
selection. Cold-complete is the later side; errors without a physically valid
observed onset stop the attempt. Stop immediately at the first full successful
exact hit. No forcing search, event snap or tolerance change.

Qualification still requires the complete ordinary kernel seam: onset/prefix
exactly 1800 s, remainder and snow H exactly zero, positive supported residual
ice, zero liquid-tail C/E/m/D and directional/phase/drainage energies, with real
cold gross exchange and receiver closure retained. Independently recertify the
selected H's onset, final stores and gross ledgers under existing limits.
Preserve the search source and trace, then remove exploratory search/observer
from routine source; retain a literal regression only if qualified. No successful
kernel fixture establishes an ordinary supplied-input/CLI exact-end case. Any
failed bracket, closure or bounded exhaustion keeps that acceptance gap open.

### V3 transaction and genuine late rollback execution

**Ran:** mixed R3 V3 day publication matrix passes with actual owned-stage
partial-write failure for result/manifest, link failures and late day-manifest
failure. Prior day bytes remain unchanged, attempted day pair and owned stages
are absent, and retry matches uninterrupted day artifacts exactly:
[day attempt002](artifacts/red-green/v3-transaction-day-fault-attempt-002.log),
49.669 s. Earlier attempt001 only injected before staging; it is superseded
for partial-write cleanup coverage, not erased.

Final-manifest stage/install failures preserve all four day artifacts, leave no
final manifest or stage orphan, and install exactly once on retry:
[final attempt003](artifacts/red-green/v3-transaction-final-fault-attempt-003.log),
44.733 s. First attempt001 failed a test comparison because different temporary
run directories appear in final manifests. Corrected comparison retains invariant
schema/engine/source/binary hash and input/output checksum values across roots;
same-directory retry requires exact final bytes. Day bytes remain exact.

The unchanged frozen arrival92 timing control now executes through real Direct:
commit day0, snapshot whole frame, run day1, receive actual NG-E-001 generic cold
clock custody rejection and preserve the complete frame:
[late Direct attempt001](artifacts/red-green/v3-direct-late-rollback-attempt-001.log),
3.946 s. This is distinct from malformed-envelope/preproposal rejection.
Internal phase93/94 reach is supported by the earlier independent carried trace;
the new test's direct observation is the typed failure and full rollback.

Frozen [transaction-r5](artifacts/transaction-review-r5/) source:
supplied-native `3adc2afb71664e18b1bdd3dcbf3d9670ea55300c7b68e10ad4b7bee025592137`,
publication `5dda590d9e0c2f509815c0376173740a732a01ccc27cb2dd8b9e3a1c8f01ac49`,
runfile `8fec761d995dc48039328ea63e25592525e3347a64962368439597ed9407dd00`.
A non-test unused-ordinal warning was removed after the focused runs; terminal
regression will cover the exact final source. Primary independently reviews
these snapshots while the same sole writer moves to the corrected solver-only
exact-end diagnostic. No source activation or overall qualification is implied.

Primary `/root/primary_review` **Static PASS + inspected Ran evidence** closes
transaction-r5 without a correctness blocker. It verifies test-only hooks,
ownership-safe cleanup, exact day-artifact retries, final-manifest invariant
comparison and same-root byte identity, and genuine Direct whole-frame rollback.
It confirms the accepted common semantic/rain predicates are unchanged. The
only post-run delta is the non-test unused-ordinal no-op; exact terminal source
will be covered by full regression. QA independently checks the same tranche.

Secondary `/root/qa_review` **Static + retained Ran PASS** independently closes
transaction-r5. It recomputes all three source hashes and verifies partial owned
stage cleanup, exact prior-day/destination sets, no stages/final after failures,
exact four-day-artifact retry, final install-once/same-root byte identity and
actual typed Direct day-index1 whole-frame rollback. Link hooks inject just
before `create_link`: these establish rollback at the transaction boundary,
not execution of a raw OS hard-link failure; existing generic nonregular-target
coverage remains separate. No transaction-specific gap remains in this scope.

### Corrected exact-end result — bounded gap retained

**Ran:** corrected diagnostic attempt002 failed before any candidate because a
relative trace path was resolved from the test working directory. The unchanged
instrumented source reran with an absolute fresh path as attempt003. Executed
source was frozen **before** running in
[executed-source-r2](artifacts/red-green/exact-end-corrected-preflight-001/executed-source-r2/),
SHA `fc4ee49744879ebd249db1f1dbf5d7a99ab08476468394c816d4a30a62bf48f4`.
The fixed inverse/weather artifacts are retained alongside it; the copied late
ordinary input is unrelated to this kernel fixture and was not used to construct it.

[Attempt003](artifacts/red-green/exact-end-corrected-attempt-003.log) exits1 after
80.919 s, with exactly 48 candidate rows in the flushed
[trace](artifacts/red-green/exact-end-corrected-attempt-003.trace), SHA
`709c967e8d843220dd997c497b4c79b33802ce79b0adf00669b92cefc2319b07`.
Parent independently summarizes the trace in
[summary](artifacts/red-green/exact-end-corrected-attempt-003.summary.json):
42 finite onset observations, nearest below1799.9999999999998 s and nearest
above1800.0000000000002 s, no exact observation and no selected candidate.
The initial bracket is valid: colder endpoint completes cold; warmer endpoint
produces a full Phase onset1799.99999890128674 s. H* produces a finite
canonical onset1799.9999999999868 s with −1.11e-16 J/m² heat closure before
its tiny remainder rejects time support. Observed physically closed onsets,
not arbitrary error labels, determine the diagnostic bracket.

No complete exact-zero-tail seam was found within this bounded search. This
is a fixture gap, not proof of physical impossibility. No selected candidate
exists for independent selected-H reconstruction. No further search is
scheduled; no snapping, threshold widening or new physics is authorized.
The exploratory test/observer are removed after exit, while executed source,
trace and failures remain durable. Ordinary supplied-input exact-end remains
unestablished separately.

The sole writer now owns all twelve already-modified Rust paths for strict
workspace/all-target lint and formatting, without suppressions, per-stage heap
boxing or numerical operation regrouping. Focused physical/publication controls
follow meaningful refactors; root owns final release/full-workspace validation
and recovery commit/push. The original 02:29 UTC ceiling remains binding.

Secondary QA independently verifies the corrected exact-end **failure/gap**
report: executed-source and trace hashes match, attempt002 has zero candidates,
attempt003 has 48 rows (one Phase, 41 errors with finite observed onset/closure,
six Cold outcomes), 42 finite onsets, zero exact candidates and selected=None.
No error lacks an observer; no NaN/Inf is present. The original low/high bracket
and outward humidity match the independent inputs. This validates the reported
bounded gap only; it does not establish impossibility or ordinary exactness.

Strict Clippy attempt001 preserves the first cleanup mistake: observer removal
left the exploratory test body referring to it. This is a compile failure,
not a new scientific run. Complete diagnostic removal precedes lint remediation;
the writer continues through the known enum/large-value/helper structure and
mechanical test/documentation findings under the declared constraints.

### Five-hour principal reassessment — 23:29:37 UTC

Charged package5.0103 h; carried project28.9909 h; remaining2.9897 h.
Elapsed wall time is charged once without pure-wait deductions. Since the
four-hour checkpoint, shared semantic/rain and arithmetic findings closed,
physical vectors/negatives gained real assertions, V3 failure/retry and authentic
Direct rollback passed both reviews, and the corrected exact-end attempt
established a reproducible bounded gap without relaxing acceptance.

Solver exploratory code is fully removed and reviewed baseline restored.
Strict Clippy attempt002 reports38 findings. The previous writer returned after
diagnosis without implementation; principal transfers sole Rust ownership to
`/root/lint_completion` for actual corrections through strict lint and focused
green behavior. [Pre-lint-r6](artifacts/pre-lint-r6/) preserves all twelve source
files and full patch for arithmetic/call-order comparison. Target lint completion
by00:30, then frozen full regression, coherent release controls, same-review
reconciliation and scoped recoverable HOLD commit/push. These are internal
management targets, not a budget renewal or a scientific waiver.

### Server recovery — 23:31 UTC

Server restart interrupted the orchestration. Parent checked actual source,
processes and logs: twelve Rust files plus package remain dirty; strict attempt002
is still latest; no Cargo/nextest process survived and no subagents remained.
No staging/commit/push has occurred. Sole writer is reassigned to
`/root/lint_recovery` to implement the same authorized lint correction, comparing
against preserved pre-lint-r6. The 18:29 start and 02:29 hard ceiling are unchanged;
no restart-time deduction or budget reset is taken. Prior independent review
verdicts remain recorded; terminal reviewers must account for any unavailable
same-review conversation and inspect newly changed source independently.

Post-restart lint writer `/root/lint_recovery` implemented stack-only
`ControlFlow` outcomes, borrowed large Ledger inputs and bounded stage/report
extractions. **Ran:** physical three-vapor-arm and rejection checkpoint passes
2/2 in6.755 s after those edits, with885 skipped:
[focused log](artifacts/red-green/lint-recovery-ng40-focused-001.log).
Crate test compilation and diff whitespace checks also pass at that checkpoint.
Strict workspace lint and exact terminal regression remain pending; this focused
pass does not replace either. Continued extraction must preserve arithmetic and
call order against pre-lint-r6.

Post-restart independent primary `/root/primary_recovery` reviews frozen
[lint-r7](artifacts/lint-review-r7/) solver SHA
`ffc5f3a16c5941b0b05e65f25b9975e8978fcecfcfdba3882d1c09507269f292`
against pre-lint-r6. **Static only:** it finds one MEDIUM guard-parity defect:
replacing `!(heat < 0 || heat == 0)` with a Greater-only partial comparison
fails to reject NaN at the original endpoint boundary, changing the typed error
from generic-cold endpoint to resolved surface closure. Accepted fix: reject
unordered comparison as well. No other production arithmetic-tree, RK call-order,
count, ownership, tolerance, suppression or heap-allocation drift was found in
that snapshot. Same reviewer will verify the fix and final delta; earlier
physical2/2 predates later extraction and does not qualify exact r7 by itself.

Same primary verifies solver equality correction at whole-file SHA
`f6f422066016f1f7a9c6d277e195317f111d845bb013dcd3addaa7fe20f895db`:
only seven predicate rewrites differ from r8; numeric signed-zero/NaN semantics
and the earlier endpoint precedence are restored. **Static PASS** for that fix;
exact-final lint/physical/full runs remain required.

Output crate compiles after the PhaseClosure test migration, but three long
production functions remain. The writer repeatedly returned without performing
these authorized extractions. Principal pauses `/root/lint_recovery` and assigns
`/root/output_lint` sole ownership of native_daily_sink.rs for the three concrete
helper extractions, strict output checks and focused behavior. No numerical,
serialization-byte, predicate or tolerance change is authorized. This narrow
reassignment continues within the same eight-hour ledger.

Output-only writer completes helper extraction at SHA
`e0acde8b934ff51f9ad762533eb279cfa60049d743e6adec07c21ab1ff50e6b4`.
**Ran:** strict output all-target Clippy PASS and40/40 output tests PASS in
[lint004](artifacts/red-green/output-lint-attempt-004.log) and
[tests004](artifacts/red-green/output-lint-attempt-004-tests.log). Attempts001–003
remain retained. No new lint suppressions. Frozen
[output-r9](artifacts/output-lint-review-r9/) goes to the same independent primary
for JSON-order, arithmetic and guard/error parity review.
The writer now owns runner lint correction; full workspace lint, fresh physical
and V3 workflow checks, frozen full regression and recovery remain required.

### Six-hour principal reassessment — 00:30:22 UTC

Charged package6.0228 h; project30.0034 h; remaining1.9772 h. All wall time,
including restart and waits, stays charged once. Orchestrator all-target and
output all-target strict lint passed at their recorded checkpoints; output40/40
and intermediate physical/publication controls passed. Independent primary
closed the two lint-parity defects and accepted output-r9 and runner-r10 bounded
deltas. Runner strict remains red, reduced from94 all-target findings to17
production findings before subsequent mechanical cleanup; no terminal PASS.

Continue the concrete runner corrections to a coherent result, with01:15 UTC
as internal source-freeze target. Preserve at least the remaining final interval
for full correctness, real final CLI controls/byte comparisons, authority checks,
independent reconciliation and exact recoverable HOLD commit/push. Missing
strict lint or scientific acceptance cannot be waived. May and exact-end remain
unmet; no production source activation is authorized by partial checkpoints.

### Final execution priority decision

Runner attempt017 compiles and reduces strict production findings to nine,
including1449/664-line validators. Principal bounds further lint restructuring:
finish coherent mechanical/smaller helper corrections, then freeze compiling
source by00:50 UTC rather than consume the final interval in a materially larger
validator rewrite. Strict lint remains a current unmet FAIL if those findings
persist; this is neither a waiver nor a retrospective PASS/deferral. The changed
internal sequencing prioritizes the user's actual functional execution, full
correctness, independent final review and recoverable qualified commit/push.
The owner02:29 ceiling and May/exact-end scientific HOLD are unchanged.

### Terminal candidate freeze

Runner writer has stopped all source edits. Final runner hashes:
supplied-native `7268df3fc9a714db3548b6cd8ad7dbe1f6d2e9ab01c48ad650434a4a066da7a0`,
publication `dcca5fda6ac044bc8c8a783b524d524013a56fd609104c5ab5a8a1290b8e47c0`,
runfile `8fec761d995dc48039328ea63e25592525e3347a64962368439597ed9407dd00`.
**Ran:** runner compilation, formatting and whitespace checks PASS; NG40 filter
3/3 PASS and V3 filter20/20 PASS in attempt019 focused logs. Strict workspace
all-targets **FAIL**, retained in
[strict final](artifacts/red-green/strict-clippy-attempt019-workspace-all-targets-final.log):
runner lib-test reports46 errors (49 raw error blocks include summary lines).
Runner-lib final has eight remaining findings: a single-character-name cluster
and seven function-length findings, including1449/664-line validators. This
current required gate is unmet, not waived or represented as deferred acceptance.

Root starts frozen terminal full regression using run_terminal_regression.py.
All source, HEAD/index and this package record stay unchanged until completion.
Independent review may inspect immutable evidence while it runs. Full source
recovery, coherent release CLI controls/byte comparison, authority metadata and
doctests follow; source activation remains prohibited by overall HOLD.

Terminal r10 full invocation is **environment-invalid and interrupted**, not a
completed correctness result. Its scratch path under package artifacts caused
Unix socket SUN_LEN failures and related repository/staging-root rejection.
Principal sent SIGINT to that identified nextest process once these unrelated
harness violations were established, avoiding further time in an invalid setup.
Driver exit100 after356.103 s; source/HEAD/index verification unchanged, no Rust
edit. Full log, partial JUnit and executed driver copy are retained under
validation-terminal-r10. The helper now creates a short unique `/tmp` scratch
outside the repository; identical Rust reruns as terminal-r11. Freeze resumes
for source/HEAD/index/package until that invocation exits. No failed evidence
is erased or relabeled PASS.

Non-Cargo terminal metadata checks all PASS. The initial Nix metadata wrapper
was blocked by the occupied Cargo target before executing checks; direct host
execution of the same non-Cargo commands then passed, recorded separately.

### Terminal executed result and bounded disposition

**Ran:** [terminal-r11 full](artifacts/validation-terminal-r11/full-workspace.log)
passes3,002/3,002 in903.288 s with41 profile skips. The driver reports905.001 s
including setup/custody; source/HEAD/index stayed unchanged. JUnit SHA
`2e0579519374431b0e86ac6439aebf7bbcb4b8d10d10d29fd01b708634e8c603`.
Auth11's three required-suite guards are present and pass. The first invalid,
interrupted r10 remains distinct from this complete result.

[Doctests and release build](artifacts/release-terminal-r11/results.json) pass;
final formatting and all ten non-Cargo metadata/authority checks pass. A first
stdin-based Nix driver invocation did not execute its Python body; it is not
counted as validation. The saved run_release_candidate.py executed the actual
commands. Retained final binary SHA
`79ad6bd0fd84c0c1f6511810f9a06d507e5544f1be389f0fdc8c36358b6948a9` binds source
patch `ac94e18dd7eec25c458c176456a08feb8b3e0b3db36a510b9903d14a114ce9a9`.

[Final CLI results](artifacts/functional-terminal-r11/results.json): R3, two-phase
and recooling exit0 and reproduce their audited V3 body hashes exactly; late
failure exits1 and leaves only the lawful first-day pair. These release runs took
0.388/0.541/0.584/0.493 s respectively under concurrent control execution; they
are wall observations, not a runtime qualification or benchmark. [Compatibility](artifacts/compatibility-terminal-r11/results.json)
passes V1 and dark/daylight V2 with exact retained daily JSON hashes. V1's usable
historical golden is day2 only; both final V1 days execute, but no day1 historical
byte comparison is claimed.

[Unchanged final May](artifacts/may-terminal-r11/result.json) uses exact input
SHA `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`
and original runfile SHA `a2ebbbd73023d27fd8251c2056cd70439d799a0a818b80775fc82961ed78eaa0`.
It exits1 in6.048 s at NG-E-003 generic endpoint snow support, with no output.
No forcing, guard or scientific acceptance was altered to obtain a pass.

[Fresh raw-operand reconstruction](artifacts/terminal-audit/results.json) binds
retained audit source76549f8b…13d96 to the final three V3 outputs. Prior independent
phase integrations/refinement evidence is reused because controls and complete
published body bytes are identical; this does not claim an independent full bare
or May trajectory. R3 day2 readback:

| Quantity | Final value |
| --- | ---: |
| Onset within final clock | 123.52496691827446 s |
| Final snow ice | 0.15748549117351712 kg/m² |
| Gross melt | 0.0025139147046963684 kg/m² |
| Drainage to litter | 0.0025051648551266117 kg/m² |
| Drainage enthalpy | 835.7229956702377 J/m² |
| Combined whole-day mass residual | −1.817903466649895e−14 kg/m² |
| Combined whole-day energy residual | 9.85360202321317e−8 J/m² |

Final [cargo-deny](artifacts/security/terminal-result.json) exits1 again: ten
advisory/unmaintained/yanked errors. Bans, licenses and sources pass. MIT-0's
unmatched allowance is a warning, not the failure cause. Dependency files are
unchanged. Neither security nor the46 strict-lint errors are waived.

Independent primary `/root/primary_recovery` inspects terminal static and Ran
evidence: no remaining numerical/guard/error/custody/grammar/serialization defect
within the declared scope; full regression/CLI/compatibility evidence accepted.
It explicitly prohibits committing the Rust candidate because overall acceptance
remains HOLD. QA final recovery-scope verification follows before publication.

### Reproduction and source recovery

Current workspace already contains the candidate; do not apply its patch again.
The exact recovery patch is [recovery/source.patch](artifacts/recovery/source.patch)
with [base/file hashes and application proof](artifacts/recovery/source.json).
Base is `c3c55c615f78c4477ed8cbe9621fdb7b881ab766`. preserve_candidate.py archived
those twelve base Rust files, checked/applied the patch outside the repository,
and verified every recovered file hash against the tested candidate. This is an
exact source-application check, not a claim that a separate clean clone was built.

In a clean separate checkout of the recovery delivery (whose Rust still matches
that base), use `git apply --check` then `git apply` on the patch before building.
Retain all committed package fixtures: seven JSON files are compile-time runner
dependencies, including Plant/internal-transfer and the frozen R3 V3 output.
Use `tools/dev/develop tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill`;
the wrapper reports its target directory. The local retained binary is deliberately
not committed; rebuild it from the patch when replaying on another machine.

On the current workspace, this runs all four ordinary controls in a fresh
`functional-replay` directory (use another unused label for another replay):

```bash
cd /workdir/openWEPP-ecohydrology-reset
phase_artifacts=docs/work-packages/20261217-native-phase-publication-001/artifacts
.venv/bin/python "$phase_artifacts/run_functional_candidate.py" replay "$phase_artifacts/binaries/openwepp-cli-hill-terminal-r11"
```

The accepted R3 result is
[functional-terminal-r11/r3/native-days/2026121701/lane-000/day-2.json](artifacts/functional-terminal-r11/r3/native-days/2026121701/lane-000/day-2.json).
The driver records exact CLI command, inputs, binary hash, output hashes and
readback in each case's cli.log/result.json. Compatibility has its own saved
driver and results. Independent audit dependencies and thermal asset identities
are retained; historical missing4f audit source and invalid exact-end attempt001
source remain explicitly nonreplayable rather than reconstructed retroactively.

Retention owner is the openWEPP principal. Retain package source/evidence and
local final binary plus Nix pin `native-phase-publication-20261217` (environment
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`)
until a successor has reproduced/replaced the evidence and recovered source.
Caches and binaries are not authoritative source custody. No automatic extension
or activation follows this HOLD; remaining work is May scientific scope/reference,
exact-end qualification, strict reader/test lint and dependency-security closure.

### Final independent QA and publication ledger

`/root/qa_recovery` **Static + retained Ran: ACCEPT recovery-only commit/push**.
It verifies package-only staging, all seven compile-time fixtures, exact recovery
patch/file hashes, full3,002-pass evidence, final workflows and accurately bounded
audit claims. No Rust/Cargo files, binaries, scratch or bytecode are staged.
Strict lint, dependency security, May and exact-end remain blocking for production;
no waiver or activation follows. The generic staged whitespace scan flags only
39 preserved patch/raw-log files; exact evidence bytes remain intact. Its raw
output is retained compressed, while active authored files and Rust whitespace
checks pass.

Publication checkpoint: 2026-12-18 01:06:00 UTC; charged package
6.6168 h, carried project30.5974 h, allowance remaining1.3832 h.
Every elapsed interval, restart and wait is charged once; parallel agent work
is included in that wall ledger and attributed by named role/tranche above.
Per-agent billable/token usage is unavailable. The following scoped commit/push
and remote verification remain inside the unchanged02:29 UTC ceiling.
Principal concludes this bounded execution with **HOLD**, qualified recovery
publication and no production activation; no successor implementation or budget
extension is silently started.
