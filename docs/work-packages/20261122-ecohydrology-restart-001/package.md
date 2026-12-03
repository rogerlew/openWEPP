# Ecohydrology reset and incremental restart

## Authorized reset implementation — 2026-11-26

Owner authorized a new default branch from the pre-implementation baseline, capture of this package, revision of specification/planning, and preservation of Nix, worktree lifecycle and ow-dev-01 development/cleanup governance.

New branch: `ecohydrology-reset`, worktree `/workdir/openWEPP-ecohydrology-reset`, baseline `06f7d8041f7d957a803a52db87fb5957461f84df`. Original `main` and both dirty worktrees remain untouched. Current governance/tooling comes from `dfd0926b53a5479cbd4a4def42b41d53f3b14b5a`; the exact initial carry map is [recorded](artifacts/reset-carry-forward.json). The complete executed November 22 package is retained byte-for-byte under [diagnostic evidence](artifacts/20261122-diagnostic/package.md), including driver and raw output. It is historical evidence, not an executable dependency of the reset workspace.

Implementation intent: preserve baseline Rust/manifests/fixtures, carry current operational governance and its executable dependencies, revise active roadmap/restart specification, keep historical evidence explicitly historical, validate tools and baseline compatibility, commit/publish this new branch and set GitHub default after review. No force push, history deletion, cache cleanup or host timer changes. Two independent reviewers cover correctness/authority and QA/source custody. New solver work and runtime qualification are not this reset increment.

Selected checks: exact baseline source comparison, carry/capture hashes, document links, tooling fixture tests, Nix shell/toolchain/host checks, fmt/check/Clippy, full baseline correctness/doctests, cargo-deny and applicable authority anti-evasion checks. Failed historical science or missing external fixtures will be reported, not waived or patched into new physics. Source reset acceptance is distinct from release/runtime qualification.

Deployment budgets remain 500 us CPU / 550 us wall per completed OFE-day; native ET 250 us, strictly frozen 750 us, mixed 1500 us, transitions 2500 us CPU; 10-OFE century 182.625 CPU / 210 wall seconds. Baseline completed-day cost is unmeasured.

## Reset planning addendum — 2026-11-26

The active planning authority is the new
[incremental-delivery specification](../../specifications/ecohydrology-incremental-delivery.md).
This package is R0 only: reset/source qualification and baseline compatibility.
R1--R6 are staged direction, not authorization to revive the former C3 woody
stack, change scientific equations, add proxy physics, or replay the carried
diagnostic. The old coupled-C3 queue is prospectively retired; archived-main
material remains evidence only.

The preserved November 22 record is immutable at
[artifacts/20261122-diagnostic](artifacts/20261122-diagnostic/package.md). Its
absolute paths are historical, and it receives no new replay on this reset. The
carry manifest identifies the reviewable governance/tooling overlay. It does
not make later science/implementation authoritative for the baseline.

Worktree ownership is one mutable writer per worktree. Keep source, inputs, raw
results, and required Nix pins in durable storage outside `/tmp`; record an
owner and release condition before removal. Review retention/recovery before
removing a worktree or its caches, never run blanket worktree prune, and keep
the `ow-dev-01` host policy and its per-worktree/host-heavy locks intact.

Implementation and review/results sections remain owned by the lead.

## Implementation and validation — reset branch

The candidate starts at the exact pre-implementation parent. All production Rust,
workspace manifests/lockfile and simulation tests remain byte-identical to that
baseline. Changes under `crates/` are guidance only. Current operational guidance,
Nix tools and their tests come from `dfd0926b`; three hash-bound archive-engine
scripts are retained at their original paths so the legacy retirement command
remains executable. A fourth historical fixture (`owned-files.json`) is retained
for the carried agent-tool link test. The carry manifest identifies both sets.

