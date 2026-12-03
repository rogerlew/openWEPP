# Ecohydrology restart · one cold-canopy OFE-day

**Executed negative result — WarmReceiver fails before terminal-receiver custody on the normal stack.** Can an existing authority-backed cold-canopy case traverse the ordinary covered continuation after terminal-derived custody, hand off to the snow-free child, and complete one OFE-day on the normal stack?

The deployment targets are 500 µs CPU and 550 µs wall per completed OFE-day. The whole-run targets are 182.625 CPU seconds and 210 wall seconds for 365,250 OFE-days. Current cost is unknown. A one-day case can establish reachability and a first cost observation. Whole-run qualification requires separate evidence.

## Start here

Use one lead agent and at most one working day from kickoff. This is a fresh diagnostic assignment. The Source53 allocation expired. Use its preserved source and evidence read-only. Make the package record the sole narrative. The owner requested scaffolding; execution starts on fresh-agent pickup.

The retained successor checkout is based on `9a640496cc37feec3a2f3ca8e6b50f9ef5c566cb` with a frozen overlay. Primary HEAD `2a2ce72c7c8444e5476ad1d84c9f2286d66f8451` is a different source. Record the actual source and fixture identity for any new result. Start with these read-only commands from the primary checkout:

```bash
base=/workdir/.cache/openwepp/heat-receipt-validation-20261014
src="$base/b-runtime-preparation-20261018-203300/successor"
evidence="$base/receipt-role-scope-successor-completion-20261028-171550/source53-completion-20261110"
git -C "$src" rev-parse HEAD
rg -n 'ordinary_deferred_custody|terminal_endpoints|overflowed' \
  "$evidence/observer-diagnostic02.stderr" "$evidence/native-multilane-diagnostic01.stderr" | tail -30
rg -n 'NativeMixedPhase|NativeMultiOfe' "$src/crates/openwepp-hillslope-orchestrator/src" | head -40
```

The prior diagnostic recorded nine covered attempts, all exact terminal endpoints. The two-lane control overflowed before observation. Repeating either command with identical inputs buys no new evidence. Start by checking the existing case inputs and forcing chronology for a genuine trajectory. Preserve evaluation-only boundaries and the WB14/litter handoff. [Prior diagnostic on the development host](/workdir/.cache/openwepp/heat-receipt-validation-20261014/receipt-role-scope-successor-completion-20261028-171550/source53-completion-20261110/observer-diagnostic02.stderr) · [Terminal snow domain, INV-034](../../specifications/science-contracts/contracts/SC-SNOWENERGY-001.md) · [Covered custody, INV-154](../../specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001/terminal-support.md) · [Surface liquid, INV-026](../../specifications/science-contracts/contracts/SC-SURFACELIQUID-001.md)

## Run and decision

1. Identify one existing case with authority for its forcing, initial state, trajectory and day boundary. Before a run, record its path, source identity, exact command/filter and predicted observations. If the inputs cannot support the question, stop with the missing field or trajectory, cases inspected, and the source or measurement needed to supply it. Fabricating or combining fixtures, changing the solver, and widening the stack are outside scope.
2. Execute only the selected case with the pinned toolchain and `RUST_MIN_STACK` unset. Use routine disposable storage and keep the decisive output in this package. Confirm one case actually ran. Require observable terminal-derived custody, two contiguous ordinary covered attempts, the exact post-terminal handoff, and a completed day for the same OFE. Check the litter/WB14 inactive-state invariant while snow is represented. Record the first failed predicate or typed runtime failure if execution stops early.
3. If the day completes, report CPU and wall time for the model interval, completed OFE-days, and measurement resolution. Exclude compilation and harness startup. If the runner exposes only whole-process cost, label that measurement and leave per-day deployment cost unresolved. Keep raw output and the replay command with the decision. One independent reviewer checks an experimental result against the inputs and output. No production change, campaign run, branch or publication is part of this assignment.

**Finish** with one of three results: observed route and completed day, an executed case with the first failed condition, or a specific missing authority-backed input. At the working-day limit, record the strongest supported result and next decision. No experiment ran during scaffolding.

## Execution · 2026-11-22

Ran: exactly **one** WarmReceiver model invocation, exit **1**, on an ordinary
Rust thread with `RUST_MIN_STACK` unset and no stack-size override. Day 0's
48 supports were constructed. The first runtime failure was:

```text
AdaptiveTrial { phase: "terminal direct", start_ns: 0,
end_ns: 1800000000000, duration_ns: 1800000000000,
source: Owner(Runtime(Runtime(Physical(Physical(LandSurface(
UnsupportedDomain("hydraulic_redistribution"))))))) }
```

