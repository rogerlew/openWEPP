---
contract_id: SC-PRECIPCALORIC-001
title: External Prescribed-Phase Precipitation Caloric Producer Contract
status: approved
maturity: active
owner: openWEPP maintainers + hydrology reviewer
contract_version: 6
producer_scope:
  - external prescribed rain and dry-snow equilibrium-temperature/enthalpy preparation
consumer_scope:
  - native liquid receipt and bounded discrete dry-snow material receiver
evidence_level: static
last_reviewed: 2026-12-13
supersedes: []
superseded_by: []
---

# SC-PRECIPCALORIC-001 External prescribed-phase precipitation caloric producer

## Purpose and scientific scope

This contract defines a pure external-input preparation profile, distinct from
`OPENWEPP_NATIVE_C3_ENTHALPY_V1`. It is limited to prescribed,
non-supercooled rain and prescribed dry snow. It defines neither acquisition,
spatial alignment, humidity conversion, precipitation partition, wet snow,
snow receipt ownership, C3, Direct runtime invocation, nor default activation.
Only the discrete end-of-clock dry receiver of SC-NATIVEGROUND-001
revision 20 may accept an externally prepared EXTERNAL_DRY_SNOW_V1
receipt. Native liquid validation remains rain-only. Neither receiver
invokes this producer to infer a missing input.

## Authority anchors

| ID | Authority | Contract use | Evidence |
|---|---|---|---|
| REF-PRECIPCALORIC-HP2013 | Harder & Pomeroy (2013), Appendix A.5--A.11, https://research-groups.usask.ca/hydrology/documents/pubs/papers/harder_pomeroy_2013.pdf | fixed-phase vapor-density residual, diffusivity, conductivity, and phase-specific latent expressions (`Lv`, `Ls`) | [DIRECT][Static] |
| REF-PRECIPCALORIC-BUCK1981 | Buck (1981), https://journals.ametsoc.org/doi/pdf/10.1175/1520-0450%281981%29020%3C1527%3ANEFCVP%3E2.0.CO%3B2; NCAR transcription https://www.eol.ucar.edu/data-software/conventions-and-standards/water-vapor-pressure-formulations | `ei2` ice saturation for dry-snow fixed phase only | [DIRECT][Static] |
| REF-PRECIPCALORIC-NATIVE-CALORIC | SC-NATIVEGROUND-001:147,647,663 | adopted `Tf=273.15`, `Lf=333600`, `cw=4218`, and `ci=2106` phase-reference constants | [DIRECT][Static] |
| REF-PRECIPCALORIC-VECTORS | `docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/hp-producer-independent-reference-20261211.py` and `.log` | independent 80-digit equation reconstruction and frozen vectors | [INFERENCE][Ran] |

## Variables and units

| Symbol | Units | Meaning / domain |
|---|---|---|
| `e_a` | `Pa` | externally supplied actual vapor pressure; finite `>=0` |
| `T_a`, `T` | `K` | air and solved hydrometeor temperature; `T_a in [250,320]` |
| `m` | `kg m^-2` | finite prescribed phase mass, `>=0` |
| `H` | `J m^-2` | signed phase-reference enthalpy |
| `D` | `m^2 s^-1` | molecular diffusivity |
| `k` | `W m^-1 K^-1` | air conductivity |
| `rho` | `kg m^-3` | vapor density |
| `L_v`, `L_s` | `J kg^-1` | vaporization/sublimation latent heat |
| `Tf`, `t` | `K`, `K` | `Tf=273.15 K`; `t=T-Tf` for every saturation/latent expression |
| `profile`, `model_id` | enum | `EXTERNAL_HP_CALORIC_V1`; rain `NATIVEGROUND_LIQUID_V1`, dry snow `EXTERNAL_DRY_SNOW_V1` |
| `provenance` | immutable record | convention, method, reference, source identity, support, literal `Pa` units |
| `evaluations`, `midpoint_evaluations` | count | endpoint-plus-midpoint and midpoint-only residual calls |
| `half_width`, `abs_residual` | `K`, `kg m^-3` | terminal solver diagnostics |

## Algorithm state surfaces

