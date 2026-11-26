# R0 — Reset baseline consumer and cost qualification

Status: CHECKPOINT A HOLD — required independent conservation operands unavailable
in configured outputs; assessment INCOMPLETE. No qualification runs performed.
Prepared from reset `b1ed272993f95baf46c3399870a148532433ebd3`; production Rust,
Cargo inputs and simulation tests remain at `06f7d8041f7d957a803a52db87fb5957461f84df`.

## Outcome and current gap

Complete a reproducible assessment of the existing baseline's actual hillslope
consumer, scientific output checks and runtime cost. Give the owner a supported
choice: proceed to R1 specification, first repair a named baseline defect, or
first establish/reduce cost. This is qualification of the sampled baseline,
not new ecohydrology implementation, empirical validation or release approval.
A completed negative assessment is a legitimate package result; it must leave
baseline qualification FAIL/HOLD rather than imply that the baseline qualified.

Deployable speed remains a prerequisite: representative long-run ceilings are
500 us CPU and 550 us wall per completed OFE-day; 10-OFE century ceilings are
182.625 CPU seconds and 210 wall seconds. Native ET is 250 us CPU; frozen,
mixed and transition ceilings are 750/1500/2500 us. RSS ceiling is
128 MiB + 16 MiB/OFE; scaling ceilings are T10/T1 <= 12 and T19/T10 <= 2.2.
The [incremental specification](../../specifications/ecohydrology-incremental-delivery.md)
and [complete cost contract](../20261122-ecohydrology-restart-001/artifacts/restart-preservation/performance-budget.md)
retain all workload conventions, evaluation-count and exclusive-envelope rules.
These are targets, not measurements. Baseline model CPU/wall/RSS are unknown.
Legacy-management evidence cannot establish native-ET or cold-regime compliance.
The 1/2-OFE cases provide baseline cost screening; comparison with the 500/550-us
figures does not establish representative 10+-OFE budget acceptance.

The reset's full correctness run passed 2,398 tests, with zero failures and 33
pre-existing profile skips. Strict Clippy failed on inherited metadata sorting;
cargo-deny reported nine inherited advisories. These remain recorded FAIL/release
holds in the [reset record](../20261122-ecohydrology-restart-001/package.md).
Do not spend this package upgrading dependencies, suppressing diagnostics or
repairing unrelated lint. Assess their relevance and propose separate remediation.

## Scope, authority and supervision

The owner requested a fresh-agent package following the supervised R0 discussion.
This authoring turn prepares the handoff only; the next agent executes it.
Permitted execution: static source/input admission, existing focused tests,
release build, authentic production consumer runs, external timing and independent
output reconstruction. Write this record and necessary small scripts/raw evidence
under its `artifacts/`; make input copies in owned durable storage. A small
standard-library timing/analysis wrapper is allowed; a new Rust driver, benchmark
framework, receipt system or gate planner is not.

Preserve production source, Cargo/lockfile/toolchain, fixtures, scientific contracts,
selectors, tolerances, stack limits and production outputs. No solver repair,
optimization, new physics, cold-canopy replay, dependency remediation, parameter
fitting, native seed invention or historical implementation restoration. Do not
alter climate, management, geometry or initial states to make a case run. Copying
inputs and changing only output destinations is permitted and must be recorded.

Prospective package stop rule for close supervision: return a checkpoint to the
owner after two unsuccessful correction cycles, or 60 active minutes without the
next declared checkpoint result, whichever occurs first. This is the limit chosen
for this fresh-agent handoff, not a claim that the owner previously supplied a
numerical time allowance. Active time includes agent/reviewer work, counts
concurrent wall time once, and excludes logged pure build/run waits. A failed
correction plus verification counts; changing agents or naming a new checkpoint
does not reset consumed allowance. The executor cannot renew the allowance.

Stop immediately on a scientific/semantic consumer failure, a missing required
physical input/authority, an out-of-scope implementation need, or measured budget
failure requiring redesign. Preserve the first failure and finish its bounded
static attribution; do not patch physics, select an easier case, or rerun it into
PASS. Missing tooling/input materialization may be corrected within the same
allowance if canonical bytes/settings can be restored. Permit at most one retry
of an invocation solely for a demonstrated infrastructure failure, retaining both
attempts; a semantic failure or unknown cause is not retryable.

