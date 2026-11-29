# R0 — Reset baseline consumer and cost qualification

Status: 2026-11-29 BOUNDED CONTINUATION STOPPED; QUALIFICATION HOLD pending owner scope/authority decision.
Thirteen synthetic provenance-test migrations and formatting are corrected.
Final full correctness: **2407 PASS, three FAIL, 33 existing skips**; all2410
selected tests executed. The three failures are real active-routing publication
regressions. ET residue-mass lineage/authority conflict separately blocks
scientific admission. Assessment remains INCOMPLETE; authentic campaign0/12,
model CPU/wall/RSS unmeasured. This is a scientific/scope hold, not a spent
execution-limit hold.
Prepared from reset `b1ed272993f95baf46c3399870a148532433ebd3`. Original
production baseline was `06f7d8041f7d957a803a52db87fb5957461f84df`; the owner-authorized
continuation below changes production publication/provenance and focused tests.
Cargo inputs, physical fixtures, solver physics and tolerances remain unchanged.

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

## Owner-authorized bounded repair continuation — 2026-11-26

The owner directed: “proceed with bounded repair as continuation to the current
work-package ad worktree.” This supersedes the earlier no-production-repair
boundary only for the two reviewed admission blockers: truthful computed
conservation identity provenance and an observable, independently reconstructable
operand path for the same p61/p102 consumers. It does not authorize new physics,
solver changes, relaxed tolerances, altered physical inputs, dependency upgrades,
historical implementation restoration, or R1. Continue in the same package and
`/workdir/openWEPP-ecohydrology-reset`, branch `ecohydrology-reset`, starting from
clean `ce22bcd2248800d7cd254a8ee5e6c3177e09ffb2`.

Repair intent: trace existing authoritative pre/post state, flux and transfer
records; replace fabricated identity success with computed, guarded provenance;
expose only the evidence needed for independent reconstruction, preferentially
through existing output surfaces. A minimal publication/evidence extension is
within this repair direction only if existing surfaces cannot carry the required
operands; its exact design and authority must be recorded before production edits.
Merely hiding the zeros, marking all identities unavailable, or enabling WAT
without independent operands cannot close this repair. Missing physical accounting
that requires new science or a broader redesign is a stop condition.

Next declared checkpoint: a bounded design with operand lineage and concrete
write/test surfaces, followed by implementation, focused verification, two
independent reviews and required full correctness before repair acceptance.
Publication/conservation semantics make this a critical change under the testing
strategy; historical full correctness is not reusable for the changed behavior.
The exact test/authority commands will be selected from the concrete design before
edits. The original 12-invocation qualification campaign remains unlaunched and
requires a fresh source/binary/protocol freeze after repair acceptance.

`/root/admission` resumes as the sole production/test implementer; parent owns
package/evidence integration and execution environment. Existing independent
correctness and QA reviewers remain assigned to their scopes. No nested agents.
Continuation starts approximately 22:31 UTC. Carry prior consumption conservatively
as 9 active minutes, 0 unsuccessful correction cycles, 0/12 model invocations,
retry unused; do not reset the 60-active-minute/two-cycle allowance. Build/run pure
waits will be recorded separately. Cost remains unknown against the unchanged
500 us CPU / 550 us wall per completed OFE-day screen; operand capture must be
bounded per OFE-day and must not accumulate unbounded in-memory trajectories.

Environment correction (Ran): the pinned flake's own nixpkgs resolves zlib to
`/nix/store/483x61iy35irm4wr2b7dwzihljhp6da2-zlib-1.3.2`. Prepending its `lib`
directory to the shell's existing `LD_LIBRARY_PATH` restores imports of the
unchanged `.venv` Python 3.12.14, pandas 3.0.5, NumPy 2.5.2 and PyArrow 22.0.0.
No reinstall, lockfile, toolchain or source modification was needed. Preserve this
explicit environment for validation/analysis. See
[inspection](artifacts/repair-environment-inspection.txt) and
[successful verification](artifacts/repair-environment-verification.txt).
Correction verification succeeded; unsuccessful correction count remains 0.

A named scientific lineage consultation is assigned to `/root/repair_lineage_advice`
to resolve whether existing frost/pre-day/transfer producer state suffices for
M-E4/M-I without new physics. This adviser is not an independent reviewer.
Absent public fields alone do not establish an out-of-scope physics need: the
bounded repair explicitly allows capturing existing authoritative operands.

Pre-edit consumer baseline selection: run the existing four package-named targets
under `cargo nextest run --profile full --locked --test cli01_runner_hillslope_integration --test cli03_runner_contract_derived_tests --test erosion_single_ofe_p61_sediment --test erosion_multi_ofe_p102_chain`.
This supplies current wiring/contract-test evidence, including their disclosed
synthetic mutations; it is not an authentic-case run or timing sample. Use pinned
`tools/dev/develop`, host-heavy lock, the explicit corrected library path, and
caller-owned `/workdir/.cache/openwepp/targets/reset-final` (same reset worktree,
retained regenerable validation target; no exact-byte measurement obligation).
Stop and attribute the first relevant semantic failure without production repair
outside the two authorized provenance/observability defects.

Pre-edit baseline (Ran): [repair-preflight.log](artifacts/repair-preflight.log),
Nextest run `66afa643-1fed-498d-a42f-916dd8cdd664`, exit 0, **31 passed / 0 skipped**
across the four selected binaries in 14.996 seconds. This is contract/wiring
validation, not measured authentic model throughput. Investigation continued
concurrently, so no pure-wait time is deducted for this run.

### Repair design and operand lineage (before production edits)

Authority: existing `SC-WATBAL-001` INV-096..100, M-E4-REDO and M-I, including
TOL-007 `1e-11 mm` and TOL-008 `1e-9 mm`. No formula or tolerance amendment is
proposed. Capture authoritative producer/state operands and stream a minimal
versioned conservation evidence record alongside normal outputs using the
existing publication staging/commit/failure-cleanup lifecycle. Compute summary
maxima from these records and reject invalid/nonfinite or over-tolerance identities
with typed errors; never fabricate zeros or pass status. Keep O(OFE-count) summary
state and bounded output buffering, not full-trajectory retention.

| Operand | Units/basis | Required source/role |
| --- | --- | --- |
| Pre-day liquid and frozen storage | m, OFE-local depth | Independent lane state captured before day/frost mutation; day-1 included, not reconstructed from current fluxes. Authoritative. |
| Post-day liquid and frozen storage | m, same OFE basis | Completed state/hydrology producer, independently captured from current state; not storage solved by the validator. Authoritative. |
| Gross local liquid / interception | m, OFE-local | Existing liquid-input and interception producers; current publication RM = post-interception local liquid + interception. Subtract interception once. Authoritative. |
| Ep, Es, Er, Dp, tile | m, OFE-local | Existing direct hydrology producer fields; preserve separate terms/units. Authoritative. |
| Surface/lateral sent and received | m, local source/receiver areas | Actual producer sends and actual receiver inputs, including hourly arrays where required; compare using upstream-area/current-area. Never recreate both sides from one side. Authoritative. |
| OFE area | m² | Existing lane geometry; use the same areas for transfer conversion and hillslope normalization. Authoritative. |
| Frost adjustment / upper overflow | m, OFE-local | Existing frost result/carry: adjustment = frwatc net liquid delta + frozen_after - frozen_before + watpdg; upper overflow `watpdg` is also explicit outflow. Exclude `watbtm` from the adjustment because Dp owns lower overflow. Authoritative. |
| Existing water-ledger or storage-reconciliation residual | m | Diagnostic only; not an independent conservation operand or acceptance residual. |

Per-element storage is `delta(liquid + frozen)`. Hillslope M-I is the area-weighted
external-in minus external-out minus storage-delta sum; surface/lateral exports
are external only at the outlet. Internal transfers must independently cancel.
The canonical equation governs acceptance; no residual-driven correction to
physical state, balancing plug or tolerance scaling is permitted. If actual
producer operands fail, retain the failure and stop before a physics repair.

Tests must independently separate pre/post snapshots, frost upper/lower terms,
sent/received transfer sources and unequal areas; test nonfinite and material
closure guards plus successful nonzero-at-noise computed provenance. Verify
streamed records and output cleanup through the real consumer and independently
reconstruct the identity from emitted raw operands. Existing physical output
bytes/values must retain their meaning. A minimal evidence extension is authorized
here; schema/lineage documentation and compatibility checks are part of the fix.
Concrete code/test write surfaces and exact focused commands follow implementer
selection; contract-derived red evidence precedes production edits.

Concrete intended write surfaces: runner streaming summary/sink
`04_direct_publication.rs`, manifest helper
`direct_publication/day_input_and_helpers/02_publication_and_manifest_helpers.rs`,
transaction/target definitions in `00_runner_intake_and_lane_setup.rs`,
`05_runner_execution_and_outputs.rs` and `output_transaction.rs` as required;
orchestrator direct-publication/day-frame capture where independent snapshots
are needed; focused runner/orchestrator tests and schema/consumer documentation.
No general refactor is authorized.

Scientific consultation resolved a crucial capture constraint: frost ingress
consumes `winter_frost_outcome` and can clear the carry on thaw-complete days.
Capture explicit frost outcome operands before that consumption (or from the
unchanged day input), not end-of-day carry alone. Similarly,
`percolation_inputs.soil_water_initial_m` is overwritten after frost and cannot
stand in for the pre-day snapshot. Use persistent lane liquid/frozen state before
mutation. The final reconciled scalar must be checked against independently
aggregated layer storage; the existing self-built closure residual cannot carry
acceptance. Tests must exercise thaw-complete and unequal-area transfer cases.

[Lineage advice](artifacts/repair-lineage-advice.txt) records the scientific
consultation and unresolved runtime risks. Source capture must preserve initial
frost authority, not assume uninitialized lane zero; actual lower-overflow-to-Dp
realization must be checked. No advisory finding waives executed acceptance.

Exact new focused test filter selected before edits:
`cargo nextest run -p openwepp-runner --lib hillslope::tests::mofe_mi_provenance::`
through the same pinned environment, explicit zlib library path, caller-owned
`reset-final` target and `tools/dev/heavy`. New tests reside in
`crates/openwepp-runner/src/hillslope/tests03/mofe_mi_provenance.rs` with inclusion
in `03_tests.rs`. Expected pre-implementation red is not an unsuccessful repair
correction cycle; any later failed correction/verification counts normally.

Pre-implementation red result: new tests cannot compile because the proposed
operand/accumulator API is absent (expected E0422/E0433, exit 101, approximately
21 seconds). This establishes API absence only, not a behavioral regression.
Parent and independent correctness review then rejected two draft test predicates
before production implementation: unequal-area transfers used equal depths and
the proposed M-I arithmetic did not close; the frost vector included upper overflow
in adjustment but omitted its matching outflow. Correct the fixtures to independently
consistent per-element, transfer and hillslope identities before implementation.
This is pre-implementation test review, not an executed model failure or a failed
production correction cycle. No tolerance/authority change is allowed to fix it.

Bounded implementation decision: proceed with the existing authorized capture
increment across orchestrator and runner, not a runner-only formula pasted over
incomplete rows. This remains the same repair scope; anticipated completion time
alone is not a scientific blocker or reason to reset the allowance. The implementer
must preserve coherent progress at the actual supervision boundary if unfinished.
Capture pre-day initialized state, raw frost outcome before consumption, actual
outgoing transfer, and independent final-layer storage; carry these to the row,
then stream raw evidence and compute the distinct identity summaries. Final
acceptance remains contingent on all required checks and reviews. No partial
accumulator may claim the unimplemented identities passed.