The entire 37-file November 22 executed package is copied and hash-verified;
its standalone diagnostic remains outside workspace membership and references
its historical external source. It is not a reset workflow. Original `main`,
its six dirty tracked paths and its untracked evidence remain in place, as does
the existing detached restart worktree. No cache, worktree or host timer was
removed or reconfigured. Read-only service observation confirms the routine
prune and Nix prune timers remain enabled/active; the optional storage-inventory
timer is not installed. Their environment files still reference tools under
`/workdir/openWEPP`. The original checkout therefore also remains an operational
service dependency: do not remove it until the owning maintainer explicitly
rebinds and verifies those units. The reset carries the same scripts/templates.

The active roadmap retires the old C3 queue. The new incremental-delivery spec
preserves all runtime ceilings and makes scientific qualification distinct from
this source reset. Current Nix staging/pins, per-worktree target claims, host-heavy
locking, owned cleanup and durable evidence rules are retained. The three CI
workflow branch bindings and quality-observatory head check now target
`ecohydrology-reset`; receipt field names and fail-closed SHA checks are preserved.
The live impact-map hash alone was rebound to the carried validation standard;
no required suite, case or fixture binding was removed.

Two bounded compatibility fixes were necessary. The host checker used an early
exiting `grep -q` under `pipefail`, which falsely rejected the existing 3-day TMP
policy; consuming the complete config output fixes the check without changing
host state. The compact comparator role lost its executable-discovery guidance
while baseline tests still required it; the current role now includes the actual
owcmp interfaces and output/retention guidance, retaining parent-declared scope,
no nested agents, and no source/authority edits. No tests were weakened.

### Executed checks and limits

Evidence directory: [reset-validation](artifacts/reset-validation/).

| Check | Result and scope |
| --- | --- |
| Pinned Nix entry, nixfmt, flake check, shellcheck | PASS. Three-input staged flake retained; no repository-sized Nix input. |
| Host baseline | Initial false FAIL from pipeline behavior; corrected check PASS, all existing ow-dev-01 policies retained. |
| Nix lifecycle and target-claim fixtures | PASS. |
| Development-cache, routine scratch, storage inventory, legacy inventory and validation-target fixtures | PASS; test-created disposable objects only. |
| Legacy archive/retirement fixture | Unprivileged invocation correctly refused incomplete process inspection; explicit root test of temporary fixture PASS. No real legacy target retired. |
| Agent tools / review packet | 23/23 and 5/5 PASS after carrying the missing historical test fixture. |
| Default-branch bindings | PASS: correct ref/SHA accepted, wrong SHA, old main ref and malformed ref refused; workflow bindings inspected. |
| Workspace check and formatting | PASS on unchanged baseline Rust with pinned Nix. |
| Strict all-target/all-feature Clippy | FAIL on unchanged `openwepp-hillslope-output` metadata sorting (`unnecessary_sort_by`). No baseline source changed to suppress it. |
| Authority-suite anti-evasion source check | PASS; required suites/cases and assertions retained. |
| Full correctness attempt 1 | INVALID for qualification: 2,302 passed, 96 failed, 33 skipped, while checkout prerequisites were incomplete/being restored. Raw failures remain in `full-correctness.log`; this is not a clean baseline FAIL or PASS. |
| Materialized inputs and Python setup | PASS: all 87 baseline LFS files verified against their OIDs; local Python 3.12.14 with locked pyarrow 22.0.0. |
| Full correctness attempt 2 | FAIL: run `66aae90a-09f6-4472-90c2-561a0924d71f`, 2,397 passed, one failed, 33 skipped in 759.051 s. The remaining diagnostic imports pandas, absent from the comparator-only Python lock. This result remains FAIL; it is not converted to PASS by a targeted replay. |
| Full correctness after complete Python setup | PASS: fresh run `19f923a8-2ee1-4312-bf49-2aba5efdda75`, 2,398 passed, zero failures, 33 pre-existing profile skips. Focused HP0298 preflight also passed 5/5. Terminal command exit 0, 743.604 s including launch/listing. See `full-correctness-complete-environment.log` and `complete-environment-results.json`. |
| Workspace doctests | PASS, original baseline Rust unchanged. |
| cargo-deny | FAIL: nine inherited dependency advisory errors; bans, licenses and sources passed. No dependency upgrade or advisory ignore was introduced. |
| Actual model performance | NOT MEASURED. Test/process durations are not completed OFE-day model CPU/wall measurements. |