Astra orchestrates one implementer and consequence-appropriate independent review
under [the package guide](../AGENTS.md) and bounded execution standard. Use two
complementary reviewers for the scientific qualification claims: correctness/
contract and independent reconstruction, plus QA/evidence/timing provenance.
Reuse those reviewers for fixes and terminal review; no extra verifier wave.
Independent reconstruction must be an actual independent calculation, not just
reviewing the producer's residual. Routine tool commands need no owner assent.
Before the result-bearing campaign, freeze the short protocol below in this record
and have both reviewers inspect its scientific predicates and evidence limits.
Then execute through disposition within these bounds, without a further permission
question. R1, remediation and all later stages require separate owner direction.

## Durable source and execution environment

Work only in `/workdir/openWEPP-ecohydrology-reset` on `ecohydrology-reset`.
Start with status/HEAD inspection; preserve any new unrelated dirty work. Do not
switch/create branches or worktrees. `/workdir/openWEPP` holds shared Git and
original dirty source; it is not the execution tree. The former restart and
successor worktrees were retired; do not recreate them or depend on their paths.
Private recovery remains owned by the reset preservation package, outside scope.

Use `tools/dev/develop`, `tools/dev/heavy`, existing target ownership and host
locks; read `tools/dev/README.md` for their actual interfaces. Use the existing
Python 3.12 validation environment with `tools/dev/requirements-validation.lock.txt`
when analysis requires pandas/PyArrow. Do not silently substitute host Python or
packages. Record toolchain, CPU/hardware, build profile, feature flags, relevant
environment and actual target path. Build release once before the campaign:

```bash
tools/dev/develop tools/dev/heavy cargo build --release -p openwepp-runner --bin openwepp-cli-hill
```

Recover the actual produced binary path from the pinned environment; do not assume
repository `target/release`. Hash the binary and relevant inputs before execution.
No increased `RUST_MIN_STACK`, custom compiler optimization or selector overrides.
Inspect inherited selector environment; use documented default production
selection and record any removal of stale diagnostic overrides before the freeze.

Keep input copies, outputs and raw logs under an owned durable directory such as
`/workdir/.cache/openwepp/r0-baseline-qualification-20261126/`, never `/tmp` for
required evidence. Record owner, capacity estimate and release condition before
launch. Do not hydrate unrelated LFS fixtures or copy whole repositories. Do not
put exact-binary obligations in an automatically evicted managed target: use the
existing caller-owned target route where required. Preserve the measurement
binary through review; afterward retain it only for an identified obligation.
No cleanup/GC/pin release outside this package's recorded owned outputs is allowed.
If an exact Nix closure needs retention beyond the normal window, use an existing
package pin and give its reason/release condition; do not invent lifecycle tooling.

## Checkpoint A — admit the source, cases and method

Read root/common/role guidance and this package; then only the selected consumer,
contracts and input provenance. Do not preload the historical catalog or archive.
Record any substantive source drift since preparation. Reuse prior full correctness
only after demonstrating unchanged relevant code/build/test/fixture inputs; do not
reinterpret old failures or use tests as throughput measurements.

Concrete entry points verified statically during preparation:

| Surface | Entry point and limitation |
| --- | --- |
| Production CLI | `usersum/openwepp-cli-hill.md`; `crates/openwepp-runner/src/bin/openwepp-cli-hill.rs`; `openwepp_runner::execute_hillslope_run`. Trace actual default selection to day execution, report and output writer; names alone do not prove the path. |
| Primary case | `tests/fixtures/erosion_single_ofe_p61/`, runfile `p61.run`, 1 OFE. README attributes operator-supplied real climate to `/wc1/runs/as/assisted-weakness/wepp/runs/p61.*`; frost.txt is an inherited generic default absent from the source run. Admit its existing authority explicitly; do not call it fully observed or independently calibrated. |
| Second case | `tests/fixtures/erosion_multi_ofe_p102/`, runfile `p102.run`, 2 OFEs. README identifies genuine source with climate already truncated to years 1–10. Preserve the stored span, label that limitation and do not truncate further. Its pmetpara/frost/snow/wepp_ui sidecars are the same standard set used by p61, not independent site observations. |
| CLI smoke coverage | `tests/integration/cli01_runner_hillslope_integration.rs`; `cli03_runner_contract_derived_tests.rs`. Small synthetic/contract fixtures prove wiring only, not authentic runtime acceptance. |
| Existing 1-OFE integration | `tests/integration/erosion_single_ofe_p61_sediment.rs`, `erosion_single_ofe_p61_produces_nonzero_sediment_through_direct_runtime`, amplifies a storm from 40.1 to 80.2 mm in its copy. Use only as an explicitly modified contract test, never as authentic timing or a reason to require nonzero sediment in the untouched case. |
| Existing 2-OFE integration | `tests/integration/erosion_multi_ofe_p102_chain.rs`, `erosion_multi_ofe_p102_wave1_chain_routes_sediment`; includes a separate coarsened-soil variant; keep its contract evidence distinct from the unchanged campaign input. |
| 19-OFE discovery only | `tests/fixtures/laned_shadow_h2637/p2637.run.toml`; `tests/integration/laned_shadow_h2637.rs`. The ignored `h2637_native_active_owner_routes_and_closes` test warms climate and patches native management coefficients. Its three executions are not an untouched real-input timing matrix. Do not run it as R0 authentic evidence. |
| Timing limitation | Runner `hillslope/laned_shadow.rs` has diagnostic timings; Nextest timing tools measure suites. Neither supplies whole-model CPU cost merely by existing. No dedicated trustworthy 1/10/19 timing matrix was established by the targeted preparation search. |
| Restart limitation | No production hillslope split-run/resume integration was located in the targeted search. Phenology restart unit tests do not establish whole-model restart. Confirm actual capability; do not implement a new restart path here. |

Static climate-span check: p61 contains 4,018 distinct daily rows from
2000-01-01 through 2010-12-31, while its header declares beginning year 2000
and 100 years simulated. Its recorded command also names a 2000–2010 source.
Do not treat it as a century or silently repair the header. Checkpoint A must
confirm that SC-WATBAL-001 INV-WATBAL-022 (full available ordered climate span),
the climate parser and `hillslope/02_output_and_climate_helpers.rs`
`build_climate_run_span_summary` authorize an available-record interpretation.
Only then freeze 4,018 completed days / 4,018 OFE-days as this case’s expected
coverage, not 100 requested years. Otherwise HOLD before launch. Reconcile
manifest/output span metadata with that interpretation; disagreement is not
ignored because exit status is zero. p102 contains 3,652 distinct stored days
(years 1–10), implying 7,304 OFE-days only if both OFEs actually execute all days.
Recount and verify continuity through the real parser in A; these static counts
are not execution denominators or completed-run evidence.

Mandatory scientific reading for the sampled paths starts with
`SC-WATBAL-001`: scope, quantities/units, applicable tolerance table,
INV-WATBAL-001, -018, -020, -022 and relevant per-OFE/hillslope closure addenda.
Select the actual binding tolerances and invariants before measurement, including
any more specific invariant that supersedes a generic equation. In particular,
MOFE01 M-I uses TOL-WATBAL-008 and explicit area-weighted external terms; internal
transfers are not external exports. Follow the admitted output/routing path into
`SC-OFEROUTE-001`, `SC-SED-001`, and relevant output contracts. Read applicable
A0/A1/A3 obligations, guards and dependencies; the list is a starting point, not
permission to omit an applicable obligation. No package-local tolerance is allowed.

