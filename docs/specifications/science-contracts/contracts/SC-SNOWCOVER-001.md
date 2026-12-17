---
contract_id: SC-SNOWCOVER-001
title: CTSM Source-Defined Fractional Snow-Cover and History Contract
status: approved
maturity: active
owner: openWEPP maintainers + snow-process reviewer
contract_version: 3
producer_scope:
  - nonlake nonurban CTSM fractional-cover/history update
consumer_scope:
  - future snow-radiation snow-hydrology and ground-exposure consumers
evidence_level: static
last_reviewed: 2026-12-10
supersedes: []
superseded_by: []
---

# SC-SNOWCOVER-001: CTSM source-defined fractional snow cover and history

## Purpose and scientific scope

This contract defines only CTSM commit `fdfc03a0abec838ec0b66663a6a2f5e619cd2611`
nonlake/nonurban fractional cover `f` and history `A`, for `oldfflag=0` and
`subgridflag=1`. Its physical clock is the selected fixed `1800 s`. It does
not own snow water mass, energy, vapor, rain partition, snow layers, density,
compaction, thin-snow litter geometry, solid overflow, default activation, or
any unrelated draft snow-energy physics.

`S` is tile snow-water mass owned by a joined material owner. `A` is source
history, never a material store. This component observes actual receipts and
returns `(f,A)` only; it cannot create a material event or a second `S` owner.

## Authority anchors

| ID | Authority | Contract use | Evidence |
|---|---|---|---|
| REF-SNOWCOVER-001 | CTSM `CanopyHydrologyMod.F90:510-645`, commit `fdfc03a0abec838ec0b66663a6a2f5e619cd2611`, SHA-256 `edc297a4eb102fd4f5498450bb4de5e1cb402925e200c3503b94de3732db4f90` | cover/history equations, order, flags, process receipt timing | [DIRECT][Static] |
| REF-SNOWCOVER-002 | CTSM `initVerticalMod.F90:721-737`, same commit, SHA-256 `ee8eb2227b56aa94a3f13b7ac2c328eda1fde92b224204615e0606c9afac5483` | site-derived `N` | [DIRECT][Static] |
| REF-SNOWCOVER-003 | CTSM `SnowHydrologyMod.F90:333-346,547-565,952-1000,1009-1014`, same commit, SHA-256 `21f5c2e8366770038453ce5adc44b1bbdc9d9712e104cfeece36513a5367b635` | material drainage/zero-store ordering and SnowWater/Combine representation seam | [DIRECT][Static] |
| REF-SNOWCOVER-004 | `docs/work-packages/20261210-native-ground-default-adoption-001/inputs/ctsm-cover/sources.json` | pinned source custody | [DIRECT][Static] |
| REF-SNOWCOVER-005 | CTSM `namelist_defaults_clm4_5.xml:23,314`, same commit, SHA-256 `b31ab2d9e43b5ea33ed084756ae9c57ab0f9f1be4efd775763f05de355b485de` | selected `dtime=1800 s`, `int_snow_max=2000 kg m^-2` (CLM5) | [DIRECT][Static] |
| REF-SNOWCOVER-006 | CTSM `clm_driver.F90:463,669-721`, same commit, SHA-256 `c881ca54a3883fbf765212e22251a0a8c9a226c48c4ebacd9231f0bb79fd2eb1`; `HydrologyNoDrainageMod.F90` SnowWater call, SHA-256 `f97c0cea7efb032b13221dcbf726b6463b884ae0da5d90bf3a6c54306edb521d` | canopy cover update before surface/thermal and snow-water completion | [DIRECT][Static] |

## Variables and units