The retained [deny log](artifacts/reset-validation/deny.log) names:
chrono `RUSTSEC-2026-0543`, pulldown-cmark `RUSTSEC-2026-0414/0433`, thrift
`RUSTSEC-2026-0435`, unsafe-libyaml `RUSTSEC-2024-0449`, zstd
`RUSTSEC-2026-0391/0398`, zstd-safe `RUSTSEC-2026-0403`, and zstd-sys
`RUSTSEC-2026-0410`. These include vulnerability and unmaintained-package errors;
they are not all maintenance notices. They block release qualification. The
baseline lockfile remains intact for the requested source reset; remediation
must be explicit and separately validated before release.

The initial validation target is
`/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3`;
the final full run uses `/workdir/.cache/openwepp/targets/reset-final`.
Both are generated build output owned by this restart package, retained for
failure investigation until R0 disposition. They have no exact-byte scientific
binary acceptance obligation; source, toolchain lock and raw evidence are the
recovery basis. Release them only through the existing reviewed lifecycle once
investigation no longer needs them. Required source/evidence stays in the durable
worktree. No new package GC pin or cleanup authorization is implied.

### Review and current disposition

Independent correctness `/root/reset_correctness` and QA `/root/reset_qa`
returned terminal APPROVE / no blocker for reset-branch commit, push and GitHub
default change after inspecting the fresh full-profile PASS and same-reviewer
fix evidence. Correctness verified the baseline boundary, exact diagnostic
capture, policy hash and absence of production Rust/Cargo/test changes. QA
verified all 37 captured files, staged raw evidence, terminal test counts and
explicit qualification holds. Neither approval qualifies runtime or release.
Accepted findings corrected historical restart links, complete Python setup,
comparator-role compatibility, the agent-tool fixture and the host-check pipeline.

The staged authored-source whitespace check passes. Full staged `--check` reports
only cargo-deny's emitted whitespace and a doctest log's final blank line; raw
logs retain their original bytes. This is a log-format observation, not a source
formatting failure or a validation waiver. The 180-path staged inventory is
confined to governance, tools, workflows, planning and evidence. The recorded
Nix toolchain is Rust/Cargo 1.95.0, Nextest 0.9.136 and Python 3.12.14.

**Reset branch delivery: COMPLETE and published as the GitHub default. R0 scientific,
runtime and release qualification: HOLD.** The branch/default change is not a
release or permission to advance to ecology implementation. The next scientific
action is baseline failure/consumer/cost assessment under R0, preserving the
inherited lint and security findings.

The second run exposed a missing pandas import in the historical HP0298 harness,
not a numerical disagreement. The new Linux/Python 3.12 validation lock records
pandas 3.0.5, NumPy 2.5.2, PyArrow 22.0.0, python-dateutil 2.9.0.post0 and six
1.17.0, exactly as recovered from the original checkout's environment. The
Nix development README now selects that lock for full validation. The narrower
comparator lock remains unchanged. A fresh full run after this concrete setup correction passed all 2,398
selected tests; prior failures remain preserved. The 33 existing profile skips
remain explicit and no empirical, runtime or release qualification is inferred.

## Publication and handoff

The reviewed source-reset commit is `149cd8da9a1ec19561138d6da508870733b238e4`. It was pushed normally
to `origin/ecohydrology-reset`, and GitHub's default branch was changed to and
verified as `ecohydrology-reset`. Local `origin/HEAD` now points there too.
[Publication verification](artifacts/reset-validation/publication.json) binds the
source commit and retained remote main `dfd0926b53a5479cbd4a4def42b41d53f3b14b5a`.
This closeout record is a documentation-only follow-up to that source commit.

Continue in `/workdir/openWEPP-ecohydrology-reset`. The original
`/workdir/openWEPP` remains on main with all pre-existing dirty work, and
`/workdir/openWEPP-ecohydrology-restart` retains the original executed diagnostic.
Neither was switched, reset, cleaned or removed. Installed cleanup timers still
depend on the original checkout as recorded above. No release was assembled or
deployed. R0's next work is explicit baseline consumer/cost and inherited
lint/dependency assessment; the reset itself does not authorize new physics.