Input is the fixed phase, `m`, `T_a`, `e_a`, and immutable provenance:
humidity convention (direct vapor pressure or explicit water/ice-RH conversion),
conversion method/reference, source identity, support, and literal `Pa` units.
Output is either a zero-mass result or a receipt preserving phase, mass,
provenance, model identity, profile identity, `H`, solved `T`, and convergence
metadata. This pure producer mutates no state.

## Algorithm specification

1. Public constructors independently validate finite/nonnegative `e_a` and
   `m`, and finite typed `T_a`; they have no total cross-constructor order.
   `produce` then validates complete nonblank provenance with literal `Pa`,
   applies `T_a in [250,320] K`, and receives already-valid wrapped `e_a,m`.
2. For `m=0`, return exactly `H=0` with preserved phase/mass/provenance and no
   root or residual evaluation.
3. For positive mass, retain the prescribed phase before iteration. Define
   `D=2.06e-5*(T_a/273.15)^1.75`, `k=0.000063*T_a+0.00673`,
   `rho(e,T)=0.01801528*e/(8.31441*T)`,
   `L_v=1000*(2501-2.361*(T-273.15))`, and
   `L_s=1000*(2834.1-.29*t-.004*t^2)`, where `t=T-Tf` and `Tf=273.15 K`.
4. Solve exactly one canonical bounded bisection of
   `f(T)=rho(e_s_phase(T),T)+(k/D)*(T-T_a)/L_phase(T)-rho(e_a,T_a)`.
   Rain uses `e_s=611*exp(17.3*t/(237.3+t)) Pa` on `[273.15,320] K`;
   dry snow uses Buck `e_i=611.15*exp(22.452*t/(272.55+t)) Pa` on
   `[250,273.15] K`. Dry snow's continuous `L_s` at `Tf` is the explicit
   fixed-phase adaptation: it does not apply the paper's temperature-selected
   phase behavior or authorize a phase switch.
5. Evaluate lower then upper endpoint. Return the first exact-zero endpoint in
   that order only after both evaluations; otherwise require `f_lo<0<f_hi`.
   For at most 40 midpoints, use `lo.midpoint(hi)`, reject an unchanged bound,
   evaluate, test pre-update `(hi-lo)/4 <=5e-9 K` and
   `abs(f)<=1e-12 kg m^-3`, then update `lo` on `f<=0` or `hi` on `f>0`.
6. Emit once: rain `H=m*(333600+4218*(T-273.15))`; dry snow
   `H=m*2106*(T-273.15)`.

## Branch and guard table

| Trigger | Guard class / enforcement path | Failure behavior |
|---|---|---|
| blank provenance field or units not literal `Pa` | runtime constructor/`produce` provenance validator | typed provenance failure |
| nonfinite/negative `e_a` or `m`; nonfinite `T_a` | public typed constructors | typed domain failure at construction; no invented combined precedence |
| out-of-domain finite `T_a` | `produce` range guard after provenance | typed air-temperature-range failure |
| `m=0` after `produce` validation | explicit zero branch | exact sealed zero result; no solve |
| nonfinite arithmetic | canonical bisector evaluator check | typed arithmetic failure |
| finite non-strict bracket | canonical bisector bracket guard | typed incompatible-bracket failure |
| midpoint equals a bound | canonical bisector progress guard | typed stagnation failure |
| 40 midpoints without joint condition | canonical bisector budget guard | typed exhaustion; no alternate solver |

## Invariants and invariant guard map

| ID | Statement | Guard | Failure posture | Authority / evidence |
|---|---|---|---|---|
| INV-PRECIPCALORIC-001 | Producer preserves supplied phase/mass/provenance and uses only the bounded fixed-phase solver. | typed provenance/domain/bracket/arithmetic/stagnation/exhaustion failure | hard typed failure | REF-PRECIPCALORIC-HP2013, REF-PRECIPCALORIC-BUCK1981 [DIRECT][Static] |
| INV-PRECIPCALORIC-002 | No RH inference, convention switch, clamp, phase repartition, dry-day implicit temperature, or second solver is admitted. | external-only HOLD | promotion HOLD | [INFERENCE][Static] |
| INV-PRECIPCALORIC-003 | Result profiles are `EXTERNAL_HP_CALORIC_V1`; rain is `NATIVEGROUND_LIQUID_V1` using the adopted native liquid reference; dry snow is the explicitly versioned `EXTERNAL_DRY_SNOW_V1` sensible reference. | immutable sealed result identity/provenance | hard typed failure / only INV-NATIVEGROUND-022 admits dry snow | REF-PRECIPCALORIC-NATIVE-CALORIC [DIRECT][Static] + fixed-phase adaptation [INFERENCE][Static] |
| INV-PRECIPCALORIC-004 | Shared scalar psychrometric primitives preserve existing phase-wrapper units, operation order, and auto-phase behavior; this fixed-phase producer selects its branch before iteration and does not thereby amend the existing phase API. | existing wrapper regression tests plus producer vectors | hard test failure / promotion HOLD | [INFERENCE][Static] |
| OBL-PRECIPCALORIC-P-001 | No runtime partition, C3 path, Direct invocation of the producer, wet-snow route or default activation. A dry-snow receiver may only accept a sealed receipt under INV-NATIVEGROUND-022. | promotion HOLD | promotion HOLD | [INFERENCE][Static] |