Correctness [same-reviewer predicate verification](artifacts/repair-predicate-review.txt):
corrected unequal-area and frost unit vectors are now consistent. This is not
implementation approval. `per_element_identity_max_abs_mm` retains its M-E4
storage-identity meaning under TOL-007; the separately applicable M-B
runoff/infiltration/depression equation cannot replace it. Raw components,
thaw-complete capture, independent layer reconciliation, consumer output checks
and executed reconstruction remain required.

Orchestration reassessment (approximately 22:45 UTC): the original implementer
completed an isolated accumulator but repeatedly returned without executing the
approved capture/integration edits. No new scientific blocker was established.
Assign `/root/repair_implementation` as replacement sole production/test writer;
`/root/admission` is idle and must not edit. Scope, acceptance and consumed budget
are unchanged. Preserve/reuse the accumulator and corrected tests, and complete
the concrete executor/capture/stream/manifest integration. Existing reviewers
remain independent and assigned; no extra verifier wave is created.

Independent analysis preparation (Ran):
[reconstruct-water-balance.py](artifacts/reconstruct-water-balance.py) uses raw
serialized operands and an independent volume-form `math.fsum` reduction; it does
not read producer residuals. [check-reconstruction.py](artifacts/check-reconstruction.py)
creates a labeled two-OFE synthetic vector and a perturbed-prestate negative.
Its first attempt exposed a local script type-check bug (hourly arrays treated as
scalar fields); correction then passed the positive and negative checks. This is
one successful correction, zero unsuccessful correction cycles. The
[self-check result](artifacts/reconstruction-selfcheck.json) is analysis-tool
validation only, never model or authentic-case qualification. Producer schema
alignment, actual output execution and independent review remain pending.

Implementation freeze for first consumer check (approximately 22:59 UTC): the
replacement implementer reports source wiring complete and `cargo check -p
openwepp-runner` PASS. The new focused helper tests passed 3/3 in run
`aed5c944-d9c7-44f6-a357-3887d6f406ea` ([attempt 2](artifacts/repair-mofe-mi-focused-attempt2.log));
168 unrelated tests were filtered, not passed. The first integration compile
attempt failed on missing new test fixture fields ([retained log](artifacts/repair-mofe-mi-focused.log));
correction verification passed, so unsuccessful correction cycles remain 0.
Subsequent raw frozen-layer/active-route changes have compile evidence only.

First real current-source focused consumer command:
`cargo nextest run --profile full --locked --test cli01_runner_hillslope_integration --fail-fast --test-threads 1`
through the same pinned environment, explicit zlib path, target and host-heavy
lock. Serialize this check to localize the first failure. This is existing
synthetic CLI wiring evidence, not an authentic campaign invocation or timing.
Do not edit frozen executable/test sources during execution. On a semantic
failure, retain exact output and statically attribute it before any next run.

First repaired consumer check (Ran):
[CLI01 log](artifacts/repair-cli01-first.log), Nextest
`a1c44ddf-0b7f-4d98-8620-6f50f0965f25`, **4/4 PASS**, zero skipped, exit 0.
Build 8.91 seconds, test execution 6.853 seconds; neither is an authentic-case
throughput measurement. This is interim evidence, invalidated for affected claims
by subsequent review fixes.

Independent in-progress review identified remaining blockers, retained in
[correctness review](artifacts/repair-correctness-review.txt) and
[QA review](artifacts/repair-qa-review.txt): final frozen aggregation used input
rather than final root-uptake layers and lacked the required equality guard;
transfer summaries checked totals instead of hourly bins; the independent reader
needed the actual upstream-basis arrays and receiver area ratio; and the new
sidecar was transaction-published without manifest checksum custody. Accepted
fixes are being applied without changing physics/tolerances. The independent
reader now uses upstream-basis arrays and the recorded receiver ratio, independent
full frozen layers for storage delta, and TOL-007 for frozen scalar lineage;
synthetic checks passed again, but actual sidecar consumption remains pending.

The opt-in laned-active route currently has explicit typed-unavailable evidence
rather than fabricated closure rows. This is a behavior/capability limitation
requiring disposition and regression review, not qualification of that route.
The selected R0 default-route cases must not be silently switched to another route.
The quoted review's “active campaign path” refers to this opt-in route, not evidence
that the frozen-default R0 campaign ran or failed. Whole-repair approval remains
HOLD until this limitation and all required validation are resolved.

Durable terminal-test scratch is package-owned
`/workdir/.cache/openwepp/r0-baseline-qualification-20261126/repair-test-scratch`.
Set `TMPDIR` to this absolute path inside the pinned command for subsequent
consumer tests so their existing isolated case copies/outputs survive for
independent JSONL consumption. It is outside the checkout and existing publication
roots. Retain raw copies/results through review and recovery; no broad cleanup
is authorized. The earlier interim CLI01 used development scratch and supports
only its retained test log, not durable output-reconstruction acceptance.

Corrected consumer check (Ran): the implementer accidentally first selected the
root integration targets from `-p openwepp-runner`, selecting no tests; this is a
retained command-selection error, not model or scientific evidence. Corrected
`cargo nextest run -p openwepp --test cli01_runner_hillslope_integration --test cli03_runner_contract_derived_tests`
ran **29/29 PASS**, zero skipped, run
`c81fdc32-99d7-49b3-a9b0-d508b2f8bd95`, build 5.73 seconds, tests 18.882 seconds.
[Original command error](artifacts/repair-cli01-cli03-after-corrections.log) and
[successful command](artifacts/repair-cli01-cli03-after-corrections-retry.log)
remain distinct. This used default profile (not the requested full profile),
without `--locked` or serial execution; all 29 selected target tests did run.
It does not substitute for full correctness or authentic-case qualification.
Campaign invocations remain 0/12; no semantic campaign retry occurred.

Independent reconstruction (Ran): consumed the actual JSONL from CLI03's
three-OFE, **two-day** synthetic publication test; actual source climate contains
2000-01-01 and 2000-01-02 and manifest reports 6 rows/3 OFEs/2 days. An initial
analysis call mistakenly requested three days and correctly failed coverage;
source-file inspection established the two-day input before correcting that
analysis argument. No model was rerun or climate truncated.
[Reconstruction result](artifacts/repair-produced-reconstruction.json) PASS:
maximum per-element residual `1.1368683772161603e-13 mm`, area-weighted hillslope
residual `2.4253192047278088e-14 mm`, adjacent and aggregate transfer residuals zero;
full frozen-layer/scalar discrepancy zero. The full identity arithmetic is
independent of the manifest residuals. The JSONL SHA-256 matches the manifest
output-checksum entry. [Retained case copy](artifacts/repair-consumer-mofe03/)
contains the original input/output bytes; embedded manifest paths still name the
original durable test copy. This is actual executed synthetic consumer evidence,
not p61/p102 qualification, empirical validation, frost-active acceptance or timing.

The [CLI consumer documentation](../../../usersum/openwepp-cli-hill.md) now describes
the new automatic sidecar, version, depth/area units, incoming upstream-area ratio,
transaction/checksum participation and explicit opt-in laned-active limitation.
This documentation is part of the bounded repair write set; it does not claim
that the remaining qualification gates passed.

Terminal source freeze: formatting completed before the full workspace check
started at approximately 23:11 UTC. The frozen write set is direct-runtime
publication snapshots/transfer capture, runner accumulator/JSONL publication,
transaction registration/checksums, targeted fixture constructors and provenance/
rollback tests, plus consumer documentation and this package's evidence. No
solver, physical fixture, dependency, toolchain or science-contract changes.

Same-reviewer terminal verification: [correctness](artifacts/repair-correctness-terminal.txt)
accepts the repaired default-route operand lineage and independently reconstructs
all six retained records using Decimal volume arithmetic (no emitted residuals).
Its maximum per-element residual is `4.0175e-14 mm`, hillslope residual
`2.1841666667e-14 mm`, transfers/cancellation/frozen discrepancies zero; arithmetic
precision differs from the independent float reader but both pass the frozen
thresholds. Four nonzero transfer-array entries exercise unequal areas. All six
rows have zero frozen/frost terms, so this does not establish frost-active capture.
The reviewer retains HIGH active-route capability regression and MEDIUM missing
frost-active producer evidence; whole-repair acceptance remains HOLD.
[QA](artifacts/repair-qa-terminal.txt) accepts checksum custody and new failure-path
nonpublication assertions, inspecting the [5/5 targeted log](artifacts/repair-provenance-transaction-focused-final.log)
and [4/4 shifted-hour log](artifacts/repair-mofe-shifted-hour.log).

Required terminal full correctness command is
`cargo nextest run --workspace --profile full --locked --fail-fast`, via pinned
`tools/dev/develop`, `tools/dev/heavy`, unchanged retained target, zlib environment
and durable test scratch. [Raw log](artifacts/repair-full-correctness.log).
A concurrent formatting check was rejected by the development wrapper's target
ownership lock before Cargo ran; serialize that check after correctness. No lock
bypass or test retry is authorized by that infrastructure diagnostic.

Full correctness first attempt (Ran): 40/2402 selected tests ran, 38 PASS, 2
infrastructure FAIL, 33 profile skips; 2362 selected tests not run. Both failures
in unchanged `assurance_dossier_build_contract` are UnixListener::bind rejecting
socket paths longer than SUN_LEN (lines 277 and 461). Their fixtures derive paths
from TMPDIR; the chosen long durable scratch root itself nearly exhausts the
socket limit. This is demonstrated infrastructure failure, not a model/semantic
failure. Retain the original log. Use the one permitted infrastructure retry,
unchanged source/test/profile/predicates, changing only TMPDIR to package-owned
`/workdir/.cache/ow-r0-20261126`. This short durable scratch root is retained through
review; no cleanup is authorized. The retry allowance is now consumed. No model
qualification invocation has occurred (still 0/12).

### Bounded repair checkpoint — semantic stop, NOT ACCEPTED

Ran: full correctness infrastructure retry
[log](artifacts/repair-full-correctness-retry.log), Nextest
`34f7a6ff-733e-4a8b-9e96-e46b31df04dd`, exit 100, 677.453 seconds.
**260/2402 tests executed: 258 PASS, 2 FAIL, 33 pre-existing profile skips;
2142 selected tests NOT RUN after fail-fast.** This is not a full correctness pass.
Both failures are existing McKenzie clay-loam production-consumer tests:
`erod16_wave1_continuity_conserves_on_mckenzie_clay_loam_storm_forcing` and
`dff_ws3_representative_clay_loam_documents_runoff_peak_and_directional_sediment`.
Both encounter the same day-202/OFE1 per-element residual
`5.6262533965067973e-8 mm`, exceeding `TOL-WATBAL-007 = 1e-11 mm`.
The second failure was already in flight when fail-fast cancelled further work.
No semantic retry, production repair, fixture change, threshold relaxation or
compensating term followed. The first semantic failure invokes the explicit
package stop rule independently of remaining time.

Static: [same-reviewer failure attribution](artifacts/repair-semantic-attribution.txt)
finds a storage-lineage/tolerance-resolution incompatibility. Existing projection
accepts layer-vs-reconciled discrepancy up to `1e-9 m`; the new independent check
requires `1e-14 m`. The observed `5.6262534e-11 m` is between these limits. This
is not evidence that either threshold should change and does not establish a
physics defect. Pre-state carry, final-layer aggregation, individual ET/other
fluxes and underlying closure remain unseparated by the retained failure detail.
The concrete next diagnostic is to retain those independent day-202 operands
and determine their source before considering any correction. A physics defect
would require separate owner-adopted scope. The active-route capability regression
and missing frost-active producer evidence also remain open acceptance blockers.