## Authorized preservation and worktree cleanup follow-on — 2026-11-26

Owner requested the four recommended preservation additions and thorough cleanup
of unneeded worktrees. Intent: localize the complete historical cost contract;
record science-decision dispositions without adopting later equations; preserve
selected regression evidence as historical cases; archive unique dirty and
untracked evidence with verified recovery before retiring obsolete worktrees.
Operational service bindings will move to the reset checkout with their existing
policy unchanged. Source baseline is `6c3e8fb2b626a30a596496184bd04ecec3297213`.

Scope excludes new physics, scientific replay, blanket worktree pruning, host GC,
and unrelated cache deletion. The primary checkout contains the shared Git
repository and remains retained; the reset remains the active development tree.
Inspect the two existing detached trees and each absent temporary registration
individually. Required recovery includes exact source and Git/index state,
materialized inputs and unique evidence, verified by fresh restoration and hashes.
Private recovery archives remain outside Git; commit only nonsecret inventories,
provenance and verification records. Keep at least 125 GB free and limit archive
cohorts to 20 GB raw. There is no capacity emergency (979 GB available on /workdir
at initial observation); this is owner-requested lifecycle cleanup.

Selected checks: local budget byte/hash identity, historical case provenance and
links, archive integrity and restored bytes/modes/mtime, root-capable active-user
inspection and locks, fresh path identity before deletion, protected-tree checks,
individual registration recovery, and service configuration/tool equivalence.
Independent cleanup review precedes deletion; review counts escalate if a proposed
change affects science or validation authority. No model tests are selected for
historical documentation and operational cleanup. R0/runtime/release holds remain.

Service handoff executed: `routine-prune.env` and `nix-lifecycle.env` now bind
`/workdir/openWEPP-ecohydrology-reset/tools/dev/`. Both referenced scripts are
byte-identical to their original-checkout copies; pool names, timer schedules,
retention policy and unit definitions are unchanged. Daemon reload, enabled/active
timer checks, Python tool help and Nix lifecycle read-only listing passed.
Neither prune service was invoked. Before/after bindings and results are in
[service-rebinding](artifacts/service-rebinding/result.json). This supersedes the
old service dependency above; shared Git custody still requires the main checkout.

The [preservation index](artifacts/restart-preservation/README.md) now contains
the complete 808-line performance budget copied byte-exactly from `dfd0926b`,
with its Git blob/SHA-256 and an explicit archived-relative-path interpretation.
The active specification links the local copy. Its runtime ceilings,
evaluation-count obligations and exclusive-envelope attribution remain binding;
historical measurements do not qualify this reset. A science-decision disposition
table separates retained obligations from architecture to reconsider and retired
implementation. Five compact source/input/evidence samples cover rollback,
restart, phase transitions and receiving-owner concerns, with exact source paths
and hashes. These remain historical investigation material outside active suites;
no old result becomes an acceptance oracle. All six copied files were compared
against the archived commit. No production code, contract equation or suite changed.

### Completed worktree retirement

Ran: source archives and fresh restore checks passed for main, the November 22
restart tree, and the dirty October successor. Private recovery is retained at
`/workdir/openwepp-recovery/20261126-reset-cleanup/20261126T203806Z-capture`
under mode-0700 ancestors. It includes original staged/unstaged patches,
untracked/ignored source and evidence, materialized inputs, the shared index,
worktree administration, and a complete Git bundle. Fresh bare bundle import
and commit lookup proved all recorded worktree HEADs recoverable. Archive
restoration compared bytes, types, modes, ownership, timestamps, symlink targets
and internal hardlink relationships. Main `.git`/target are retained live; this
archive is not a claim to preserve external symlink targets or Nix closures.