[Raw output](run.stderr) · [Exit](run.exit) · [Replay](replay.sh) ·
[Binary/driver/lock identity](run-inputs.sha256).
This establishes the second permitted outcome: an executed case with its first
failed condition. Terminal-derived custody, two contiguous ordinary covered
attempts, exact snow-free handoff and a completed OFE-day were **not established**.
No stack overflow occurred in this run. No completed-day CPU/wall measurement
was obtained; compilation and process duration are not per-day model cost.
The deployment targets and unknown performance gap at the top remain unchanged.

### Source, intent and selected case

The user-selected checkout began clean at
`dfd0926b53a5479cbd4a4def42b41d53f3b14b5a`. One lead worked within the
one-working-day limit, with one independent reviewer. Production source,
fixtures, solver, authority, stack limits and branch were unchanged; nothing
was published. Changes are confined to this package's record, a standalone
diagnostic driver and raw evidence. The driver is not a workspace member.

The existing successor at
`/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor`
reports base `9a640496cc37feec3a2f3ca8e6b50f9ef5c566cb` plus its existing
retained overlay. It was read only. [Source-input hashes](source-inputs.sha256)
bind 776 crate source/data/manifest and root lock/toolchain entries; their
manifest SHA-256 is
`e2a91400b7abd5091a4f50f550dcefd5f1eacfc2797543ca333a8998762c3795`.
This is a manifest identity, not the Git base or a hash of every repository file.
Verification passed after build immediately before invocation and after the run.
The binary binds the same manifest identity at compile and invocation time.

Selected input: the unchanged public
`restart_authority_native_initial_terminal_fixture_v1(WarmReceiver)` in
`crates/openwepp-hillslope-orchestrator/src/snow_stage3_v11_native_fixture.rs:1067`.
It uses 0.0006 m initial SWE, zero cold delta, existing 28/22 C warm climate,
strict climate parsing, native soil/frozen-litter custody, and 48 provider-bound
half-hour supports. It is an existing terminal-receiver test case, not a newly
measured environmental trajectory. The exact constructor and inspected sources
are retained in [inspection evidence](input-inspection.txt) and the manifest.

The existing full-route test
`native_warm_receiver_after_terminal_receiver_custody_resumes_and_archives_v1`
in `crates/openwepp-persisted-restart-v1/src/snow_stage3_v11_native_receipt_route_tests.rs:513`
explicitly uses a 64 MiB thread. Instead, the package-local [driver](driver/src/main.rs)
uses the same public fixture, isolated B01 policy and public
`stage_prepared_day_until_posture_v2(..., AfterTerminalReceiver)` API on a default
Rust thread. This preserves the retained source and fixture while satisfying the
normal-stack boundary. It does not exercise or claim the original test's
serialization, poison, restore or archive controls.

Before invocation the selected protocol allowed one model call and predicted
48 supports followed by either stack overflow or a typed failure before custody;
historical warm evidence suggested `hydraulic_redistribution`. If the requested
pause were reached, the driver would report the remaining ordinary-pair/retention
observation gap rather than claim success. No predicate or fixture was changed
after observing the result. The actual failure prevents progression past the
first required custody stage; no follow-on solve or model retry was attempted.

### Input inspection and review correction

Static: the initial inventory covered mixed-phase/replay and native two-lane
controls, six parity regimes, generic shadow day input and column-only
`A_cold_ice_day` / `C_freeze_then_melt_day` cases. Mixed-phase has a 1,800 s
parent and its prior nine attempts were all terminal endpoints; the two-lane
control previously overflowed. The parity helpers use short supports/large
threads. Column-only day cases do not bind the integrated Stage-3/WB14 route.
Those old failing commands were not repeated.

Reviewer `/root/restart_review` found an omitted existing full-day native fixture.
The lead accepted this blocking finding, withdrew the premature missing-input
completion claim, inspected ColdEarlier/WarmReceiver and implemented the small
normal-stack driver. The reviewer checked that driver before execution and
required post-build source verification. Thus this package ends with a current
executed failure, **not** a missing-input assertion.

The retained Source30 historical warm result
`/workdir/.cache/openwepp/heat-receipt-validation-20261014/receipt-role-scope-successor-completion-20261028-171550/source30-fix04-warm-receiver-route01-reconciled.json`
recorded the same error class under a different source identity and an explicitly
qualified 64 MiB harness. It informed the prediction only. Source53 and Source30
results were not substituted for this run.

### Checks, limits and custody

