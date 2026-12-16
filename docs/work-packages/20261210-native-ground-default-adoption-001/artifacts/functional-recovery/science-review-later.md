# Same-reviewer bounded science authority record

Reviewer identity: `/root/a_science_review` (independent primary scientific/correctness reviewer)
Repository: `/workdir/openWEPP-ecohydrology-reset`
Base revision for every recorded comparison: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Evidence class: Static only; no Cargo/runtime execution

Source scopes:

- Scientific authority: `docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md`, `SC-NATIVEGROUND-001.md`, and `SC-PLANT-001.md` only.
- CLI bridge authority: `docs/specifications/subsystems/runner/openwepp-hillslope-cli-specification.md` only.
- No production, contract, package, or configuration edits were made by this reviewer. This file is the explicitly authorized evidence artifact.

The following four responses are retained verbatim.

## Correction 4 scientific-contract HOLD

Static correction-4 review — **HOLD on three narrow fixes**

Review window: `2026-12-16T00:37:41Z`–`2026-12-16T00:38:14Z`
Base: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Scoped diff SHA-256: `2eb2778350e6e99baf144081d1ffa33f4f6672c97a560c30f0e135190322f479`
No edits or Cargo execution.

## Findings

1. **HIGH — Several positive Direct domains still omit `WB11_ZERO_THRESHOLD`.**
   `SC-NATIVEPARAM-001.md:271-283` still uses plain `>0` for:

   - layer `depth_m`, `field_capacity_theta_1`, `coca_1`, and `porosity_1`;
   - subsurface `slope_length_m`, `lateral_anisotropy_ratio_1`, `soil_depth_m`, `drain_spacing_m`, and `drain_diameter_m`.

   `validate_layers` and `validate_subsurface_inputs` pass these through `validate_positive`/`validate_positive_fraction`, which require `value > WB11_ZERO_THRESHOLD`. The current grammar therefore admits values that the existing Direct seam rejects.

   Required fix: replace those lower bounds with `>WB11_ZERO_THRESHOLD`. Retaining the contract’s stricter physical upper bounds of one is acceptable.

2. **MEDIUM — External-ingress `receiver_lineage` is not an actual retained field.**
   `SC-NATIVEGROUND-001.md:1765-1768` requires both donor and receiver lineage. Existing `NativeGroundLiquidTransfer::ExternalIngress` carries `donor_lineage` and `receiver_layer`, but no receiver-lineage string.

   Required fix: remove `receiver_lineage` from the external-ingress variant. `receiver_layer` is its receiver identity. Keep both lineages for internal edges and donor/receiver lineage plus sink for external egress.

3. **MEDIUM — Public telemetry removal was not completed in the prose.**
   `SC-NATIVEGROUND-001.md:1671-1677` still says the public diagnostic custody includes capacity contacts and accepted steps and that contacts are published separately. The exhaustive grammar intentionally contains neither. Line 1715 also refers ambiguously to duplicate contacts.

   Required fix: state that capacity contacts and accepted-step telemetry remain only in the in-process receipt/validation and are not public sink fields. Clarify line 1715 accordingly.

## Closed

Trace is fixed false; conditional restrictive-layer and boundary-height guards are explicit; `Edge` now distinguishes internal sources and external sinks; Plant is reconstructable as a non-additive subset; snow contact is explicitly zero; interval identity is exact; and `ColumnState` is correctly identified as a balance snapshot with litter capacity state.

The TOML pointer/CLI/runfile intake join remains future implementation authority and was not treated as implemented or qualified.

**Verdict: HOLD only for findings 1–3.**

## Correction 5 scientific-contract PASS

Static correction-5 disposition — **PASS**

Review window: `2026-12-16T00:39:24Z`–`2026-12-16T00:39:29Z`
Base: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Scoped diff SHA-256: `d0516ab5ad32ad7560d28c68aff92e4bc99c54115ef5a5ab40171d8c58458e6a`

No remaining scientific-contract blocker found in the three-contract scope.

Verified:

- All identified Direct positive domains now use `WB11_ZERO_THRESHOLD=1e-12` with units inherited per field.
- Forcing temperature and humidity domains match `validate_pretrial`.
- Request tracing is deterministically false.
- External ingress no longer invents receiver lineage.
- Edge variants retain the actual source/sink and lineage topology needed for reconstruction and Plant exclusion.
- Public sink prose and grammar consistently exclude capacity-contact certificates and accepted-step telemetry while preserving in-process validation.
- Conductive face pairs are distinguished from external transfers and cannot be double-counted.
- Snow contact remains explicitly zero in the bounded snow-free domain.
- Prior accepted warm-start, chronology, conservation, ownership, plant-free, BEI, and calibration restrictions remain intact.
- `git diff --check` passed.