Ran: `cargo fmt --all -- --check` PASS before the retry
([empty successful log](artifacts/repair-format.log)); authored `git diff --check`
PASS. Current strict Clippy NOT RUN after semantic stop; inherited Clippy FAIL and
nine advisory release holds remain unresolved. Required remaining full correctness,
authentic p61/p102 qualification, release CPU/wall/RSS measurement, cold/freeze/
thaw producer capture and performance acceptance are NOT COMPLETE. The default
warm synthetic consumer and focused negative/rollback evidence retain only their
narrow passing claims. Original campaign invocations remain **0/12**. Existing
regression tests are not the frozen qualification campaign. Throughput remains
unknown against the unchanged 500 us CPU / 550 us wall per completed OFE-day
screen; no R1 readiness or deployability conclusion is supported.

Time/correction custody: carry the original 9 active minutes. Continuation began
22:31 UTC; semantic stop occurred approximately 23:23 UTC. Conservatively exclude
only nine minutes of logged pure test waiting between 23:12 and 23:23 (all
reviewers idle), not concurrent implementation/review or diagnostic work. Retain
remaining closeout as active time; this checkpoint consumes approximately
**56 active minutes total** including preservation, below 60. One demonstrated
infrastructure retry was consumed; zero unsuccessful correction cycles preceded
the semantic stop. Do not renew the allowance on continuation.

Source/evidence custody: preserve this unaccepted repair as a scoped local WIP
commit on `ecohydrology-reset`, based on
`ce22bcd2248800d7cd254a8ee5e6c3177e09ffb2`; do not publish it as an accepted repair.
The commit containing this record is the exact terminal source identity; all
result-bearing source/tests were frozen before the final commands, with only
package evidence/disposition added afterward. No new physics, solver change,
physical fixture edit, authority edit, dependency update or tolerance change is
included. The local commit is intentionally not pushed at this incomplete gate.
Raw logs and the small complete synthetic reconstruction case are committed here.
The long durable scratch root and `/workdir/.cache/ow-r0-20261126` retain test
copies (including the failed `erod16_wave1_p4_1795735383337795691` input copy).
Failed output transactions clean their staged sidecars; no complete day-202 raw
JSONL was published or claimed. The caller-owned `reset-final` Cargo target and
same pinned Nix environment remain retained. Package owner releases these only
after accepted source/evidence recovery and disposition; no cache cleanup occurred.

Terminal staged diff check: authored Rust, scripts, consumer docs and package
record PASS. The all-files staged whitespace check reports the unchanged retained
`repair-consumer-mofe03/case.man` CRLF input bytes; preserve those raw input bytes
for checksum/provenance rather than normalize evidence. This is a documented raw
artifact warning, not a claim that the all-files check passed.

## Owner-authorized day-202 diagnostic checkpoint

Owner now explicitly authorizes a bounded diagnostic checkpoint after the returned
semantic stop: freeze `60969e992`, preserve failed inputs/binary/environment,
capture prior/current/final independent operands, reconstruct at higher precision,
and return attribution/proposed correction before changing production behavior.
This is diagnostic authorization, not repair acceptance or resumption of R0.
Previous consumption remains 56 active minutes; the owner-directed new checkpoint
is bounded to 20 additional active minutes, one instrumented failing-test execution,
and independent reconstruction/review. No semantic correction or acceptance retry.
Start approximately 00:10 UTC 2026-11-27. Stop on the checkpoint bound or any need
to alter physics, thresholds, input bytes, state transfer or publication behavior.

Preservation: [custody hashes](artifacts/day202/preservation.json) records actual
failed executable bytes, failed test input copy, frozen source archive and pinned
Nix files at `/workdir/.cache/openwepp/r0-day202-diagnostic-60969e992`.
The neighboring generated binary metadata predates this binary and names the old
06f7d804 source; it is stale and is not used as identity evidence. The executable's
actual SHA256 is `589b6f448dd8b0ffe4d753577eb312a5c59193e562238b444424c39731becb44`.
Preserve the original target/environment and runtime Nix dependencies through
checkpoint disposition. No cache disposal is authorized.

Single writer `/root/repair_implementation` prepares a temporary stderr-only patch
capturing days 201/202, layer and scalar storage lineage, individual raw fluxes,
unit conversion and upstream operations. No numerical operation, threshold,
branch outcome or transactional publication change is permitted. Parent retains
the exact patch and diagnostic binary, runs only erod16 once, then restores
production source bytes to frozen 60969e992. Diagnostics/logs live separately
under `artifacts/day202/`; they are failure evidence, never accepted output.
An independent reviewer reconstructs raw binary64 values with higher-precision
arithmetic and reviews operation lineage. Existing rollback behavior stays intact.

### Day-202 result — attribution complete, correction proposed only

Ran: the [instrumented build](artifacts/day202/instrumented-build.json) is frozen
60969e992 plus the retained [60-line diagnostic-only patch](artifacts/day202/diagnostic-only.patch).
It compiled using `cargo test --locked --test erod16_wave1_continuity_fixture_conservation --no-run`
in separate retained target `/workdir/.cache/openwepp/targets/day202-diagnostic-60969e992`
([build log](artifacts/day202/build.log)). The pinned `tools/dev/develop` environment
and `tools/dev/heavy` executed the preserved diagnostic ELF once with
`--exact erod16_wave1_continuity_conserves_on_mckenzie_clay_loam_storm_forcing --nocapture`,
`OPENWEPP_DAY202_DIAG=1`, `TMPDIR=/workdir/.cache/ow-d202`, and the previously
recorded zlib `LD_LIBRARY_PATH`. [stdout](artifacts/day202/test.stdout.log) and
[stderr](artifacts/day202/test.stderr.log) are separate failure diagnostics.
Exit **101**, exactly one failed test, 0.13 seconds, original day-202 residual
reproduced exactly. The expected diagnostic reproduction is successful; the
underlying model test remains FAIL. No corrected model or second diagnostic run.

[Input and transaction checks](artifacts/day202/transaction-and-input-check.json)
confirm all five diagnostic inputs are byte-identical to the original failed
inputs, with **no published or staged output files**. Production source was restored
byte-for-byte to 60969e992 after capture. No source, test, fixture, contract,
threshold or publication behavior change is retained by this checkpoint.
[Environment versions](artifacts/day202/environment.txt),
[Python package versions](artifacts/day202/python-environment.json), the Nix
`environment-root` and `zlib-root` GC roots under the custody root preserve the
runtime/build environment. Existing `.venv` is retained; do not alter/dispose it
before evidence recovery. Both original and instrumented ELF bytes are retained
outside the mutable Cargo targets. The source archive named `source.bundle` is
explicitly recorded as a tar archive produced by `git archive`, not a Git bundle.

Ran, independently by `/root/correctness`:
[100-digit reconstruction script](artifacts/day202/independent-reconstruct.py) and
[results](artifacts/day202/independent-reconstruction.json). Round-trip Rust Debug
values are parsed back to binary64 and then converted with `Decimal.from_float`,
so decimal arithmetic uses the actual captured floating-point operands. The
reviewer separately reconstructs the five layers using
`theta + residual_theta * (depth - frozen_depth)`, individual ET components,
percolation/subsurface losses, and the native millimetre guard operation order.
[Terminal correctness review](artifacts/day202/correctness-review.txt) and
[QA review](artifacts/day202/qa-review.txt) are independent of the diagnostic writer.

Attribution:

| Candidate cause | Evidence / disposition |
| --- | --- |
| Diagnostic capture | Day-202 committed → seeded → pre-snapshot → reconciliation initial liquid is identical. Native guard replay exactly matches residual bits `3e6e34a9ee000000`. Excluded as cause. |
| Day-boundary transfer | Day-201 reconciled scalar equals day-202 committed scalar; day-201 final layer tuples equal day-202 committed and input layers exactly. Excluded as cause. |
| Layer aggregation | Independent binary64 fold of all five final layers equals producer `0.3610489659812325 m`, bits `3fd71b6d1f493776`. Exact-decimal total differs by only `1.3428683e-18 m`. Excluded as material cause. |
| Percolation, lateral drainage, root uptake | Independently reconstructed scalar balances differ by approximately `2.05e-17`, `-2.73e-17`, and `-3.77e-17 m` respectively. These small arithmetic effects do not account for the `5.626e-11 m` loss. |
| Soil-evaporation numerical cleanup | **Established cause:** `withdraw_soil_evaporation`, `evapotranspiration.rs:1578–1585`, subtracts the modeled withdrawal then discards a positive remainder whenever `theta_m < 1e-10 m`. The discarded water is absent from the recorded flux. |
| Unit conversion / arithmetic | Exact binary64 metre→millimetre conversions and sum order replay the failure. Runtime residual minus the discarded remainder is only `6.27784191355e-15 mm`. Arithmetic is secondary, not the cause of failure. |
| Underlying process equations | No process-physics defect is implicated by this failure; the attributable defect is a numerical state-cleanup loss. This does not establish global physics correctness. |

On day 202, top-layer available liquid starts at `1.1252505537445212e-10 m`.
Upper-0.10-m extraction from a 0.20-m layer records withdrawal
`5.626252768722606e-11 m`, leaving the same positive amount. The `< 1e-10 m`
cleanup then changes that remaining liquid to zero. Published soil evaporation
is `5.6262527622918945e-11 m`; its tiny difference from the layer-withdrawal
vector arises at the `demand - remaining` flux calculation, not a second material
loss. Demand and intermediate remaining were not separately logged, so their
individual binary64 subtraction is not claimed replayed. The storage/flux
mismatch is independently localized by the pre/post layer states and withdrawal.
Final reconciled scalar is `0.36104896603749503 m`; actual final layer aggregate
is `0.3610489659812325 m`. The existing `1e-9 m` projection allowance admits that
mismatch, while the independently sourced `1e-14 m` M-E4 identity rejects it.

The high-precision residual using independently summed layer tuples and individual
ET terms is `5.6262526805211086e-8 mm`; native binary64 guard replay is exactly
`5.6262533965067973e-8 mm`. Arithmetically restoring the discarded positive
remainder leaves approximately `6.28e-15 mm`, below TOL-WATBAL-007. This is a
**counterfactual calculation only**, not evidence of a corrected model run or
whole-season acceptance. The remaining rounding contributions are recorded
individually in the reconstruction JSON.

Proposed correction for owner adoption: preserve the nonnegative post-withdrawal
layer remainder instead of zeroing positive storage below `1e-10 m`. Keep the
same upper-0.10-m withdrawal, flux ownership, typed domain guards and
TOL-WATBAL-007. Do not relabel the discarded remainder as additional ET, replace
independent layer storage with a reconciled scalar, or compensate in publication.
A narrowly authorized correction should include the captured partial-depth
small-storage vector and threshold-boundary tests, then the original two failing
consumers and required full correctness; any new failure needs attribution.
No such implementation or rerun is performed here.