### Revision 4: qualified ordinary endpoint receiver

[INFERENCE][Static] The sole additional receiver is the revision-36 ordinary
cold-snow clock in `SC-NATIVEGROUND-001`. It accepts a sealed
`EXTERNAL_DRY_SNOW_V1` result exactly once at the declared right endpoint with
matching binding, clock support, receiver lineage, phase/profile/model and
signed H. The receiver preserves the producer's 2106 J kg^-1 K^-1 source
reference and does not recreate H from T. It neither calls `produce` nor
infers a receipt from a rate. Partition, wet snow, C3, default activation and
all unqualified receivers remain HOLD.

Receiver admission consumes, and never invokes, an externally prepared complete
sealed result `{phase,producer_profile,caloric_model_id,mass_kg_m2,
enthalpy_j_m2,temperature_k,provenance,solver_witness}`. It validates exact dry
identities, finite units/binding/clock lineage, immutable provenance, and the
producer bisection witness before sealing its receiver copy. Missing or
inconsistent operands are typed `ExternalDryReceiptAdmission` failures; caller
labels/digests never qualify. Zero mass preserves producer semantics: H is zero
and no temperature, endpoint event, or positive inventory is invented.

### Revision 5: supplied dry-receipt consistency verification

[DIRECT][Static] SC-NATIVEPARAM-001 revision 18 carries actual producer Ta/e_a
and the bounded bisection witness. The receiver validates that supplied witness
with the canonical residual and step arithmetic; it does not call `produce` or
`solve`, search for another candidate, or replace supplied T/H. For positive P,
validate the provided H bits using the producer's existing operation order:
`sensible=2106.0*(T-273.15); comparison_H=P*sensible`. Reject unequal bits as
`ExternalDryReceiptAdmission`, then discard comparison_H and preserve the
supplied H unchanged. This is an explicit validation-only exception to the
no-recomputation wording: no computed comparison value becomes a receipt,
material credit, or atmospheric debit. Native material still uses its distinct
2100 J kg^-1 K^-1 inverse after the supplied H is credited once. Keep this check
and witness verification in the meteorology owner with shared canonical scalar
operations; no duplicate runner physics or second production root solver.

A present zero-result wire envelope retains its complete receipt custody in
input/output while P=H=0, T and solver_witness are null, and no positive-material
event/store/age contribution is made. Null receipt is separately the absence of
an envelope. Invalid/missing/crossed inputs, metadata, caloric H or zero/null
semantics reject atomically. Required tests include valid endpoint/midpoint
seals, impossible witness, altered H with valid P/T/witness, exact supplied-H
bit preservation, and zero-envelope/null/replay/output crossover. This does not
qualify an observation, change producer physics, or activate a default.

### Revision 6: closed external dry-receipt checkpoint custody

[INFERENCE][Static] A positive externally admitted dry receipt may cross a
restart boundary only as a versioned closed record containing exact `m`, `H`,
`T`, complete vapor-pressure provenance, and every bounded witness coordinate
(`T_a`, `e_a`, evaluation counts, half-width and residual). Restore constructs
typed operands and calls the same external-dry re-admission gate; it never
calls `produce`, reruns a solver to replace the receipt, or trusts a serialized
profile/model label. Unsupported origins, zero receipts, schema/version errors,
malformed provenance, changed witness coordinates, or changed `m`/`H`/`T` fail
before a consumer receives material. A successful restore retains supplied `m`
and `H` bits and has the ordinary external dry identity/profile. This changes
no caloric law, solver, tolerance, phase selection, or producer activation.