- PASS: isolated offline build and final locked rebuild; [build output](build-final.stderr).
- PASS: driver formatting after correcting one line wrap; [final check](format-final.log).
- PASS: `cargo clippy --offline --locked --manifest-path driver/Cargo.toml
  --no-deps -- -D warnings`; [output](clippy.log). Retained dependency warnings
  were not changed or represented as a green workspace lint result.
- PASS: `cargo deny --manifest-path driver/Cargo.toml check` under the checkout's
  `deny.toml`; [final output](deny-final.log). The initial check rejected missing
  driver license metadata and unconstrained path dependencies. Added Apache-2.0
  and matching `0.1.0` requirements only. The executed manifest is preserved as
  [Cargo.executed.toml](driver/Cargo.executed.toml), matching the original
  `Cargo.toml` entry in `run-inputs.sha256`. The lockfile, feature choices and Rust
  bytes are unchanged; the executed result is reused for this metadata correction.
- PASS: all dependency version/source/checksum tuples match the retained
  Cargo.lock; only the standalone driver package was added. [Lockfile](driver/Cargo.lock).
- PASS: source manifest verification before and after execution; zero mismatches.
- PASS: one `CASE_START`, `INPUT_READY day=0 supports=48`, typed failure and exit 1.
- PASS: shell syntax, package links, `git diff --check`, recorded binary/driver/
  lock hashes, and exact manifest-delta inspection. No unrelated changed paths.
- A first launch used an incorrect binary path and exited 127 before any model
  invocation. The retained environment helper overrides `CARGO_TARGET_DIR` with
  its per-checkout target; correcting the path resolved this tooling friction.
  [Original launch output](launch-path-error.stderr) is retained separately.

INV-SNOWENERGY-034 remains evaluation-only. INV-LANDSURFACEENERGY-154 and
INV-SURFACELIQUID-026 require inactive byte-identical litter V3/V4, no litter/WB14
work while snow is represented and resumption only at the exact snow-free child.
Those invariants were not demonstrated for a completed day by this failed run.
No full campaign, production readiness or throughput qualification is claimed.

The [build command](build.sh) and [replay command](replay.sh) use the retained
`tools/dev/develop` toolchain and built binary respectively;
[rustc identity](toolchain.log), lockfile, feature flags and binary hash are
retained. The actual build target is
`/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-restart-d1406a8cb26b`.
It is generated cache, eligible for routine disposal after result review;
rebuild before replay if removed. No new package GC pin was created; inherited
source/evidence/environment ownership was not changed. This checkout owns the
new driver and decisive evidence. Preserve them locally with the package;
no remote publication is claimed.

Next technical decision: assess the existing native warm route's
`hydraulic_redistribution` unsupported-domain boundary before further continuation
or performance work. Changing that physics/runtime behavior is outside this
single-case diagnostic package.

### Independent review and closure

Reviewer `/root/restart_review` returned the following terminal assessment,
including verification of the accepted inventory correction and manifest fix:

> Static + Ran (identity checks only; no model invocation): Independent reviewer
> `/root/restart_review`, covering fixture selection, driver correctness,
> retained source identity, decisive output, and evidence reuse.
>
> Findings:
>
> - Resolved blocking finding: the initial inventory omitted the existing
>   full-day `ColdEarlier`/`WarmReceiver` fixture. The corrected package selects
>   unchanged `WarmReceiver` and withdraws the unsupported missing-input disposition.
> - Driver verification passed: isolated B01, `RUST_MIN_STACK` rejected if set,
>   default Rust thread with no stack override, one unchanged fixture
>   construction, and one staging call.
> - Result verification passed: `run.stderr` contains one `CASE_START`,
>   `INPUT_READY day=0 supports=48`, then the typed terminal-direct
>   `UnsupportedDomain("hydraulic_redistribution")`; `run.exit` is 1. No
>   terminal-receiver custody, handoff, completed day, invariant, or performance
>   claim is made.
> - Source manifest `e2a91400…c3795` reverified with zero mismatches. Binary,
>   Rust source, lockfile, and replay hashes match retained evidence.
> - Post-run manifest correction is safely reusable: `Cargo.executed.toml`
>   preserves the executed manifest hash; only license metadata and matching
>   `0.1.0` path requirements changed. Cargo.lock, features, and Rust bytes are unchanged.
>
> Open findings: none.
>
> Verdict: **PASS for the second permitted outcome—one executed case with its
> first typed runtime failure.** This is a bounded negative diagnostic result,
> not route completion or production qualification.

**Disposition: COMPLETE for this bounded diagnostic assignment.** Required
experimental failure remains visible; the original scientific route and
deployability objectives remain unestablished. Terminal diff is confined to
this package, with no production/fixture/authority changes or publication.