Authority decision required before that correction: pinned baseline
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70` contains the same positive-storage cleanup
in `evap.for:639,643,655` and `evappm.for:494,499,509`. The
[source excerpts and hashes](artifacts/day202/source-excerpts.json) retain this
static provenance. Removing the cleanup is therefore an explicit deviation from
legacy numerical cleanup, requiring a documented conservation-based adjudication
against SC-EVAP-001 HPHYS0249 points 2/4 and SC-WATBAL-001 TOL-WATBAL-007, not an
unrecorded parity change or new process equation. No legacy execution or claim
about a baseline run's numerical residual was made.

Checkpoint disposition: requested attribution and proposed correction delivered.
Production remains frozen at 60969e992; qualification remains HOLD. Active-route
capability and frost-active capture gaps remain unresolved. Performance is still
unmeasured against the unchanged 500 us CPU / 550 us wall per completed OFE-day
screen. R0 campaign remains 0/12; this checkpoint used one separately authorized
diagnostic reproduction. Approximately 10 additional active minutes (prior 56
retained cumulatively, approximately 66 total), within this checkpoint's 20-minute
bound; no unsuccessful correction cycles or second invocation. Preserve all
custody paths/GC roots until owner-adopted correction and evidence disposition.
The terminal local commit contains only this record and diagnostic artifacts;
no production behavior change is included and nothing is pushed.

## Owner-authorized positive-remainder correction — 2026-11-27

Owner directed “proceed with the proposed correction”, adopting the explicit
soil-evaporation baseline-cleanup deviation above. Start 01:09 UTC from clean
`d7df002394932a968acf956c3e0bcd107156422a` in the same worktree/branch. Prior
consumption remains approximately 66 active minutes cumulatively. Bound this
new authorized correction checkpoint to 30 additional active minutes / two
unsuccessful correction cycles; exclude logged pure waits. Stop on a new
semantic consumer failure, preserving and statically attributing it, without
expanding into other cleanup paths, physics or tolerance changes.

Implementation intent: canonical SC-EVAP-001 v28 INV-EVAP-029 first documents
retention of nonnegative post-withdrawal remainder and the narrow legacy
supersession, with unchanged withdrawal/flux semantics, typed domains and
TOL-WATBAL-007. Parent owns this authority amendment and package evidence;
`/root/repair_implementation` owns targeted tests then the sole production edit
in `withdraw_soil_evaporation`. Existing independent correctness and QA reviewers
verify their respective scopes. No root-uptake cleanup or unrelated repair.

Validation selected prospectively: contract-derived observed partial-depth and
threshold/depletion vectors RED then GREEN; original erod16 and dff_ws3 consumer
targets with fail-fast/serial execution; independent reconstruction of real
corrected JSONL if those consumers complete; formatting, warnings-denied affected
Clippy and A0/A1/A3 authority checks applicable to the canonical amendment;
critical-change full workspace correctness with the full profile, locked Cargo
inputs and fail-fast. Full correctness is required, not replaced by focused
checks. Existing lint/security holds remain visible; no unrelated remediation.
Use preserved pinned environment with zlib, durable short TMPDIR and a separate
correction target copied from retained reset-final. No qualifying timing claim.
The original R0 campaign remains 0/12 and active-route/frost gaps remain HOLD.

Pre-implementation RED (Ran): both selected `soil_evaporation_withdrawal_tests`
failed on zeroed positive remainder, not compile/arithmetic mismatch
([log](artifacts/remainder-correction/focused-red.log)); 0/2 passed, 490 unrelated
tests filtered. These are prospective expected-red tests, not a semantic retry
or unsuccessful correction cycle. The observed partial-depth vector asserts
independent expected half-depth retention/withdrawal; boundary tests preserve
remainders below/at/above the retired threshold and exact depletion.

Authority checks (Ran): [A0 log](artifacts/remainder-correction/a0.log) rejects
the changed SC-EVAP-001 because its pre-existing metadata is `in_review`/`draft`;
[binding-exposure lint](artifacts/remainder-correction/binding-exposure.log)
rejects its pre-existing missing Binding Exposure Index. Both properties were
verified in d7df00239, before this amendment. Do not promote the entire contract
or manufacture an index to bypass review. Under testing-strategy section 6.1,
continue authorized non-authoritative edit-loop verification; increment closure
remains BLOCKED under sections 5/6.2 until authority admission is resolved.
The initial `--help` invocation of the binding-exposure script was invalid (the
script accepts a positional contract path); the correctly invoked retained check
is the substantive result. No active SC-EVAP A3 suite binding exists in the
external-authority suite/required-obligation registry, and no constitutive
relationship changes here; A3 is not applicable to this numerical cleanup.
A1 is exercised by the contract-derived remainder/closure tests and original
consumer closure; required full correctness remains selected.

Focused GREEN (Ran): 2/2 remainder tests passed after the sole production cleanup
removal ([log](artifacts/remainder-correction/focused-green.log)). Independent
correctness review accepted the narrow production/authority semantics and requested
an explicit retained invalid-demand guard test; no exact direct-helper test existed.
The added test initially expected `DirectDomainViolation`, but the unchanged guard
correctly returns `NegativeDirectValue` / `NonFiniteDirectValue`. This test-predicate
error is retained in [focused-final.log](artifacts/remainder-correction/focused-final.log)
(2 PASS, 1 FAIL); the chained consumer command did not run. Fix only the assertion
to the existing typed variants. Conservatively count one unsuccessful test-correction
iteration, not a physical model failure; no production error handling changes.

Frozen correction verification (Ran): [focused final corrected](artifacts/remainder-correction/focused-final-corrected.log)
**3/3 PASS**, run `8ff7cd07-0864-4567-b52b-34410ffad13d`; [original consumers](artifacts/remainder-correction/original-consumers.log)
**3/3 PASS, zero skipped**, run `667f50ec-0d55-4c6a-a2f6-2017af0c516e`, full profile,
locked inputs, serial and fail-fast. Both previously failing consumer tests now
complete, alongside the additional test in those targets. Corrected erod16 emits
2192 complete days; its five inputs are byte-identical to the original failed
case. [Custody](artifacts/remainder-correction/corrected-custody.json) retains
input/output bytes and corrected ELF under
`/workdir/.cache/openwepp/r0-day202-correction-d7df00239`; the
[frozen source patch](artifacts/remainder-correction/corrected-source.patch) binds
the exact change to d7df00239. No diagnostic instrumentation is active.

Formatting PASS ([empty log](artifacts/remainder-correction/fmt.log)). Strict
[Clippy](artifacts/remainder-correction/clippy.log) FAIL on unchanged
`openwepp-hillslope-output/src/hillslope_wat.rs:66` `unnecessary_sort_by`, the
inherited metadata-sorting failure. Do not suppress or repair it in this scope;
this command cannot establish green lint for the correction. No dependency change
triggered a new cargo-deny run; nine previously recorded advisories remain holds.
[QA review](artifacts/remainder-correction/qa-review.txt) accepts the bounded diff
and focused evidence only. Independent corrected-output reconstruction and the
required full workspace regression are in progress. Full command:
`cargo nextest run --workspace --profile full --locked --fail-fast` using the
same correction target, zlib environment and `/workdir/.cache/ow-rem` scratch;
[log](artifacts/remainder-correction/full-correctness.log). Source/tests/contracts
remain frozen throughout this command; only evidence/package narrative may change.

Independent corrected consumer reconstruction (Ran by `/root/correctness`):
[script](artifacts/remainder-correction/independent-reconstruct.py),
[result](artifacts/remainder-correction/independent-reconstruction.json), and
[unaltered day-201/day-202 serialized records](artifacts/remainder-correction/day201-day202-raw.jsonl).
All **2192 days / 1 OFE PASS**: maximum per-element (also single-OFE hillslope)
residual `3.40406992572971708e-13 mm` at day 113, below TOL-WATBAL-007;
day-202 residual `-7.058918945e-15 mm`. Liquid/frozen interday carries are exactly
zero; maximum full frozen-layer/scalar discrepancy `1.3e-16 mm`.
The 100-digit calculation consumes serialized JSON decimal operands, not producer
identity/status/residual fields; it is distinct from the previous diagnostic
binary64 operation replay. The production guard independently also passed.
Provenance SHA256 `923309eec2a3813e41c7f50d104dfe8c190afb5db5f7117dac0544af01f632dd`
matches the manifest; five retained inputs and five manifest-listed outputs match
custody hashes. The manifest reports base d7df00239; source identity is that base
**plus corrected-source.patch**, not a clean-base-only claim.

Frost operands are nonzero on 290 rows and frozen storage on 256 rows. These are
observations from the complete corrected case, superseding any blanket statement
that only warm zero-frost data exists. They do not by themselves close the named
cold/freeze/thaw-complete/watpdg-positive producer acceptance gate or the unrelated
laned-active capability regression. No cost or empirical-validation claim follows.
The delayed previous diagnostic reviewer text is preserved as
[prior diagnostic supplement](artifacts/remainder-correction/prior-diagnostic-review-supplement.txt);
the frozen day202 artifacts were restored unchanged rather than rewritten.

### Correction checkpoint terminal result — scoped PASS, overall HOLD

[Same-reviewer correctness verification](artifacts/remainder-correction/correctness-review.txt)
accepts the exact production/authority change, corrected typed guard tests and
independent 2192-record reconstruction in its bounded scope. No numerical or
publication compensation was introduced. QA independently accepted the change
and retained test/error evidence. The only production change is removal of three
positive-remainder cleanup lines, replaced with an authority comment; all other
executable changes are the three focused tests. Canonical SC-EVAP v28 and its
registry date record the explicitly owner-adopted deviation. No new physics,
solver, physical fixture, dependency, output-schema or tolerance change.

Required full correctness (Ran): [log](artifacts/remainder-correction/full-correctness.log),
Nextest `b5e2e1e0-4987-4c21-8b39-8a23b480c0f0`, exit100, 687.190 seconds.
**890/2405 selected tests ran: 889 PASS, 1 FAIL, 33 pre-existing profile skips;
1515 selected tests NOT RUN due to fail-fast.** This is not full-workspace PASS.
The failed existing test is
`pl14s_tier_a_candidate_emission_and_replay_contract::simimpl18_contract_requires_cold_day_partition_zero_rm_and_runtime_snow_storage`.
Its day-1/OFE1 residual is `-0.5754190193819732 mm` vs `1e-11 mm`;
pre-storage `104.77411146217382 mm`, post-layer storage `105.34953048242201 mm`,
gross RM approximately `8.66217688e-10 mm`, all logged frost/frozen terms zero.

The explicit first-new-semantic-failure stop rule applies. No failure retry,
further production repair, tolerance change or fixture adjustment follows.
The fixture's cold climate and PMET runfile are constructed by the unchanged
existing test, not by agent edits. [New failure custody](artifacts/remainder-correction/new-failure-custody.json)
preserves its exact input copy and failing ELF alongside the successful corrected
erod16 case at `/workdir/.cache/openwepp/r0-day202-correction-d7df00239`.
No claim is made that this cold failure is caused by the clamp deletion or that
it occurred before that deletion: no pre-correction reproduction of this fixture
was performed. Preserve source at the correction plus tests/authority diff for
any subsequent diagnostic checkpoint.

Remaining requirement dispositions: A0 BLOCKED by draft/in-review canonical
contract, Binding Exposure lint FAIL (missing pre-existing index), strict Clippy
FAIL on inherited unchanged output sorting, full correctness FAIL as above.
Affected doctests NOT RUN after semantic stop. Authored diff whitespace checks
PASS; static terminal diff contains no placeholder/stub or external-authority
suite/fixture-binding changes, so anti-evasion commands are not triggered.
No cargo-deny rerun is triggered by this source-only change; inherited nine
advisories retain their prior release-hold disposition. The current correction
is implemented and its target failure resolved; **increment acceptance remains
HOLD**, not waived by scoped tests. R0 campaign remains 0/12, performance unknown,
active-route capability unresolved, and dedicated frost/thaw acceptance incomplete.

[Bounded same-reviewer cold-failure attribution](artifacts/remainder-correction/new-failure-static-review.txt)
identifies a concrete schema/accounting gap: SC-EVAP-001 INV-EVAP-025 authorizes
positive PMET condensation return; production adds it to the top layer and
reconciled storage, whereas M-E4 operands lack a corresponding return input.
The observed residual is consistent with this omitted term, but its runtime
value was not logged; exact attribution remains unproven. The proposed next
bounded diagnostic is to freeze this correction, capture day-1 PMET return and
pre/post-layer/reconciliation/publication operands from the retained cold fixture,
and independently reconcile them before a separate evidence-schema correction.
Do not infer a physics repair or alter the threshold. No such diagnostic or
correction is executed here.

Preservation/disposition: keep this scoped correction and evidence in a local
commit; no push. The source patch in corrected-custody.json plus base d7df00239
matches the executable/tests used for focused and full checks; the terminal commit
contains that same source and adds only evidence/disposition afterward. Retain
original diagnostic ELF/input/environment custody, corrected consumer ELF/case,
new cold-failure ELF/case, both generated targets and environment GC roots through
owner disposition; no cleanup was performed. At approximately 01:31 UTC,
checkpoint elapsed 22 minutes, conservatively excluding only seven logged pure
wait minutes after reviewers finished; **approximately 15 active minutes for
this correction, 81 cumulative including prior checkpoints**, within the
declared 30-minute continuation bound. One unsuccessful test-predicate
iteration; no semantic retry or scope expansion. Review/verifier roles are complete
and no job remains running. Scoped defect corrected; full increment/package
acceptance explicitly remains HOLD for the listed unmet gates.

Terminal staged whitespace check flags only the literal single-space blank
context lines inside the preserved `corrected-source.patch`. Keep those exact
patch bytes (whose SHA256 matches the tested source diff); authored source,
contract, package, scripts and other artifacts pass the check with that raw patch
excluded. This is not a claim of an all-files whitespace PASS.

## Owner-directed failure resolution and remaining R0 qualification

Owner now directs “resolve failure and remaining qualification”. Resume at clean
`d2988ebf8210e3d0a78e4c1e0771306862122881`, same branch/worktree, approximately
02:31 UTC 2026-11-27. Prior cumulative active consumption remains ~81 minutes.
This direction authorizes diagnosis and correction of the known cold-day evidence
failure and remaining R0 qualification blockers within existing scientific
boundaries, rather than another proposal-only stop. Preserve new failures and
attribute them before any in-scope correction. No new physics, tolerance relaxation,
fixture manipulation, solver redesign, native-ET invention or R1 is authorized.
Keep the original 60-active-minute/two-unsuccessful-cycle supervision checkpoint
for this owner-directed continuation; no change of agent/checkpoint renews it.

Plan: one diagnostic-only reproduction of the preserved cold-day fixture,
then one corrected verification if the captured source proves the omitted-return
accounting defect. Independently reconstruct the actual operands. Resolve active
publication/capture gaps through existing state/transfer authority only; audit
canonical admission and binding exposure without rubberstamp promotion. Perform
required focused/current full checks, then freeze source/release binary/input
protocol for the original 12-invocation R0 campaign if admitted. Resolve bounded
lint needed for current qualification; inherited dependency advisories remain
release-debt assessment unless remediation is concretely required by this scope.
No dependency upgrade is inferred. Qualification may end FAIL/HOLD if evidence
shows a boundary the authorized repairs cannot resolve; it must not be reported
PASS by waiving a gate.

`/root/repair_implementation` is sole diagnostic/code writer, parent owns package,
source custody and commands; `/root/admission` performs read-only authority-route
extraction. Existing independent correctness and QA reviewers retain their scopes.
Original cold ELF/input/environment remain preserved in prior custody records;
new diagnostic output is stderr only and separate from accepted output staging.

Cold diagnostic (Ran, one unchanged-fixture reproduction) preserved the same
failure and published no output files. [Custody](artifacts/cold-return/diagnostic-custody.json)
binds raw-only instrumentation, executable and existing inputs/environment.
The independent reviewer reconstructed with 100-digit Decimal arithmetic
([calculation](artifacts/cold-return/independent-reconstruction.json)). Missing
PMET return accounts for the large residual; adding it alone leaves
`+8.662178878559968e-10 mm`, above unchanged TOL-WATBAL-007. Static producer tracing
locates positive liquid loss at canopy rainfall scaling and deferred winter-local
projection thresholds. This is a state-transfer/accounting defect, not evidence
for altering physics or compensating another flux.

Prospective correction intent: capture the executed reconciliation's PMET return
as a mandatory v2 provenance operand, validate it, and include it explicitly once
in both element and hillslope input sums (leave the frost equation unchanged).
Preserve all positive canopy rainfall and deferred winter-local liquid in existing
producer/projection paths; keep exact-zero handling, negative/nonfinite guards,
source-informed runoff canonicalization and all tolerances. Existing
SC-EVAP-001 INV-EVAP-025 and SC-WATBAL-001 INV-WATBAL-102 / TOL-WATBAL-006/009
supply authority: positive source-backed water cannot be erased by a threshold.
No constitutive relation, new solver or invented timing is introduced. Add
contract-derived boundary/guard tests before these production edits, run focused
checks and one corrected original cold consumer, then independently reconstruct
v2 output. If successful, run required full correctness once on frozen source.
Any further semantic failure is preserved and classified before further action.

SC-EVAP v29 adds its previously absent Binding Exposure Index without deleting
binding text, waiving comparative conditions or promoting metadata. Strict lint
passes all nine rows; independent correctness confirms binding conservation.
A0 is still blocked pending the existing-authority audit, not waived by edit-loop
verification. Campaign remains 0/12; cost remains unmeasured.

Pre-implementation expected RED (Ran): both new positive-source tests fail on
zeroed values, with no compilation failure (`focused-red.log`, 0/2 pass, 493
filtered). Production then changes only the two positive cutoff predicates;
partition/Green-Ampt equations and tolerance normalization remain untouched.
Tests freeze together with the existing PMET-return correction for GREEN and
original cold-fixture verification.

Independent authority follow-up by `/root/admission` distinguishes stale migration
wording from an actual boundary gap: PMET demand/condensation producers exist, so
GAP-EVAP-008 is not evidence of absent physics. GAP-EVAP-005/006 explicitly define
authority but retain implementation qualification holds; GAP-007/011 constrain
residual attribution. GAP-003 remains substantive for draft PERC/SUBHYD coupled
ownership/aliases, although RESIDUE is now active. No contract metadata or impact
map is promoted to bypass that unresolved review. Current correction relies on
the defined positive-source and condensation obligations; full coupled authority
admission remains BLOCKED.

QA initially questioned the default zero PMET field, then withdrew that blocker
on actual call-path review: all `Default` constructions are test-only, while the
sole production constructor explicitly captures the executed required f64.
Missing fields cannot compile in that constructor; there is no JSON defaulting
adapter. Independent v2 reader self-check rejects v1 and missing-field records.
The omission regression names omission from the identity equation, not JSON
schema-field absence. No Option/fallback adapter was introduced.

Corrected focused checks (Ran): 9/9 PASS (`focused-green.log`); original cold
consumer 1/1 PASS (`corrected-cold.log`). [Corrected custody](artifacts/cold-return/corrected-custody.json)
retains exact test ELF and complete case in
`/workdir/.cache/openwepp/r0-cold-return-d2988ebf8`; all nine input files match
the failing diagnostic byte-for-byte. The frozen source patch is based on
`d2988ebf8210e3d0a78e4c1e0771306862122881`; no stderr instrumentation remains.
The old failing run still has no published outputs. Accepted outputs are only
from the successful corrected transaction.

Independent corrected v2 reconstruction (Ran by `/root/correctness`): all two
days / one OFE PASS, maximum element/hillslope residual `1.72e-14 mm`, below
unchanged `1e-11 mm` element tolerance. One day has positive PMET return
`0.5754190202482031 mm`. Maximum layer/reconciled observation `1e-14 mm`; carry
and frozen-layer lineage observations are zero. See
[raw operand reconstruction](artifacts/cold-return/corrected-independent.json).
This closes the original cold fixture's arithmetic defect, not empirical
cold-process validation or general frost/thaw qualification. Strict reader
self-check PASS rejects v1/missing-return records (`reader-selfcheck.log`).
Independent QA accepts the bounded source/evidence scope (`qa-review.txt`), with
full regression and remaining qualification holds explicit.

Current full command `cargo nextest run --workspace --profile full --locked
--fail-fast` is running on this frozen source, pinned environment and durable
`/workdir/.cache/ow-cold` scratch (`full-correctness.log`). It selects 2410 tests
with 33 existing profile skips. SC-EVAP Binding Exposure lint PASS9; current A0
again BLOCKED on in_review/draft metadata (`a0-final.log`). Neither is inferred
from prior runs. No A3 constitutive relation or external-authority binding changed.

The independent cold review also traces day-1's retained tiny input explicitly:
`8.662176878559968e-10 mm` gross liquid becomes
`8.66217687855997e-10 mm` outlet export, while PMET return owns the soil-storage
increase. This is custody/closure evidence, not an assertion that tiny-flux process
allocation has been empirically validated. The JSONL checksum matches its manifest
([review](artifacts/cold-return/corrected-independent-review.txt)).

Read-only active-route audit by `/root/repair_implementation` identifies why the
remaining capability regression cannot be removed by substituting row aliases.
`03_executor.rs` deliberately suppresses DC01 surface transfer under router
ownership; `laned_active_assert_no_dc01_surface_feed` rejects receiver soil runon.
The router's `UpstreamHandoff` enters the next mesh, not receiver soil storage,
and its independent identity includes mesh storage/outlet. Raw pre-soil/frost and
lateral-transfer snapshots are available, but the default M-E4/M-I schema has no
router-storage boundary. Mapping active mesh handoff to soil incoming surface
would fabricate a double feed. Retain the typed publication failure until an
active-specific ledger/identity with raw edge and mesh-storage operands is
specified and independently reconstructed. No active source was changed or test
run inferred. This remains an explicit capability regression/qualification hold,
not an accepted route or missing scientific process implementation disguised as
a provenance fix. Independent correctness is checking this boundary attribution.

Independent correctness confirms the active boundary: dynamic publication with
router ownership emits zero DC01 surface carry/weights/hourly payload while
retaining lateral (`03_executor.rs:1176-1205`); routed `UpstreamHandoff` reaches
the next mesh with width conversion (`ofe_routing/cascade.rs:235-245`). Active
closure explicitly owns soil release minus terminal outlet minus mesh storage
(`laned_active.rs:1199-1250`). Default v2 lacks that routed ledger. The reviewer
therefore accepts retaining typed `MissingDirectUpstream` as fail-closed, while
explicitly not accepting active publication capability. This is a distinct
remaining evidence/schema task, not authority to invent soil ingress.

At 02:51 UTC both reviewers and the implementer are complete/idle. Full-suite
source remains frozen. Subsequent logged pure waits for its result are excluded
from active work; approximately 21 active minutes consumed in this continuation
so far (conservative rounded accounting). No unsuccessful correction cycle:
expected pre-implementation RED was followed by successful GREEN and consumer.

Full regression terminal result (Ran): 1301 PASS, one FAIL, 1108 not run,
33 existing skips, 707.077 seconds. The failure is
`cqr_day_execution_failure_enriches_aggregate_storage_context`, which stops at
`MissingDirectUpstream { upstream: "runner frost pre-day authority" }` before
its diagnostic-context assertion. [Failure custody](artifacts/cold-return/full-failure-custody.json)
preserves the compiled synthetic input/test and exact failing ELF with the frozen
source patch. No authentic physical input failed or was edited in this result.
This is the first unsuccessful correction/full-verification cycle in this
continuation; the two-cycle limit remains binding.

Prospective final bounded correction: establish the synthetic helper's actual
unfrozen initial state, explicitly supply its required pre-day frozen operand,
and retain all original diagnostic assertions and production missing-input
guards. No physical fixture or model behavior change is permitted. Run the full
CQR executor test module and final source-quality/doctest checks, then one full
regression on the terminal source. Any further failed correction reaches the
supervision checkpoint; preserve its failure and return remaining qualification.
The long suite wait with all agents idle ran approximately 02:52–02:59 UTC;
exclude seven pure-wait minutes, conservatively counting other time active.

## Continuation disposition — cold defect resolved; qualification HOLD

The diagnostic test-only correction derives `water_balance_pre_frozen_m` from
its actual skeleton frost state and asserts exact zero before supplying it. Both
independent reviewers accept this fixture binding: the skeleton constructs
`DirectWinterColumnState::zero()`, the production missing-authority guard remains
unchanged, shared calendar-only input remains absent, and all original diagnostic
assertions remain. Focused executor checks PASS7/7 (`cqr-focused-green.log`).
The [terminal patch/custody](artifacts/cold-return/terminal-custody.json) preserves
this final test-only delta as well as the already accepted cold correction.

Final selected quality checks (Ran):
- Formatting FAIL: `cargo fmt --all -- --check` requests only import ordering and
  one line wrap in newly authored `direct_runtime_r7g_frost.rs` tests (`fmt.log`).
  This is our current-source formatting debt, not inherited or scientific failure.
- Strict affected Clippy FAIL101: unchanged `hillslope_wat.rs:66` metadata-sorting
  lint prevents completion (`clippy.log`). No suppression/unrelated lint fix.
- Affected doctest command exits0 but discovers **zero doctests** in both crates;
  it supplies no executed-example coverage (`doctests.log`).
- Binding Exposure lint PASS9; A0 BLOCKED on SC-EVAP in_review/draft. No A3
  constitutive suite/binding change and no external-authority fixture/cohort
  alteration; anti-evasion commands are not triggered. No dependency change;
  inherited nine advisories retain their recorded release hold.

Conservative supervision accounting counts the formatting failure after the
second bounded correction as the **second unsuccessful verification cycle**.
The prospective second full run is therefore **NOT RUN**, not deferred into PASS.
Stop further corrections/execution now under the adopted package limit. Current
full-workspace correctness remains FAIL from the preserved first run, even
though its one encountered synthetic-test defect is corrected and focused PASS.
At approximately 03:04 UTC, elapsed continuation time is ~33 minutes minus seven
logged pure-wait minutes: **~26 active minutes**, ~107 cumulative including prior
checkpoints. Neither the time left nor a different agent renews the spent cycle
allowance. No build/test or reviewer job remains active.

Remaining work, in order for a resumed allowance: apply the reported test-only
formatting, recheck it, then run terminal full correctness and investigate any
new first failure within bounds. Preserve strict Clippy's inherited disposition.
Authority qualification requires substantive review/disposition of the coupled
PERC/SUBHYD boundary and accurate existing A0 bindings; do not promote metadata
solely to make the gate green. Active-route support requires explicit routed
edge/mesh-storage provenance and independent identities, not default soil aliases.
Dedicated frost/thaw acceptance is still open. The original authentic p61/p102
12-invocation campaign remains **0/12**, CPU/wall/RSS **unmeasured** against the
recorded 500/550-us/OFE-day targets. Whole-model restart remains NOT QUALIFIED;
10/19-OFE scaling/native-ET acceptance remains outside this sampled R0 evidence.

Preserve all failed and corrected source/input/ELF custody, raw suite logs,
corrected output transactions and environment GC roots named above. Parent owns
retention through resumed qualification and owner disposition; no cleanup, pin
release, dependency upgrade or push occurred. Preserve the terminal change in a
scoped local commit. The production correction and targeted original cold defect
are resolved; **increment and whole-package qualification remain HOLD**, not
completed by targeted passing tests or this negative checkpoint.

Terminal whitespace inspection preserves exact raw patch/log bytes: Git flags
blank context lines in patches/rustfmt output and trailing blank lines in captured
stdout/doctest logs. Do not edit those evidence bytes. Authored source/docs/scripts
pass whitespace inspection with raw `.patch` and `.log` evidence excluded; this
does not override the separate real Rustfmt FAIL above.

## Owner extension — complete remaining qualification

Owner explicitly authorizes extending the limit to complete remaining work.
Resume from clean local `916936004ca1e2555c144b7d272d8423eefaf9c4`, same branch
and worktree. Preserve the consumed ledger (~107 cumulative active minutes,
including the preceding two failed verification cycles); the spent two-cycle stop
is superseded by this explicit continuation. Use subsequent 60-active-minute /
two-unsuccessful-cycle boundaries as internal reassessment points with documented
continue/reassign decisions, not repeated owner permission requests. The existing
no-new-physics, unchanged acceptance/tolerances, real-input custody and no-push
bounds remain. Do not infer dependency upgrades or invented physical inputs.

First clear the reported test formatting, then repeat full correctness. In
parallel, examine the actual existing coupled-contract boundaries for accurate
admission and the active-router ledger for a capture-only restoration. Preserve
new failures, attribute them before correcting, and obtain the same independent
correctness/QA reviews for materially changed evidence. Complete remaining
applicable qualification; any genuine authority/physics exclusion must remain
explicit rather than be bypassed by metadata, aliases or weaker tests.

Extended execution began approximately 05:31 UTC 2026-11-27. Formatting now PASS
(`artifacts/completion/fmt.log`); the diff is only the previously reported test
import order/line wrap. Full correctness is running on `916936004` plus that
formatting diff (`completion/full-correctness-1.log`), with source/tests/contracts
frozen. No other model invocation has been launched.

Authority reconciliation is substantive: the adviser confirms the existing
ET/PERC/SUBHYD storage-depth handoff and ET→redistribution→WB19→SWU order; broader
companion lifecycle holds are not automatically transitive A0 blockers. QA
corrected its earlier contrary interpretation after inspecting actual A0 matching.
Actual changed semantics still require accurate EVAP/WATBAL and applicable
RUNOFFPART/SNOWFREEZE mappings. Independent correctness found a real SC-EVAP
normative omission: residue mass `Cr` is declared with Eq.5.2.13 but its ET-side
consumption/guard is not specified. This is being traced to the cited Chapter 5
and pinned baseline before any amendment; no mass-to-intercepted-water alias,
physics addition, or metadata-only approval is authorized. Both current independent
reviews and all existing implementation/parity gaps remain binding.

Extended full run 1: FAIL after 1304 passing tests, one failing synthetic
`cqr_day_row_reconstructs_distinct_operands_and_rejects_storage_alias_mismatch`,
1105 unrun and 33 existing skips (707.199 s). It omits required pre-day frozen
state and still calls the old row constructor, now fail-closed for active-only
missing provenance. Prospectively inspect the full affected orchestrator crate
once with `--no-fail-fast` to inventory this test-migration class before a single
bounded test-only correction batch. Preserve all original semantic assertions;
no production default, physics change, real-fixture mutation or guard relaxation.
This focused diagnostic does not replace the required terminal full run.

Affected-crate diagnostic completed: 481/495 PASS, 14 FAIL. Twelve are synthetic
fixture/API migrations; two are the previously recorded real active-publication
capability regression. The test-only batch supplies declared pre-frozen state,
uses the explicit raw-provenance constructor and consistent synthetic final
frozen layers, retaining every original assertion. QA caught a wrong initial
text-replacement target and a post-state-as-pre-state mistake before execution;
both were corrected. Focused batch result: **492/492 PASS, three active-named tests
filtered** (`completion/orchestrator-migration-check.log`); this is not a green
495-test crate claim. No production Rust changed in this continuation.

A substantive scientific stop condition is now established independently by
`/root/authority_resolution` and `/root/correctness`: pinned baseline
`watbal_hourly.for:531-537` constructs residue mass `cv = rmagt + sum(rmogt)` in
kg/m², consumed by `evap.for:160-162` and `evappm.for:438-448`. Current ET uses
canopy-cover fraction instead, including PMET and manual branches, without an
adopted deviation. Chapter-5 Eq.5.2.13 separately defines
`Es = Esb exp(-0.000064 Cr)` with residue-on-soil `Cr` in kg/ha; its law/pool basis
is not identical to the pinned expression. Choosing a law or supplying a new
mass-based ET input would change process physics beyond the original prohibition,
not finish a capture-only repair. Source conservation PASS does not repair this
scientific lineage defect.

SC-EVAP v30 records this truth: false cv/cancov aliases and binding attributions
are corrected, exact storage-depth units are retained, existing INV-EVAP-004 and
its required runtime guard remain, and new non-promotable GAP-EVAP-012 holds
regime/precedence and typed mass-custody conformance open. No law is selected and
no production ET implementation or metadata promotion occurs. The initial
review claim that no residue invariant existed was retracted: INV004/guard map
already existed. Correctness verifies the final authority-recording fixes; QA
confirms draft/in_review and all old gap/binding conditions remain. Binding
Exposure lint PASS9 does not supply scientific admission.

Active-ledger attribution is now precise: separate soil M-E4 and SC-OFEROUTE
router capture have existing authority, but a combined active M-I claim first
needs canonical clarification of clamp mass, mesh end-window storage/reset,
normalization and soil/router internal cancellation. The default soil schema
cannot silently substitute that control volume. Keep the two active failures
visible; do not change expected results or fabricate default operands.

Internal reassessment: the owner extended execution limits, not the no-new-physics
boundary. Finish the authorized regression/evidence inventory and source custody;
do not launch the authentic campaign or attempt ET/routing authority promotion
past this established scientific boundary. Prospectively run one terminal full
workspace regression with `--no-fail-fast`, including the known active failures,
to collect all current requirements rather than leave the remaining tests unrun.
No accepted predicate, test or profile skip is relaxed. Further disposition will
identify actual failures and the concrete scientific follow-on, not a budget-only
HOLD or a false qualification PASS.

Exact focused command was `cargo nextest run -p openwepp-hillslope-orchestrator
--profile full --locked --no-fail-fast -E 'not test(cqr_laned_active_)'`.
The three filtered tests are the topology-negative
`cqr_laned_active_publication_rejects_non_linear_topology_before_input_build`,
`cqr_laned_active_zero_source_publication_commits_summary_and_trace`, and
`cqr_laned_active_positive_source_publication_routes_before_consumption`.
The terminal full command includes all three and all original full-profile tests;
it retains the 33 pre-existing profile skips. Source identity is `916936004`
plus `completion/terminal-source.patch`; no production Rust differs from that
commit. Formatting was checked immediately before terminal launch.

Prospective remaining read-only evidence work: independently reconstruct the
entire already-emitted 2192-day erod16 v2 trajectory from extended full run 1,
including every freeze/thaw and condensation-return row, with unchanged element
and hillslope tolerances. Classify whether this closes the raw frost/closure
observability gap; do not infer empirical snow/frost validity or new physics
qualification. No new model invocation or favourable-row subset is authorized by
this read-only reconstruction.

Independent extended erod16 v2 reconstruction (Ran by `/root/correctness`):
all 2192 ordered rows PASS, maximum M-E4/single-OFE M-I residual
`3.40406992572971708e-13 mm`; frozen carry is exact zero and frozen layer/scalar
maximum difference is `1.3e-16 mm`. The complete trajectory includes 105 positive
and 185 negative frost net exchanges, 127 freezing and 129 thawing frozen-store
changes, 91 freeze onsets, 36 partial freezes, 38 partial thaws and 91 full thaws.
There are 256 rows touching positive frozen storage, 79 bottom-drainage rows and
one upper-overflow row. Every row has valid mandatory v2 storage-return evidence;
none has positive return, so the separate original cold fixture retains that
coverage. JSONL checksum matches its manifest. See
`completion/erod16-v2-independent.json` and reviewer attribution in
`completion/erod16-v2-independent-review.txt`.

Disposition: raw daily one-OFE frost conservation observability is CLOSED for
this executed v2 cohort, with no favourable-row selection. Frost constitutive/
empirical authority, active and multi-OFE regimes, and authentic campaign remain
unqualified. P61's existing mutated-storm test manifest and JSONL independently
agree on 4018 ordered rows/span/checksum; this supplies actual parser/span
coverage only, not an authentic campaign invocation or throughput sample.

Terminal full inventory completed (Ran): **2406 PASS, four FAIL, 33 pre-existing
profile skips**, 748.129 seconds; all 2410 selected tests executed. Three failures
are the known real active-publication provenance regression: the zero-source and
positive-source orchestrator cases, plus the native forest runner consumer. The
fourth, `production_runner_publishes_positive_depression_storage_for_independent_reconstruction`,
uses an arbitrary serialization helper with `water_balance: Default::default()`;
it fails the new conservation requirement before its independent WB14 storage
assertions. Preserve the original ELF, compiled fixture, exact source patch and
remaining case directory in `completion/terminal-failure-custody.json`.

Prospective correction is confined to the synthetic WAT5 publication fixture,
with an explicitly declared coherent budget and all original WB14 depression
assertions and fail-closed transaction guards retained. No production arithmetic,
physical case, tolerance, or default authority changes. Then run the affected
runner tests, final formatting/strict lint, and full workspace inventory on the
final source. This is continued authorized test migration, not a new attempt to
run the authentic campaign through the scientific hold. Same reviewers verify
the fix. Previous terminal evidence remains FAIL, not rewritten.

Same-reviewer static verification (`/root/correctness`, `/root/qa`) accepts the
WAT5 fixture budget and confirms `observe_subhourly_generation` uses the real
WB14 day, with the synthetic row supplying identity only. Initial focused build
failed E0422 because the test named a ledger type not re-exported at crate root.
Keep `runner-migration-check.log` and `wat5-fixture-compile-failure.patch`; correct
only the test field assignment syntax, not the production API. This unsuccessful
verification is an internal reassessment point under the owner extension. The
concrete in-scope remedy is established; proceed to focused and final full tests.

Runner migration validation (Ran): `cargo nextest run -p openwepp-runner
--profile full --locked --no-fail-fast -E
'not test(native_forest_yaml_executes_through_the_direct_production_consumer)'`
PASS **236/236**, 30.385 seconds, 24 skipped (23 pre-existing profile skips plus
the explicitly filtered known active consumer). This is not a green unfiltered
runner/workspace claim. See `completion/runner-migration-green.log`. The compile
correction uses direct assignments to the already-public operand fields only.

Final quality attempt: formatting PASS; affected doctest command exits0 but
discovers zero examples; strict Clippy FAIL101. Unlike the earlier command, this
run also exposes the prior provenance-repair `DirectPublicationPreDayWaterBalance`
unit-suffix naming lint and this continuation's enlarged CQR test length lint,
besides inherited `hillslope_wat.rs:66` sorting. Do not label the entire current
lint failure inherited from reset. Preserve `final-clippy.log`. Refactor newly
enlarged test setup into named helpers without suppression or assertion changes;
retain scientific `_m` field units and report the earlier repair's naming debt
truthfully. No numerical or production behavior change is authorized by this
quality correction. Full source freeze follows these bounded test refactors.

Terminal test refactors accepted by both same independent reviewers: pre-day
capture, layer-derived frozen scalar, alias-mismatch rejection and accepted-row
assertions are unchanged; WAT5 helper uses every explicit raw operand and still
leaves real WB14 storage reconstruction separate. Final focused selection of the
two modified tests PASS2/2 (`final-refactor-focused.log`), formatting PASS
(`final-refactor-fmt.log`); strict Clippy FAIL on prior-repair unit-suffix naming
and inherited reset sorting, with the new test-length diagnostic resolved
(`final-refactor-clippy.log`). No diagnostic suppression occurred.

Final full run source: `916936004ca1e2555c144b7d272d8423eefaf9c4` plus
`completion/final-source.patch`. Command: `cargo nextest run --workspace
--profile full --locked --no-fail-fast`, pinned `tools/dev/develop` /
`tools/dev/heavy` environment and retained day202 target as above. Log:
`completion/full-correctness-final.log`. Source/tests/authority are frozen for
this run. It includes the original three active-route failures, all synthetic
migrations and every original full-profile selection.

Internal reassessment at approximately06:23 UTC: ~52 elapsed minutes since
extension, including at least8 earlier logged pure-wait minutes and ~2 additional
pure waits. Current cumulative active estimate is ~149 minutes including prior
107. The owner-extended numerical allowance is not the stop condition. Remaining
work is final evidence collection, same-reviewer reconciliation, local commit and
scientific-HOLD disposition. All reviewers/implementer are now idle. Subsequent
pure full-suite waits will be excluded from active time.

## Extended continuation disposition — final evidence and scientific HOLD

Ran: terminal full workspace `cargo nextest run --workspace --profile full
--locked --no-fail-fast` exits100: **2410 executed, 2407 PASS, three FAIL,
33 pre-existing skips**, 748.545 seconds. See
[full log](artifacts/completion/full-correctness-final.log) and
[source/binary/environment custody](artifacts/completion/final-custody.json).
The exact remaining failures are:

- `cqr_laned_active_positive_source_publication_routes_before_consumption`;
- `cqr_laned_active_zero_source_publication_commits_summary_and_trace`;
- `native_forest_yaml_executes_through_the_direct_production_consumer`.

All three fail at the preserved typed missing M-E4/M-I raw pre-day/actual-transfer
provenance boundary. They are real active-route capability regressions, not
synthetic migrations, expected negative tests or approved skips. Thirteen
synthetic fixture migrations now pass, including the last WAT5 positive-depression
storage independent reconstruction; the full run includes all previously filtered
active tests. No retry count or selected-test total is represented as PASS.

Final authored diff from916936004 is test-only Rust in four files, plus truthful
SC-EVAP v30 authority-defect recording and this package's evidence. Production
Rust, physical fixtures, Cargo inputs, tolerances and runtime guards are unchanged
in this extension. Test helper extractions retain every original semantic and
negative assertion. Final source patch SHA and preserved runner/orchestrator ELF
hashes are in `final-custody.json`; comparison after the full run confirms no
source drift. All prior failed source/input/binary and environment custody remains.

Quality: formatting PASS (`completion/final-refactor-fmt.log`). Strict affected
Clippy FAIL (`completion/final-refactor-clippy.log`) on reset-inherited sorting
and the earlier provenance repair's metre-suffix naming diagnostic; the new CQR
test-length diagnostic is fixed. This is neither a lint waiver nor an all-inherited
claim. Affected doctests find zero examples, not executed-example coverage.
Binding Exposure lint PASS9; A0 remains BLOCKED/FAIL on draft scientific authority.
A1 conservation/remainder/storage-return checks are exercised by this full suite
and independent raw-operand reconstructions. No constitutive formula or A3 suite
binding changes in this extension: A3 is NOT APPLICABLE to the test/documentation
diff, not an empirical validation PASS. No external-authority suite/cohort/binding
change triggers anti-evasion commands. No dependency/resolution change triggers
a new cargo-deny invocation; the recorded nine advisories remain unresolved.
Authored whitespace inspection excludes immutable raw patch/log bytes. Static diff
inspection finds no new placeholder/stub or production branch.

Scientific qualification cannot finish within the retained no-new-physics scope:

1. ET currently substitutes canopy fraction for the baseline residue-mass operand.
   Chapter5 and pinned legacy additionally differ in residue pool, coefficient and
   offset. Canonical regime/precedence adjudication and typed mass-input custody,
   followed by an authorized implementation and independent conformance tests,
   are required. SC-EVAP GAP012 records the defect; draft status and all other
   implementation gaps remain. No formula was silently selected or promoted.
2. Active publication needs explicit soil and routed-edge/mesh ledger operands.
   Combined M-I authority must settle clamp ownership/sign, end-window mesh
   storage/reset, area normalization and internal release/injection cancellation
   before claiming closure. Do not double-feed receiver soil, derive storage from
   the residual, weaken TOL007/008 or convert the failing tests into expected errors.

The package's original stop rule says to stop on a "missing required physical
input/authority" or "out-of-scope implementation need". The owner's extension
removed the numerical checkpoint stop; it did not waive these scientific bounds.
This is the reason qualification remains HOLD after completing the authorized
regression and diagnostic work. Next scope belongs to owner-adopted authority/
implementation repair addressing the two named boundaries, then full admission,
regression and the original unchanged authentic campaign. No new package or
physics work is started here. Recorded performance targets remain binding:
500us CPU/550us wall per completed OFE-day screening reference; representative
10+-OFE and regime/scaling obligations remain as stated above. Authentic campaign
0/12 and cost UNKNOWN cannot establish budget compliance.

No job remains running after final collection. Approximately11 further pure-wait
minutes during the final full run are excluded; conservative rounded cumulative
active estimate at disposition is ~155 minutes including the earlier107. This is
an execution ledger, not the reason for HOLD. Parent retains the package's source,
failed/corrected binaries, copied cases, test outputs and GC pins through owner
disposition/follow-on qualification; no cache cleanup or pin release is justified
while those recovery obligations remain. Changes and evidence are committed
locally only; no push or external publication is authorized or performed.

Same-reviewer terminal QA (`/root/qa`, independent of author/adviser) accepts
source/custody/evidence fidelity and confirms all2410 selected tests ran with
exactly three known active failures. QA correctly distinguishes the stale
pre-refactor `final-clippy.log` from authoritative `final-refactor-clippy.log`:
the former contains the now-fixed length lint; the latter still FAILS mandatory
quality on the two remaining diagnostics. No qualification acceptance is inferred.

Same-reviewer terminal correctness (`/root/correctness`, independent of author/
adviser) verifies the five frozen source/authority paths exactly match the final
patch SHA73209a4f95df7e13362f13518490c90889c8dc478b2539d8331f93dca2029f11
and verifies both preserved ELF hashes. It accepts correctness-preserving bounded
migrations and truthful source/custody/result reporting, with no new finding.
It independently confirms all three remaining failures are the explicit active
provenance boundary, focused2/2 and formatting PASS, and both remaining lint
diagnostics. Its verdict is QUALIFICATION HOLD, not workspace-green, ET/active
conformance, campaign or cost acceptance. Original attributable response is in
`completion/authority-correctness-review.txt`; QA terminal verdict is recorded
above. No required reviewer is an author or direction-setting adviser.


## Owner-adopted bounded continuation — 2026-11-29

Execution resumes at clean `b03c6b3fa51bf1c16fcb71382d93a61a833ed4ad`, existing
`ecohydrology-reset` branch in `/workdir/openWEPP-ecohydrology-reset`; separate
`/workdir/openWEPP` is excluded. Owner instruction
`/tmp/openwepp-r0-bounded-continuation-20261129.md` expands the former production
restriction solely to active-routing conservation provenance, ET residue-mass
input/attenuation lineage, and the two named lint defects. Earlier restrictions
remain historical where superseded here. No solver redesign, surrogate physics,
physical fixture/tolerance/dependency changes, branch creation or push is allowed.

Targets remain 500 us CPU / 550 us wall per completed OFE-day and all regime,
RSS, century and scaling obligations above. Costs UNKNOWN, campaign 0/12;
2410 selected tests last executed: 2407 PASS, three active-consumer FAIL,
33 existing skips. ET conformance is unresolved despite 2192-day conservation
reconstruction PASS. Prior failure outputs, completion custody and Nix pins remain
retained without overwrite or cleanup. `final-refactor-clippy.log` owns prior
terminal lint evidence. Science intent is implementation, not calibration or
empirical validation; observations remain DIAGNOSTIC_ONLY.

Checkpoint A establishes canonical authority before implementation. Selected
authority: SC-WATBAL combined soil/router control volume and SC-OFEROUTE actual
transfer/mesh ledgers; SC-EVAP GAP-EVAP-012, Chapter-5 Eq.5.2.13 and pinned baseline
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70` residue producers/consumers. Baseline
migration direction does not silently erase Chapter-5 differences. Resolve exact
regime, mass pools, kg/m2 versus kg/ha, producer timing, consuming operations,
internal release/injection cancellation, terminal export/lateral bypass, clamp
sign/ownership, router end-window storage and day reset/carry, total-area depth.
Record exact selected law and operand lineage before tests/production edits.
Independent correctness and QA review must accept implementable authority;
unavailable required physical inputs or an unsupported new scientific choice
stops dependent work with concrete alternatives and recommendation.

