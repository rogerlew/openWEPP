# Milestone A authority draft: original independent responses

## /root/a_qa_review

Static QA review — 2026-12-16T00:08:12Z to 2026-12-16T00:09:20Z. No commands/tests run, per assignment. Diff reviewed against `32686c3b`; no runtime acceptance claimed.

Findings:

1. **P1 — supplied packet cannot enforce its promised calendar/receipt identity boundary.**
   [SC-NATIVEPARAM-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md:98) requires a calendar, support, and source/provider/tile/area/day/hour-bound receipts, but names existing `NativeGroundRunRequest`, `NativeGroundHourlyRainReceipt`, and `DirectNativeGroundHourlyDayInput` as the representation. The current receipt type only contains mass, enthalpy, temperature, and receiver lineage; the existing day identity is a `day_index` plus elapsed seconds, not a UTC/proleptic-Gregorian date. Consequently, a calendar relabel, cross-day receipt, or repeated per-day interval ID cannot be mechanically rejected from the declared schema. [SC-NATIVEGROUND-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1610) repeats the requirement without defining the missing typed envelope or equality relations.
   Required correction: define the supplied packet/receipt envelope and exact comparisons for immutable run/binding ID, UTC calendar date, epoch/time scale, `[start,end)`, packet/day/hour ordinal, request identity, receipt identity, phase/profile, and source provenance. Require rejection tests for calendar relabel, duplicated/reordered day, cross-day receipt, reused interval ID, and changed receipt lineage before mutation.

2. **P1 — native sink obligation is not implementable/testable as a complete scientific closure contract.**
   [SC-NATIVEGROUND-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1627) requires “complete existing signed/gross inventory” and “independent closure residuals,” but does not enumerate the output fields, sign conventions, closure equations/tolerances, receipt-to-sink correspondence, sink identity, atomic commit/rollback behavior, or the independent reconstruction inputs. The term “existing inventory” is implementation-private and cannot constrain a new public/native-only sink. This leaves an implementer free to omit a gross hydraulic, phase, vapor, or energy operand while still asserting closure.
   Required correction: give `NativeDailySinkV1` (or equivalent) an explicit field schema and units/area/time basis; list all mandatory hourly/day receipt components and the exact water/energy closure formulas/tolerances; define sink ID and duplicate/retry behavior; add positive reconstruction and omitted/duplicated/signed-negative-component/no-legacy-callback negative vectors.

3. **P2 — new BEI rows use a review-gate value outside the contract schema and the new plant declaration has no direct vector set.**
   [SC-NATIVEPARAM-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md:632), [SC-NATIVEGROUND-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1668), and [SC-PLANT-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-PLANT-001.md:1011) use `dual review before implementation`; `science-contract-spec.md` defines only `none`, `flagged-binding-addition`, or `science-review-follow-on`. Put the dual-review timing in Notes and use the canonical gate value. Also add explicit `INV-PLANT-045` vectors for each prohibited omission/`not_represented`/rounded-net-zero/conflicting declaration, plus assertion that no crop/ET/legacy default is constructed.

Non-blocking:

- Positive: the draft clearly preserves default-off status, declares supplied models `ASSUMED_FOR_EXECUTION`, retains the RME path, and expressly withholds WAT/PASS/routing/default activation.
- Missing evidence is expected but remains missing: contract-derived tests, A0/A1/A3/gate evidence, consumer implementation, native sink behavior, and continuous ordinary-run evidence.

**Verdict: HOLD for Milestone-A implementation.** The proposal has the right bounded plant-free/default-off posture, but the two core trust/output schemas must be made explicit before implementation can satisfy the stated identity, calendar, receipt, and independent-closure acceptance without relaxing it.

## /root/a_science_review

Static: independent correctness/authority review of the frozen three-contract diff at HEAD `32686c3b737b983f0918560e0b054e1ecb6ef936`; scoped diff SHA-256 `d7679ad724224d6a78a98842f3364f1e5c5266efe6410e53147fddd1e0fd3662`.

Review interval: `2026-12-16T00:08:04Z`–`2026-12-16T00:11:46Z`.

Ran: no Cargo, model, comparator, or runtime workflow. No files edited.

## Findings

### HIGH — The supplied-model schema omits the hydraulic inputs required by the existing native transaction

Locations:

- `docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md:88-102`
- `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1612-1641`