Freeze here, before scientific execution: exact two case identities and spans;
runfile/output bindings and sidecar policy; route/selectors; completion counters;
contract sections/tolerances and operand lineage; scientific versus diagnostic
roles; exact commands; fixed repetitions/timeouts; timing boundaries; necessary
focused tests with exact Nextest target/filter argv (Cargo targets include
`cli01_runner_hillslope_integration`, `cli03_runner_contract_derived_tests`,
`erosion_single_ofe_p61_sediment`, `erosion_multi_ofe_p102_chain`); reviewer assignments; output capacity and retention. Record a
concrete missing-input/authority disposition if either candidate cannot be admitted.
Do not replace it with another case after seeing results. Record 10/19-OFE input
availability from targeted static inspection only; fabricating matched copies to
claim scaling is prohibited. Scaling qualification belongs to R3, not this package.

## Checkpoint B — one frozen production measurement campaign

Run the selected existing focused CLI/output and contract checks first, under
Nextest process isolation where required. Confirm that selected tests actually ran.
If a relevant focused check fails, preserve and localize it before any timed run.
The existing production command shape is:

```text
<release-binary> --run-dir <fresh-owned-case-copy> --run-file p61.run \
  --output-dir <fresh-owned-manifest-dir> --policy compat --legacy-sidecar-discovery
```

The second case uses `p102.run`. Verify sidecar discovery against each runfile and
contract during A; freeze the resulting exact arguments. Outputs in `[outputs]`
resolve against run-dir, not necessarily --output-dir: keep all writes in the owned
case copy. Do not run against checked-in fixtures or overwrite a prior result.

Campaign allowance: for each of the two admitted cases, one correctness/consumer
run that also serves as the declared warm-up, followed, only if it passes, by
five independent release process timing repetitions
of the identical full stored trajectory with fresh outputs. At most twelve model
invocations total, plus the single infrastructure-only retry allowed above.
Focused tests are separate validation and are not repetitions in the timing sample.
Existing contract tests may perform their documented synthetic/negative fixture
mutations in isolated copies; those runs are never authentic-case or timing evidence.
Use a 300-second wall timeout per invocation with bounded termination/collection;
a timeout is a failed invocation, not a completed-day rate. Record exact timeout
handling before launch. Stop the campaign at the first semantic/closure failure;
retain any earlier valid results without claiming the missing matrix passed.

Use the archived cost contract’s year/multiyear protocol, not its micro/day
protocol: five measured independent processes after one warm-up per case. Pin
all campaign invocations to the same one logical CPU selected from the host’s
allowed affinity set; record the CPU ID/topology, observed affinity and relevant
host load. Do not assume CPU 0 is available, change host governors or disable
services. A failed affinity setup blocks launch; any inability to isolate noise
limits the conclusion. Disable unrelated diagnostic profiling in the frozen
environment. No micro/day benchmark or p95 claim is authorized by this sample.

Measure each process with existing `/usr/bin/time` or equivalent bounded wrapper:
user+system CPU, elapsed wall and max RSS, exit, and complete raw output. Exclude
build time by launching the already-built binary directly. Keep startup, parsing,
I/O and harness costs visible. Where existing valid instrumentation isolates the
model interval, report it separately and account for instrumentation overhead.
Otherwise report whole-process cost as a conservative upper bound on model cost;
model-only CPU stays NOT MEASURED. A process upper bound above budget does not
prove the model interval itself is over budget. Do not subtract guessed overhead.

Determine completed OFE-days from actual successful execution and output coverage,
reconciling chronology, OFE count, manifest counters and row keys. Do not divide by
requested span after failure or assume a counter's unit. Report all five timings,
median, maximum, range and coefficient of variation, measurement resolution
and denominator. Freeze the variability/uncertainty interpretation in A without
introducing a package-local substitute for the adopted budget. If uncertainty prevents
a threshold decision, report INCONCLUSIVE; do not add adaptive repetitions or
select the fastest run. Build/suite/partial/proposal costs remain separate.

For scientific acceptance, trace producer -> state/frame -> runner handoff ->
real output/consumer; establish that no shadow or compatibility substitute carries
the claim. Read the produced HBP/loss and configured interchange outputs using
existing readers. Check full expected day/OFE coverage, units, finiteness and
applicable closure. Independently reconstruct the selected conservation identity
from its actual stores/fluxes and correct area basis, including missing terms and
internal transfer cancellation; repeating an emitted residual is not reconstruction.
A tiny analysis script is permitted; an unobservable required operand is a concrete
evidence gap, not permission to infer or fabricate it. Do not add a new publication
schema. Record deterministic scientific-output comparisons across repetitions,
separating known metadata timestamps from physical values.

