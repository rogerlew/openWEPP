# Secondary QA and evidence review (preliminary)

Reviewer: `/root/qa_review` (independent of implementation and correctness review). Scope: restart CLI/test ergonomics, evidence reproducibility, negative controls, protected-prefix preservation, and validation selection. This is a live-cut review; no compilation or runtime command was run because the sole source writer has not declared a freeze.

Evidence class: **Static**. Inspected base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d`, the current dirty source/package cut, `review-correctness/review.md`, and `artifacts/live-restart-prefix/`. The retained prefix SHA manifest verifies the checkpoint, marker, day-one sink/manifest, input, and runfile bytes. It does not retain the executed argv/stdout/stderr, an uninterrupted comparison, a resumed day-two artifact, or a final manifest.

## Findings

1. **HIGH — missing end-to-end automated coverage:** `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:118-480`, `crates/openwepp-runner/src/bin/openwepp-cli-hill.rs:131-142`.
   The new public stop/resume protocol is substantial production behavior, but the inspected runner diff contains no test for its argument grammar, stop-after-day-one transaction, fresh-process resume, or failure mapping. The current live CLI artifact is useful smoke evidence only. Add a real-consumer test which runs the CLI in two processes and compares the protected day-one sink and manifest byte-for-byte with an uninterrupted control; compare the resumed day-two sink/manifest and final-manifest semantics where the completing case permits it. Include missing/doubled flags, noncanonical digest, bad marker/checkpoint digest, altered prefix, and retry/crash-boundary controls. This is independently blocking under the package acceptance and the critical restart/publication impact rules.

2. **HIGH — no completing in-domain V2 acceptance case:** `docs/work-packages/20261217-native-snow-restart-001/package.md`, `artifacts/live-restart-prefix/`.
   The sole live scenario intentionally reaches the established day-two `NG-E-003` support failure. Its preserved output contains only committed day-one objects; there is no day-two output or final manifest to compare. It supports fail-closed prefix behavior, not the required completion, publication-equivalence, and recovery claims. Retain it as the snowy failure control, but add the separately predeclared in-domain two-day V2 case and its uninterrupted/stop-resume comparison before a PASS verdict.

3. **HIGH — no retained negative-control or no-replay evidence:** `docs/work-packages/20261217-native-snow-restart-001/artifacts/live-restart-prefix/`, `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:326-337`.
   The marker/prefix hash checks are present statically, but no evidence shows that a changed checkpoint, marker, sink, day manifest, supplied input, or runfile is rejected without emitting/overwriting day two. Nor is there a test-visible day-one execution counter/observer to establish that a resume begins at the next packet rather than merely leaving the old day-one file untouched. Add deterministic mutation cases and a no-replay observer (or equivalent controlled invocation count), retain their command/result records, and assert day-one protected bytes remain unchanged on every rejected resume.

4. **MEDIUM — live execution evidence is not reproducible as retained:** `docs/work-packages/20261217-native-snow-restart-001/artifacts/live-restart-prefix/SHA256SUMS.txt`.
   The SHA list identifies a binary and resulting objects but not the exact two CLI argv values, working directories, exit statuses, stderr carrying the expected typed failure, start/end times, or dirty-diff identity. The package narrative asserts this run, but the artifact alone cannot recreate or independently classify it. Retain compact command transcripts (or a structured result) for uninterrupted, stop, and fresh-process resume arms, binding the binary, inputs, output roots, expected exit/error, and hashes.

5. **HIGH — required critical-scope validation remains unexecuted on this live cut:** affected orchestrator/runner/meteorology crates and package record.
   Restart state, serialization, public CLI, publication, and trust roots are critical under `testing-and-gate-strategy.md` sections 6.2 and 8. Current package evidence names a runner check/focused checks only and records strict Clippy as previously pending; no terminal `cargo fmt`, warnings-denied Clippy, selected component/contract/integration tests, full correctness regression, or `cargo deny check` evidence is retained. Select and run the applicable profiles after a source freeze; record exact commands and results. This finding does not ask for a concurrent build.

## Non-blocking follow-ups

- Keep the CLI help/usage text discoverable for the three supplied-native flags; currently the parser accepts them but the reviewed comment is the only user-facing documentation found in the affected CLI code.
- The staged `transaction`, `sink.stage`, and `manifest.stage` names should be represented in test fixture assertions once the primary review's recovery implementation settles, so cleanup/recovery behavior stays observable.

## Bounded QA disposition

**HOLD.** The retained live prefix verifies useful byte identities and is consistent with the expected day-two typed failure, but it does not yet prove completion, no replay, negative-control integrity, or the required critical validation set. I will recheck only the affected findings at the terminal frozen cut.

## Live-cut recheck

Evidence class: **Static**. I inspected the new `package.md` ledger entry,
`inputs/in-domain-control/`, and the runner tests/source. I did not compile or
run the actively edited source. The new focused test is materially better: it
has a completing two-day V2 fixture, verifies both daily file pairs against an
uninterrupted control, exercises markerless recovery, and rejects a false
caller-supplied digest before day-two publication. These points resolve the
earlier absence of any focused real-consumer coverage, conditional on the
reported test result being retained at the frozen source identity.

### Residual findings

6. **HIGH — interruption test is an in-process returned error, not a process-loss test:** `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:526-528,567-570,1979-2021`.
   Each of the three “interruption” hooks returns a normal
   `HillslopeCliError` from the same process; recovery then invokes the runner
   again in that same test process. It does not kill a child process or prove
   that the persisted state survives process loss without stack unwinding.
   The live CLI record exercises a deliberate stop/new process but none of
   these crash boundaries. Add a subprocess/process-exit test (or a retained
   CLI process-kill evidence arm) for post-stage, post-sink-link, and
   pre-marker states, then restart in a distinct process.

7. **HIGH — the claimed no-replay test has no replay observer:** `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:1979-2021`.
   `supplied_v2_interruption_boundaries_recover_from_transaction_without_replay`
   asserts that day-one/day-two files and the final manifest exist after
   recovery, but neither records day-one bytes before recovery nor observes
   executor/day-packet invocations. Its name consequently claims more than
   the assertions establish. Add a test-only day ordinal/call counter (or
   equivalent trace) and assert resume invokes only day two; also compare the
   pre-recovery day-one pair byte-for-byte after every boundary recovery.

8. **HIGH — mutation suite covers only a wrong external digest, not custody tampering:** `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:1946-1977`.
   The new negative test supplies `00…00` while leaving all custody files
   unchanged. It does not cover a changed checkpoint with its newly computed
   caller digest, an altered marker/context, altered staged transaction,
   sink, manifest, runfile, or supplied document. Add these mutations and
   assert the expected typed rejection, no day-two/final-manifest emission,
   and unchanged protected day-one bytes. This remains necessary even while
   the primary reviewer owns exact-prefix/optical binding correctness.

9. **MEDIUM — completing CLI evidence is summarized but not retained as an independently reproducible result:** `docs/work-packages/20261217-native-snow-restart-001/package.md` (08:02Z ledger entry), `docs/work-packages/20261217-native-snow-restart-001/inputs/in-domain-control/`.
   The ledger gives abbreviated hashes and a binary hash, but the package has
   no retained command/result record, copied output pairs, full hashes,
   manifests, stderr/exit status, or clean/dirty source identity for the
   uninterrupted and stop/new-process/resume dry-control arms. The new input
   alone is not execution evidence. Preserve a compact transcript plus
   SHA-256 manifest for both arms and the final manifests, explicitly listing
   allowed invocation/path differences.

10. **HIGH — terminal validation remains pending:** affected runner,
orchestrator, meteorology, CLI, and contracts. The ledger still declares the
critical full regression, strict Clippy, and reviewer fix verification open;
the stated broad native-ground test selection also has a current failure.
After a source freeze, record applicable fmt, warnings-denied Clippy,
component/contract/integration tests, full correctness regression, and deny
results against the exact final cut. Do not classify the focused runner result
as closure evidence for this critical change.

### Recheck disposition

**HOLD.** The completing mechanics case and focused coverage are promising,
but the interruption/no-replay assertions and retained CLI evidence remain
insufficient, in addition to the open correctness and terminal-validation
work.

## Abort-matrix and retained-evidence recheck

Evidence class: **Static + Ran (artifact integrity only)**. I did not build or
execute the live source. I inspected the seven-boundary subprocess-abort test
and ran `sha256sum -c` against the retained dry-control list. The child path
uses `std::process::abort()` after the flushed checkpoint-ready stderr receipt;
the parent extracts its digest and starts a distinct resume child. That closes
the former returned-error/process-loss gap. The observer establishes that the
two child executions enter daily packets at `(day 0, clock 0)` then `(day 1,
clock 48)`.

### Residual mandatory findings

11. **CRITICAL — retained completing comparison uses different binaries for its two arms:** `artifacts/dry-cli-control/*/output/openwepp_hillslope_run_manifest.json`.
   The uninterrupted final manifest identifies binary SHA-256
   `7bf79052eaba30dbf2c47dbec96c3a54099456bd9f72fb20acc96a9cd1fd785b`,
   while the stop/resume final manifest identifies
   `b692ea808441b062243fa6a52207819595f476af0aafd07e9c76b128591028c1`.
   Both source manifests name the same base commit, but this is a dirty-cut
   package and the binary is a claim-relevant execution input. The byte-equal
   outputs therefore do not establish exact-cut uninterrupted-versus-resume
   equivalence. Rebuild/freeze one identified binary and rerun *both* arms
   with it; retain the shared binary identity in the command/result evidence.

12. **HIGH — dry-control SHA evidence presently fails verification:** `artifacts/dry-cli-control/SHA256SUMS.txt`.
   `sha256sum -c` reports that every payload is OK but the list's first,
   self-referential entry fails: it records the empty-file SHA-256
   `e3b0…b855` for a nonempty `SHA256SUMS.txt`. Remove the self-entry or use a
   separately named, non-self-referential checksum receipt, then retain the
   successful verification result. A failed manifest cannot support the
   publication-equivalence claim.

13. **HIGH — abort matrix asserts recovery completion, not exact recovery equivalence:** `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:2264-2333`.
   For each abort state the test asserts the resumed child succeeds and that
   day-one/day-two files exist. It does not preserve day-one bytes at the
   abort point, nor compare either resumed daily pair/final manifest semantics
   to a single uninterrupted control. Extend each boundary row to assert the
   protected pre-resume pair remains byte-identical and the completed pair
   plus permitted final-manifest differences match a common baseline.

14. **MEDIUM — observer proves daily packet selection but not single endpoint/receipt consumption:** `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:560-568,1032-1046,2322-2325`.
   The observer is placed immediately before `run_supplied_native_v2_daily_packet`,
   so `day_index=1/clock=48` is good no-day-zero replay evidence. It cannot
   observe whether restore/requalification consumes the committed endpoint or
   receipt more than once. Add a narrowly scoped test-only consumption/arrival
   observer (or an equivalent exact count on the endpoint receipt) and assert
   once in the first child, zero on restore, and only new day-two consumption
   after resume. This is complementary to the correctness review's lineage
   comparison.

15. **MEDIUM — stop-arm invocation/result is still not retained:** `artifacts/dry-cli-control/`.
   The uninterrupted and resume final manifests retain their argv, but the
   successful stop-after-commit arm has no final manifest and no retained
   command/exit/stderr receipt. Preserve its exact argv, successful exit, the
   flushed checkpoint-ready receipt and checkpoint digest in the same durable
   evidence record.

### Current bounded disposition

**HOLD.** The true child-abort/fresh-child-resume mechanism and daily no-replay
observer are now substantively appropriate. Items 11–13 are required to make
the completing mechanics evidence admissible; item 14 is the remaining
granularity guard. Snowy physical completion remains separately HOLD.

## Final frozen-source QA fix verification

Reviewer: `/root/qa_review`, same independent QA reviewer. Reviewed frozen
source identity: base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` plus dirty
diff SHA-256 `e2a7f6e30531b2ec098ea80f504443a5b3d2440197152c8a5c2c78baed01ffb2`
(`artifacts/validation/source.json`, 2026-12-18T08:53:33Z). Evidence class:
**Static + inspected Ran logs**; I did not execute commands because the
orchestrator owns the running terminal gates and common-binary CLI rerun.

### Fix verification

- **Finding 6 (actual process loss): fixed statically and by inspected focused
  run.** `supplied_v2_subprocess_abort_preserves_prefix_and_resumes_without_replay`
  starts a child test binary, reaches all seven boundaries with
  `std::process::abort()`, parses the pre-envelope flushed checkpoint receipt
  from parent-captured stderr, then starts a distinct resume child. The
  inspected `focused-abort-matrix.log` reports PASS.
- **Findings 7 and 13 (no replay/protected prefix/exact recovery): fixed
  statically and by inspected focused run.** Every abort row captures existing
  day bytes, requires those bytes unchanged after resume, compares all daily
  result/manifest bytes against one uninterrupted control, and compares the
  allowed final-manifest semantic fields. The test-only observer requires the
  exact `day 0 / clock 0`, `day 1 / clock 48` sequence.
- **Finding 14 (endpoint consumption granularity): fixed statically.** The
  post-success observer now records endpoint clocks 47 and 95 exactly once;
  the abort test requires the complete four-line daily/endpoint trace. This
  demonstrates no re-execution of the committed endpoint in the resume child.
- **Findings 8 and 3 (negative custody and protected-prefix controls): fixed
  statically and by inspected focused runs.** The checkpoint table covers
  schema, cursor, area binding, profile/stress, optical seal, receipt
  inventory and consumer bytes, with a resealed caller/marker digest; separate
  cases cover changed future input, poisoned markerless stage and marker
  symlink. Each asserts no day-two/final publication and preserved day one.
  `focused-custody-mutations.log` and `focused-negative-paths.log` report PASS.
- **Legacy V1 Direct/RME compatibility: fixed statically and by inspected
  focused run.** A raw base-captured V1 consumer wire (SHA-256
  `57181f…1623`, with provenance retained under `artifacts/legacy-v1/`) is
  inserted into the real Direct outer checkpoint, restored through
  `restore_first_midnight`, and continued through day two to equal the
  uninterrupted owner/custody. `focused-v1-rme-restore.log` reports PASS.

### Remaining evidence conditions (not source defects)

1. **HIGH — frozen common-binary CLI evidence remains pending.** The earlier
   dry-control arms used different binaries and its checksum receipt had a
   self-entry failure. A new run must use one frozen binary for uninterrupted,
   stop, and fresh-process-resume arms; retain stop argv/exit/flushed receipt,
   full output hashes, and a successful non-self-referential checksum check.
2. **HIGH — terminal critical validation remains pending.** The package must
   retain results of the selected full workspace/contract/authority checks,
   fmt, strict Clippy, doctests, deny, and full correctness regression against
   this exact frozen diff before mechanics closure. Focused logs do not replace
   those commands.

### QA verdict

**Mechanics source/test QA PASS, conditional on the two retained terminal
evidence items above.** No additional QA source finding remains from the
previous review. The snowy d8 result remains **HOLD**: this dry completing
mechanics control does not establish a completed snowy trajectory or remove
the documented generic-cold support failure.

## Final-hardening frozen-cut recheck

Reviewed source seal: base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` plus
diff SHA-256 `5ea2a782cfbea4e3a2d7946cebf15f9add1fb3f4c755a290a6a5c7dd73518d65`
at 2026-12-18T09:48:09Z (`artifacts/validation-final/source.json`). Evidence
class: **Static + inspected Ran focused result**. I did not run commands while
the orchestrator's final validation batch is in progress.

- **Canonical semantic mutation coverage: verified.** The raw-byte matrix
  preserves DTO field order, re-seals the marker/digest, and exercises schema,
  cursor, area, context ordinal, receipt inventory, hydraulic profile,
  consumed-history lineage, plant stress, optical seal, and calorically
  inconsistent consumer state. Each asserts its named guard and no day-two or
  final-manifest write. The inspected
  `focused-canonical-semantic-mutations-freeze-2.log` reports the test PASS
  and workspace warnings-denied Clippy PASS.
- **Retry/finalization/replay hardening: verified statically.** Ordinary
  publication again rejects orphan pairs; the separately named authenticated
  recovery route is the only orphan-recovery entry. Resume rejects an already
  present regular final manifest before frame/solver work. Focused tests cover
  final-stage/install failure then one exact retry and reject a completed
  resume replay without rewriting output.

No additional QA source/test finding was identified at this frozen cut.

### Still pending before unconditional mechanics QA PASS

1. The orchestrator-owned `validation-final` batch must finish and retain
   successful exact-seal results for all selected full critical checks. The
   earlier 3,022/1/41 full-run receipt is a prior-cut failure and cannot be
   reused as success.
2. Retain the rebuilt, single-binary CLI uninterrupted/stop/fresh-resume
   evidence with a passing non-self-referential checksum receipt and stop-arm
   argv/exit/checkpoint-ready receipt.

The snowy d8 completion remains independently **HOLD**.

## Terminal evidence verification and bounded disposition

Evidence class: **Ran + Static**. Rechecked terminal artifacts bound to the
final frozen source seal, base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d`
plus diff SHA-256
`5ea2a782cfbea4e3a2d7946cebf15f9add1fb3f4c755a290a6a5c7dd73518d65`.

### Findings

No new mechanics QA finding.

`validation-final` records exit 0 for whitespace, science admission,
authority anti-evasion, format, workspace warnings-denied Clippy, doctests,
auth11, release build, required exposure/unit checks, and full nextest. The
full run reports **3,025 passed, 41 skipped** in 1294.566 s.

The one-binary CLI evidence is complete and integrity-checked. Every dry and
snow arm identifies binary SHA-256
`1072eaf9dc736b5f0cbacd06b775e698162eac6ba8fdb2c16a284b34a1608ef9`.
The retained argv/results include successful dry uninterrupted/stop/resume,
expected completed-replay rejection, and expected snowy uninterrupted/resumed
typed failures. The comparison reports byte-identical daily outputs and
unchanged day one for both scenarios; dry completes and snowy does not. I ran
`sha256sum -c` from `artifacts/final-cli/`: every listed artifact passed, with
no self-referential list entry. Stop receipts retain the trusted checkpoint
digest and committed cursor.

`cargo deny check` exits 1. Its reported dependency **advisory/yank** findings
remain the package's named inherited adoption/security holds; bans, licenses,
and sources pass. They are not cleared or misrepresented as passing by this
restart evidence.

### Final bounded QA disposition

**PASS — supplied native V2 restart mechanics, CLI ergonomics, publication
recovery, no-replay controls, mutation coverage, and retained evidence.**

**HOLD — snowy scientific completion.** The frozen snowy input still reaches
the retained day-two generic-cold support failure; restart behavior proves its
prefix and fail-closed repeatability, not a complete snowy trajectory.

**HOLD — adoption/security dependency disposition.** The ten inherited
`cargo deny` advisory/yank holds remain outside this mechanics correction and
require their named owning follow-up before an unconditional package/release
security claim.