Independent `/root/cleanup_review` approved exact retirement plan
`6c7d717ffab0d0cd46c611603383c37c0e36b01c537c3237885d81d33d7039fb`, operator
`e906c5a2d70ba0983e2eee364b7ed57416adb0469f9cee81f7fbf31bd2e27460`.
The launcher exited 0. All 22 selected entries were retired: 20 already-missing
`/tmp` registrations, `/workdir/openWEPP-ecohydrology-restart`, and
`/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor`.
No blanket prune or fallback was used. The exact journal has 22 intent events,
22 successful removals and one terminal COMPLETE. Root process inspection,
actual host/target locks, fresh recursive source/admin identity checks,
protected Git checks and terminal protected-source comparison passed. Only
main and reset remain registered. The old successor's retention condition
allowed explicit supersession; the owner-directed reset/cleanup supplies that
supersession. Historical receipt paths now recover through the archives.

The [retirement result](artifacts/worktree-cleanup/retirement-result.json) records
all selected paths and identities. Selected allocation was 18,991,501,312 bytes;
free space rose from 915,675,361,280 to 934,573,989,888 bytes during retirement.
That is gross working-copy retirement, not net savings after archive creation.
The 20 temporary directories were already absent; preserving their remaining
administration/commits does not recreate previously lost uncommitted files.

Review corrected archive recursion, inventory path/type parsing, bounded
streaming, archive/proof bindings, interrupted-removal handling, and retained
branch/index protection before destructive execution. The first interrupted
capture, failed preflight, superseded preparation plans, and first failed
bundle-materialization command remain private as unsuccessful evidence. The
corrected capture/restore and fresh bundle materialization passed; no failed
result was relabeled PASS. No model replay, physics change or scientific
qualification was performed. Existing R0/runtime/release holds remain.

The three generated scratch restorations were subsequently released under
independently approved plan
`31ce913dc72bc00656141e826a093819f7dcae2d0840c14944c29ab999e5c194`, operator
`a5482cd961623ca09b138736aea67ec3489c13405aedc83e624a544aaa8a5d04`.
Exact archive-member union, fresh archive content/metadata comparisons,
per-entry identity checks and root process/lock checks passed. Launcher exit 0;
the seven-event journal records three intent/removal pairs and COMPLETE.
Independent terminal evidence comparison confirms all seven retained source
archive cohorts and Git recovery evidence unchanged. See
[restore-copy result](artifacts/worktree-cleanup/restore-release-result.json).

Final observation: 975,437,926,400 bytes free on `/workdir`; the entire private recovery
collection `/workdir/openwepp-recovery/20261126-reset-cleanup` occupies
22,920,126,464 allocated bytes (`sudo du -sB1`), including the separate initial
invalid capture and review evidence. The successful capture subdirectory alone
occupies 22,901,485,568 allocated bytes by the same measurement. Compared with the initial free-space observation, this
operation uses approximately 3.93 GB more disk overall because it preserves a
new independent archive of main's unique evidence as well as the retired trees.
No claim of net disk reclamation is made. No external Cargo target, Nix pin,
shared cache or host GC was released. Source-restoration scratch is gone.

**Preservation additions and authorized worktree cleanup: COMPLETE.** Independent
`/root/cleanup_review` accepted the historical preservation and service changes,
exact worktree retirement, and exact scratch release after inspecting the
terminal journals and unchanged recovery identities. Staged whitespace checks,
Python compilation, shell syntax, exact six-file historical byte comparison,
and a disposable missing-worktree removal fixture passed. Production Rust,
Cargo inputs and simulation tests remain at the reconstructed baseline; no
model tests were rerun for these documentary/operational changes. The earlier
baseline correctness result and lint/dependency/runtime holds are unchanged.

Continue development only in `/workdir/openWEPP-ecohydrology-reset`. Keep
`/workdir/openWEPP` for shared Git and original dirty source custody. Keep private
recovery until an explicit retention decision releases it; recovery instructions
are in [RECOVERY.md](artifacts/worktree-cleanup/RECOVERY.md). The former detached
restart and successor paths are retired, and historical links to them require
archive recovery. Installed service bindings now use the reset scripts, with
both timers still enabled/active and original policies intact.