Inspect existing restart/rollback capability and relevant existing evidence.
If a supported production resume interface exists, select its existing conformance
test in A; otherwise record NOT IMPLEMENTED/NOT QUALIFIED for that capability.
Repeated full runs do not prove restart, and a missing restart feature does not
authorize implementing it during R0.

## Checkpoint C — review and disposition

Report independent dimensions, with exact supporting evidence:

| Dimension | Required disposition |
| --- | --- |
| Source/build/input custody | Exact baseline realization, binary, environment and input identities; drift and synthetic/default input limitations disclosed. |
| Consumer execution | Completed expected trajectory and real outputs for each admitted case, or first typed failure/timeout and static attribution. |
| Scientific correctness | Applicable authority admitted; required invariants and independent reconstruction PASS, or named unresolved/failed obligation. No empirical validation or calibration claim. |
| Cost | CPU/wall/RSS per verified completed workload, measurement class/uncertainty, observed budget comparison and remaining budget bound; no native/representative-10+-OFE/19-OFE/century extrapolation as measured qualification. |
| Restart and scaling | Capability/evidence inventory and explicit gaps. R3 owns representative 1/10/19 scaling; this package does not silently waive it. |
| Release debt | Carry inherited Clippy/advisory failures and scope of exposure, remediation owner/direction. No ignore, upgrade or release qualification here. |

Use two distinct conclusions: `assessment_status` (COMPLETE / INCOMPLETE) and
`sampled_baseline_qualification` (PASS / FAIL / HOLD). A scientifically failed
run can complete a bounded negative assessment after attribution/review, but
cannot give baseline PASS. Missing required current evidence leaves qualification
HOLD. A sampled PASS covers only the admitted cases and measured cost class;
whole-model deployment, untested regimes, native ecology and release remain
NOT QUALIFIED. Recommend R1 only when the observed capability/cost supports it;
otherwise name the first bounded repair, input/authority or measurement decision.
No successor execution is authorized by this record.

Validation selection: this package does not change executable production inputs,
so it is not a release/campaign closure and does not require a reflex full-workspace
rerun. Reuse the prior full profile only with the dependency identity proof in A.
Run all selected current consumer/contract/reconstruction requirements directly.
Reviewers challenge omissions and evidence reuse. If an unanticipated production,
fixture, toolchain, workspace or authority edit becomes necessary, stop for scope
revision; do not invoke a lighter classification to make it fit. Independent
review verifies accepted fixes against the same evidence and reconciles the exact
terminal diff. Documentation-only changes here receive link/syntax/diff checks.

Commit/push permission for the reset branch carries from the owner's reset work;
keep the final scoped changes on `ecohydrology-reset`, verify publication when
pushed, and never include unrelated dirty files or private archives. Retain raw
inputs/results and exact source recovery until terminal review; release only
package-owned generated output whose retention obligation has ended through the
existing lifecycle. Do not create a new cleanup tool or delete the reset archives.

## Preparation state / fresh-agent start (historical)

Authorship evidence: Static source/provenance inspection only; no CLI, model,
benchmark or scientific gate was run for this package. The known p61 default frost,
p102 shortened span, H2637 test mutations, absent established timing matrix and
unproven production restart are preparation findings, not results to fix silently.

Start with checkpoint A. Update this record with the frozen protocol and elapsed/
correction ledger before execution; keep raw evidence separate without creating
another maintained narrative. The first owner-facing checkpoint should say which
real consumer and cases are admitted, what scientific/cost conclusion the method
can support, and whether a concrete blocker prevents launching the frozen campaign.

## Independent preparation review

