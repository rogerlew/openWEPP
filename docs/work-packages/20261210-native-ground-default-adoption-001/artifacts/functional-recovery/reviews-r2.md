# Milestone A authority correction: original independent responses

## /root/a_qa_review

Static fix verification — 2026-12-16T00:21:40Z to 2026-12-16T00:22:00Z. No runtime/Cargo commands run.

**PASS (bounded static QA).** My QA1–QA3 blockers are resolved:

- `SuppliedNativeGroundRunV1` now defines strict DTO grammar, UTC epoch/date/clock and interval succession, complete request/receipt identity envelope, rain consistency, explicit error surface, and pre-mutation rejection vectors in [SC-NATIVEPARAM-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md:142).
- `NativeDailySinkV1` now has sink identity/versioning, unit/area/time/sign semantics, authoritative versus diagnostic operands, uncancelled closure equations/scales/tolerances, atomic retry/rollback semantics, and relevant positive/negative vectors in [SC-NATIVEGROUND-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1637).
- `plant_free_v1` now binds exact date/support/binding, complete-zero state/operations/tissues/demand, sealed `Ws=1` carry, and direct negative vectors in [SC-PLANT-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-PLANT-001.md:382).
- New BEI entries correctly use `unpromoted-binding` and `flagged-binding-addition`, with draft/non-adoption explicit.
- `git diff --check` passed for the three contracts.

No runtime/default/qualification acceptance is implied. Remaining evidence is intentionally absent: implementation, contract-derived tests, execution/gate evidence, and acceptance runs.

## /root/a_science_review

Static re-review — **HOLD**

Review window: `2026-12-16T00:21:13Z`–`2026-12-16T00:24:14Z`
Base: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Frozen scoped diff SHA-256: `b68b21702cc0cdee139d8333ab0bfa51812748cf7bb116dc2d47b7f44d36edef`
No edits or Cargo/runtime execution performed.

## Findings

1. **HIGH — The hydraulic DTO still cannot instantiate or exactly reconcile the existing Direct hydraulic state.**
   Locations: `SC-NATIVEPARAM-001.md:176-203`; `direct_runtime/subsurface.rs:953-967`; `direct_runtime/03_executor.rs:3220-3253`.

   Evidence:

   - The contract says each layer has “exactly” the fields at lines 178–180, but `theta_m` is outside that exact list, and `frozen_depth_m` plus `frozen_water_m` are absent entirely. All three are required members of `DirectSubsurfaceLayerInputs` and `DirectSubsurfaceLayerState`.
   - Saying soil ice is derived through native inversion does not define the required projection from native liquid/ice mass in `kg m^-2` into Direct `theta_m`, `frozen_water_m`, and `frozen_depth_m` in metres.
   - The contract requires `upper_limit_m=(porosity_1-residual_theta_1)*depth_m`. Existing admission deliberately computes `porosity*depth-residual_theta*depth`, with an explicit warning that reassociation changes bits. A valid contract value can therefore be rejected by the existing bitwise admission.
   - “Rejects initial hydraulic/native water mismatch” is not executable without exact equations and arithmetic order.

   Required fix: enumerate all Direct layer fields and define the exact canonical native-phase-to-Direct projection, units, admissible frozen geometry, and arithmetic order. Use the existing upper-limit operation order verbatim. Define whether values are supplied and checked or receiver-derived; do not permit a default-zero frozen state.

2. **HIGH — The claimed closed JSON grammar remains incomplete.**
   Locations: `SC-NATIVEPARAM-001.md:142-225`; `SC-PLANT-001.md:382`; `SC-NATIVEGROUND-001.md:1638-1675`.

   Evidence:

   - `additionalProperties:false` cannot be implemented from the current prose because nested grammars remain unspecified, including `initial.binding`, `provenance`, `forcing_source`, `wb14`, and parts of the root-demand/day objects.
   - The plant-free invariant names semantic categories such as “all crop/growth projection fields” rather than the concrete property names, types, nesting, and units accepted by the parser.
   - `NativeDailySinkV1` has no exhaustive top-level/nested property grammar or vector object schemas despite also claiming `additionalProperties:false`.

   Required fix: provide a complete versioned JSON schema or an equivalent exhaustive grammar for every nested object, including exact property names, scalar types, units, enum spellings, domains, array cardinalities, and identity fields. A reference to an existing type is sufficient only if its exact serialized representation is named and version-bound.

3. **HIGH — Sink energy classification still permits double counting, and scale operands are not exact.**
   Locations: `SC-NATIVEGROUND-001.md:1653-1701`; `direct_runtime/00_core_frames.rs:601-610,659-713,917-955`; `native_ground.rs:4808-4811`.

   Evidence:

   - The contract classifies vapor energy and liquid/ice energy as authoritative external operands. Existing native closure establishes `vapor_energy == liquid_energy + ice_energy`; the daily residual intentionally uses the liquid/ice components and excludes the aggregate vapor-energy fields.
   - Publishing all three as authoritative without declaring vapor energy a derived, non-additive diagnostic permits an implementation or consumer to count the same transfer twice.
   - `S_M/S_W/S_I/S_H` are described as containing “all listed” or “every” gross operand. That is ambiguous about WB14/floor partitions, aggregate vapor energy, and other diagnostic duplicates. It does not exactly reproduce the existing source’s scale membership.

   Required fix: explicitly classify aggregate vapor-energy fields as derived non-additive diagnostics, or choose the aggregate and exclude its phase components. Enumerate every residual-scale operand individually and state that WB14 partitions, floor-drain decompositions, and other diagnostic duplicates do not enter the main residual or scale twice.

4. **HIGH — The UTC-day and interval identity rules remain underdetermined.**
   Location: `SC-NATIVEPARAM-001.md:155-164,207-219`; sink identity at `SC-NATIVEGROUND-001.md:1640-1645`.

   Evidence:

   - `epoch_utc` may be any integer-second UTC instant. Therefore `start=epoch+86400*i` can describe noon-to-noon support while the packet is called a complete UTC calendar day.
   - The first hourly interval ID has only `id>0`; its exact relationship to `day_interval_id` is absent.
   - `day_interval_id` has no stated domain, uniqueness rule, or deterministic relationship to day support, although it is part of the sink identity.

   Required fix: require `epoch_utc` at `00:00:00Z`, define exact first-hour/day interval-ID mapping and checked successor rules, and specify `day_interval_id` domain and uniqueness across run/restart.

## Closed from the first review

- Transactional cursor/owner/sink rollback and duplicate-writer exclusion are now explicit.
- The plant-free scientific state, zero demand, root/LAI witness, and sealed `Ws=1` carry are conceptually complete; only their exact serialized grammar remains open.
- Receipt identity, rate-to-mass consistency, retained provenance, and sole-rain-owner intent are materially improved.
- BEI classification, flagged-binding gate, unadopted status, guard rows, and calibration/qualification limits are adequate.
- Intentionally unchanged adopted header versions are not a blocker while the text remains explicitly unadopted.

## Residual risk and missing tests

This is contract-only static review. Runtime acceptance remains unavailable by design. After correction and adoption, implementation evidence still needs the positive one-day and changed-forcing consecutive-day lanes, independent initial hydraulic phase correspondence, exact sink reconstruction with non-additive diagnostics, chronology/replay/overflow negatives, rollback, and negative old-writer/callback proof.

**Verdict: HOLD.** The draft is not yet scientifically implementation-complete because findings 1–4 permit incompatible initial water state, parser divergence, energy double counting, or non-calendar-day execution.