| Symbol | Units | Domain / meaning |
|---|---|---|
| `S` | `kg m^-2` | supplied tile snow-water mass: unresolved snow ice, or resolved snow ice plus snow liquid, according to `representation`; finite `>=0` |
| `P` | `kg m^-2` | clock-integrated actual tile ground-snowfall receipt, finite `>=0` |
| `D_prev` | `kg m^-2` | clock-integrated actual preceding-clock snow drainage, finite `>=0` |
| `D_current` | `kg m^-2` | clock-integrated actual current-clock snow drainage supplied at completion, finite `>=0` |
| `f` | `1` | snow-covered ground fraction, `[0,1]` |
| `A` | `kg m^-2` | source history (`int_snow`), finite `>=0`, not mass |
| `N` | `1` | positive finite shape exponent |
| `sigma_topo` | `m` | explicit finite site topographic standard deviation, `>=0` |
| `dt_cover` | `s` | exactly `1800 s` |
| `snow_cover_clock_time` | `s` | boundary-registry grouping for exact absolute physical-clock start/end supports |
| `snow_cover_mass` | `kg m^-2` | boundary-registry grouping for concrete `snow_material.*` and `snow_cover.history_kg_m2` fields |
| `snow_cover_fraction` | `dimensionless` | boundary-registry grouping for `snow_cover.fraction` |

The CTSM source names these water quantities in mm-water conventions. This
contract names the same tile-area water mass in `kg m^-2`; conversion, if
needed, is a named boundary operation, never hidden in the cover algorithm.

## Algorithm state surfaces

Persistent state is `(f,A,D_prev,N,clock_identity)`. Start/end observations
declare `representation` as `Absent`, `UnresolvedIce`, or
`ResolvedIceLiquid`. `S` is the actual tile snow-water amount under that
declared representation: `UnresolvedIce` permits positive unresolved source
snow ice; `ResolvedIceLiquid` requires the named resolved ice/liquid basis;
`Absent` requires `S=0`. Cover must not infer missing ice from a zero liquid
store. The end observation supplies current drainage `D_current` and post-clock
`S`. Each named frost/condensation/covered-rain history receipt carries its
sealed process-time representation (or one sealed SnowWater outcome
representation) and is permitted only when that representation is
`ResolvedIceLiquid`. Start/end representation alone does not establish
eligibility: an absent or unresolved start may become resolved, and a resolved
start may be combined to another representation. An unresolved process clock
carries no such covered receipt; ground vapor remains another owner's process.
`clock_identity` binds tile/provider identity and the next exact physical-clock
boundary. All are candidate state until both owners commit. Runtime boundary
registration is provided by `boundary_catalog.rs` for the persisted site input
and exact clock supports.

The bounded API is a pure checked proposal/completion pair:

```text
SnowCoverState::new(..., site: SnowCoverSiteIdentity,
                     next_clock: ClockIdentity)
begin_cover_clock(pre: SnowCoverState, start: SnowCoverStartObservation,
                  proposal_id)
  -> Result<SnowCoverProposal, SnowCoverError>
complete_cover_clock(proposal: SnowCoverProposal,
                     observation: SnowCoverMaterialObservation)
  -> Result<SnowCoverCandidate, SnowCoverError>
```

State construction validates finite `sigma_topo`, exact `1800 s` next-clock
width, and exact site/clock `tile` and `provider` agreement; it retains that
site identity through candidate/restart state. `start` supplies the finite, source-qualified physical-clock snowfall receipt
`P` and its receipt identity, as well as the start representation and `S`.
`begin` returns an immutable proposal containing source-updated `f_pre_flux`
and working `A` after the prior-drainage and snowfall maps, including `A+=P`.
Thus within-clock physics can use source cover without circular dependence on
the end outcome. `complete` accepts only the exact proposal ID/start/end,
tile/provider identity, representation, matching snowfall receipt identity and
amount, and finite sealed end observation. It adds eligible resolved history
receipts, returns `f_end` and candidate
`(f_end,A_end,D_prev=D_current,next_clock_identity)`, but no material state or
enthalpy. It exposes no partial mutation. The caller must atomically commit its
candidate with the exact observed material transaction; physical material
closure is independently caller-owned. Restart retains committed state and next
clock identity; no pending proposal is restart-committable.

Every snowfall and non-snow history receipt carries an immutable identity
`(tile,provider,clock_ordinal,receipt_id)` and integrated amount. Snowfall
has the fixed ground-snowfall kind identified by its API field; it precedes
layer creation and needs no resolved-process representation. Non-snow history
receipts additionally carry process kind and process-time representation for
resolved-snow eligibility. All identities must bind the proposal's exact
1800-s clock; `receipt_id` must be nonempty and unique within its sealed set,
including the snowfall receipt. The completion observation is the complete
sealed set of history additions for this clock, not an incrementally appended
stream. Repeated IDs, a receipt from a previous/future clock, or mismatched
source binding fail `SNOWCOVER-E-002` before a candidate exists. Repeated pure
evaluation of the same immutable proposal is a deterministic retry, not a
commit. The committed next-clock ordinal prevents replay after restart; callers
may not relabel the original clock on a delivered receipt. No unbounded global
receipt-ID registry or second physical material ledger is introduced.

