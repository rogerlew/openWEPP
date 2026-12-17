# B authority draft — secondary QA/evidence review r1

**Static review only.** Reviewed base `bdb97a2ff` plus the six changed canonical
contracts: SC-NATIVEGROUND r36, SC-NATIVEPARAM r16, SC-PRECIPCALORIC r4,
SC-SNOWENERGY r15, SC-SNOWFREEZE r140, and SC-LANDSURFACEENERGY r4.  No source,
package, or contract edits were made by this reviewer.  This is not
implementation, security, full-B, or default-adoption acceptance.

## Blocking findings

### B-QA-1 — Critical — `SC-NATIVEPARAM-001.md` r16 vs `SC-PRECIPCALORIC-001.md` INV-PRECIPCALORIC-003

`DrySnowReceipt` reverses the two sealed identity literals: it specifies
`caloric_profile:"external_dry_snow_v1"` and
`caloric_model_id:"EXTERNAL_HP_CALORIC_V1"`.  The producer authority specifies
that `EXTERNAL_HP_CALORIC_V1` is the profile and `EXTERNAL_DRY_SNOW_V1` is the
dry-snow model.  This makes the nominally typed endpoint receipt impossible to
validate consistently and risks accepting the wrong cross-caloric identity.

**Required correction:** use the producer's exact profile/model identities (and
their canonical field names) consistently in the DTO and every receiver rule;
add a contract-derived negative that rejects the swapped pair.  Do not relax the
sealed identity check.

### B-QA-2 — Critical — `SC-NATIVEGROUND-001.md` r36 `NativeDailySinkV2`

The sink says `initial_snow` and `final_snow` are nullable only together, while
the same draft admits an endpoint dry-snow receipt and describes `SnowClock`
receipt/null custody.  A legal first right-endpoint arrival from a bare initial
state necessarily has `initial_snow:null` and `final_snow:Some`; the paired-null
rule rejects that required arrival chronology (and similarly obscures a later
supported disappearance case, even though disappearance remains held).

**Required correction:** define V2 state cardinality by physical chronology,
including the allowed bare-to-occupied endpoint arrival in this bounded scope,
and explicitly reject only transitions outside the admitted B control.  Give the
exact initial/final state grammar and a negative/positive state-transition
matrix; do not solve the contradiction by suppressing the receipt or by claiming
general disappearance support.

### B-QA-3 — Critical — `SC-NATIVEGROUND-001.md` r36 and `SC-NATIVEPARAM-001.md` r16

The draft calls the input a complete/closed DTO and V2 independently
reconstructible, but key nested terms have no grammar or admissibility rule:
`SnowClock`'s point receipt/null, gross frost/sublimation, vapor heat,
per-receiver SW/LW/sensible/contact, hydraulic/WB14/WB19 operands,
`snow_cover` history, `snow_response`, and its ``qualified raw material/optical
support provenance`` are only prose labels.  There is consequently no exact
field set, unit/basis, nullability, identity binding, receipt-to-clock relation,
or validation precedence for a consumer/reconstructor.  “Recomputed receipt
digest” also lacks the canonical byte encoding and declared inputs.

**Required correction:** provide exact nested closed grammars and field sets,
units/bases, nullable rules, 48-clock/request membership and global-ID binding,
raw support/source SHA and material/site binding, canonical digest serialization,
and fail-closed validation order.  Name the independent raw spectral/time-domain
reconstruction inputs and limits, rather than allowing an opaque prepared
response to become authority.

### B-QA-4 — High — `SC-NATIVEPARAM-001.md` r16 control status

`control` admits caller-provided `observed_qualified` without a qualification
authority, source record, or validator.  That conflicts with the existing
ordinary rule that a digest never qualifies a caller and permits a caller label
to imply observational qualification.  The draft only constrains
`ASSUMED_FOR_EXECUTION`, not the observed alternative.

**Required correction:** make `observed_qualified` unavailable in this bounded
ordinary DTO until a separate canonical qualification record and verifier exist,
or define its non-caller, immutable qualification authority and required evidence
exactly.  The frozen cold-24h control must remain
`ASSUMED_FOR_EXECUTION`, with actual-May/full-B/disappearance qualification still
HOLD.

### B-QA-5 — High — BEI placement and vocabulary in `SC-SNOWENERGY-001.md`, `SC-SNOWFREEZE-001.md`, `SC-LANDSURFACEENERGY-001.md`; missing new mappings in `SC-NATIVEGROUND-001.md` and `SC-NATIVEPARAM-001.md`

The new SNOWENERGY revision is placed immediately under `## Binding Exposure
Index`, and LSE similarly places r4 before alias/guard material.  The BEI parser
therefore consumes non-BEI narrative.  Existing SNOWENERGY/SNOWFREEZE/LSE rows
use `draft` / `flagged-binding-addition`, producing retained exposure failures.
Additionally, the NativeGround and NativeParam BEI rows still map only the prior
ordinary V1 invariants (036/037 and 013/014), leaving r36's 038/039 and r16's
015/016 without a specific binding record.

**Required correction:** move r15/r4 narrative to proper revision sections
outside BEI parsing; add explicit narrow rows for the new obligations using only
the accepted status/classification vocabulary (for example active
`unpromoted-binding` where that is the repository's appropriate unpromoted
state), with notes that preserve all implementation/default/full-B HOLDs.  Add
separate NativeGround/NativeParam mappings for 038/039 and 015/016.  Do not
silently convert draft/held science into active runtime/default authority.

## Evidence and disposition

Author-provided prechecks report all six unit checks PASS.  NativeGround,
NativeParam, and PrecipCaloric exposure checks PASS; SnowEnergy, SnowFreeze, and
LandSurfaceEnergy exposure checks are retained FAILs for the BEI placement/status
issues above.  No independent raw spectral/time integration was run in this
authority-only review; it remains required evidence once a frozen protocol and
implementation exist.

**Verdict: HOLD.** Resolve B-QA-1 through B-QA-5 and rerun the affected
contract/exposure/BEI checks before this authority draft can be accepted.  No
production or default-adoption conclusion follows.