## Producer and consumer obligations

External owners supply the actual pressure and immutable provenance; they own
all RH conversion and alignment. Consumers preserve the receipt and must not
recompute its caloric energy or add a second atmospheric debit. Rain admission,
if ever requested, remains governed by `SC-NATIVEGROUND-001`; only the separate
discrete receiver may credit actual signed dry-snow H and project
its 2106 J kg^-1 K^-1 source reference to snow with 2100 J kg^-1 K^-1.

## Symbol alias map

| Canonical symbol | Boundary/API name | Scope | Units check | Owner contract |
|---|---|---|---|---|
| `phase` | `PrecipitationCaloricInput.phase` | producer input | enum; no conversion | SC-PRECIPCALORIC-001 |
| `m` | `PrecipitationCaloricInput.mass` | producer input | `AreaMass`, `kg m^-2`; typed wrapper | SC-PRECIPCALORIC-001 |
| `T_a` | `PrecipitationCaloricInput.air_temperature` | producer input | `TemperatureKelvin`, `K`; typed wrapper | SC-PRECIPCALORIC-001 |
| `e_a` | `PrecipitationCaloricInput.actual_vapor_pressure` | producer input | `ActualVaporPressurePascals`, literal `Pa`; typed wrapper | SC-PRECIPCALORIC-001 |
| `vapor_pressure_provenance` | `PrecipitationCaloricInput.vapor_pressure_provenance` | producer input | immutable record; `units()` literal `Pa` | SC-PRECIPCALORIC-001 |
| `humidity_convention` | `VaporPressureProvenance::convention()` | provenance accessor | enum; no conversion | SC-PRECIPCALORIC-001 |
| `conversion_method` | `VaporPressureProvenance::conversion_method()` | provenance accessor | nonblank string | SC-PRECIPCALORIC-001 |
| `conversion_reference` | `VaporPressureProvenance::conversion_reference()` | provenance accessor | nonblank string | SC-PRECIPCALORIC-001 |
| `source_identity` | `VaporPressureProvenance::source_identity()` | provenance accessor | nonblank string | SC-PRECIPCALORIC-001 |
| `support` | `VaporPressureProvenance::support()` | provenance accessor | nonblank string | SC-PRECIPCALORIC-001 |
| `pressure_units` | `VaporPressureProvenance::units()` | provenance accessor | literal `Pa`; no conversion | SC-PRECIPCALORIC-001 |
| `phase` | `PrecipitationCaloricReceipt::phase()` | positive result accessor | enum; preserved | SC-PRECIPCALORIC-001 |
| `caloric_model_id` | `PrecipitationCaloricReceipt::caloric_model_id()` | positive result accessor | versioned enum; no conversion | SC-PRECIPCALORIC-001 |
| `producer_profile` | `PrecipitationCaloricReceipt::producer_profile()` | positive result accessor | versioned enum; no conversion | SC-PRECIPCALORIC-001 |
| `m` | `PrecipitationCaloricReceipt::mass()` | positive result accessor | `AreaMass`, `kg m^-2`; typed wrapper | SC-PRECIPCALORIC-001 |
| `T` | `PrecipitationCaloricReceipt::temperature()` | positive result accessor | `TemperatureKelvin`, `K`; typed wrapper | SC-PRECIPCALORIC-001 |
| `H` | `PrecipitationCaloricReceipt::enthalpy()` | positive result accessor | `AreaEnergy`, `J m^-2`; typed wrapper | SC-PRECIPCALORIC-001 |
| `vapor_pressure_provenance` | `PrecipitationCaloricReceipt::vapor_pressure_provenance()` | positive result accessor | immutable record; literal `Pa` | SC-PRECIPCALORIC-001 |
| `evaluations` | `PrecipitationCaloricReceipt::convergence().evaluations` | positive diagnostic | count; no conversion | SC-PRECIPCALORIC-001 |
| `midpoint_evaluations` | `PrecipitationCaloricReceipt::convergence().midpoint_evaluations` | positive diagnostic | count; no conversion | SC-PRECIPCALORIC-001 |
| `half_width` | `PrecipitationCaloricReceipt::convergence().half_width_k` | positive diagnostic | `K`; bounded scalar diagnostic | SC-PRECIPCALORIC-001 |
| `abs_residual` | `PrecipitationCaloricReceipt::convergence().absolute_residual_kg_m3` | positive diagnostic | `kg m^-3`; bounded scalar diagnostic | SC-PRECIPCALORIC-001 |
| `external_dry_checkpoint` | `PrecipitationCaloricReceipt::{external_dry_checkpoint_v1,restore_external_dry_checkpoint_v1}` | restart custody | complete versioned scalar/provenance/witness record; restore via canonical admission | SC-PRECIPCALORIC-001 revision 6 |
| `phase` | `ZeroMassPrecipitationCaloricReceipt::phase()` | zero-mass accessor | enum; preserved | SC-PRECIPCALORIC-001 |
| `m=0` | `ZeroMassPrecipitationCaloricReceipt::mass()` | zero-mass accessor | `AreaMass`, `kg m^-2`; typed wrapper | SC-PRECIPCALORIC-001 |
| `H=0` | `ZeroMassPrecipitationCaloricReceipt::enthalpy()` | zero-mass accessor | `AreaEnergy`, `J m^-2`; typed wrapper | SC-PRECIPCALORIC-001 |
| `caloric_model_id` | `ZeroMassPrecipitationCaloricReceipt::caloric_model_id()` | zero-mass accessor | versioned enum; no conversion | SC-PRECIPCALORIC-001 |
| `producer_profile` | `ZeroMassPrecipitationCaloricReceipt::producer_profile()` | zero-mass accessor | versioned enum; no conversion | SC-PRECIPCALORIC-001 |
| `vapor_pressure_provenance` | `ZeroMassPrecipitationCaloricReceipt::vapor_pressure_provenance()` | zero-mass accessor | immutable record; literal `Pa` | SC-PRECIPCALORIC-001 |
| `result` | `produce(input)` -> `PrecipitationCaloricResult::{Receipt,ZeroMass}` | producer boundary | typed enum; no conversion | SC-PRECIPCALORIC-001 |