Frozen acceptance for B: actual pre/post soil states, edge transfers and mesh
storage; no residual-derived operands, receiver-soil double feeding, weakened
TOL-WATBAL-007/008 or error-expecting substitutes for three positive consumers.
ET consumes authoritative residue mass in both affected branches, never canopy
fraction/intercepted water or both competing attenuation laws. Tests distinguish
pools/units/timing and rejected aliases, exercise multi-day routing/reset and
nonzero transfer/storage, and include independent numerical reconstruction.
Preserve process ordering, transactional fail-closed publication and state
ownership. Fix metadata sorting in hillslope_wat.rs and prior provenance
field-naming lint while preserving units and API/serialization meaning.

Initial write surfaces: this package record/evidence, affected SC-WATBAL/EVAP
contracts and necessary accurate authority bindings, routing/publication and ET
input/consumer source plus focused tests, and the two named lint sites. Discover
nearest guidance before each new surface. Changes are critical conservation/
lineage/authority changes under testing-and-gate-strategy.md, requiring immediate
full correctness at integrated increment and exact-source campaign checks.
Check sequence: authority/schema/binding and applicable A0 admission; contract-
derived tests with pre-implementation evidence; focused component/negative and
three real consumers; independent conservation/ET calculations; affected strict
Clippy/format/doctests; full workspace nextest `--profile full --locked
--no-fail-fast`; terminal workspace quality, doctests, stub/schema and cargo-deny
plus actual affected A1/A3 requirements. If suite posture/cohort/bindings change,
run both specified anti-evasion checks. No metadata-only admission or waiver of
unrelated lifecycle gaps. Exact commands/mappings will be recorded when resolved.

