# Independent correctness/science review — B authority draft r1

Evidence: **Static** review of the six-contract diff against `bdb97a2ff`.
Supplied gate logs were inspected but not run by this reviewer: units 6/6 PASS;
strict exposure PASS for NativeGround, NativeParam, and PrecipCaloric; strict
exposure FAIL for SnowEnergy, SnowFreeze, and LandSurfaceEnergy. No Rust,
contract, package, or configuration edits were made by this reviewer.

Reviewed current SHA256 identities:

- `SC-NATIVEGROUND-001.md`: `873cfe77562268f0f83ce3f51c361c5e8624332b81b44bd20b721e1b4596e50f`
- `SC-NATIVEPARAM-001.md`: `d906dad8140da9e4970801e2eca3b227e6deead47dee1c56ff0720c04ea3db3e`
- `SC-PRECIPCALORIC-001.md`: `c51e5fbe75f7d25759e10aa847fa69b812ccf4bd641bf178576f33e60c110c82`
- `SC-SNOWENERGY-001.md`: `3a23ed0fa2d2bf0f702e5526c3e8fb704c5f44e6f3fc26ef00153a9860d77e21`
- `SC-SNOWFREEZE-001.md`: `afac9f63b2df71fcbb12d5d994a48ae989e83af9f94cd062d0bad7af02dc9554`
- `SC-LANDSURFACEENERGY-001.md`: `5e77f90bb282b115fd2ecb30520f7240172e686a6aa09ae6f0720342cf7cd3d9`

## Findings

### HIGH B-AUTH-CORR-001 — Endpoint snowfall and cover chronology are not executable-authoritative

Locations: `SC-NATIVEGROUND-001.md:1823-1831` and
`SC-NATIVEPARAM-001.md:334-344`.

The draft says each clock invokes cover begin/complete once and applies the dry
receipt only at the right endpoint after positive-duration exchange. Under
`SC-SNOWCOVER-001`, however, `begin_cover_clock` seals snowfall `P` and computes
the cover used by within-clock physics. Supplying the endpoint packet to `begin`
before integration lets future material affect the preceding interval; beginning
with `P=0` and adding it after integration conflicts with completion's requirement
that the sealed start snowfall identity and amount match. The draft also does not
say whether the material event is applied before or after cover completion, or
which cover becomes the next clock's carried state.

Required correction: print one exact sequence for all clocks, including absent
prefix clocks and receipt clocks. Positive-duration physics must use only the
carried pre-event material/cover. The right-endpoint material/H credit and the
single cover/history update must be ordered so the packet affects only the next
positive interval, with the same receipt identity/amount used exactly once and
all material, cover, history, cursor, and output state committed atomically.
State how this sequence conforms to, or narrowly amends, the SnowCover proposal/
completion contract; do not silently reinterpret an hourly rate as the event.

### HIGH B-AUTH-CORR-002 — Raw optical/thermal projection is open-ended and is assigned to the wrong phase of execution

Locations: `SC-NATIVEPARAM-001.md:323-352` and
`SC-NATIVEGROUND-001.md:1833-1853`.

`optical_support` is narrative rather than a closed DTO. It does not enumerate
the SNICAR arrays, band order, direct/diffuse weights, units, source digest
meaning, thermal wavelength/angular nodes, floor properties, solar direction,
or exact site/time geometry needed to reproduce `response`, `join`, and
`boundary_response`. The selected material accepts any positive density and
grain radius even though this control is authorized only at 100 kg m^-3 and
100 micrometres. The mass union alone is not physical-response authority.

The text also requires admission to regenerate a response using “current” cover,
mass, and temperatures before owner installation. Those are evolved candidate
states and are not knowable during whole-run DTO admission. No response payload
is defined for admission to compare against, making “recomputes and validates
the response” internally inconsistent.

Required correction: define a versioned, deny-unknown-fields raw-support grammar
with exact array shapes/order/units, site geometry and clock-time/solar-angle
producer, spectral and thermal source identities, floor/material operands, and
supported domains. A digest may authenticate those raw factors but must never
select an algorithm or response. Restrict density/grain radius to the actually
qualified control values unless broader ranges receive authority. Split static
pre-owner validation (raw factors, identity, units, chronology, supported ranges)
from per-clock candidate response construction using actual forcing and the
carried material/cover/temperatures. Define the precise solar cosine/beam
projection and response tolerances on each disconnected mass interval; prohibit
interpolation across `(3,4)` and trajectory-specific prepared powers.

### HIGH B-AUTH-CORR-003 — Dry-snow producer profile and caloric model are swapped

Location: `SC-NATIVEPARAM-001.md:338-342`; controlling authority:
`SC-PRECIPCALORIC-001.md:109-128`.

The proposed receipt declares
`caloric_profile:"external_dry_snow_v1"` and
`caloric_model_id:"EXTERNAL_HP_CALORIC_V1"`. The canonical producer does the
opposite classification: producer profile is `EXTERNAL_HP_CALORIC_V1`, while
dry-snow caloric model identity is `EXTERNAL_DRY_SNOW_V1`. This would reject a
real canonical receipt or admit a mislabeled reconstruction at the ordinary
boundary.

Required correction: expose unambiguous fields equivalent to
`producer_profile:"EXTERNAL_HP_CALORIC_V1"` and
`caloric_model_id:"EXTERNAL_DRY_SNOW_V1"` (plus the dry-snow phase). If the wire
retains a field called `caloric_profile`, explicitly map it to the producer's
profile rather than the model ID. Preserve supplied signed `H`; do not recreate
it from temperature.

### HIGH B-AUTH-CORR-004 — `NativeDailySinkV2` cannot represent the admitted arrival and is not a closed, independently reconstructable sink