Actual exhaustion means the material owner's end observation reports exactly
zero represented snow water on its declared basis. It is not an inferred small
mass, zero cover, zero ice in a liquid-bearing resolved pack, or a tolerance
threshold. The component validates end `Absent` if and only if `S==0`; either non-Absent
end representation requires strictly positive `S`.

Initialize only from an explicit site input:

```text
N = 200 m / max(10 m, sigma_topo).
```

The source floor does not authorize a universal `N=20` default.

## Algorithm specification

### Scoped endpoint-point support clarification (native cold control)

For the revision-36 native cold-control only, the caller may supply the sealed
right-endpoint P to `begin` so its identity/history candidate is immutable, but
must use carried `f` for the positive-duration exchange. `f_pre_flux` is only
the candidate post-endpoint material geometry; it may not retroactively weight
the preceding exchange. Completion receives the identical P identity/amount and
the caller applies material exactly once at endpoint. This clarifies custody,
not the source map, cadence, or other callers.

`SnowfallTiming = StartOfClock | RightEndpoint`. Existing callers remain
`StartOfClock`; the ordinary cold adapter explicitly requests `RightEndpoint`
and completion matches it. For RightEndpoint snapshot pre-clock material,
cover/history and ground; begin once with pre-clock observation and sealed P
(null uses a unique clock-bound zero-P identity); integrate using carried cover;
form surviving material; credit P/H once at endpoint (zero receipt has zero H
and creates no snow); validate post-deposit geometry with proposal fraction;
complete once with identical timing/P, post-deposit material, zero drainage and
actual resolved frost history; atomically commit all candidate state. Absent
prestate is Absent/S=0 and positive endpoint deposit may become ResolvedIceLiquid.

`INV-SNOWCOVER-006`: endpoint-point callers retain carried `f` for the elapsed
clock and use `f_pre_flux` only as the post-endpoint candidate; mismatched P,
fraction phase, or duplicate material credit is `SNOWCOVER-E-006`, atomic
no-mutation. Required vectors prove bare endpoint arrival, occupied endpoint
arrival, and that preceding gross exchange is unchanged by P.

At each and only each committed `dt_cover=1800 s` physical clock, use immutable
pre-clock `(S,f,A,D_prev)`. Numerical subdivision of other physics must not
replay or repartition this source update and establishes no claim of
subdivision-independence.

1. `begin` validates scope, domains, identities, start representation, and the
   exact next clock. Set the working history
   `A=max(A,S)` even when no snowfall occurs.
2. If pre-clock `S>0`, then if `D_prev>0` set the working `f` to

   ```text
   R = min(1, S / min(A, 2000 kg m^-2))
   f = 1 - [acos(min(1, 2R-1))/pi]^N.
   ```

   `R`'s declared `[0,1]` domain supplies the lower argument bound; no
   additional argument clamp is authorized.
   Otherwise retain `f`. If pre-clock `S==0`, initialize working `f=0`.
3. Still in the pre-clock-`S>0` branch, if `P>0`, set the working `f` once:

   ```text
   f = 1 - (1 - tanh(0.1 m2 kg^-1 * P)) * (1-f)
   A = min(1e8 kg m^-2,
       (S+P) / (0.5*(cos(pi*(1-max(f,1e-6))^(1/N))+1)))
   A = A + P.
   ```

   The final `A` may exceed `1e8 kg m^-2`: the cap applies only to the source
   inverse stage. Separately, exactly once, the material owner applies the
   sealed `P` to `S`; `A` cannot be used as a second snowfall store.
4. Otherwise (pre-clock `S==0`), branches are mutually exclusive with step 3:
   if `P>0`, use `f=tanh(0.1 m2 kg^-1*P)` then the same inverse/history/addition
   order; if `P==0`, set `f=0` and retain working `A` until completion.
   `begin` seals the resulting `f` as
   `f_pre_flux` and its working `A` in the proposal.