Issued payload fields are private and read-only. The zero-mass variant has no
`temperature` or `convergence` field/accessor.

## Invariant guard map

| Invariant ID | Enforcement path | Guard class | Failure behavior | Gate impact | Evidence artifact |
|---|---|---|---|---|---|
| INV-PRECIPCALORIC-001 | `VaporPressureProvenance::try_new`/`validate`; typed `ActualVaporPressurePascals` and `AreaMass` constructors; `produce`; `solve_canonical_bisector`; private payload construction | runtime | typed `MissingProvenance`, `InvalidProvenanceUnits`, `NonFinite`, `BelowMinimum`, `AirTemperatureOutOfRange`, `NonFiniteArithmetic`, `IncompatibleBracket`, `Stagnation`, or `Exhausted`; no receipt | blocking hard-fail; no promotion | `crates/openwepp-meteorology/src/precipitation_caloric.rs`; `crates/openwepp-meteorology/tests/precipitation_caloric.rs` |
| INV-PRECIPCALORIC-002 | `produce` has no RH conversion, clamp, repartition, implicit temperature, or alternate solver; source review scans API/call surface | governance | no alternate behavior; external-only scope remains `HOLD` | promotion `HOLD` | `hp-authority-final-profile-checklist-20261211.md`; contract algorithm/obligation text |
| INV-PRECIPCALORIC-003 | `model_id(phase)` and immutable private receipt fields; read-only accessors; native liquid receiver admits rain only | runtime + governance | identity cannot mutate; dry-snow receipt restricted to INV-NATIVEGROUND-022 | blocking identity guard; receiver promotion `HOLD` | producer source; `SC-NATIVEGROUND-001` supplied-H section |
| INV-PRECIPCALORIC-004 | shared `psychrometrics` calls in `residual`; unit/regression and frozen vector tests; phase selected before `solve` | test + runtime | typed test failure or vector mismatch; promotion `HOLD` | blocking touched-family evidence gate | `crates/openwepp-meteorology/src/psychrometrics.rs`; `crates/openwepp-meteorology/tests/precipitation_caloric.rs` |
| INV-PRECIPCALORIC-005 | closed receipt export accepts only externally admitted positive dry custody; restore rebuilds typed input and calls `admit_external_dry_receipt` | runtime + test | typed admission failure before consumer mutation; no producer rerun or normalization | blocking restart custody guard | `crates/openwepp-meteorology/src/precipitation_caloric.rs` |
| OBL-PRECIPCALORIC-P-001 | no partition/C3/Direct/wet-snow/default caller admitted; governance review and profile checklist | governance + profile | explicit `HOLD` outside INV-NATIVEGROUND-022 | promotion `HOLD` | `hp-authority-final-profile-checklist-20261211.md`; producer/consumer obligations |