The draft supplies native thermal parameters/seed, hourly requests, rain receipts, one WB14 witness, and one root-demand witness. That is not a complete executable input for the existing native owner.

`DirectNativeGroundHourlyDayInput` explicitly describes itself as partial and not a qualified normal-input bundle at `crates/openwepp-hillslope-orchestrator/src/direct_runtime/01_publication.rs:47-64`. Execution additionally consumes `DirectPercolationInputs` and `DirectSubsurfaceComputeInputs` from the day frame (`03_executor.rs:3443-3507`). Admission requires exact layer identity and cross-surface equality for depth, porosity, residual water, field capacity, upper limit, conductivity, lateral conductivity and `coca` (`03_executor.rs:3202-3260`). Restart also preserves the full static hydraulic settings and layer vectors (`00_core_frames.rs:1241-1416`).

Consequently, an implementer must either invent these missing values/defaults or source them from the legacy ordinary builder, violating the draft’s no-default, no-duplicate-writer, and immutable supplied-model claims.

Required fix:

- Add the complete qualified hydraulic-source schema, with units and provenance, including the percolation/subsurface layer operands and scalar settings actually retained across restart.
- Define exact equality/derivation rules between native thermal grid/porosity, hydraulic layers, initial native soil mass, Direct water state, WB14 witness, and root-demand view.
- State which values are externally supplied and which are uniquely derived by named existing constructors.
- Require rejection before owner installation for every mismatch; no legacy/default hydraulic builder may fill omissions.

### HIGH — Receipt custody and chronology claims cannot be represented by the named receiver type

Locations:

- `SC-NATIVEPARAM-001.md:84-143`
- `SC-NATIVEPARAM-001.md:315-316`
- `SC-NATIVEGROUND-001.md:1612-1641`

The draft says each caloric receipt binds packet source/provider/tile/area/day/hour, exact support, phase/profile identity, mass, enthalpy, temperature and receiver lineage, then states its receiver representation is `DirectNativeGroundHourlyDayInput`.

The actual `NativeGroundHourlyRainReceipt` contains only mass, enthalpy, temperature and receiver lineage (`native_ground.rs:2729-2738`). Its validator checks duration, domain and caloric consistency, not the claimed per-receipt source/time/phase/profile identity (`native_ground.rs:2740-2759`). The enclosing day packet carries some shared identity, but that does not define a non-lossy projection or retain the claimed receipt provenance in output custody.

Chronology is also insufficiently specified. Existing commit admission requires globally successor interval IDs across days and consecutive hourly IDs within each day (`00_core_frames.rs:2851-2869`, `2915-2952`). “24 ordered” and “replayed chronology” do not define the first ID, nonzero/overflow behavior, per-hour mapping, next-day successor, or exact calendar-to-86,400-second clock law.

Required fix:

- Define the complete external DTO/schema for both new `SuppliedNativeGround*V1` types: exact fields, required provenance members, allowed enum values, serialization grammar/versioning, unknown-field policy, and domain rules.
- Define a distinct identity-bound caloric receipt wrapper or sealed projection. Specify which identity fields are retained after conversion to `NativeGroundHourlyRainReceipt` and how the native sink preserves them.
- Specify exact rain/request consistency: mass versus integrated request rate, caloric equation/profile, zero-mass treatment, support, phase, provider/area/tile/day/hour and receiver lineage.
- Freeze the interval-ID and clock laws, including cross-day successor behavior and overflow rejection.
- Map failures to exact typed error variants/codes rather than generic “typed admission/identity failure.”

### HIGH — The native sink is not yet an implementable conservation/publication contract

Locations:

- `SC-NATIVEGROUND-001.md:1628-1641`
- `SC-NATIVEGROUND-001.md:1668`

“Complete existing signed/gross inventory” does not define a stable output schema. The existing inventory has many separately meaningful operands (`00_core_frames.rs:363-399`) and reconstructs mass, liquid, ice and energy with specific signs (`00_core_frames.rs:917-951`). Some fields are internal custody partitions, not independent external inputs/exports. Publishing them without an explicit classification permits double counting—for example floor drain, WB14 ingress/retention/runoff, transport ingress/egress and internal edges.

The draft also lacks output aliases, serialization/versioning, publication-unit metadata, residual fields, authoritative-versus-diagnostic classification, and explicit signs for each quantity. “Each hourly request/receipt” is not a schema.

Required fix:

- Enumerate the native sink fields and their exact types/units, area basis, support, layer/edge identity and sign convention.
- Separate authoritative external water/energy balance operands from gross internal transfers and diagnostics.
- Print the daily mass/liquid/ice/energy reconstruction equations and existing tolerances, and define the published residuals/scales.
- Preserve gross melt/freeze, directional transport edges and signed enthalpy without netting or positivity filtering.
- Define the single sink owner, atomic creation/link/rollback rules, and prohibit any parallel legacy/native writer for the same result.
- Add output alias and unit-governance rows, including publication metadata.

### HIGH — `plant_free_v1` does not fully define initial and consecutive-day biological custody

Location:

- `SC-PLANT-001.md:382`

The zero-pool ledger is useful, but it omits the initial and committed `Ws` surface required by `INV-PLANT-042`, the exact `DirectGrowthStateSurface` projection, and the cross-check against the supplied root-demand witness.

The current native PMET path makes root/LAI zero yield zero demand and sealed `Ws=1` (`native_pmet.rs:949-952`, `1057-1061`). Without binding that behavior, “no implied stress history” is ambiguous: an implementation could omit `Ws`, reseed it each day, or accept a conflicting root-demand witness while still satisfying the listed zero tissue fields.

Required fix:

- Enumerate the complete initial biological state projection, including every required growth-state field and initial lane `plant_water_stress`.
- Require root-demand witness root depth and LAI to be exact zero and require sealed transpiration/withdrawal/`Ep` to be exact zero.
- Define the allowed PMET/PT atmospheric demand payload for an empty plant, if retained, and prove it cannot create plant demand.
- Require the canonical zero-demand result `Ws=1`, atomically carry that sealed result across days/restart, and clarify that custody is not a synthesized biological stress history.
- Bind each daily operation/tissue declaration to the exact calendar support and reject omitted, repeated or foreign-day declarations.

### MEDIUM — The amendment is not review-ready under the contract schema

Locations:

- `SC-NATIVEPARAM-001.md:1-16,289-316,649-652`
- `SC-NATIVEGROUND-001.md:1-14,498-511,533-700,1610-1641,1686`
- `SC-PLANT-001.md:1-18,472-517,518-545,1106`

All three front-matter versions trail their new change-log revisions: 14/15, 34/35 and 40/41. The new invariants are absent from the existing guard maps and symbol alias maps; `INV-PLANT-045` is notably missing after a guard map that stops at `INV-PLANT-041`. New supplied-input and sink dimensional surfaces have no complete unit-governance/publication rows. Meanwhile, the new BEI rows say `active` although the text and package identify the amendment as unadopted draft authority.

Required fix:

- Add guard-map rows for `INV-NATIVEPARAM-013/014`, `INV-NATIVEGROUND-036/037` and `INV-PLANT-045`, with concrete enforcement paths, typed failures and gate impacts.
- Add all new boundary and publication aliases plus unit-governance rows.
- Reconcile draft/adopted BEI posture.
- On adoption, increment `contract_version` and `last_reviewed` consistently with the change logs.

## Residual risk and missing tests

After correction, contract-derived tests still need to cover:

- Hydraulic/native grid mismatch, residual/FC/UL mismatch, missing static settings, inconsistent initial water and foreign provenance.
- At-freezing litter fractions 0, interior and 1; capacity boundary; saturated/over-saturated soil; caloric inconsistency.
- One-day and two-day interval-ID/clock succession, replay, gap, reorder, overflow, calendar mismatch and foreign receipt identity.
- Same-date changed-forcing controls proving value-driven execution, not date/hash/fixture dispatch.
- Zero and positive rain with exact rate/mass/caloric agreement.
- Plant-free exact-zero root demand/uptake/`Ep`, sealed `Ws=1`, and uninterrupted versus restart carry.
- Native sink negative signed energy, nonzero runoff/drainage, gross melt/freeze, internal-edge non-double-counting, independent residual reconstruction and failed-sink rollback.
- Negative proof that no legacy ET, hydrology, row, erosion, PASS or output callback writes the native day.

The draft correctly retains the adopted solver/equations, treats supplied parameters as `ASSUMED_FOR_EXECUTION`, and avoids calibration, validation, transferability or default-activation claims. Those portions have no blocker in this static review.

## Verdict

**HOLD** for Milestone A implementation. The draft is not yet a complete scientifically implementable input/output authority. Same-reviewer verification is required after the five correction groups above; static approval would still not constitute runtime acceptance.