Location: `SC-NATIVEGROUND-001.md:1862-1878`.

The frozen control starts the day bare and ends snow-covered after a right-
endpoint arrival. Requiring `initial_snow` and `final_snow` to be nullable only
together prohibits precisely that required transition; it would also prohibit
the inverse disappearance required by full B.

Beyond this contradiction, the draft names nested objects but does not define
their exact keys, variants, array cardinalities, state/identity fields, signed
flux convention, or required-nullable rules. A single `snow_cover` and a single
`snow_response` cannot establish all 48 pre/post cover/material states and
forcing-bound responses. Day-boundary layers plus aggregate clock operands are
insufficient to independently reconstruct each clock's mass/enthalpy closure.
No equations identify external point deposits, frost/sublimation signs,
reciprocal contact cancellation, receiver debits/credits, uncancelled scales,
or the applicable `1e-9 kg m^-2` / `1e-6 J m^-2` closure tests.

Required correction: permit initial and final material nullability independently
according to actual state (`null -> present` arrival, `present -> null`
disappearance). Print a closed V2 wire grammar, including every nested exact key,
enum, identity, required-nullable field and cardinality. Retain per-clock pre/post
material and cover state (or an exactly equivalent lossless reconstruction),
point receipt, actual response identity/raw support, signed gross operands,
paired receiver entries, hydraulic/WB14/WB19 custody, and final state. Print the
mass and energy closure equations, signs, scales, tolerances, independent raw-
operand reconstruction requirement, and V1/V2 dispatch negatives. No core-
precomputed residual may substitute for independent sink reconstruction.

### HIGH B-AUTH-CORR-005 — Ownership wording can duplicate snow mass/H and the claimed “full ordinary day” exceeds the admitted success physics

Locations: `SC-NATIVEGROUND-001.md:1815-1846`,
`SC-SNOWENERGY-001.md:1146-1155`, and
`SC-LANDSURFACEENERGY-001.md:499-507`.

The owner set includes both `dry_snow` and `material` while stating that
`NativeGroundDrySnow` retains mass/H. Existing arrival authority retains the
sealed donor as provenance while the material owner alone carries physical
inventory. The new wording does not explicitly exclude `dry_snow` from storage
and closure, so two apparent mass/H owners exist.

The same section says it admits a “full ordinary day” but permits the first
increment to fail at phase crossing and explicitly leaves remap, melt, refreeze,
drainage, disappearance/bare return, and nonzero covered hydraulics on HOLD.
That is a bounded cold-control/fail-closed increment, not the package's full-B
success authority. The assumed held hour-6 forcing is not actual-May or
disappearance qualification.

Required correction: state that the sealed donor is immutable receipt evidence,
not a second material store or balance operand; identify the sole snow inventory/
enthalpy owner and exact paired exchange owners. Relabel this revision as the
bounded prescribed cold-control increment and mark it non-promotable for full B.
Add explicit test-vector/gap language preserving actual-May transition, phase
remap, melt/refreeze/drainage/disappearance, small-positive/exact-zero stores,
nonzero unallocated heat, covered hydraulics, rollback, and source-supported
sequence requirements. Do not treat an expected typed phase-crossing failure or
the assumed 24-hour input as B completion, implementation acceptance, or default
authority.

### MEDIUM B-AUTH-CORR-006 — New binding obligations are outside required guard/BEI structures, and SnowFreeze has an empty revision

Locations: `SC-NATIVEGROUND-001.md:1855-1883`,
`SC-NATIVEPARAM-001.md:363-369`, `SC-SNOWENERGY-001.md:1144-1157`,
`SC-LANDSURFACEENERGY-001.md:499-509`, and
`SC-SNOWFREEZE-001.md:1-17`.

New `INV-NATIVEGROUND-038/039` and `INV-NATIVEPARAM-015/016` are prose additions,
not integrated into the contracts' invariant/guard, alias/unit, test-vector,
gap, and Binding Exposure Index structures. SnowEnergy places revision narrative
inside its `Binding Exposure Index` before the existing v14 adapter/table; LSE
adds precedence after the gap register without a mapped invariant/guard/BEI row.
SnowFreeze increments 139 to 140 with no substantive amendment or change-log
entry. Supplied strict-exposure failures confirm that the draft structure is not
promotion-ready; inherited draft/flagged statuses must not be “fixed” by
promoting held physics or weakening the checker.

Required correction: integrate each new binding into the canonical invariant and
guard maps with named typed failures, aliases/units, tests, gap disposition, and
BEI rows. Move precedence narrative to a valid section while preserving every
existing draft/flagged/HOLD classification. Either remove the SnowFreeze version
bump because no authority changed, or add the precise dependency/ownership
amendment and corresponding change log/guard/BEI mapping. Resolve exposure gates
by correcting contract structure/vocabulary, never by broad lifecycle promotion
or validator relaxation.

## Residual evidence and acceptance limits

- The supplied units/exposure logs are structural evidence only. Three exposure
  contracts currently fail and none of the logs establishes physical correctness.
- No implementation, runtime response reconstruction, actual snowy-day output,
  sink closure, rollback, performance, full-B transition, or default behavior
  was reviewed or accepted.
- The prescribed hours 6--24 held control is explicitly
  `ASSUMED_FOR_EXECUTION`; it is not an observed/actual-May, calibration,
  validation, disappearance, or full-B qualification case.
- Existing unpromoted SnowEnergy, SnowFreeze, and LandSurfaceEnergy physics
  remains on HOLD. This review does not authorize broad contract promotion.

## Recommendation

**HOLD.** Correct all six findings and return the exact amended contract cut for
same-review verification before contract-derived implementation begins. No
implementation or default adoption is accepted by this review.
