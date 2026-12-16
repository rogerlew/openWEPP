# Later QA review evidence

Reviewer: `/root/a_qa_review` (independent QA/evidence review)
Scope source: base `32686c3b`; frozen worktree drafts under
`docs/specifications/science-contracts/contracts/{SC-NATIVEPARAM-001.md,SC-NATIVEGROUND-001.md,SC-PLANT-001.md}` and, where named below,
`docs/specifications/subsystems/runner/openwepp-hillslope-cli-specification.md`.

No runtime/Cargo execution was performed in these reviews.

## Correction 4 verification

Static verification — 2026-12-16T00:37:46Z to 2026-12-16T00:37:51Z. No runtime/Cargo execution; `git diff --check` passes.

**PASS for the requested correction.** The prior `request_id` ambiguity is resolved: `HourlyDiagnostic.interval_id` must equal its same-index request/receipt and the deterministic `24*d+h+1` identity law. Edge variants now constrain source/sink/lineage and debit-credit endpoints. The draft also explicitly fixes `trace:false`, warm-start zero-ice/frozen-state exclusion, capacity snapshot state, zero snow-contact publication, and excludes solver-internal contacts/steps from public sink output while retaining validation custody.

No runtime/default acceptance is implied.

Open pre-implementation item: record/amend one concrete TOML-pointer JSON intake integration. It is not supplied by this contract-only correction and must not be silently inferred during implementation.

## Initial CLI bridge review

Static review — 2026-12-16T00:39:51Z. No runtime/Cargo execution; diff formatting passes.

**P1 — native CLI intake/manifest lacks immutable input-byte identity and an executable commit-marker schema.**
[openwepp-hillslope-cli-specification.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/subsystems/runner/openwepp-hillslope-cli-specification.md:832) makes the per-day manifest the sole commit marker, but does not define its schema, digest algorithm/covered bytes, or bind it to the exact supplied JSON bytes. A supplied JSON file can change after an earlier day commits while retaining `run_id` and identities; a subsequent day could then be accepted under the same ostensibly immutable run. Likewise, “conflicting targets reject” does not define an identical-retry manifest verification path.

Required correction before implementation:

- Define a versioned manifest grammar containing run/lane/day identity, native-sink filename, exact sink-byte SHA-256, and whole supplied-JSON-byte SHA-256 (plus the preserved runfile-relative pointer for provenance).
- Read/validate the input bytes once; require the same digest before every later day/restart and reject alteration.
- Define recovery: no valid manifest means no committed day; an existing manifest retries only if all identities and digests exactly match; otherwise reject without overwrite.

The bridge otherwise adequately provides one explicit TOML pointer, exclusive native inputs/outputs, no diagnostic selector, native-only output directory, and per-day staged publication. The latest contract changes remain within prior bounded QA acceptance. This is not runtime/default acceptance.

## Final CLI bridge verification

Static verification — 2026-12-16T00:42:11Z to 2026-12-16T00:42:15Z. No runtime/Cargo execution; `git diff --check` passes.

**PASS (bounded static QA).** The frozen CLI bridge now defines the versioned per-day manifest and SHA-256 coverage for sink, supplied JSON, and runfile bytes; snapshots and rechecks both input files before each day/restart; defines manifest-last commit, orphan/conflict rejection, and byte-identical retry semantics. Native top-level keys are exact, excluding `interception_biomass_mode` and all other legacy controls. Supervised handoff retains both the literal pointer and original runfile parent for relative resolution. The final provenance manifest is scoped to committed native artifacts and cannot act as a day commit marker.

This closes the initial CLI P1 and the subsequent root concerns. It is static specification evidence only: no parser/API/runtime implementation, acceptance run, default activation, or release qualification is claimed.

## Lifecycle adoption verification

Static review — 2026-12-16T00:44:47Z to 2026-12-16T00:44:55Z. No runtime/Cargo execution.

**P2 — lifecycle wording remains internally contradictory.** The added authority is labeled adopted in the section headings, front-matter versions/review dates, BEI rows, and CLI branch, but [SC-NATIVEPARAM-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md:316) and [SC-NATIVEGROUND-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1803) still label their enforcement tables `Draft invariant`; the PARAM v15 change-log entry likewise says `Drafted` at line 831. Rename these current-authority labels to `Adopted invariant` and state the v15 adoption in the change log. This is lifecycle/documentation consistency only; it does not reopen the previously accepted DTO, guard, or scientific content, nor imply runtime/default qualification.

### Same-reviewer fix verification

Static verification — 2026-12-16T00:45:47Z. **PASS.** Both enforcement tables now use `Adopted invariant`, and the PARAM v15 change log records adopted static authority. `git diff --check` passes for the corrected contracts. No substantive authority, DTO, guard, runtime, or default-qualification claim changed.