Checkpoint C retains the original p61/p102 case-admission, complete stored spans,
12 invocations, warm-up plus five measured repetitions each, 300-second timeout,
single fixed CPU, fresh outputs and infrastructure-only retry protocol above.
Freeze exact source/release binary/inputs/environment/protocol after admission;
never treat mutated contract fixtures as campaign cases. Model/whole-process costs
remain distinct from suite time. First authentic failure is retained/classified;
a measured miss requiring redesign ends with a bounded cost-reduction proposal.
No incomplete campaign or mandatory failure can yield qualification PASS.

Orchestration uses one implementation writer `/root/implementation` (configured
implementer role), then distinct correctness and QA roles with reviewer-owned fix
verification; no nested spawning. Parent owns this record and integration.
Numerical limits are owner-extended: two failed cycles/60 active minutes are
internal reassessments, not permission stops. Carry prior ~155 active minutes;
this continuation began about 17:23 UTC. Stop only at the explicit scientific,
input, scope or performance-redesign boundary; preserve recoverable work and next
action. Current next action: implementer's bounded primary-source authority and
physical-input investigation, followed by independent review before production.


### Checkpoint A finding — missing producer-owned residue mass

Static, source `b03c6b3fa51bf1c16fcb71382d93a61a833ed4ad`: implementer
`/root/implementation` and independent QA `/root/qa` identify a concrete
missing-input boundary, rather than another routine compile/test correction.
Pinned `watbal_hourly.for:531-537` forms `cv = rmagt + sum(rmogt)` once on the
first hour of the day. Manual `evap.for:160-162` and PMET
`evappm.for:438-448` consume the kg/m2 operand with
`exp(-0.5*(cv+0.1))`. Chapter-5 Eq.5.2.13 instead consumes residue-on-soil
`Cr` in kg/ha using `exp(-0.000064*Cr)`. Changing units alone cannot reconcile
the pools, coefficient and offset. Their difference does not itself establish
two valid selectable physical regimes. No new regime/law is adopted here.