5. `complete` validates that its end observation matches the sealed start
   snowfall receipt and then adds only actual, process-time-`ResolvedIceLiquid`
   tile-basis frost, condensation, and covered-rain history receipts to `A`
   once, without multiplying them by `f`. Unresolved vapor remains ground-owned
   and is rejected as a cover-history input.
   Sublimation and evaporation neither decrement `A` nor recalculate `f`.
   Drainage acts only as `D_prev=D_current` at the next physical clock.
6. Set `f_end=f_pre_flux`; if the joined material owner reports actual
   post-clock `S==0`, atomically reset `(f_end,A)=(0,0)`. This neither deletes
   receipt evidence nor moves mass.

## Branch and guard table

| Trigger | Guard / branch | Failure behavior |
|---|---|---|
| invalid/nonfinite state, receipt, derived value, or `N` | domain guard | `SNOWCOVER-E-001`, no mutation |
| missing/nonfinite/negative `sigma_topo` or identity | initialization guard | `SNOWCOVER-E-001`, no default |
| nonselected land/flag regime | unsupported scope | `SNOWCOVER-E-003`, no mutation |
| representation inconsistent with stated `S`, missing process-time receipt representation, or covered history receipt supplied outside process-time `ResolvedIceLiquid` | receipt representation | `SNOWCOVER-E-001`, no mutation |
| `D_prev>0 && S>0` | drainage branch | execute step 2 once |
| `S>0 && P>0` | existing-snow snowfall branch | execute step 3 once |
| `S==0 && P>0` | zero-start snowfall branch | execute step 4 once |
| pre-clock `S==0 && P==0` | zero-start branch | set `f_pre_flux=0`; retain working `A` until completion |
| post-clock `S==0` | exhaustion completion | reset `(f_end,A_end)=(0,0)` |
| inverse/range arithmetic failure | numerical guard | `SNOWCOVER-E-004`, no mutation |
| duplicate/skipped/reordered/wrong-identity clock | transaction lineage | `SNOWCOVER-E-001`, no mutation |
| caller material transaction fails | atomic caller rollback | discard cover candidate; retain prior cover/history cursor |
| `SnowfallTiming` differs between begin/complete, RightEndpoint uses proposal fraction during elapsed exchange, endpoint P identity/amount differs, or P is credited other than once at endpoint | endpoint-timing guard | `SNOWCOVER-E-006`, no mutation |

The typed error classes are `SNOWCOVER-E-001` (invalid input/domain or clock),
`SNOWCOVER-E-002` (sealed receipt/transaction mismatch), `SNOWCOVER-E-003`
(unsupported source regime), `SNOWCOVER-E-004` (derived arithmetic failure), and
`SNOWCOVER-E-006` (endpoint timing/fraction/receipt/material-credit mismatch).
The cover component cannot detect a caller committing only half a transaction;
that caller obligation remains a coupling HOLD and an integration-test requirement.

## Invariants and invariant guard map

| Invariant ID | Statement | Authority | Evidence | Guard | Failure posture |
|---|---|---|---|---|---|
| INV-SNOWCOVER-001 | Source branch order/constants run once on the fixed 1800-s physical clock; numerical substeps do not replay it. | REF-SNOWCOVER-001, REF-SNOWCOVER-005, REF-SNOWCOVER-006 | [DIRECT][Static] | clock identity and vectors | typed failure / HOLD |
| INV-SNOWCOVER-002 | `A` is history, not material; cover processing neither debits nor credits `S`, and snowfall has exactly one material owner. | REF-SNOWCOVER-001, REF-SNOWCOVER-003 | [DIRECT][Static] | paired receipt reconstruction | `SNOWCOVER-E-002` |
| INV-SNOWCOVER-003 | Drainage affects cover next clock only; actual process-time resolved tile frost/condensation/covered-rain increment only `A`; unresolved process clocks carry none, and sublimation/evaporation do neither. | REF-SNOWCOVER-001, REF-SNOWCOVER-003 | [DIRECT][Static] | receipt-kind/clock guard | `SNOWCOVER-E-001` |
| INV-SNOWCOVER-004 | `N` derives from provenance-qualified `sigma_topo`; source floors/caps are constitutive only, never mass floors/defaults. | REF-SNOWCOVER-002 | [DIRECT][Static] | initialization guard | `SNOWCOVER-E-001` |
| INV-SNOWCOVER-005 | `(f,A,D_prev,clock_identity)` commits/rolls back atomically with joined material ownership and restart state. | transaction integrity | [INFERENCE][Static] | sealed transaction identity guard and caller transaction/restart tests | `SNOWCOVER-E-002` on identity mismatch; coupling HOLD for missing atomic owner |
| INV-SNOWCOVER-007 | Resolved warming/draining continuation records only actual process-time frost and liquid condensation once; sublimation/evaporation add no history, and current drainage reaches cover only as next-clock `D_prev`. | REF-SNOWCOVER-001, REF-SNOWCOVER-003 | [DIRECT][Static] | paired phase-receipt/clock guard | typed failure / implementation qualification HOLD |
| INV-SNOWCOVER-006 | A `RightEndpoint` caller retains carried `f` through the elapsed clock, applies sealed P/H exactly once only at the endpoint, and completes with identical timing/receipt; `f_pre_flux` is post-endpoint geometry only. | scoped native cold-control clarification | [DIRECT][Static] | endpoint-timing guard, bare/occupied arrival, retry/restart and gross-exchange vectors | `SNOWCOVER-E-006`, atomic no-mutation |