## Constants and unit-governance map

### Constants and parameters with provenance

| Symbol/constant | Value | Units | Provenance | Boundary/typing |
|---|---:|---|---|---|
| `Tf` / `FREEZING_K` | `273.15` | `K` | REF-PRECIPCALORIC-NATIVE-CALORIC | bounded internal scalar |
| `MIN_AIR_K`, `MAX_AIR_K` | `250.0`, `320.0` | `K` | fixed producer domain | bounded internal scalars; `produce` guard |
| `MAX_MIDPOINTS` | `40` | count | fixed solver budget | bounded internal scalar; bisector guard |
| `HALF_WIDTH_K`, `RESIDUAL_KG_M3` | `5e-9`, `1e-12` | `K`, `kg m^-3` | fixed solver tolerances | bounded internal scalars; joint convergence guard |
| `2.06e-5`, `1.75` | exact diffusivity literals | `m^2 s^-1`, dimensionless | REF-PRECIPCALORIC-HP2013 | checked internal scalar |
| `0.000063`, `0.00673` | exact conductivity literals | `W m^-1 K^-1` expression | REF-PRECIPCALORIC-HP2013 | checked internal scalar |
| `0.01801528`, `8.31441` | exact density literals | `kg mol^-1`, `J mol^-1 K^-1` | REF-PRECIPCALORIC-HP2013 | checked internal scalar; `e_a` stays `Pa` |
| `611`, `17.3`, `237.3` | exact rain saturation literals | `Pa`, dimensionless, `K` offset | REF-PRECIPCALORIC-HP2013 | checked internal scalar |
| `611.15`, `22.452`, `272.55` | exact dry-snow saturation literals | `Pa`, dimensionless, `K` offset | REF-PRECIPCALORIC-BUCK1981 | checked internal scalar; producer-only branch |
| `2501`, `2.361`, `1000` | exact rain `L_v` literals | `kJ kg^-1`, `kJ kg^-1 K^-1`, scale | REF-PRECIPCALORIC-HP2013 | checked internal scalar |
| `2834.1`, `0.29`, `0.004`, `1000` | exact dry-snow `L_s` literals | `kJ kg^-1`, temperature terms, scale | REF-PRECIPCALORIC-HP2013 | checked internal scalar; no phase switch |
| `333600`, `4218` | exact rain enthalpy literals | `J kg^-1`, `J kg^-1 K^-1` | REF-PRECIPCALORIC-NATIVE-CALORIC | native liquid source; typed `AreaEnergy` output |
| `2106` | exact dry-snow enthalpy literal | `J kg^-1 K^-1` | REF-PRECIPCALORIC-NATIVE-CALORIC fixed-phase producer adaptation | typed `AreaEnergy`; exact signed dry receipt |

### Unit-governance map

| Symbol | Declared units | Boundary registry entry | Conversion helper | Scalar exception | Publication metadata |
|---|---|---|---|---|---|
| `m` | `kg m^-2` | `AreaMass` | none | none | `mass()` |
| `H` | `J m^-2` | `AreaEnergy` | none | none | `enthalpy()` |
| `T_a`, `T` | `K` | `TemperatureKelvin` | none in fixed-K API | none | input/receipt accessors |
| `e_a` | literal `Pa` | `ActualVaporPressurePascals` | no kPa/RH conversion | none | provenance accessor |
| `D` | `m^2 s^-1` | no public registry entry | none | checked private scalar | not published |
| `k` | `W m^-1 K^-1` | no public registry entry | none | checked private scalar | not published |
| `rho` | `kg m^-3` | no public registry entry | none | checked private scalar | not published |
| `L_v`, `L_s` | `J kg^-1` | no public registry entry | none | checked private scalar | not published |
| `evaluations`, `midpoint_evaluations` | count | `ConvergenceMetadata` | none | typed `usize` diagnostics | `convergence()` |
| `half_width_k` | `K` | `ConvergenceMetadata` | none | bounded scalar diagnostic | `convergence()` |
| `absolute_residual_kg_m3` | `kg m^-3` | `ConvergenceMetadata` | none | bounded scalar diagnostic | `convergence()` |