Production evidence (all paths under `crates/`):

- `openwepp-runner/src/hillslope/direct_publication/day_input_and_helpers/00_builders_and_authority.rs:332`
  carries surface/root/interrill/rill/pending litter/depth state, with no standing
  mass state. Its initial seed is `sumsrm_seed`.
- The adjacent `00d_authority_runtime_impl.rs:189-197` constructs
  `DirectResiduePartitionInputs` with literal zero standing mass, flat offset and
  buried mass. Existing partition field names therefore do not establish a
  producer-owned standing-mass input. The named surface state exists before ET
  assembly, but has no proven baseline `rmogt` lineage: its `sumsrm_seed` source
  is defined as submerged residue in
  `docs/specifications/wepp-input-files/specs/plant-file.spec.md:433-434`.
  Evolved interrill/rill ground pools are possible flat-blend sources, still
  requiring exact `rmogt` custody/adjudication. Neither supplies the missing
  standing contribution. Do not treat the named surface field as an
  authoritative fallen-residue route.
- `openwepp-hillslope-orchestrator/src/direct_runtime/evapotranspiration.rs`
  uses canopy fraction in both the PMET helper (~949) and manual branch (~1366).
  Neither canopy fraction nor intercepted-water depth is residue mass.
- Pinned `decomp.for:580-581` independently evolves/floors standing `rmagt`;
  `:645` onward transfers standing losses into ground pools. `resup.for:258/359`
  can add harvest residue to standing mass. An initial zero is not an
  authoritative all-days zero and cannot replace these state transitions.