This is a bounded static contract approval only. It provides no Rust implementation, runtime, comparator, default-activation, CLI/runfile, or source-qualification evidence. The separate TOML-pointer intake specification remains outside this disposition.

## Initial CLI bridge HOLD

Static CLI bridge review — **HOLD**

Review window: `2026-12-16T00:39:53Z`–`2026-12-16T00:40:45Z`
Base: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Scoped diff SHA-256: `1f0df70ac9938c3ec4432504546c1f1e5309f3d45648945a9be5cfb1f6da8d87`
No edits or Cargo execution.

## Findings

1. **HIGH — Existing run-level output invariants contradict the new per-day native transaction.**
   Locations: CLI specification lines 63–88, 105–106, 265–290, and invariants `RUNNER-HILL-INV-003`/`014`.

   The native branch forbids pass/loss and commits successful days independently, retaining earlier days after later failure. Unqualified existing authority still:

   - requires pass/loss for every run;
   - requires the run manifest to checksum pass/loss;
   - treats all requested outputs as one rollback-safe set.

   Required fix: explicitly scope pass/loss and whole-output-set requirements to the existing non-native branch. Define native behavior in the manifest section and invariant table: each day is its own rollback-safe result/manifest set; the required completed-run provenance manifest, if retained, checksums all committed native day artifacts rather than pass/loss and is not a day commit marker. Its failure must not invalidate or erase previously committed days.

2. **HIGH — Day publication is not yet fully bound to scientific owner/cursor commit and identical retry.**
   Location: lines 139–148.

   Current text defines filesystem staging but does not explicitly require:

   - owner/cursor/sink candidate commit only after successful day-manifest publication;
   - rollback of that candidate on result or manifest publication failure;
   - acceptance of an already committed byte-identical result/valid manifest as the prior sealed sink;
   - rejection of unequal, incomplete, orphaned, or invalid-marker targets;
   - an exact manifest schema and immutable input snapshot identity.

   Root’s accepted correction addresses the required manifest content and input custody: versioned schema, run/lane/day identity, sink filename and exact SHA-256, supplied-JSON SHA-256, runfile SHA-256, original pointer string, one immutable input snapshot, and pre-day digest checks. The text must also explicitly couple manifest-last success to the native owner/cursor transaction and state the identical-retry predicate.

## Accepted portions

The exclusive TOML selector, retained v1 schema/run-name/metric requirements, runfile-relative path semantics, prohibition of legacy inputs/outputs and discovery, absence of dummy/default substitution, deterministic native output path, and prohibition on RME diagnostic routing are consistent with the three approved scientific contracts.

**Verdict: HOLD until findings 1–2 are written into the CLI specification.** This is static authority review only; no implementation or default qualification is inferred.

## Final CLI bridge verification

Static CLI bridge correction verification — **PASS**

Review window: `2026-12-16T00:42:06Z`–`2026-12-16T00:42:24Z`
Base: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Scoped diff SHA-256: `9e03e6fcd2bb40906ce7586664bca54a79674fe94fdaa9d954011306dc81c35f`

No remaining blocker found in the bounded CLI bridge scope.

Verified:

- Existing required soil/management/slope/climate and pass/loss surfaces are explicitly non-native only.
- `RUNNER-HILL-INV-003` and `RUNNER-HILL-INV-014` now distinguish non-native whole-run publication from native per-day publication.
- The final native run provenance manifest covers every committed day result and day manifest, includes the runfile and supplied-JSON snapshot digests, is not a day commit marker, and cannot erase prior committed days on failure.
- The per-day manifest has a closed versioned grammar binding run/lane/day/date, adjacent sink filename, exact raw sink SHA-256, supplied-JSON SHA-256, runfile SHA-256, and the original TOML pointer string.
- Runfile and supplied JSON are read as immutable raw-byte snapshots before owner installation and rechecked before every day or restart; relative paths retain the original source-runfile base.
- Result publication uses atomic create-if-absent, the manifest is published last, and candidate owner/cursor/sink installation follows successful manifest publication.
- Failed publication discards the candidate and only removes files created by that attempt; earlier committed days and unrelated files remain unchanged.
- Identical retry requires valid regular files, exact manifest identities and input digests, matching sink digest, and byte equality to the candidate. Orphaned, partial, symlink, corrupt, unequal, or invalid-marker targets reject without overwrite.
- Native top-level/input/output keys exclude legacy control, sidecar, WAT/PASS, and RME diagnostic-selection leakage.
- `git diff --check` passed.

This is static authority approval only. It provides no implementation, runtime, test, comparator, default-activation, or source-qualification evidence. The previously recorded three-contract scientific PASS is reused unchanged.