Static: `/root/r0_package_correctness` approved after same-reviewer fix verification;
`/root/r0_package_qa` approved and verified the resulting protocol/provenance edits.
The correctness review caught the initial three-sample protocol conflicting with
the retained multiyear measurement rule, and p61’s declared/stored-span ambiguity.
Both are corrected above: one warm-up plus five independent measured processes,
fixed CPU affinity and required statistics; explicit span admission or pre-launch
HOLD. QA confirmed CLI/Cargo targets, modified-test separation, bounded run counts,
source custody and the qualification/characterization distinction. A local
preparation check counted the stored dates only; no model result is inferred.

No blocking preparation findings remain. The reviewers retain the explicit risk
that current configured outputs may not expose independently reconstructable
conservation operands. That must produce an evidence gap/HOLD, not invented state,
a tautological PASS or unbounded instrumentation work. Reuse unchanged preparation
review; execution review must cover the concrete admitted protocol, selected
obligations, actual measurements/reconstruction and terminal claims.

Preparation disposition (superseded by the execution ledger below): READY FOR
FRESH-AGENT CHECKPOINT A. Runtime and scientific qualification
are NOT RUN. The authoring turn ran local link and whitespace checks only, alongside
static source/input inspection; it did not run model/tests/benchmarks. Closeout
must replace this preparation status with actual evidence and remaining scope;
do not erase the initial limitations.

## Execution ledger — 2026-11-26

Checkpoint A started at approximately 22:06 UTC on clean
`de8061d99` (`ecohydrology-reset`). Intended writes are this record and necessary
small scripts/raw evidence in `artifacts/`; no executable production, fixture,
contract, dependency or toolchain changes. Acceptance is the package's existing
source/case/method admission, followed only when admitted by the frozen campaign
and two independent reviews. Selected initial checks are Git dependency identity,
static consumer/authority/operand inspection, fixture integrity and environment
inspection; current consumer tests and scientific execution remain NOT RUN.

Detailed admission investigation is assigned to `/root/admission` (implementer,
no source edits or model execution). Parent owns custody and integration; the
correctness and QA reviewers will independently inspect the concrete protocol or
any blocking admission finding. The explicit 60-active-minute/two-unsuccessful-
correction-cycle allowance starts with this execution, counts concurrent wall
once, and is not reset at internal checkpoints. Correction cycles: 0. Model
invocations: 0/12. Infrastructure retry: unused. No pure build/run waits yet.

Package-owned durable storage, if launch is admitted:
`/workdir/.cache/openwepp/r0-baseline-qualification-20261126/`, owned by this
package/executor. Initial estimate is 15 GiB for caller-owned build target and
2 GiB for twelve copied inputs/results; available workdir space at entry was
909 GiB. Retain exact measurement binary, inputs and raw results through terminal
review; release only owned generated output after its evidence/recovery obligation
ends. No cache cleanup or new Nix retention pin has been performed.

### Checkpoint A result — pre-launch HOLD

Static: source inspection found that the configured outputs cannot support the
required independent water-balance reconstruction. This is an observability gap,
not an executed model failure or evidence that a physical balance failed.
Neither case is admitted for the campaign. The protocol is **not frozen for
execution**. Stop before Checkpoint B under the missing-required-evidence and
out-of-scope-change limits; do not run an acceptance campaign that cannot perform
its required correctness check.

Decisive primary evidence at `de8061d99e01c375b890b9446d7c64a93d30199b`:

- `tests/fixtures/erosion_single_ofe_p61/p61.run` and
  `tests/fixtures/erosion_multi_ofe_p102/p102.run` bind only `pass`, `loss` and
  `pass_parquet`. Both omit WAT. The output resolver in
  `crates/openwepp-runner/src/hillslope/00_runner_intake_and_lane_setup.rs:878`
  takes WAT solely from the runfile; `--output-dir` does not add that binding.
- `crates/openwepp-hillslope-output/src/hillslope_pass.rs:18` carries chronology,
  runoff/subsurface volume and sediment surfaces, not per-OFE storage and ET.
  HBP event/no-event payloads in
  `crates/openwepp-input-contract/src/parsers/hbp/types.rs:104` likewise lack
  the complete water-balance operands. The loss builder in
  `crates/openwepp-runner/src/hillslope/04_direct_publication.rs:732` emits
  span/count/frost metadata and first-day precipitation, not daily balances.