## Producer and consumer obligations

- OBL-SNOWCOVER-P-001: `begin` accepts source-qualified start representation,
  a new exact 1800-s clock, a unique proposal identity, and sealed integrated
  snowfall receipt; it exposes `f_pre_flux`. `complete` accepts only the exact
  sealed end observation and returns one `f_end` candidate.
- OBL-SNOWCOVER-P-002: the pure component never represents a continuous source
  operator as an instantaneous material event and never exposes partial state.
- OBL-SNOWCOVER-P-003: producer records `SnowfallTiming` in its sealed proposal;
  for `RightEndpoint` it rejects timing/receipt mismatch and returns no partial
  state or material credit.
- OBL-SNOWCOVER-C-001: consumers use `f` as geometry only; they cannot infer
  mass, energy, density, layers, or a material receipt from it.
- OBL-SNOWCOVER-C-002: restart restores exact committed `(f,A,D_prev,N,clock_identity)`
  with tile/provider identity before the next source clock.
- OBL-SNOWCOVER-C-003: existing consumers select `StartOfClock`; the ordinary
  cold adapter selects and completes `RightEndpoint`, uses carried `f` for
  elapsed exchange, applies P/H once at endpoint, and proves the same branch on
  retry/restart. Tests bind bare and occupied endpoint arrival, unchanged
  preceding gross exchange, timing mismatch, duplicate credit and restart.

## Symbol alias map

| Canonical symbol | Boundary/API name | Scope | Units check | Owner contract |
|---|---|---|---|---|
| `frac_sno` | `snow_cover.fraction` | future cover state | `dimensionless` | SC-SNOWCOVER-001 |
| `int_snow` | `snow_cover.history_kg_m2` | future cover state | tile `kg m^-2` | SC-SNOWCOVER-001 |
| `h2osno` | `snow_material.snow_water_kg_m2` | joined material owner | tile `kg m^-2` | SC-SNOWFREEZE-001 |
| `qflx_snow_drain*dtime` | `snow_material.prior_drainage_kg_m2` | joined material owner | integrated `kg m^-2` | SC-SNOWFREEZE-001 |
| `newsnow` | `snow_material.snowfall_kg_m2` | joined material owner | integrated `kg m^-2` | SC-CLIMATE-001 |
| `sigma_topo` | `snow_cover.site.sigma_topo_m` | persisted site identity | `m` | SC-SNOWCOVER-001 |
| `snow_cover_clock_time` | `snow_cover.clock.exact_start_seconds`, `snow_cover.clock.exact_end_seconds` | persisted exact clock supports | `s` | SC-SNOWCOVER-001 |
| `tile,provider` | `snow_cover.site.tile`, `snow_cover.site.provider` | persisted site/clock provenance | identity scalars | SC-SNOWCOVER-001 |
| `snow_cover_mass` | `snow_material.snow_water_kg_m2`, `snow_material.snowfall_kg_m2`, `snow_material.prior_drainage_kg_m2`, `snow_material.current_drainage_kg_m2`, `snow_cover.history_kg_m2` | typed boundary grouping | `kg m^-2` | SC-SNOWCOVER-001 |
| `snow_cover_fraction` | `snow_cover.fraction` | typed boundary grouping | `dimensionless` | SC-SNOWCOVER-001 |