## Tolerance and numeric notes

There are exactly two endpoint evaluations and at most 40 midpoint evaluations
(at most 42 residual evaluations). A non-endpoint admission requires both
half-width `<=5e-9 K` and residual `<=1e-12 kg m^-3`; an exact endpoint is the
separate contractual return before midpoint admission. Independent reconstruction bounds
`0.0002631475589941321 < df/dT < 0.006834560374947108 kg m^-3 K^-1`, with
40-step temperature bound `4.260982677806169e-11 K` and residual bound
`2.982687874464318e-13 kg m^-3`, below the `1e-8 K` target.

## Calibration and identifiability posture

`CALIBRATION_NOT_APPLICABLE`: all constants/equations are source-fixed and
inputs are externally supplied. `science_implementation_status=IMPLEMENTED`,
`calibration_evidence_status=NOT_APPLICABLE`, and
`identifiability_status=NOT_APPLICABLE`. This does not claim observational rain
temperature accuracy; no qualified phase-temperature dataset is installed.

## Test-vector obligations

Use frozen Pa inputs, not a production RH helper: rain
`(293.15,1875.6061790746926820)->290.6624070209107068 K`, rain
`(278.15,611.1958668069134697)->275.8291461643288819 K`, dry snow
`(268.15,321.3766348539432437)->267.1864960783405881 K`, and dry snow
`(263.15,129.9362373140131086)->261.3532483642143387 K`. Verify independent
phase enthalpy, phase/mass/provenance/profile identity, four exact endpoints,
phase-specific bracket rejection, zero-mass common-validation precedence,
typed pressure/provenance failure, evaluator call count, stagnation, nonfinite
arithmetic, and exhaustion after exactly 42 calls.

## Binding Exposure Index

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `PRECIPCALORIC-EXTERNAL-HP-V1` | Harder--Pomeroy 2013; Buck 1981 | `active` | `maps-to-existing-INV` | `INV-PRECIPCALORIC-001, INV-PRECIPCALORIC-002, INV-PRECIPCALORIC-003, INV-PRECIPCALORIC-004, INV-PRECIPCALORIC-005, OBL-PRECIPCALORIC-P-001` | `none` | external rain/dry snow only; no activation |

## Gap register and promotability

| Gap ID | Statement | Promotability |
|---|---|---|
| GAP-PRECIPCALORIC-001 | No qualified observed rain/dry-snow temperature calibration dataset exists. | non-promotable for observational-accuracy claims |
| GAP-PRECIPCALORIC-002 | Independent correctness and QA verified the narrow authority/source; labeled preproducer-source RED and exact-source GREEN replay are retained in the active package. | RESOLVED for narrow authority; general runtime/default exclusions remain |
| GAP-PRECIPCALORIC-003 | No general runtime/default activation beyond the discrete receiver. | HOLD |

## Change log

| Date | Version | Change |
|---|---|---|
| 2026-12-11 | 1 | Relocated the complete external prescribed-phase caloric authority from broad draft surfaces; no equation, threshold, or activation change. |
| 2026-12-11 | 2 | Clarified constructor versus producer validation ordering, sealed-result immutability, guard/failure schema, aliases, and unit surfaces; no equation, threshold, or activation change. |
| 2026-12-13 | 3 | Admit only the sealed dry arrival under INV-NATIVEGROUND-022. Producer equations, phase and solver remain unchanged. |
| 2026-12-16 | 4 | Added the qualified ordinary cold-clock receiver; producer equations and no-inference posture remain unchanged. |

| 2026-12-17 | 5 | Clarify validation-only sealed dry witness/H consistency and custody-only zero envelopes; producer and native caloric laws unchanged. Static authority dual-reviewed; implementation remains HOLD. |
| 2026-12-18 | 6 | Define closed checkpoint custody for externally admitted positive dry receipts and canonical re-admission on restore; no caloric or solver change. |