- `SC-WATBAL-001` INV-WATBAL-001, -096..100 and the M-E4-REDO/M-I addenda
  require independently sourced stores/fluxes. M-I uses
  `sum((external_in - external_out - delta_storage) * OFE_area) / total_area`,
  excluding internal transfers, with `TOL-WATBAL-008 <= 1e-9 mm`.
  The frost adjustment/overflow, initial storage and independently captured
  transfer operands cannot be invented from exported residuals. The generic
  daily `TOL-WATBAL-001 <= 1e-9 m` does not replace this specific tolerance.
- Additionally, the current direct manifest builder
  `crates/openwepp-runner/src/hillslope/direct_publication/day_input_and_helpers/02_publication_and_manifest_helpers.rs:290`
  assigns literal `0.0` to all four identity maxima (lines 339–342), including
  `hillslope_total_identity_max_abs_mm`. Those fields cannot serve as measured
  closure evidence. This is a production provenance defect/contract violation:
  multi-OFE identity pass statuses are selected without computed residual
  operands, and all four maxima are unconditionally zero, violating the
  INV-WATBAL-096/100 anti-tautology requirements. Independent correctness review
  confirms that attribution below. It does not establish the numerical residual
  or a physical balance failure of any executed case.

Adding a WAT binding alone is not established as sufficient: M-E4/M-I also need
independent pre-day state and frost/transfer operands. No new binding, trace
selector, schema, driver or production repair was introduced. The first owner
scope decision is a bounded audit/remedy of conservation-operand observability
and computed identity provenance, preserving the adopted canonical tolerances.
R1 is not recommended on the current evidence; cost feasibility remains unknown.

### Admission work completed and remaining

The real consumer is `openwepp-cli-hill` -> `execute_hillslope_run` ->
`DirectProductionExecutor` -> `execute_hillslope_direct_production_days` ->
direct publication/output writer. Default candidate selection resolves to that
executor (`crates/openwepp-runner/src/api.rs:35`); the current findings
are about its configured consumer surfaces, not a shadow execution.

The static p61 available-record interpretation is supported by
`SC-WATBAL-001` INV-WATBAL-022, `parse_climate_from_str` and
`validate_year_coverage` (`crates/openwepp-input-contract/src/parsers/climate.rs:354,841`),
and `build_climate_run_span_summary`
(`crates/openwepp-runner/src/hillslope/02_output_and_climate_helpers.rs:1237`).
The parser reads available daily records and requires their years to fit inside
the declared range; it does not require the entire declared 100 years. This is
static admission evidence only. Real-parser recount/continuity verification was
NOT RUN after the blocker, so the prepared 4,018/3,652 day counts are not frozen
accepted coverage or completed-work denominators.

Both runfile output families and the legacy-sidecar discovery route were inspected
(`00_runner_intake_and_lane_setup.rs:902–975`). Fixture provenance remains as
prepared: p61 generic frost absent from its original source, and p102's stored
10-year climate and shared standard sidecars. Full sidecar scientific authority
admission was not completed. Neither fixture was modified or substituted.
Restart/scaling inventory and the remaining routed/output contract admission are
unfinished; historical preparation limitations remain, with no new capability
qualification. No 10/19-OFE scaling claim is made.

### Executed checks and evidence limits

Ran: Git identity/diff inspection and pinned environment inspection only, plus
terminal documentation checks recorded below. Raw records:
[source identity](artifacts/source-identity.txt),
[host entry](artifacts/host-entry.txt), and
[environment inspection](artifacts/environment.txt).

`git diff 149cd8da9 HEAD -- crates tests Cargo.toml Cargo.lock .cargo .config tools/dev nix-toolchain rust-toolchain.toml`
was empty (exit 0). `149cd8da9` is the published reset source associated with the
retained full correctness evidence. Changes since package preparation `b1ed27299`
are only this package and package index/locator documents. No relevant Rust,
Cargo, simulation-test, fixture or tooling source drift was found. This is not
proof of complete current execution-environment equivalence.

