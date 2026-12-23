# Clear inherited dependency findings before native adoption

## Principal decision, 2026-12-21 Pacific

**COMPLETE, 2026-12-23, under the owner-approved chrono waiver.**
Nine findings are resolved and RUSTSEC-2026-0543 is explicitly owner-waived, not
technically fixed. Source **b0e7cb817** is published on origin/main and reproduced
from an independent remote clone. All qualification, workflow and comparison
checks pass, and both independent reviewers accept completion. Legacy Direct
remains the default; broader release qualification and activation remain separate.
The original no-waiver plan and blocked records below retain their historical
meaning; the explicit owner amendment governs the single current exception.

Deliver a locked workspace that passes
the existing dependency checks and preserves the qualified hillslope and
watershed workflows. Close every inherited finding with evidence from the
resolved graph, the current advisory database and the real consumers.
Keep Legacy Direct as default. Release and activation require their own
qualification. Runtime remains non-blocking for functional recovery.

**Review at e67a23aa7.** The [watershed delivery](../20261221-native-watershed-handoff-001/package.md#production-merge-and-fresh-checkout)
qualified 8984c3567 and reproduced the liquid event through a fresh build.
The [corrected comparison](../20261221-native-watershed-handoff-001/artifacts/reproduction-05/common-05/comparison.json)
passes. The qualified full profile passed 3,223 with 42 documented skips.
No executable paths changed in the closing evidence commits. The recorded
event increased outlet volume by 0.235685981 m³. Retain this case and the
20 protected daily files as regression controls.

### Baseline to verify

Planning checked both log hashes in the [ten-finding inventory](../20261221-native-watershed-handoff-001/artifacts/qualification-04/hold-comparison.json)
and matched the eight named package versions to Cargo.lock. These are
historical diagnostics. Refresh the database and resolve all new findings
under the same policy. Record database revision, tool versions and scope.

| Dependency path in the recorded lock | Findings | First decision |
| --- | ---: | --- |
| Arrow and Parquet → chrono 0.4.44 | 1 | Check maintained compatible graph and date behavior |
| Parquet → thrift 0.17.0 | 1 | Identify a supported reader/writer dependency set |
| Parquet → zstd 0.13.3, zstd-safe 7.2.4, zstd-sys 2.0.16+zstd.1.5.7 | 4 | Inspect root and member feature unification and actual codec requirements |
| serde_yaml → unsafe-libyaml 0.2.11 | 1 | Qualify maintained YAML handling across all consumers |
| openwepp-assurance → pulldown-cmark 0.13.4 | 2 | Check compatible resolution against assurance fixtures |
| futures-util → pin-project-lite 0.2.17 | 1 | Resolve the yanked version and confirm deterministic builds |

## Effort and execution

The prior acceptance checkpoint recorded 94.2341 cumulative active hours
plus unobserved publication time. The owner's final report places the
watershed package at approximately 12 h 42 min including rebudget.
Do not double-count that package. Proposed ceiling when commissioned is
eight additional active hours including review and validation. No rollover.
Apply [bounded execution](../../standards/bounded-agent-execution.md).

| Active hours | Target |
| --- | --- |
| 0–1 | Reproduce checks, trace feature owners, test feasibility of the coupled Arrow/Parquet and YAML changes |
| 1–4 | Resolve the graph and adapt consumers with focused compatibility tests |
| 4–6 | Exercise real workflows and independent review, correct integration failures |
| 6–8 | Reserve for full regression, verification, merge and clean reproduction |

Log UTC, waits, delegated work, active totals, results and remaining hours
here. Count overlaps once. Reassess after 60 active minutes or two failed
cycles. At four hours without a demonstrably improved graph, record the
specific dependency constraint and change approach. At eight stop edits,
preserve recoverable work and report remaining blockers. No automatic renewal.

Start from clean current origin/main. Read [package guidance](../AGENTS.md),
[orchestration](../role-orchestration.md), [testing strategy](../../standards/testing-and-gate-strategy.md)
and nearest instructions via tools/agents/find-agents before edits.
Record base, manifests, feature graph, compatibility predicates and intended
checks. Preserve unrelated work. Capture the baseline failure separately
from the final check. A database fetch failure is inconclusive.

```bash
git merge-base --is-ancestor e67a23aa7 HEAD
git status --short --branch
tools/dev/develop tools/dev/heavy cargo deny check
```

```bash
tools/dev/develop bash -eu -c '
  for dep in chrono thrift zstd zstd-safe zstd-sys unsafe-libyaml pulldown-cmark pin-project-lite; do
    cargo tree --locked --workspace --target all -e features -i "$dep"
  done
'
```

1. Inspect root dev dependencies and member production consumers together.
   Distinguish locked, target-specific, test-only and production paths.
   Verify actual compatible versions from the registry and primary upstream
   records. Prefer narrow updates. Keep Arrow array, IPC, schema and Parquet
   interoperable. Preserve supported compression formats and pinned toolchain.
   No blanket lock refresh, new ignore, downgrade of policy, unreviewed
   substitute source, skipped workspace member or hidden feature removal.
   Evaluate the old paste exception separately if its dependency disappears.
2. Exercise openwepp-assurance, management-schema, landuse-migrate, runner,
   hillslope-output and root integration tests. Freeze representative old
   outputs before editing. Check YAML parsing, duplicate keys, typed failures,
   scalar and enum handling, migration and round trips. Check Markdown
   extraction and generated assurance content. Read old Parquet/IPC fixtures
   with the new consumer, inspect new files independently and verify schema,
   precision, nullability, dates, units, ordering and compression. Preserve
   exact byte requirements wherever contractual. Keep negative cases.
3. Treat resolution changes as critical. Run immediate campaign-strength
   full correctness on the integrated change. Include fmt, strict workspace
   Clippy, doctests, assurance, physical authority, anti-evasion, auth11,
   affected schema and fixture checks. Include the root targets
   `infile_management_yaml_contract` and
   `cli04_runner_wat_parquet_contract_derived_tests`. Reconcile terminal
   diff. If scientific behavior changes, stop that migration path and
   investigate the cause under applicable science authority. No physics,
   C3, tolerances, default selection or calibration changes.
4. Require cargo deny check to exit zero across advisories, licenses,
   bans and sources on the delivered resolution. Record each original
   finding, dependency path, correction and final evidence. Recheck new
   transitive dependencies. Retain a failure if no qualified resolution
   exists and continue independent fixes. No waiver or release claim.
5. Rebuild the hillslope CLI, worker and watershed CLI. Repeat the
   [qualified workflows](../20261221-native-watershed-handoff-001/package.md#qualification-of-8984c3567),
   protected daily comparisons, restart, failure paths and independent
   outlet reconstruction. Preserve actual source and binary identities.
   New dependencies can change executable hashes. Compare candidate and
   fresh builds under matched Nix paths with separate targets. Use the
   reviewed structural comparison and retain original failed evidence.

Require independent correctness and QA review including supply chain,
consumer interoperability and validation coverage. Return fixes to reviewers.
Freeze source, HEAD and index during full runs. Record commands, results,
reviewers and disposition. Reuse unchanged evidence by identity. Commit and
push qualified changes, verify from a clean checkout and update the
[roadmap](../../ROADMAP.md#functional-model-recovery). Report dependency
clearance separately from release readiness and default activation.

## Commissioned execution — 2026-12-23

Owner authorized execution, independent review, validation, merge and clean
reproduction with an eight-active-hour hard ceiling. Started approximately
2026-12-23T17:24Z; initial onboarding and checkout recovery count toward the
ceiling. No prior package time is charged again. Runtime remains non-blocking
for this functional recovery package; release/default activation remain separate.

Clean base: `7e59ce7d4b24d8911acd7490fbdf3e148e129166`, fetched origin/main;
ancestry from e67a23aa7 verified. Mutable source is
`/home/roger/openWEPP-dependency-release-20261223`. Initial status was clean.
The first checkout under /workdir failed for space and Git removed that failed
checkout; existing unrelated worktrees and dirty source are preserved. This
checkout initially retains LFS pointers; hydrate required fixtures explicitly.

Intent: narrow dependency resolution and necessary consumer compatibility edits
in root/member Cargo manifests, Cargo.lock, affected assurance/YAML/output/runner
consumers and focused tests; remove the old paste exception only if justified by
the resolved graph. No physics, tolerances, calibration, default, codec removal,
policy weakening, blanket dependency refresh or waivers. Risk is critical.
Before source changes retain baseline cargo-deny, reverse feature graph and
representative old outputs. Follow the existing package checks above, including
full correctness, strict Clippy, doctests, authority and assurance checks, two
independent reviews, real workflow controls and separate clean reproduction.
One planned candidate qualification and fresh reproduction are authorized;
failures retain evidence and receive bounded correction under the same ceiling.
Reassess at 60 active minutes or two unsuccessful corrections and at four hours.
Stop source edits at eight active hours; incomplete checks cannot imply clearance.

### Baseline preparation, 17:30 UTC

Ran: clean worktree creation succeeded with LFS smudge deferred; `git lfs
checkout 'tests/fixtures/**' 'references/**'` then materialized 83 objects
(1.5 GB). Copied the existing pinned Python 3.12.14 validation environment;
no Python dependency change. [Baseline controls](artifacts/baseline-workflow-controls.json)
verify all 20 protected daily hashes and bind 26 old qualified Parquet outputs
at `/home/roger/.cache/openwepp/nwh-20261221-execution/qualified-04` before
implementation. This is retained-byte verification, not a new workflow run.

Assignments: `/root/dependency_implementation` is sole implementation writer;
`/root/workflow_inventory` performs read-only extraction of reusable execution
commands. Neither is an independent acceptance reviewer. Parent owns package
record, package-local qualification driver and environment preparation.
[Qualification driver](artifacts/qualify.sh) copies the prior fixed checks with
current base, home/tmp capacity checks and the explicitly required dependency
consumer/root targets. Full profile and other acceptance remain unchanged.
Candidate build scratch is `/tmp/openwepp-dependency-release-20261223-target`;
required binary archives and raw results remain under durable home storage.

### Upstream feasibility and first resolution, 17:32 UTC

Ran: refreshed cargo-deny baseline failed on the ten recorded findings; licenses,
bans and sources passed. The baseline and resolved feature graph are retained in
[execution-01](artifacts/execution-01). Direct leaf updates remove the two
pulldown-cmark findings and yanked pin-project-lite finding. Exploratory
Arrow/Parquet 60.2 resolution removes thrift, vulnerable zstd packages and paste;
its cargo-deny result retains chrono and unsafe-libyaml. Compilation and consumer
qualification are pending, so these are graph results only.

Static/primary upstream: [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
affects all chrono releases with no patched version. Both latest published
Arrow-array and Parquet require chrono unconditionally. Independent read-only
extraction by `/root/workflow_inventory` confirmed the upstream maintenance
announcement and current Arrow dependency. This is a concrete zero-findings
blocker, not a waiver. Continue every independent fix; no dependency-clearance,
merge, release or activation claim while required acceptance remains unmet.

The exploratory 60.2 graph requires Rust 1.88, exceeding declared workspace 1.85
although the pinned compiler is 1.95. Preserve the MSRV claim: investigate
maintained 59.3.3 (Rust 1.85, no thrift) and patched zstd 0.13 before adoption.
A first routine check stopped before compilation on managed-cache identity/schema
validation (exit 125); use the caller-owned /tmp target through the heavy wrapper.
No fallback solver, codec, source or policy relaxation is authorized.

### Bounded correction reassessment, 17:34 UTC

The 59.3.3 graph retains only chrono and unsafe-libyaml findings while preserving
Rust 1.85 and zstd support (patched 0.13.4). The first explicit-target check
failed because its TMPDIR did not exist, after the earlier managed-cache refusal.
Preserve both failures. Decision: continue with the explicit heavy wrapper,
caller-owned target and a created short external scratch directory; do not repair
or bypass managed-cache validation. Maintained `yaml_serde` 0.10.7 reports Rust
1.82 and libyaml-rs instead of unsafe-libyaml, offering a narrower compatible API
candidate than serde-saphyr. Verify upstream maintenance and all consumers.

### Candidate compatibility integration, 17:35 UTC

Adopt 59.3.3 for the coupled Arrow/Parquet set, retaining root codec defaults and
member arrow/snap features. YAML candidate is yaml_serde 0.10.7 (YAML Organization,
libyaml-rs parser), with the established serde_yaml import alias; this is an
explicit maintained dependency replacement subject to interoperability checks.
Pinned compiler and declared workspace Rust 1.85 remain unchanged. Arrow IPC's
FlatBuffers 25 dependency exposed an incompatible direct FlatBuffers 24 type in
the hillslope metadata writer; align that direct dependency to 25.12.19 and rerun.
The original paste exception is removed because paste leaves the graph.

Independent `/root/correctness_review` begins read-only manifest/graph, supply-chain,
MSRV, codec and remaining-blocker review. It has no design or implementation role.
Full source/terminal evidence and any accepted fixes return to this same reviewer.

### Focused validation and independent initial review

Ran: named root YAML/Parquet targets pass 5/5. First affected-crate run retains
33 passes and seven failures before fail-fast cancellation (84 not run): assurance
reported daily-climatology.csv identity drift. The file was an unhydrated LFS
pointer. Parent then ran full `git lfs checkout`, materializing all 111 objects
(7.6 GB), exit 0 with no tracked fixture modifications. Rerun is required; no
assertion or expected identity changed.

Initial independent correctness review accepts the chrono finding as an external
acceptance blocker and finds no additional manifest/graph correctness defect in
patch `cfbc3605bb07ab934afa2a96bc7477790cdd27d54587ce1db9404eb4be17751f`.
Compatibility, full correctness and real workflow evidence remain pending.
The review identifies an inherited MSRV inconsistency: baseline time 0.3.47 and
ICU/idna packages declare Rust >1.85. Selecting Arrow 59 and YAML 0.10.7 avoids
adding that conflict; it does not establish a workspace-wide Rust 1.85 build.
Actual validation continues with the unchanged pinned Rust 1.95 toolchain.

### Consumer checks and reproduction preparation

Ran: affected six-crate check passes; affected-crate Nextest rerun passes 124/124;
new YAML compatibility target passes 4/4; formatting passes. Refreshed advisory DB
is `6c06395c4661f1b5e775137d274fe4a5b7bab578` (fetch exit 0). Final candidate deny
at this cut exits 1 solely for chrono; bans, licenses and sources pass. Required
old/new IPC and codec fixture checks are still being implemented before freeze.
Independent `/root/qa_review` owns complementary QA/coverage and execution-driver
review; correctness and QA reviewers are distinct from all source authors.

Reproduction root is `/home/roger/.cache/openwepp/dependency-release-20261223`.
Use the existing verified watershed build/workflow scripts with new output roots;
retain `qualified-04`, `fresh-05` and `common-05` subdirectory names only to reuse
the original v3 structural comparator unchanged. The package wrapper parameterizes
execution root and expected HEAD; the original source/binary/input checks remain.
The comparison challenge parameterizes the genuine old foreign producer root.
[Public comparison](artifacts/compare-public.py) additionally checks every one of
26 tables against old qualification: schema/metadata, physical schema, row order,
values/nulls, codecs and signed outlet delta. Its [self-check](artifacts/comparator-self-check.json)
passes against the old baseline itself; it establishes no candidate result.

Pinned environment identity is
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49` under package pin
`dependency-release-20261223`. Keep it while frozen build/reproduction recovery is
required; principal releases it after verified replacement or completed custody.
Candidate/fresh builds launch the pinned shell from the candidate checkout so
Nix's output library path remains `/home/roger/openWEPP-dependency-release-20261223/outputs/out`;
use separate targets and change directory only inside the shell for the fresh build.

### QA correction accepted

QA identified missing explicit hash custody for package-local comparison drivers
and imported checkers. Added `compare-workflows.sh` to record a fixed batch of
comparisons, exact commands/results, before/after driver hashes, old-output hashes
and source freeze; `run-common.sh` additionally hashes itself around execution.
Removed only generated Python bytecode from this session and disabled future
bytecode writes in workflow scripts. The same independent QA reviewer accepted
this correction in [qa-driver-fix.md](artifacts/reviews/qa-driver-fix.md) after
syntax, parse and diff checks. Actual final execution evidence is still pending.

### Freeze for full qualification, 17:55 UTC

Ran: final focused YAML/interoperability selection passes 5/5, strict focused
Clippy and formatting pass. The delivered workspace Arrow59 reads four frozen
Arrow54 IPC/Parquet fixtures from `tests/fixtures/dependency_compatibility`.
The same regression covers seven writer/reader codecs, schema/type/nullability,
dates, precision, row order, units metadata and malformed-input refusals.
Exact executed isolated generator sources, locks and outputs are retained in
[interop-evidence](artifacts/interop-evidence/SHA256SUMS), with verified copies.
Independent PyArrow inspection of those isolated generator outputs is supplementary;
the workspace regression binds the delivered lock, and authentic public-table
comparison will independently inspect actual production outputs.

Terminal intended write set: root/member manifests and lock, removal of obsolete
paste exception, root YAML/interoperability tests and four old fixtures, this
package's evidence/command scripts. No production Rust, physical math, default,
contract, tolerance or calibration changes. No new tempfile dependency retained.
Freeze the next local commit for the declared campaign-strength full profile,
strict workspace Clippy, doctests, authority/anti-evasion/auth11, assurance,
affected six crates, named root targets and default release build. The driver now
uses --locked for Cargo execution and includes the new compatibility target.
No source/HEAD/index edits during these runs. Exact commit and before/after source
identities are recorded by the driver. The expected cargo-deny failure remains a
real failed requirement; run the other checks and genuine workflows independently.
Run one separate clean local-source reproduction under matched Nix paths even if
merge remains blocked, labeling it unmerged candidate reproduction.

Effort: approximately 31 minutes elapsed since 17:24 UTC, conservatively charged
in full, including concurrent work and waits (overlaps counted once). More than
seven active hours remain; no allowance extension or waiver. Required binary and
run-tree custody is the package-owned home execution root noted above.

### First frozen qualification and bounded corrections, 18:44 UTC

Ran: `fd37205e9ea425a9915d8a71e201f0239ce14aba` full regression passes
3,226/3,226, with 42 unchanged skips; raw log and JUnit are retained at
`/home/roger/.cache/openwepp/dependency-release-20261223/qualification-01`.
Strict workspace Clippy, fmt, doctests, anti-evasion, auth11 (3), phase witnesses
(18), constitutive (17), consumers (78), dependency consumers (611), root
compatibility (8), assurance generation, three release builds and all source,
HEAD, index and driver stability checks pass. Overall batch exits 1: admission
finds missing manifest bindings, and cargo-deny retains the chrono advisory.
No waiver. The first batch is complete; its source freeze is released.

Accepted independent correctness/QA finding: requested codec round trips did not
assert actual footer compression. Apply the retained codec-assertions.patch and
format it; assert every row-group/column codec for all seven newly written
formats and all three historical Parquet fixtures. Retain exact null/metadata
checks. Both original reviewers verify the correction and executed evidence.

Expand the intended write set minimally to the live direct-admission map
`tools/release/authority-policy/impact-map.json`: add exact manifest bindings for
landuse-migrate and management-schema to SC-INFILE-MANAGEMENT-YAML-001, and
watershed-output to SC-ROUTE-001, copying the corresponding existing source
bindings and executable A1 witnesses. No change to guard logic, gate definitions,
science contracts, physical behavior or frozen TESTGATE/planner tooling.
Read the science instruction chain, management YAML contract sections 1–8 and
SC-ROUTE-001 scope, INV-ROUTE-024, native publication/guards and BEI-ROUTE-010.
These bind strict typed management inputs and chronological native publication;
manifest dependency changes affect those consumers. Run cheap admission,
anti-evasion, auth11, focused codec/YAML, relevant authority-map tests and strict
Clippy before a new clean committed full qualification. This rerun is justified
by the corrected test and authority binding diff, not an attempt to erase failures.

Effort checkpoint: about 80 minutes conservatively charged since 17:24 UTC,
including waits and overlapping delegation once; about 6 h 40 min remain.
The 18:24 reassessment is retained in the external effort-checkpoint-01.json.
Nine graph findings resolved, full regression passed and bounded corrections
are concrete: continue qualification and local unmerged reproduction. Chrono
still prevents merge/publication. All previous failure logs remain intact.

### Focused correction evidence, 18:47 UTC

Ran: direct admission now passes (`A0_ADMITTED`, five science surfaces),
anti-evasion and auth11 pass, YAML/codec tests pass 6/6, live authority-map guards
pass 7/7, formatting and strict focused Clippy pass. The codec correction asserts
nonempty row groups and every column's encoded compression. Two unsuccessful
metadata assertion experiments remain in correction-02: IPC dataset metadata is
available on FileReader::schema(), not the emitted RecordBatch schema. Final
assertions check dataset_version on both old/new IPC reader schemas and on
Parquet reader schemas; batch assertions retain precision, units, exact values,
field nullability and null counts. No production or fixture values changed.
Original correctness and QA reviewers are verifying the actual correction and
these primary logs before the next committed-source freeze.

Both original independent reviewers accept correction-02 for the second freeze:
[correctness](artifacts/reviews/correctness-correction-02.md) and
[QA](artifacts/reviews/qa-correction-02.md). They inspected actual source and
primary focused evidence, verified their accepted codec finding closed, and
accepted the minimal contract bindings. No additional source defect identified.
The unresolved chrono requirement and terminal execution remain outstanding.
Freeze the next local commit for qualification-02, then authentic candidate and
separate clean-checkout workflows, same-path reproduction and independent public
comparisons. Reuse the unchanged qualified workflow drivers. No source/HEAD/index
changes during execution. About 84 minutes used; about 6 h 36 min remain.


### Corrected qualification and authentic reproduction, 19:42 UTC

Ran: frozen local source `880924111ad84d9f1d748a78218245fe02d51e61`,
based on clean origin/main `7e59ce7d4b24d8911acd7490fbdf3e148e129166`.
[Qualification-02](artifacts/qualification-02/full.log) passes 3,226 full-profile
tests in 1,587.237 seconds, with the same 42 skips. Of 28 recorded command exits, 27 pass; only `dependencies` is nonzero. Admission, whitespace, Python imports, anti-evasion,
formatting, strict workspace Clippy, doctests, auth11, phase/constitutive
witnesses, consumer/root targets, assurance generation, default release build
and all source/HEAD/index/driver custody checks pass. The six-crate consumer
selection separately passes 611/611; the named root selection passes 8/8.
The first failed admission and both failed metadata experiments remain visible
in qualification-01 and correction-02; the accepted fixes were independently
verified before this second freeze.

Final cargo-deny exits 1 solely for **RUSTSEC-2026-0543: chrono is unmaintained**;
bans, licenses and sources pass. The active Cargo advisory database remains
`6c06395c4661f1b5e775137d274fe4a5b7bab578` under the pinned Cargo home.
[Finding disposition](artifacts/finding-disposition.json) binds all ten originals
to the final lock: nine resolved, chrono blocked. No ignore/waiver was added;
the obsolete paste ignore was removed. The published Arrow/Parquet graph still
requires chrono, whose advisory affects all versions with no patched release.
A graph substitution that removes required workflows is not an acceptable fix.

[Reproduction evidence](artifacts/reproduction-02/reproduction.console) records
all seven outer stages exiting zero. The original qualified workflow driver ran
on both candidate and fresh binaries: supervised event/control, independent
water/heat and outlet reconstruction, six scientific mutation cases, restart
including terminal retry and partial-publication repair, late worker failure,
39 receiver negatives, 16 inventory mutations, 25 parser cases, protected
connected/wheat/dry/snow behavior and source/binary/input custody. Every recorded
workflow command passes. Each run verifies 31 staged inputs and the archived
binaries against its execution record.

The clean detached checkout at
`/home/roger/.cache/openwepp/dependency-release-20261223/fresh-checkout`
built the same source in a previously absent target directory. The pinned shell
was entered from the candidate path before changing checkout, retaining matched
Nix paths. [All three release executables are byte-identical](artifacts/reproduction-02/fresh-binary-identity.json).
This is **clean local unmerged reproduction**, not merged/remote reproduction.

The [old-to-candidate public comparison](artifacts/reproduction-02/comparisons/old-public.json)
and [candidate-to-fresh comparison](artifacts/reproduction-02/comparisons/fresh-public.json)
each pass all 26 Parquet tables: schema/metadata, physical schema, values,
nullability, dates, ordering, precision, units and codecs. Both reconstruct the
unchanged signed event-minus-control outlet increment **0.23568598088577514 m³**.
The [protected comparison](artifacts/reproduction-02/comparisons/protected.log)
confirms all 20 daily files byte-identical to the retained qualified controls,
with whole-run reconstruction and downstream response preserved. Same-physical-
path candidate/fresh runs pass the unchanged reviewed v3 structural comparison;
only its previously authorized creation-time fields and dependent checksums are
normalized after framing/CRC/context validation. All nine negative comparison
challenges reject, including a genuinely different old producer.

QA also reviewed the external fixed-invocation wrapper and required self-hash
custody across the entire reproduction. Its corrected EXIT trap preserves the
original failure status, records before/after identity, and fails on drift;
the same reviewer accepted the fix. Both wrapper hashes match after execution.
All comparison-driver and source-freeze checks pass. No physics, C3, tolerance,
calibration, default, contractual byte requirement or scientific comparison was
relaxed. Actual workflow execution records retain wall/user/system costs; runtime
remains non-blocking for this bounded functional recovery, with no deployability
or wider release-domain claim.

The 19:23:50 UTC checkpoint charges 1.997 elapsed hours, excluding no waits,
with overlaps counted once and 6.003 hours remaining. Continue only to final
independent evidence review, documentation and local preservation. Merge/push
remain blocked by the unmet zero-findings criterion.

### Custody and remaining acceptance

Executable/test/authority source is frozen at `880924111`; later edits are
package evidence and roadmap status only. The terminal implementation consists
of narrow manifest/lock updates, obsolete-ignore removal, YAML/Arrow/Parquet
compatibility tests and four historical fixtures, plus the three exact manifest
contract bindings. No production Rust source changed. Source commit
`fd37205e9` and its failed first qualification remain recoverable locally.

Raw reports and executed drivers are copied and byte-verified under
[reproduction-02](artifacts/reproduction-02/copy-verification.json); complete
binary and run trees remain in durable custody at
`/home/roger/.cache/openwepp/dependency-release-20261223`, especially
`qualified-04`, `fresh-05`, `common-05`, `qualification-02` and `fresh-build-05`.
The mutable recovery checkout remains `/home/roger/openWEPP-dependency-release-20261223`.
Disposable Cargo targets are separate under `/tmp`; they are not the sole copy
of required source, binaries or results. Principal owns retention of these
checkouts, run trees and Nix pin `dependency-release-20261223` until the blocked
follow-on is resolved and verified replacement custody discharges recovery.
Existing unrelated worktrees and dirty work are preserved.

Overall package acceptance remains **BLOCKED**. Required zero-findings dependency
clearance, qualified merge/push and merged-checkout reproduction are unmet;
no waiver or retrospective deferral converts them to PASS. The independent fixes
and local reproduction are useful preserved progress. A maintained compatible
Arrow/Parquet graph resolving chrono is the remaining prerequisite. Release
qualification and default activation remain separate obligations.


### Independent terminal disposition and local preservation

Both original reviewers completed their independent terminal evidence review:
[/root/correctness_review](artifacts/reviews/correctness-terminal.md) and
[/root/qa_review](artifacts/reviews/qa-terminal.md). Each was independent of the
implementation writer, parent and advisers, and verified the accepted fixes in
its own scope. Both inspected primary qualification/workflow/comparison and
source/binary custody evidence; both found **no new defect** and accepted the
bounded maintenance and local unmerged reproduction. Neither waived chrono:
overall **BLOCKED / no merge, release or activation** remains their verdict.
The inherited workspace-wide Rust 1.85 inconsistency remains explicitly separate
from the unchanged pinned Rust 1.95 compiler and the selected dependencies'
non-increased declared floor.

Final diff reconciliation: seven manifests, Cargo.lock, deny.toml, two integration
tests, four old IPC/Parquet fixtures and three entries in the existing direct
contract map account for the implementation. Package-local execution scripts,
review/evidence artifacts and the roadmap account for the remaining changes.
There is no difference from qualified source `880924111` in production, tests,
tools, science contracts, build configuration or workflow inputs. Whitespace
checks pass for maintained prose; copied raw evidence retains its original bytes.
No repeat scientific execution is required for the subsequent evidence-only
commit. The clean post-commit source-map comparison is retained externally as
`/home/roger/.cache/openwepp/dependency-release-20261223/terminal-source-reconciliation.json`;
it checks every frozen build/input/workflow map and permits only the different
Git commit ID caused by this documentation commit. The preliminary capture
correctly refused dirty documentation and is retained as a failed attempt.

Conservatively charge **2.5 active hours** for this execution, including all waits
and concurrent work once, rounded upward from the observed ledger; about **5.5
hours** of the eight-hour ceiling remain unused. No prior watershed hours are
charged. Stop at the evidenced external dependency blocker, not budget exhaustion.
The precise final clock ledger is retained beside the terminal source comparison.
All changes remain local and recoverable; no merge or push was attempted.


### Owner-approved advisory waiver and resumed delivery

On 2026-12-23, after the advisory and maintenance risk were explained, the owner
stated **"waiver granted"**. This explicitly supersedes the original no-waiver
requirement only for **RUSTSEC-2026-0543 (chrono unmaintained)**. It does not
waive other advisories, yanked versions, licenses, sources, scientific correctness,
review, qualified workflows or reproduction. Chrono remains unmaintained; nine
findings are resolved and this one is owner-accepted. Preserve the old failure
logs and prior blocked reviews without rewriting them as passes.

Intent before edits: add a single documented advisory-ID exception to deny.toml,
update package/roadmap status and evidence, and retain every other policy setting.
Principal owns revisiting/removing the exception when a qualified maintained
replacement becomes available or the dependency graph changes. No manifest,
lockfile, solver, physics, feature, production-code, fixture or tolerance change.
The previous paste exception remains removed. Refresh/check cargo-deny, obtain
the same two independent reviewers' assessment of the scoped policy and updated
acceptance, and freeze a clean commit for exact-head full qualification. This
new policy boundary justifies requalification; previous scientific evidence
remains valid for its exact source, not relabeled as the new policy result.
Then fast-forward the authorized origin/main integration if still based on
7e59ce7d, verify remote source/LFS, and build/repeat the actual workflows from a
new clean remote checkout with an empty separate target under matched Nix paths.
Reuse the unchanged scientific predicates and byte comparisons. No new branch
or modification of another worktree's main is needed.

Resume clock: 2026-12-23T19:49:28Z. Carry the already charged **2.5 hours**;
there are **5.5 hours remaining**, not a renewed allowance. Charge continuation
wall time including waits and overlapping delegation once. Stop at the original
cumulative eight-hour ceiling. Current recovery HEAD is c7903a692; origin/main
was fetched and remains 7e59ce7d. The clean mutable checkout and existing evidence
remain at their recorded durable paths.


Focused waiver validation: fresh advisory fetch and cargo-deny both exit zero;
advisories, bans, licenses and sources pass under the single owner-authorized
exception. Database remains 6c06395c4661f1b5e775137d274fe4a5b7bab578 and cargo-deny
0.19.6 under pinned Rust/Cargo 1.95.0. Only deny.toml and package evidence changed.
The two original independent reviewers now assess the exact exception and
amended acceptance. The full qualification and subsequent candidate/remote
workflow pair will use a new execution root beneath
`/home/roger/.cache/openwepp/dependency-release-20261223/waiver-03`, retaining
all previous results unchanged. The existing fixed qualification and scientific
workflow/comparison drivers are reused without predicate changes.

Both original reviewers accept the exact scoped waiver for a new clean freeze:
[correctness](artifacts/reviews/correctness-waiver-03.md) and
[QA](artifacts/reviews/qa-waiver-03.md). Parsed-policy comparison proves the one
advisory ID is the only semantic policy change. Freeze the next commit and run
the unchanged qualification driver with all checks required to exit zero. Then
repeat candidate workflows and return that evidence for pre-publication review.
Authorized fast-forward/push precedes remote-checkout reproduction by necessity;
package closure remains pending until the remote reproduction and comparisons
are independently reviewed. No new branch or temporary remote ref is planned.


### Published source and independent remote reproduction

Ran: exact source **b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9** passes
[qualification-03](artifacts/qualification-03/full.log): **28/28 command exits
zero**, including cargo-deny under the single owner waiver, full correctness
**3,226/3,226** in 1,602.415 seconds with 42 unchanged skips, 611 dependency
consumer tests, eight root compatibility tests, strict workspace Clippy,
doctests, assurance and physical authority/custody checks. The subsequent
candidate workflow passes all 14 recorded steps and preserves the signed outlet
increment 0.23568598088577514 m³. Source, HEAD, index and execution drivers stayed
frozen throughout. All three candidate binaries are byte-identical to the
pre-waiver qualified binaries; the waiver changes policy, not executable bytes.

The same independent reviewers accepted publication after inspecting those
primary results: [correctness pre-publication](artifacts/remote-reproduction-03/reviews/correctness-prepublish.md)
and [QA pre-publication](artifacts/remote-reproduction-03/reviews/qa-prepublish.md).
Origin/main was refreshed immediately, confirmed at 7e59ce7d, and fast-forwarded
without force to b0e7cb817. The [push and remote-ref evidence](artifacts/remote-reproduction-03/publication-push.log)
confirms publication of the exact reviewed source. No other worktree or its
local main branch was switched or reset.

A new shallow HTTPS clone from origin/main at
`/home/roger/.cache/openwepp/dependency-release-20261223/waiver-03/remote-checkout`
uses independent Git objects (no alternates) and its own LFS store. All **111 LFS
entries** were materialized from the remote and `git lfs fsck --objects HEAD`
passed. The checkout was clean at b0e7cb817. A previously absent, separate Cargo
target under `/tmp/openwepp-dependency-release-20261223-remote-target` rebuilt the
three executables under the same pinned Nix paths. [Input maps, policy and all
three binary hashes match](artifacts/remote-reproduction-03/remote-binary-identity.json).
Cargo-deny also passes inside the remote clone. The cheap external build-identity
helper was repeated with before/after script hashes to bind its custody; the
initial result remains retained and byte-identical. Original command shorthand
records remain alongside exact executed argv transcripts.

The remote workflow passes all **14/14** steps: event/control reconstruction,
six scientific mutations, restart/terminal repair, late-worker failure,
39 receiver negatives, 16 inventory checks, 25 parser checks, protected
connected/wheat/dry/snow outputs and input/source/binary stability. Candidate and
remote runs at the same physical job root pass the unchanged v3 structural
comparison. [All comparison exits are zero](artifacts/remote-reproduction-03/comparisons.console):
old-to-candidate and candidate-to-remote each preserve 26 public tables, all
20 protected daily files remain byte-identical, and all nine comparison
challenges reject. The independently reconstructed outlet increment remains
**0.23568598088577514 m³**. This fulfills the post-publication remote-reproduction
obligation; it is not a claim of broader-domain release or default activation.

### Bounded storage recovery during qualification

The prior two completed qualification scratch roots retained 552 generated
`native-test-binary` copies, consuming 197,398,908,928 allocated bytes. The fixed
capacity floor passed before qualification-03, but inventory exposed the repeated
per-run footprint and its pressure on the remaining reserve. No active source,
input, scientific output, raw log, pinned library or required release executable
was selected for cleanup. The source test helper and old run records establish
that these are isolated copies of completed test executables with no remaining
live or exact-byte retention obligation. The old records retain their historical
binary identities; the obsolete copy paths are explicitly released.

A fresh [552-file manifest](artifacts/storage-03/selection-manifest.json) binds
only regular single-link copies under `/tmp/owc.zYs3sr` and `/tmp/owc.NZ5EbA`.
A draft lock-path error was corrected before independent approval or execution:
no existing lock owns those completed private roots, while the active host-heavy
lock governs a different target/run. The final script uses a dedicated cleanup
lock, per-file identity and live-user checks, symlink refusal, and fsynced deletion
journals. The active `/tmp/owc.FzlpD6` run and Cargo target were excluded.

[Independent QA](artifacts/storage-03/qa-review.md) approved the exact manifest
and script conditionally on matching hashes immediately before execution; both
matched. Execution exits zero, deletes exactly 552 listed copies, and preserves
all **17,338 protected inventory entries** with identical before/after hash
04fcadd0fb14fd9a59e6e338a2e3ca9b505616a28c5ea5e5caba46f822a58974.
Free space rose from 148,486,041,600 to 345,884,364,800 bytes. The same reviewer
verified the journal, absent selected files and intact protected inventory.
No broader cleanup was authorized. Full host process preflight stays in durable
external custody; the scoped manifest, script, review and mutation journal are
retained in this package.

### Terminal review and custody after publication

Both original independent reviewers accept overall completion, conditional only
on source-neutral final evidence binding: [correctness](artifacts/remote-reproduction-03/reviews/correctness-complete.md)
and [QA](artifacts/remote-reproduction-03/reviews/qa-complete.md). They verified
publication, independent remote Git/LFS custody, fresh build identities, actual
workflows, negative cases and all comparisons. No terminal defect remains.
No new implementation changes were made. The closure diff is limited
to this package's evidence/status, the roadmap and active locator, superseding
stale proposed/blocked locator wording without rewriting historical failures.

Durable current execution custody is
`/home/roger/.cache/openwepp/dependency-release-20261223/waiver-03`: qualified-04,
fresh-05, common-05, qualification-03, fresh-build-05, remote-checkout and storage
hold exact source, inputs, binaries, results and cleanup evidence. Earlier
package records/run trees remain intact except the explicitly released test
copies. Principal retains Nix pin `dependency-release-20261223` and the archived
reference binaries for separate release/default-adoption baseline custody;
release the pin when that owner accepts replacement custody or explicitly
releases these reference executions. Cargo targets remain regenerable cache,
not the sole custody of required artifacts.

The 20:48 checkpoint charges approximately 3.48 cumulative hours, including the
prior 2.5-hour charge and all continuation waits once; about 4.52 hours remain.
No prior package hours or renewed budget were added. Final exact clock and
post-evidence-commit source/policy/remote identity reconciliation will be retained
in this execution root. Historical no-waiver FAIL/BLOCKED records remain valid
for their original policy; current acceptance is nine findings resolved and
one explicitly owner-waived maintenance advisory.


### Final evidence-only publication

The final collection changes only this package's reports/status, docs/ROADMAP.md
and docs/work-packages/active.md. The qualified implementation and single-ID
waiver stay at the b0e7cb817 input identity. Whitespace and helper syntax checks
pass; the raw copied logs retain their original bytes. Final source, policy and
remote-head reconciliation is retained at
`/home/roger/.cache/openwepp/dependency-release-20261223/waiver-03/terminal-source-reconciliation.json`
and the final clock ledger at `effort-final.json` beside it. These compare all
qualified build/input/workflow maps, allow only the documentation commit ID,
verify the unchanged deny.toml hash, and confirm the published remote head and
clean remote checkout after the evidence commit.

Conservatively reserve **4.0 cumulative active hours** for the entire execution,
including the first 2.5-hour charge and all continuation waits/overlaps once;
**4.0 hours of the original eight-hour ceiling remain unused**. The exact ledger
records the observed continuation time below that charge. No budget renewal.
Disposition: **COMPLETE under the explicit owner waiver**, with nine findings
resolved, one maintenance risk accepted, qualified source integrated/published,
and independent remote reproduction verified. No default activation or broader
release-domain qualification is claimed.