## Constants and parameters

| Symbol | Value / domain | Provenance |
|---|---|---|
| `dt_cover` | `1800 s` | REF-SNOWCOVER-005 |
| accumulation factor | `0.1 m2 kg^-1` | REF-SNOWCOVER-001 |
| inverse-stage cap | `1e8 kg m^-2` | REF-SNOWCOVER-001 |
| drainage-history cap | `2000 kg m^-2` | REF-SNOWCOVER-005 |
| inverse `f` floor | `1e-6` | REF-SNOWCOVER-001 |
| `N` | `200 m/max(10 m,sigma_topo)` | REF-SNOWCOVER-002 |

## Unit-governance map

| Symbol | Declared units | Boundary registry entry | Conversion helper / exception |
|---|---|---|---|
| `S,P,D_prev,D_current,A` | `kg m^-2` | `snow_cover_mass` (`snow_material.*`, `snow_cover.history_kg_m2`) | named CTSM-water input conversion required; no raw conversion in algorithm |
| `f` | `1` | `snow_cover_fraction` (`snow_cover.fraction`) | none |
| `N,R` | `1` | internal checked scalar, no runtime boundary | none |
| `sigma_topo` | `m` | `sigma_topo` (`snow_cover.site.sigma_topo_m`) | checked SI-meter scalar parameter; no conversion/default |
| `dt_cover` | `s` | fixed internal source constant | exactly `1800 s`; not an absolute clock support |
| `snow_cover_clock_time` | `s` | `snow_cover_clock_time` (`snow_cover.clock.exact_{start,end}_seconds`) | exact `u64` physical-clock supports; no lossy conversion |

## Tolerance and numeric notes

No tolerance normalization is authorized. Printed `min`/`max` expressions are
source constitutive branches, not mass floors. An implementation may use a
mathematically equivalent stable inverse expression only if it preserves the
printed range/order and rejects nonfinite derived values; it may not add a
denominator clamp, new fraction clamp, or alternate continuous accumulation law.
For preexisting `S>0`, the finite positive-snowfall branch can make an off-curve
history reset/jump as `P` tends to zero from above; this draft preserves that
discrete source behavior and does not add a continuity repair. The zero-start
`S=0` branch instead has `A(P)->0` as `P->0` because of the printed `1e-6`
floor; it makes no nonzero zero-start limit claim. The source's `max(A,S)`
history relation also establishes that `f` and `A` are independent state
surfaces, not an all-times identity `f=F(S/A)`.

Earlier feasibility material described a conflicting history lower-bound/minimum
interpretation. The pinned CTSM source controls this contract: every source
clock first applies `A=max(A,S)`, including a no-snowfall clock. This does not
turn `A` into material.

## Calibration and identifiability posture

`CALIBRATION_NOT_APPLICABLE` for this bounded source port: `N` is explicit site
input derived from `sigma_topo`; other constants are source-selected. Science
implementation status: `AUTHORITY_ADMITTED_BOUNDED_COMPONENT_IMPLEMENTED`; calibration evidence status:
`NOT_CALIBRATION_READY`; identifiability status: `NOT_ASSESSED`. Arithmetic
vectors and comparator agreement are not empirical snow-cover validation.

## Test-vector obligations

1. Explicit `sigma_topo` below/at/above `10 m` initializes `N`; missing or
   invalid provenance fails and no universal `N=20` fallback exists.
2. Positive drainage/positive `S` reconstructs working `A`, `R`, and the
   drainage branch including the 2000 cap. Separately `S=12,A=8,D_prev=0,P=0`
   with positive end snow must retain `A_end=12` and unchanged `f`.
3. Existing-snow and zero-start snowfall reconstruct tanh/inverse/addition;
   repeated numerical thermal substeps prove one source update only. Distinguish
   the existing-snow off-curve reset as `P` tends to zero from above from the
   zero-start limit, where the inverse fraction floor gives `A` tending to zero.