Pinned inspection returned Rust/Cargo 1.95.0, Nextest 0.9.136, Python 3.12.14 and
Nix staged identity `8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`.
No inherited OPENWEPP selector or RUST_MIN_STACK override was present. The shell
reported target `/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3`;
no build used or changed it. Python dependency import failed with missing
`libz.so.1` while importing NumPy through pandas (inspection exit 1). The original
traceback is retained. No package reinstall, environment fallback or toolchain
edit was attempted after the scientific evidence stop. This infrastructure gap
must be resolved before any future PyArrow analysis; it is not a model failure,
unsuccessful correction cycle, or use of the campaign invocation retry.

The earlier 2,398-test PASS remains historical reset evidence. Current full-profile
reuse is **not admitted** because complete environment/input equivalence was not
established; no prior failure was reclassified. Inherited strict Clippy and nine
cargo-deny advisory failures remain release holds with separate remediation
required. Current focused tests, release build, real-parser execution, authentic
consumer runs, timing, output reads, deterministic comparisons and independent
numerical reconstruction are all **NOT RUN**. There is no measurement binary,
completed OFE-day denominator or CPU/wall/RSS result. The 500/550-us baseline
screen and representative century/native/cold/scaling targets remain unmeasured.

### Disposition

`assessment_status: INCOMPLETE`

`sampled_baseline_qualification: HOLD`

Checkpoint A has returned a concrete blocker; Checkpoint B has not launched and
Checkpoint C scientific/cost qualification requirements remain unmet. No new
physics or production repair is authorized or performed. Required evidence is
retained in this worktree and Git base; publication status and terminal review
are recorded below. No package output cache or Nix pin was created or released.

### Independent review and terminal custody

Static: `/root/correctness` independently inspected the configured artifacts,
manifest builder, canonical closure requirements and p61 span interpretation at
`de8061d99`. Its [original response](artifacts/correctness-review.txt) approves the
pre-launch stop and identifies two high findings: uncomputed literal-zero
identity provenance violates the contract, and configured artifacts lack required
independent operands. Accepted reporting fix: strengthened “concern” to explicit
production provenance defect/contract violation, without alleging a measured
physical balance failure. No production fix was attempted.

Static: `/root/qa` independently inspected source custody, raw environment evidence,
configured outputs, stop limits and terminal claims. Its
[original terminal response](artifacts/qa-review.txt) approves the HOLD disposition
with no blocking reporting findings. Same-reviewer verification confirmed the
accepted fix marking the old READY state historical, current INCOMPLETE/HOLD,
0/12 invocations, no measured cost/failure claim, and no current full-profile reuse.
Both reviews are of the static stopped assessment only; neither replaces the
unperformed numerical reconstruction or campaign.

Terminal change scope is this package record plus raw static/environment/review
evidence. Local Markdown references and `git diff --check` passed. Production,
fixtures, contracts, dependencies, toolchain and selectors are unchanged.

Correctness same-reviewer fix verification: PASS; the original response is
appended in its review artifact. No remaining reporting blocker in either review.
Scientific deficiencies remain open and prevent qualification.

Supervision ledger at disposition (approximately 22:14 UTC): at most 9 active
minutes since the approximate 22:06 UTC entry, including concurrent investigation
and review counted once; no excluded pure build/run wait. Unsuccessful correction
cycles: 0. Model invocations: 0/12; infrastructure retry unused. Stop was triggered
by the concrete evidence/production-provenance gap, not allowance exhaustion.
The package record and raw evidence are retained locally for scoped commit/push
on `ecohydrology-reset` under the carried publication permission. No other tree,
private archive, cache, retained binary or environment pin was modified or removed.

Staged terminal check: authored `package.md` passes whitespace checking; full
staged `--check` reports one trailing space in the preserved original Python
traceback (`artifacts/environment.txt:41`, `ImportError: `). Raw evidence is kept
byte-for-byte; this log-format finding is not a scientific or source-code waiver.