This demonstrates a dependency beyond the authorized ET input/attenuation
correction: a source-proven standing/fallen residue producer and its persistent
state, management transfers and daily handoff. No independent observer data are
being demanded; the missing object is a production physical state/producer.
No proxy, inferred mass from cover, or constant floor injection is an admissible
wiring fix. SC-EVAP GAP012 and SC-RESIDUE INV011 remain unresolved; metadata
promotion cannot create the missing producer. Authority amendments and B/C
implementation are withheld under the owner's explicit missing-input/scope stop.

Routing investigation remains static and unimplemented: `laned_active.rs`
already captures soil release, router injection, outlet, mesh storage change and
clamp volumes independently, whereas current M-I publication lacks these router
operands. The proposed combined identity must cancel the internal release/
injection, book clamp positively, include router storage, preserve lateral bypass
ownership and normalize by total area. Day-boundary mesh reset/carry still needs
canonical adjudication and multi-day tests; this proposal is not admitted
combined-control-volume authority. The two named lint fixes also remain NOT RUN,
not waived, because the continuation reached its explicit Checkpoint A boundary.

Concrete next action recommended for owner adoption: extend this existing package
with a bounded pinned-baseline residue-producer/custody migration before resuming
ET correction. First inventory the initial standing and fallen pool sources for
both p61/p102 and native consumers; then specify exactly the required persistent
pools, decay/flattening/management/harvest transfers and first-hour ET handoff.
Reconcile EVAP and RESIDUE Chapter/baseline authority with independent review
before production. Freeze independent nonzero standing and surface test vectors,
unit conversion, day-to-day carry, operation-day timing and both ET branches.
If this inventory requires broader producer physics, return that bounded scope
rather than silently absorbing it. Existing routing/lint repairs and original
campaign follow after the missing-input boundary is cleared.

Alternative: explicitly adopt a Chapter-5-only ET regime with its own pool and
scope decision. This would depart from the recorded baseline migration target;
it is not recommended as a shortcut for the missing standing producer. Neither
alternative is selected by this execution, and no successor package is created.


### 2026-11-29 disposition and retained evidence

Assessment INCOMPLETE; sampled baseline qualification HOLD. Checkpoint A stopped
at the explicit missing-physical-input/out-of-envelope producer boundary. No
production, scientific contract, physical fixture, dependency or tolerance edit
was made. Source remains `b03c6b3fa51bf1c16fcb71382d93a61a833ed4ad`; the only
continuation changes are this record and the attributable raw review transcript
[continuation reviews](artifacts/completion/continuation-20261129-review.txt).
No model, test suite, authority gate, release build or timed campaign was run in
this continuation. Ran: documentation `git diff --check`, PASS. Historical final
suite remains 2410 executed / 2407 PASS / three FAIL / 33 existing skips, bound
to `completion/final-custody.json` and the earlier tested source patch. Strict
lint still has the two named failures; A0 admission and ET conformance remain
unmet. Campaign stays 0/12; model CPU/wall/RSS UNKNOWN against unchanged targets.
No full-suite time is represented as model time.

Independent QA `/root/qa` accepted the boundary and verified its requested
ACTIVE-to-STOPPED status correction. Independent correctness `/root/correctness`
confirmed absent standing producer and required qualification of the named
surface state's unproven `rmogt` lineage; that correction is recorded above.
Their acceptance concerns the static HOLD/evidence disposition only, never
production conformance or qualification. Final same-reviewer verification is
retained with the original responses in the linked transcript.

No job remains running. This continuation used approximately 11 active minutes
(including review; concurrent wall time counted once), bringing the conservative
cumulative estimate from ~155 to ~166 minutes; no unsuccessful correction/test
cycle or campaign retry was consumed. The owner-extended numerical allowance
is not the stop reason. Parent retains all pre-existing failed/corrected source,
inputs, binaries, logs and Nix pins in their recorded durable locations through
follow-on qualification/owner disposition; no cleanup, pin release or push.
The next action is the bounded residue producer/custody scope decision above.