4. Process-time resolved tile frost/condensation/covered-rain increase `A` once
   without `f` scaling; an unresolved process representation supplies no such
   receipt even if start/end representation differs; sublimation/evaporation
   leave `A,f` untouched.
5. Exhaustion, restart, duplicate, wrong-identity, and late-owner-failure
   vectors prove exact reset and atomic rollback. Include duplicate non-snow
   receipt IDs, stale receipts after restart, wrong provider/clock, repeated
   pure proposal evaluation without commit, and a zero-ice/positive-liquid
   resolved end observation that must not be mistaken for exhaustion. Reject
   a zero-mass non-Absent end representation and a positive-mass Absent one.
6. Independent reconstruction distinguishes `S` material from `A` history and
   rejects a second snowfall credit or instantaneous-event claim.

## Revision 3. Resolved warming/drain continuation custody (adopted static authority)

[DIRECT][Static] This amendment does not alter CTSM fraction/history equations.
It specifies the caller seam for SC-NATIVEGROUND-001 revision 40 only: a
single physical 1800-s proposal retains its carried fraction during exchange,
then completion admits actual process-time resolved frost and liquid
condensation history receipts exactly once. Each kind is one stable-clock
aggregate from accepted fine integration only: no RK stage, coarse, rejected,
or event-localizer probe has a receipt ID or may mutate history. Sublimation and liquid evaporation
do not decrement history or change fraction. Current-clock drainage is not
history and is passed solely as `D_prev` to the next physical clock. A same
clock enthalpy event does not replay begin/complete, duplicate a receipt, or
create a separate cover clock; exact-end events have no draining receipt.
Every phase receipt preserves `(tile,provider,clock_ordinal,receipt_id)` and
the material transaction rolls back cover/history/cursor with a failed late
remainder. This is adopted static custody authority only: it does not authorize snow
thermal physics, receiver behavior, phase calculation, runtime execution, or
activation.

For an accepted revision-40 phase clock only, this supersedes the revision-2
endpoint-point completion's zero-drainage/frost-only restriction: carried
fraction remains elapsed-clock geometry, endpoint P/H remains one right-endpoint
credit, actual frost and liquid condensation are separate accepted-fine history
aggregates, and actual drainage becomes only the next clock's `D_prev`. It
does not supersede any non-phase endpoint-point caller.

## Binding Exposure Index

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `SNOWCOVER-CTSM-V1` | REF-SNOWCOVER-001 through REF-SNOWCOVER-006 | `active` | `maps-to-existing-INV` | `INV-SNOWCOVER-001, INV-SNOWCOVER-002, INV-SNOWCOVER-003, INV-SNOWCOVER-004, INV-SNOWCOVER-005` | `none` | Bounded source authority independently reviewed; coupling holds remain. |
| `SNOWCOVER-ENDPOINT-POINT-V2` | Scoped native cold-control clarification | `active` | `unpromoted-binding` | `INV-SNOWCOVER-006` | `dual-review-complete` | P custody clarification only; source law/cadence and other callers unchanged. |
| `SNOWCOVER-RESOLVED-PHASE-V3` | SC-NATIVEGROUND-001 revision 40 phase receipt/cursor seam | `active` | `unpromoted-binding` | `INV-SNOWCOVER-007` | `dual-review-complete` | Static continuation custody adopted after dual review; no numerical/default qualification. |

## Gap register and promotability labels

| Gap | Disposition |
|---|---|
| caller atomic material commit/continuous receipt operator | IMPLEMENTATION_MISSING, NON_PROMOTABLE |
| snow thermal/radiation/layers/density/compaction | OUT_OF_SCOPE, NON_PROMOTABLE here |
| thin-snow vapor/litter geometry/solid overflow | OUT_OF_SCOPE, NON_PROMOTABLE here |
| production/default/hillslope/watershed activation | IMPLEMENTATION_MISSING, NON_PROMOTABLE |

## Change log

| Date | Version | Change |
|---|---:|---|
| 2026-12-10 | 1 | Review-ready pinned-CTSM cover/history draft only; no Rust, material-owner, thermal/radiation, or default activation. |
| 2026-12-16 | 2 | Scoped endpoint-point P chronology clarification for native cold control; no source-map or activation change. |
| 2026-12-17 | 3 | Drafted resolved warming/drain phase-receipt and next-clock drainage custody; independent review required. |
