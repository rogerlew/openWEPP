# QA / evidence initial review

Reviewer: `/root/qa`, independent of the source author and science/design
advisers. Scope: the current working cut for the native snow bare-return
package, its prepared terminal validation, evidence/protocol custody and
developer-facing test/gate posture. This is an initial review; it is not a
review of a future completed implementation.

**Static:** inspected the package acceptance and active record, the accepted
correctness review/fix check, current Rust transition seam and expected-red
test, frozen response and independent-audit protocols, the prepared validation
script, and current worktree identity. **Ran:** no heavy command, capture,
Rust test, or end-to-end workflow. Supplied logs/results were inspected only;
they are not reviewer-run evidence.

## Findings

1. **High — terminal-validation source freeze does not cover the candidate it
   will build.** `artifacts/validation/run.sh:20-22,41-46` records/compares
   only `HEAD`, `git diff`, and `git diff --cached`. Those commands omit
   untracked files. The current candidate has both untracked production inputs:
   `crates/openwepp-hillslope-orchestrator/src/native_ground/common_node.rs`
   and `crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v3.bin`.
   Consequently a source-freeze PASS could be reported while the compiled
   common-node implementation or embedded response asset changes during the
   run, and the retained diff cannot reconstruct the tested candidate. This
   violates the package's exact source/build/asset custody requirement and
   invalidates reuse of terminal evidence.

   Required fix before final validation: commit/stage the complete candidate
   before the frozen run, or extend the script to snapshot and compare
   `git status --porcelain=v1 -uall` plus a deterministic manifest (paths and
   SHA-256) of every untracked source/asset used by the build, before and after
   every claimed frozen gate. Retain that manifest with the binary hash and
   make a mutation of `common_node.rs` or `cold_raw_basis_v3.bin` fail the
   freeze check. Re-run every source-coupled gate after the custody fix.

2. **High — no final admission evidence exists for the new response asset or
   positive-duration common-node path.** The current seam localizes/projects
   contact then deliberately returns `Unsupported("ordinary unresolved
   common-node response")` at
   `resolved/solver.rs:1963-1995`; its sole visible regression test at
   `:3979-4009` asserts that pre-implementation outcome. The retained
   order-16/order-32 limited four-state comparison and raw captures are not
   the frozen full-envelope qualification: dense 77-mass order-32 capture is
   still active, the solar script has only a smoke result, and the package
   reports no accepted independent event/trajectory. Thus the embedded V3
   asset is not yet admissible and the eight reported focused tests cannot
   demonstrate production behavior, V4 publication, or restart custody.

   Required verification after implementation: retain the accepted dense and
   complete thermal/solar/angular/interpolation/omission qualification with
   raw-to-prepared independent reconstruction; execute the authority-vector
   set (above/equal/below support, no crossing, interior/exact endpoint,
   competing boundary, rollback and conservation); then run uninterrupted and
   fresh-process resumed 96-clock snowy arms, dry control, late-failure/retry
   and completed-replay checks against frozen source/asset identity. Verify
   V1/V2/V3 byte preservation and V4 grammar/unknown-field poison/checkpoint
   custody using actual emitted V4 output, not just contract text.

3. **High — critical required gates and independent proof remain NOT RUN.**
   The package requires the critical terminal set, but
   `artifacts/validation/run.sh` is explicitly not run and its early
   admission/exposure/unit logs are not terminal results. No current evidence
   covers strict workspace Clippy, fmt, doctests, auth11/anti-evasion, physical
   contracts, full workspace correctness, deny, release build, or exact-head
   freeze. The independent audit protocol itself correctly says a 96-clock
   reference needs both independent arms through clock 95; neither accepted
   result exists. These are acceptance requirements, not deferrable follow-up.

   Required verification: after a stable substantive cut and the custody fix,
   execute and retain the script's applicable checks (record `cargo deny` as
   N/A only if dependency inputs are unchanged under the testing strategy),
   plus the package's Direct/CLI/restart evidence. The independent audit must
   report its own event/state/ledger operands and both arms to clock 95; it may
   not use production trajectory, checkpoint, or published-state seeds.

## Non-blocking debt / follow-ups

- The expected-red test comment calls itself “pre-localizer” although the
  current cut has a localizer. Rename it when replacing the typed-error test so
  the test describes its actual assertion; keep the new behavioral vectors
  separate and readable rather than overloading this one fixture.
- Do not treat raw diagnostics outside the prepared `265 K..Tf` support as
  expanded fit admission. The stated typed unsupported behavior below 265 K
  and the narrowed qualifier are coherent; final tests should make that bound
  explicit.
- Re-review this QA scope after the common-node implementation, asset
  qualification, V4/restart tests, and terminal evidence are stable. The
  correctness reviewer’s bounded authority acceptance is respected, but does
  not close these QA/evidence obligations.

## Bounded verdict

**Ready for implementation only, with finding 1 fixed before any evidence is
called frozen or reusable. Not ready for final acceptance.** The current
authority/custody correction check permits bounded implementation; it does not
establish an admitted response asset, successful continuation, schema/restart
behavior, independent trajectory, or required critical gates. Final QA PASS
requires same-reviewer fix verification against the stable final diff.

## Same-reviewer verification — source-freeze correction

Scope is only finding 1. **Static:** the amended validation script inventories
untracked `crates`, `tests`, and the active package's `artifacts/*golden.json`
compile inputs before it dispatches a gate, requires staging, and compares the
same inventory after the run. Once staged, the base-to-worktree and index
binary diffs retain the new module, V3 asset, and fixture bytes. This covers
the compile-time `include_str!` goldens in `raw_optics.rs:1517,1529`, including
the additional spectral-64 fixture present in the inventory.

**Ran:** `bash artifacts/validation/run.sh
artifacts/review-qa/freeze-refusal-golden` — expected exit **2** before any
gate. `untracked-build-inputs.before` lists the common-node module, V3 asset,
thermal, solar, and spectral-64 golden JSON files; no `whitespace.command` was
created. The refusal therefore occurs before a gate can consume an
unrecoverable untracked compile input.

**Verified — finding 1 fixed for the known candidate build inputs.** Before a
real terminal run, stage the complete candidate and perform the required final
manual `include_str!` inventory/diff reconciliation; this bounded verification
does not execute or pass any terminal gate and does not alter the overall HOLD.
