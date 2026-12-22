---
contract_id: SC-NATIVEPARAM-001
title: Bounded External Native-Ground Parameter Producer Contract
status: approved
maturity: active
owner: openWEPP maintainers + land-surface-energy/soil reviewer
contract_version: 28
producer_scope:
  - closed dry 2022 June 22 through 23 RME sequence under INV-NATIVEPARAM-011
  - model-derived thermal, hydraulic, initial-column, and generic litter parameters for RME Douglas Fir NRP 1 only
  - authenticated external June 30 2024 point forcing and supplied rain receipts for the bare RME scenario
  - authenticated June management and 2 m temperature extrema for the plant-free unit plot
consumer_scope:
  - explicit native-ground configuration assembly and authenticated RME native daily results
  - default-off ordinary supplied-native admission, including the bounded two-OFE V4 liquid-transfer route; no legacy publication or activation
evidence_level: static
last_reviewed: 2026-12-21
supersedes: []
superseded_by: []
---

# SC-NATIVEPARAM-001 Bounded external native-ground parameter producer

## Purpose and scope

This contract admits development of one pure, immutable external model-parameter producer for
the Reynolds Mountain East (RME) Douglas Fir NRP 1 profile (`IERCO00TW`).  It
produces the existing `NativeGroundParameters` plus inseparable model-derived
provenance and limitations. Its adopted singleton branch also produces one
immutable Direct-admissible native initial column per selected analysis.  It is not a default,
calibration, site validation, spin-up, vegetation-transfer, legacy-WB11/SCON,
or general caller authority. Revision 15 separately specifies an adopted,
default-off supplied-model boundary. It does not extend the RME producer,
qualify an external source, or select execution by date, fixture, selector,
or hash.

Revision 25 is adopted static authority after complementary independent
correctness and QA review. Runtime qualification, source-specific acceptance
and default promotion remain separate and unfulfilled; earlier authority
remains normative at its recorded scope.

Revision 26 adopts closed V6 witness and CheckpointV4 authority only for the
existing ordinary-supplied-v3-vegetated one-OFE, two-day, snow-free annual-crop
route. Static authority permits candidate execution; implementation/runtime
qualification remains HOLD until all four closure findings, both independent
fix reviews, unchanged wheat cases/oracle, independent hydraulic calculation,
protected dry/snow controls, frame bound and full regression pass. The maintained
package records the later qualification verdict. No V2, RME, snow, multi-OFE,
watershed, C3 or default scope is extended.

Revision 27 is narrow static authority for the package-owned two-OFE,
snow-free V4 supplied-native route. It does not widen V1--V3 or their
checkpoints, activate surface routing, qualify a watershed, or select a
default. Its sole connection is the predeclared directed liquid transfer from
the first native OFE to the second through the existing WB14 hourly receiver.

The sole source profile is the ten contiguous depth intervals `[0,1.42] m` in
`inputs/data-review/rme-owner-20261211/douglas-fir-nrp1-selected-inputs.json`.
That extraction identifies archive SHA-256
`5b84775f94b0a6d3b742a449e642d04caa2d22348ca753a89ac34782280f8fb4` and
member SHA-256 `625f95aa98df8ae7667b522628df9dd841eb8edc7e4b9c89870be7f3ceb342f5`.
The curated JSON itself has SHA-256
`bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929`.
The unsupported `1.42--1.52 m` terminal row and unbounded litter row are
excluded.  The producer accepts only immutable curated values matching these
ten source records; a caller cannot authenticate arbitrary values merely by
attaching those hashes.

## Authority anchors

| ID | Authority | Binding use |
|---|---|---|
| REF-NATIVEPARAM-CLM5 | retained `clm5-soil-thermal.html`, SHA-256 `f67ef74b85f45176b06c1db7a28bee5181a23c6a48bec020515fed147529b32d`, §2.6.3 equations 6.75, 6.79--6.82, 6.88--6.89 | organic weighting, solid/dry conductivity, solid heat capacity |
| REF-NATIVEPARAM-LS2008 | Lawrence--Slater (2008), DOI `10.1007/s00382-007-0278-1`, Eq. 1, as adopted by CLM5 6.75 | `f=rho_C/130 kg C m^-3` |
| REF-NATIVEPARAM-NAPOLY | retained `napoly2017.pdf`, SHA-256 `2a8c14d912651457bf9205a4a963b78dd12f1aa7f243bccb025e4b81ce99716d`, Appendix introduction p.1640 (depth), prose after A14 p.1641 (density/Cp) | prescribed forest litter depth, density, heat capacity; A13 conductivity is not this parameter authority |
| REF-NATIVEPARAM-NATIVE | `SC-NATIVEGROUND-001` soil parameter semantics | output aliases and exact native freezing curve conventions |
| REF-NATIVEPARAM-SOIL | `SC-SOIL-001#INV-SOIL-015,017` | corrected total porosity and FC/WP lineage required for a future actual binding |
| REF-NATIVEPARAM-SAXTON-RAWLS-2006 | Saxton & Rawls (2006), *Soil Science Society of America Journal* 70, 1569--1578, DOI `10.2136/sssaj2005.0117`, Table 1 Eq. 1--3, 5, 15--16, 18, 21--22 | texture/SOM retention, saturation/drain, and conductivity signs/equations |

## Inputs, result, and declared-versus-observed provenance

Each curated source interval supplies ordered `top,bottom` (m), its reported
canonical thickness (m), total organic carbon stock (kg C m^-2), and `<2 mm`
sand and clay percentages.  The source thickness literals are
`(.05,.05,.1,.1,.2,.2,.2,.15,.17,.2)` m and are validated against the decimal
endpoints during source curation; their binary64 values, rather than a newly
subtracted binary endpoint pair, are the canonical producer `dz`.  Carbon
density is exactly `rho_C=stock/dz`; no coarse-fragment multiplier is applied.
Sand and clay are converted from percent to fractions before use.

An external hydraulic declaration supplies one same-grid/area tuple per
interval: `dz`, total porosity `phi`, absolute volumetric `FC_33`, and absolute
volumetric `WP_1500`, with source identity, explicit area, and the typed
`CorrectedTotalWholeLayerBulkVolume` convention: the values are on the
represented whole-layer bulk volume including coarse and entrapped-air share,
with no extra porosity/capacity multiplier and no above-residual substitution.
The retained coarse/air prose is source metadata only and cannot select a
mathematical basis. Fine-earth-only volume is rejected. It is **declared external evidence**, not a
claim that openWEPP has scientifically qualified the tuple or bound it to RME.
The eventual RME-to-corrected-producer binding is outside this contract.

## Revision 15: ordinary supplied-native input boundary

This is schema authority only: it is not an implemented caller, a source
qualification finding, or an activation decision. The external owner supplies
one immutable `SuppliedNativeGroundRunV1` with exactly one
`SuppliedNativeGroundLaneV1`:

1. `initial_column`: `source_id`, `provider_id`, `tile_id`, `area_id`, ordered
   native parameters and initial litter/soil mass-temperature seed inputs,
   declared methods, units, spatial/support description and source provenance.
   The receiver constructs its state with the existing `NativeGroundSeed` /
   `NativeGroundMassTemperatureSeed` and canonical inversion; independently
   supplied inconsistent `(M,W,I,H,T)` state is not trusted.
2. `management`: immutable management provenance and a complete
   `plant_free_v1` declaration satisfying `SC-PLANT-001#INV-PLANT-045`.
   Omission is not an empty plant; actual biological execution is later scope.
3. `days`: one or more chronological daily packets. Each has its calendar and
   `[start,end)` support, matching binding identity, 24 ordered one-hour
   `NativeGroundRunRequest` values, 24 supplied caloric rain receipts, one
   WB14 witness, one root-demand witness, and immutable forcing/receipt
   provenance. Its receiver representation is `DirectNativeGroundHourlyDayInput`.

The parameter field set is exactly `NativeGroundParameters`:
`litter_depth_m` (m), `litter_dry_density_kg_m3` (kg m^-3),
`litter_specific_heat_j_kg_k` (J kg^-1 K^-1), and same-cardinality ordered
soil vectors `soil_depth_m` (m), `soil_porosity` (1),
`soil_solid_heat_capacity_j_m3_k` (J m^-3 K^-1), `soil_suction_m` (m),
`soil_b` (1), `soil_solid_k_w_m_k` and `soil_dry_k_w_m_k` (W m^-1 K^-1).
The initial state is exactly `NativeGroundMassTemperatureSeed`: litter total
water (kg m^-2), litter temperature (K), its explicit at-freezing liquid
fraction when applicable, and ordered soil total-water (kg m^-2) and
temperature (K) vectors. `NativeGroundSeed` is derived by canonical inversion,
not supplied as an alternate inconsistent phase/enthalpy state. Each hourly
request carries `NativeGroundInterval { interval_id, provider_id, area_id }`,
absolute start (s), duration (s), forcing and boundary fields with their
existing typed units; packet calendar, day index, clock start/end, source/tile
identity and daily management provenance are immutable. Each receipt binds the
same packet source/provider/tile/area/day/hour and exact `[start,end)` support,
phase/profile identity, mass (kg m^-2), signed enthalpy (J m^-2), temperature
(K), and receiver lineage. A naked `M/H/T` receipt is not admissible.

Every external numeric field is explicitly SI/unit-labelled at admission:
`m`, `m s^-1`, `kg m^-2`, `J m^-2`, `K`, `Pa`, seconds, and dimensionless
fractions as appropriate to the established native types. Admission performs
mathematical/domain and identity consistency validation only. It neither
calculates missing radiation, humidity, phase, caloric enthalpy, hydraulics,
vegetation, management, nor provenance, and never substitutes a default. A
digest may describe bytes but is not authenticity, calibration, validation, or
source qualification.

Initial support is one lane and one or more consecutive UTC days. Zero or
multiple lanes, replayed/non-successor day or clock, changed binding/grid/area/
parameter identity, missing provenance, unsupported units, or incomplete 24-h
packet fail before owner installation, mutation, or sink creation. Changed
supplied forcing must reach the native receiver; date, hash, ordinal, source
label, or fixture identity is not a forcing proof. Multi-OFE is later scope.
The supplied model is `ASSUMED_FOR_EXECUTION`, never measured, calibrated,
validated, or representative merely because it passes typed checks. Existing
closed RME constructors, hashes, and diagnostic selectors remain unchanged.

### Revision 15: complete executable supplied packet

`SuppliedNativeGroundRunV1` is the sole ordinary intake selection: an ordinary
run may carry **one** `supplied_native_ground_v1` value, otherwise its existing
legacy/default selection is unchanged.  It is not selected by filename, date,
hash, fixture, provider label, or a diagnostic mode.  It has JSON object grammar
with UTF-8, `schema:"openwepp.supplied-native-ground"`, `version:1`, and
`additionalProperties:false` at every object level; required fields may not be
null except explicitly declared nullable fields, arrays have stated exact
cardinality, numbers are base-10 JSON finite numbers, and all identifiers are
nonempty printable ASCII strings. Unknown, duplicate, or
missing fields reject before construction.  This is an adopted source schema,
not a new provider or source-preparation workflow (that remains external).

The top-level required fields are `run_binding`, `lane`, `initial`,
`hydraulics`, `plant_free`, and `days`.  `run_binding={run_id,source_id,
provider_id,tile_id,area_id,area_m2,calendar:"proleptic_gregorian_utc",
epoch_utc}` is immutable; `run_id` is u64. `epoch_utc` is exactly an RFC-3339 UTC midnight
`YYYY-MM-DDT00:00:00Z`, not merely an integer-second instant. `lane={lane_id:0}` is the only admitted lane; any
other id or a second lane is `SuppliedNativeGroundAdmissionError::LaneTopology`.
`area_m2>0` is the explicit horizontal area; every mass/energy below is per
horizontal area, never a total. `days` has cardinality >=1 and exactly one packet for each
consecutive proleptic-Gregorian UTC date; this admits a valid one-day run and
the acceptance exercise uses two days.

`initial` is `{binding, native_parameters, mass_temperature_seed}`. Its native
parameters and seed have exactly the fields/units enumerated above; their soil
arrays all have cardinality `n>=1`. `mass_temperature_seed` contains only
`litter_total_water_kg_m2`, `litter_temperature_k`,
`litter_liquid_fraction_at_freezing` (required iff T=273.15 K), and ordered
`soil_total_water_kg_m2[n]`, `soil_temperature_k[n]`. The receiver alone
derives `NativeGroundSeed`, litter/soil `M,W,I,H,T`, and phase through the
existing canonical inversion. Thus no alternate externally supplied native
enthalpy or phase vector can override it.

`hydraulics={percolation,subsurface,layers[n],provenance}` is complete and
static across all days/restarts. Each layer has exactly
`depth_m`, `porosity_1`, `residual_theta_1`, `field_capacity_m`,
`upper_limit_m`, `conductivity_m_s`, `field_capacity_theta_1`, `coca_1`, and
`lateral_conductivity_m_s`, `theta_m`, `frozen_depth_m`, and `frozen_water_m`.
All are `f64`; depth/theta/storage fields are m, conductivity is m s^-1, and
porosity/residual/FC-theta/coca are dimensionless. `percolation` has `water_balance_cadence:"hourly"`,
`soil_water_initial_m`, `reconcile_legacy_soil_water_from_layers`,
`same_pass_infiltration_m`, `same_pass_infiltration_lineage`, `tillage_depth_m`,
`lane_substeps:24`, `restrictive_layer_enabled`,
`restrictive_layer_conductivity_m_s`, and `restrictive_layer_thickness_m`.
`subsurface` has `avg_slope_1`, `slope_length_m`,
`lateral_anisotropy_ratio_1`, `soil_depth_m`, `solwpv_mode`,
`mofe_hourly_carry_arrays_enabled`, `lane_substeps:24`, `drainage_capacity_m`,
`drain_enabled`, `drain_depth_m`, `drain_spacing_m`, and `drain_diameter_m`.
There are no neutral/default values. The listed fields are the exact existing
`DirectPercolationInputs`, `DirectSubsurfaceComputeInputs`, and static
`DirectNativeStaticHydraulicReferences` projection. V1 is a warm-start domain:
canonical seed inversion must yield exactly zero litter ice and zero soil ice
in every layer or reject `InitialState`. Only after that test, the receiver
derives (never defaults) each `theta_m = W_kg_m2/1000 - residual_theta*depth_m`,
`frozen_water_m=0`, and `frozen_depth_m=0`. It retains the canonical evolved
phase after start and never reseeds it. Frozen initial states are F scope.

Admission requires bitwise equality where the existing static checkpoint
compares bits: hydraulic `depth_m==native soil_depth_m`,
`porosity_1==native soil_porosity`, and per-layer `field_capacity_m ==
(field_capacity_theta_1-residual_theta_1)*depth_m`, while `upper_limit_m ==
(porosity_1*depth_m)-(residual_theta_1*depth_m)` in that exact operation order;
reassociation is invalid. Residual water is
`residual_theta_1*depth_m`. It rejects a differing layer count, grid, porosity,
residual, FC, UL, K, lateral K, coca, static setting, initial hydraulic water
or initial native water projection. WB14/root witnesses use that same binding,
area and grid. `provenance` describes supplied assumptions only; it does not
assert measured, calibrated, authenticated, or qualified input.

Each `days[i]` is exactly `Day` in the normative nested grammar below; no flat
alternate Day representation is admitted. `day_ordinal=i`; `start_epoch_s` is exactly
`86400*i` from `epoch_utc`, `end=start+86400`, and `utc_date` is the UTC
calendar date at start. Checked integer arithmetic rejects under/overflow.
`day_interval_id=d+1` and hourly `interval_id=24*d+h+1`, for zero-based
`d=day_ordinal` and `h=hour_ordinal`; all calculations are checked u64 and
their values are unique across run/restart. Hour `h` has
`[start+3600*h,start+3600*(h+1))`, `hour_ordinal=h`. The request is the
existing complete `NativeGroundRunRequest` (interval/boundary/forcing fields
and established SI units), with `forcing.rain_kg_m2_s==0`,
`ground_snow_kg_m2==0`, and `terminal_packet==false`; the separate receipt is
the sole rain owner. Nonzero snow is explicitly unsupported in V1. Request
identity must equal binding plus the packet/day/hour/support identity.

A `rain_receipts[h]` is an external `SuppliedCaloricRainReceiptV1`, never a
naked `NativeGroundHourlyRainReceipt`: `{receipt_id, run_id, source_id,
provider_id,tile_id,area_id,utc_date,day_ordinal,hour_ordinal,interval_id,
start_epoch_s,end_epoch_s,phase:"liquid_v1",caloric_profile:"liquid_v1",
rain_rate_kg_m2_s,mass_kg_m2,enthalpy_j_m2,temperature_k,receiver_lineage,provenance}`.
All identity/support fields must exactly equal its request and day. Receipt ids
and interval ids are globally unique. `mass_kg_m2 == rain_rate_kg_m2_s*3600`
under the established exact representational comparison; zero prescribed rate requires
zero mass and zero enthalpy, while positive mass obeys the existing liquid
caloric equation against temperature. The non-lossy envelope is retained into
the native sink; only its `M/H/T/lineage` projection enters the existing native
receiver after these checks. Swapped/recycled lineage, calendar relabel, or
foreign source/area receipt is `ReceiptIdentity`; rate/mass/caloric mismatch is
`RainConsistency` before owner installation or mutation.

The implementation error surface is closed for this schema:
`Schema`, `UnknownField`, `LaneTopology`, `Binding`, `Clock`, `Chronology`,
`IntervalOverflow`, `GridHydraulic`, `InitialState`, `RequestIdentity`,
`ReceiptIdentity`, `RainConsistency`, `PlantFree`, `UnsupportedSnow`, and
`SinkCommit`. These map at the Direct join to `DirectRuntimeError::
DirectDomainViolation` with the corresponding stable `supplied_native_v1.*`
field, except native caloric/inversion failures which retain
`NativeGroundAdmission`; no generic caller error, fallback, or mutation is
permitted.

#### Normative nested grammar (Revision 15)

All objects below have `additionalProperties:false`, every listed property is
required unless marked optional, strings are nonempty NFC strings, `number` is
finite JSON number, `u64`/`u32`/`usize` are nonnegative integral JSON numbers
in the target range, and arrays have exactly the stated size. The existing
`WB11_ZERO_THRESHOLD=1e-12` applies in each named field's existing units;
these are inherited Direct validator bounds, not a new normalization allowance. This grammar,
not a Rust debug representation, is the version-bound serialization contract.

```text
Binding = {run_id:u64,source_id:string,provider_id:string,tile_id:string,
 area_id:string,area_m2:number>0,calendar:"proleptic_gregorian_utc",epoch_utc:UTC-midnight}
Provenance = {producer_id:string,source_uri:string,method:string,assumptions:[string>=1]}
NativeParameters = {litter_depth_m:number>0,litter_dry_density_kg_m3:number>0,
 litter_specific_heat_j_kg_k:number>0,soil_depth_m:[number>0;n],soil_porosity:[number(0,1);n],
 soil_solid_heat_capacity_j_m3_k:[number>0;n],soil_suction_m:[number>0;n],soil_b:[number>0;n],
 soil_solid_k_w_m_k:[number>0;n],soil_dry_k_w_m_k:[number>0;n]}
Seed = {litter_total_water_kg_m2:number>=0,litter_temperature_k:number,
 litter_liquid_fraction_at_freezing:number[0,1]|null,soil_total_water_kg_m2:[number>=0;n],
 soil_temperature_k:[number;n]}
Layer = {depth_m:number>WB11_ZERO_THRESHOLD,porosity_1:number(WB11_ZERO_THRESHOLD,1),residual_theta_1:number[0,1),
 field_capacity_m:number>=0,upper_limit_m:number>WB11_ZERO_THRESHOLD,conductivity_m_s:number>WB11_ZERO_THRESHOLD,
 field_capacity_theta_1:number(WB11_ZERO_THRESHOLD,1],coca_1:number(WB11_ZERO_THRESHOLD,1],lateral_conductivity_m_s:number>WB11_ZERO_THRESHOLD,
 theta_m:number>=0,frozen_depth_m:0,frozen_water_m:0}
Percolation = {water_balance_cadence:"hourly",soil_water_initial_m:number>=0,
 reconcile_legacy_soil_water_from_layers:boolean,same_pass_infiltration_m:number>=0,
 same_pass_infiltration_lineage:boolean,tillage_depth_m:number>=0,lane_substeps:24,
 restrictive_layer_enabled:boolean,restrictive_layer_conductivity_m_s:number>=0,
 restrictive_layer_thickness_m:number>=0 (and >WB11_ZERO_THRESHOLD when enabled)}
Subsurface = {avg_slope_1:number>=0,slope_length_m:number>WB11_ZERO_THRESHOLD,lateral_anisotropy_ratio_1:number>WB11_ZERO_THRESHOLD,
 soil_depth_m:number>WB11_ZERO_THRESHOLD,solwpv_mode:i32>=0,mofe_hourly_carry_arrays_enabled:boolean,lane_substeps:24,
 drainage_capacity_m:number>=0,drain_enabled:boolean,drain_depth_m:number>WB11_ZERO_THRESHOLD,
 drain_spacing_m:number>WB11_ZERO_THRESHOLD,drain_diameter_m:number>WB11_ZERO_THRESHOLD}
Forcing = {boundary_temperature_k:number[250,320],specific_humidity_kg_kg:number[0,1),
 sw_direct_vis_w_m2:number>=0,sw_diffuse_vis_w_m2:number>=0,sw_direct_nir_w_m2:number>=0,
 sw_diffuse_nir_w_m2:number>=0,lw_down_w_m2:number>=0,rain_kg_m2_s:0,
 ground_snow_kg_m2:0,terminal_packet:false}
Boundary = {provider_id:string,area_id:string,pai_1:0,canopy_provider_id:null,
 pressure_pa:number>0,wind_m_s:number>0,reference_height_m:number>displacement_m,displacement_m:number>=0,
 momentum_roughness_m:number>0,ground_roughness_m:number>0,vis_albedo_1:number[0,1],
 nir_albedo_1:number[0,1],emissivity_1:number(0,1],neutral:true}
Request = {interval_id:u64>0,provider_id:string,area_id:string,start_epoch_s:u64,
 duration_s:3600,trace:false,forcing:Forcing,boundary:Boundary,provenance:Provenance}
WB14 = {identity:DayIdentity,tile_id:string,receiver_lineage:string,effective_conductivity_m_s:number>=0,
 matric_potential_m:number>=0,storage_capacity_m:number>=0,depression_storage_capacity_m:number>=0,
 provenance:Provenance}
Demand = {kind:"pmet",eto_mm_day:number,kcb_adjusted_1:number,rawp_1:number}|{kind:"pt",eu_m:number}
RootDemand = {identity:DayIdentity,source_lineage:string,root_depth_m:0,lai_1:0,
 management_pltol:null,demand:Demand,ep_m:0,transpiration_m:0,withdrawal_m:0,provenance:Provenance}
DayIdentity = {source_id:string,provider_id:string,tile_id:string,area_id:string,day_ordinal:u64,
 utc_date:YYYY-MM-DD,start_epoch_s:u64,end_epoch_s:u64,day_interval_id:u64>0}
```

`Initial={binding:Binding,native_parameters:NativeParameters,mass_temperature_seed:Seed,
provenance:Provenance}`; `Hydraulics={percolation:Percolation,subsurface:Subsurface,
layers:[Layer;n],provenance:Provenance}`; and `Day={identity:DayIdentity,
forcing_source:Provenance,requests:[Request;24],rain_receipts:[Receipt;24],wb14:WB14,
root_demand:RootDemand,plant_free_day:PlantFreeDay}`. `Receipt` is the exact
receipt grammar above with `provenance:Provenance`. `n` is identical across
parameters, seed, hydraulics and native state. `theta_m`, soil initial water,
and `soil_water_initial_m` must equal the stated projection/sum bitwise; all
other cross-object identity equalities in the prior paragraphs are mandatory.

| Adopted invariant | Enforcement path | Failure / gate |
|---|---|---|
| `INV-NATIVEPARAM-013` | ordinary intake parser, complete DTO validator, canonical seed inversion, and Direct hydraulic join | named `SuppliedNativeGroundAdmissionError` before owner installation; contract-derived ordinary-native gate |
| `INV-NATIVEPARAM-014` | ordinary intake selection and receiver-focused changed-forcing tests | no date/hash/fixture selector; implementation/default HOLD pending evidence |

### Revision 16: prescribed ordinary cold-snow day input

[INFERENCE][Static] This is only the bounded cold-control input.  It is not
full B, actual-May qualification, observation, calibration, runtime activation,
or default authority.  Every object here is a closed object
(`additionalProperties:false`; listed fields required; finite JSON numbers;
nonempty NFC strings). `control` is the literal `ASSUMED_FOR_EXECUTION` only:
a caller cannot assert `observed_qualified`.

One immutable engine-owned `ColdSnowRawSupportV1` is installed once per run and
referenced by exact `support_id`; raw factors never occur in clocks.  Its fixed
material is exactly `{density_kg_m3:100,grain_radius_um:100}` (no range), and
`site={area_id,provider_id,latitude_deg,longitude_deg,elevation_m,timezone:"UTC"}`.
Its complete closed grammar is `ColdSnowRawSupportV1={support_id:string,
material:{density_kg_m3:100,grain_radius_um:100},site:{area_id:string,
provider_id:string,latitude_deg:number[-90,90],longitude_deg:number[0,360),
elevation_m:number,timezone:"UTC"},raw_basis:RawBasis}`; all strings are
nonempty printable ASCII, all numbers finite, and its `area_id`/`provider_id`
must equal the enclosing run binding. `RawBasis={basis_id:
"OPENWEPP_COLD_RAW_BASIS_V1",sha256:string,length_bytes:9227603}`. No caller
coefficient, raw factor, material, basis, site, or support replacement exists.
`raw_basis={basis_id:"OPENWEPP_COLD_RAW_BASIS_V1",sha256:
"183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7",
length_bytes:9227603}` is one engine-owned binary asset, never caller supplied.
Its no-padding preimage is ASCII basis id plus NUL; 33 little-endian binary64
mass nodes; `[4336][2]` little-endian binary64 wavelength/weight pairs; then
`[4336][2][33][4]` thermal factors; `[2][5][3]` solar properties; and `[2][4]`
unnormalized NIR weights. Digest metadata is excluded. Its sources are
`thermal.npz` sha256 `a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712`,
SNICAR NetCDF `a17f1b42616ce0b5c0534ccc0f92c33f0020db574bcc2888d326c7da6b69c305`,
and SnowSnicarMod `b88800d933c158ee4416d397ead0c067dbb20c5bfab28ca835c73848a9836a7a`.
NPZ payloads are `<f8` C-order `mass.npy,nodes.npy,result.npy` sans NPY headers.
Nodes are micrometre wavelength/weight quadrature samples, not band endpoints;
thermal axes are angular N/2N and stored 33 mass nodes. Channels are dimensionless
`a,b,c,a_integral`, with historical `independent_a` an alias only for
`a_integral`, not a fifth channel. With face solutions `R,T`, independently
integrated absorption `A_integral`, and `d=1-.04*R`, they are exactly
`a=(1-T-R)*(1+.04*T/d)`, `b=.96*T/d`, `c=.96*(1-T-R)/d`, and
`a_integral=A_integral*(1+.04*T/d)` as capture.py defines; none is a solar
channel. Solar
uses SNICAR radius index 70, five bands, direct/diffuse extinction m2 kg-1,
single-scattering albedo and asymmetry; NIR weights are normalized separately
from `.49352158521175,.18099494230665,.12094898498813,.20453448749347` and
`.58581507618433,.20156903770812,.10917889346386,.10343699264369`.
Floor albedos are `[.10,.10,.18,.18]`, emissivity `.96`. `solar.npy` and named
May tables are regression evidence, never input/selector.

`ColdSnowDayV1={control:"ASSUMED_FOR_EXECUTION",support_id,
clocks:[Clock;48]}`. `Clock={clock_ordinal:u64,start_epoch_s:u64,end_epoch_s:u64,
thermal_interval_id,cover_proposal_id,right_endpoint_dry_snow:null|DrySnowReceipt}`.
Clocks are globally-unique, consecutive 1800-s partitions. NOAA geometry and
quadrature from sunrise/optics.py and dry_boundary.direction use supplied UTC
calendar/site (epoch/date agree). For each hour sample 16/s at
`t0+(i+1/2)/16`, calculate positive-elevation `u`, and set mu_eff=sum(u2)/sum(u);
4/s must agree within 1e-8. Clock SW means follow the exact n=0/1/2 illuminated
clock redistribution rule and conserve each hourly group energy; no midpoint,
beam/cosine division, epsilon, or sub-clock irradiance assertion. `DrySnowReceipt`
is `{receipt_id,run_id,source_id,provider_id,tile_id,area_id,utc_date,day_ordinal,
clock_ordinal,start_epoch_s,end_epoch_s,phase:"dry_snow_v1",
producer_profile:"EXTERNAL_HP_CALORIC_V1",caloric_model_id:"EXTERNAL_DRY_SNOW_V1",
mass_kg_m2>=0,enthalpy_j_m2:signed,temperature_k:number|null,receiver_lineage,
provenance,solver_witness:SolverWitness|null}`.
If a legacy wire calls the first field `caloric_profile`, it is an exact alias
of `producer_profile`, never of `caloric_model_id`. Swapped values, reconstructed
H, receipt reuse, and rate-to-point inference reject. `Forcing.rain_kg_m2_s`
and `ground_snow_kg_m2` remain zero.

### Revision 18: complete external dry-receipt solver witness

[DIRECT][Static] The closed `DrySnowReceipt` also carries the producer witness
already required by SC-PRECIPCALORIC-001 revision 4, receiver-admission paragraph.
This corrects the omitted wire operand; it adds no solver or caloric law.
`SolverWitness={air_temperature_k:number,actual_vapor_pressure_pa:number,
evaluations:u64,midpoint_evaluations:u64,half_width_k:number,
absolute_residual_kg_m3:number}` is closed. It preserves the actual producer
inputs Ta/e_a and `ConvergenceMetadata` without inference. Counts are
dimensionless; temperatures/half-width are K, vapor pressure is Pa, and absolute
residual is kg m^-3. Positive mass requires non-null finite T in [250,273.15] K
and a non-null witness; Ta is in [250,320] K and e_a is finite/nonnegative.

Admission verifies the supplied witness against PC4's exact binary64 residual
and canonical dry bracket [250,273.15] K. It does not call `produce`/`solve`,
search for a replacement root, regenerate H, or alter any supplied operand:

1. Evaluate both bracket endpoints in canonical order. If either residual is
   exactly zero, require the first such endpoint as supplied T, two evaluations,
   zero midpoints, zero reported absolute residual, and the exact initial
   half-width `(273.15-250)/2` K.
2. Otherwise require the canonical strict endpoint signs, 1..40 claimed
   midpoints and evaluations equal two plus that count. Replay the claimed
   dyadic path using supplied T to select the containing half: before the
   claimed terminal step, T above midpoint requires the PC4 residual <=0 and
   selects the lower-bound update; T below midpoint requires residual >0 and
   selects the upper-bound update. Equality before the terminal step is invalid.
   Reject stagnation and an earlier successful PC4 termination. At the claimed
   final step require supplied T to equal the canonical midpoint, the supplied
   half-width to equal exact pre-update `(hi-lo)/4`, and reported absolute
   residual to equal the evaluated absolute residual. Require half-width <=5e-9 K
   and absolute residual <=1e-12 kg m^-3. This bounded witness verification
   rejects impossible count/width/temperature combinations, including a claimed
   one-midpoint tiny half-width; it cannot turn a failed witness into a solve.

For positive mass, validate the supplied H bits against PC4's exact producer
operation order: `sensible=2106.0*(T-273.15); comparison_H=P*sensible`.
A mismatch is `ExternalDryReceiptAdmission`. Discard the comparison value;
retain the original supplied H bits in the sealed receiver copy and every
material transfer. This validation-only check is explicitly permitted by PC5;
it is not regeneration, replacement, or native-2100 conversion of source H.
The verifier lives with the canonical meteorology residual/caloric operations,
not duplicated in runner code.

Zero mass requires exactly zero H, null temperature and null witness. A present
zero-mass `DrySnowReceipt` remains a custody-only envelope: its unique receipt ID,
full binding/support/provenance and exact zero fields are retained in the sink's
`endpoint_receipt`; it is not converted to null. It contributes P=H=0, creates
no snow store or positive-material event, and cannot change material age. Null
`right_endpoint_dry_snow` remains the distinct absence of a receipt; it uses the
clock-bound no-snowfall identity. Both forms preserve canonical cover completion.
Missing, unknown, inconsistent or nonfinite operands reject as `ColdReceipt` /
`ExternalDryReceiptAdmission` before mutation. Complete caloric provenance and
right-endpoint lineage remain independently mandatory. Numerical witness
consistency does not authenticate a physical observation or qualify an external
source; source custody and readiness evidence remain separate obligations. The
sink reproduces the same complete receipt grammar.

This custody completion remains under INV-NATIVEPARAM-015/016. Required vectors
are positive supplied endpoint/midpoint witnesses with bit-preserved P/H/T, altered-H rejection with otherwise valid witness,
zero mass without invented temperature, missing witness, unknown witness key,
bool/overflow counts, count mismatch, impossible one-midpoint width, earlier
termination, invalid producer inputs/branch/half-width/residual, zero-envelope
versus null custody, and crossed receipt/provenance rejection. Actual producer-witness recovery is input
preparation only; runtime must consume the seal without calling `produce`.
First-control physical P/H/T, forcing, timing and all numerical acceptance
remain unchanged. Numerical/full-B/default qualification remains HOLD.

### Revision 17: ordinary V2 cover input and clock identity completion

[INFERENCE][Static] Before first V2 numerical qualification, extend the closed
`ColdSnowRawSupportV1` grammar by one required field
`cover:{sigma_topo_m:number>=0,provenance:Provenance}`. `Provenance` is the
existing closed supplied-input object. Sigma is finite, immutable for the run,
and explicitly supplied; there is no default or inference from elevation.
The first prescribed control supplies25m with `ASSUMED_FOR_EXECUTION` provenance,
retaining the existing May initialization value; it is not a topographic
observation. Other supplied nonnegative finite sigma values use the unchanged
SC-SNOWCOVER-001 source law, with no calibration claim. Values other than25m
receive schema/static-law authority only here; their numerical/trajectory
qualification remains HOLD. The frozen first control remains exactly25m.
At the required bare
run start, material is absent, f=A=D_prev=0, N=200/max(10,sigma_topo_m), and the
next clock is ordinal0 on [0,1800). These are explicit bare initial conditions,
not reseeding at later days. The same support and cover/history carry forward.

The bounded single-lane, single-provider run allocates SnowCover's numeric
`tile=0,provider=0` as run-local slots. Both are bound at owner installation to
that owner's entire immutable `Binding` (including run_id, source_id, external
string tile_id/provider_id/area_id and area_m2). These slots are not external
identifiers: never parse, hash or require numeric external strings. Every
comparison/replay/restore first binds the containing run and external binding,
then compares the numeric slots; identical slots from another binding are
foreign. Multi-lane/provider allocation is outside this bounded wire.

For day d and local half-hour k in0..47, `clock_ordinal=48*d+k` with checked
u64 arithmetic, shared by its input, endpoint receipt, output and cover cursor.
`start_epoch_s`, `end_epoch_s` and `ClockIdentity.exact_*_seconds` are all elapsed
integer seconds from `Binding.epoch_utc`, not Unix timestamps. The exact clock
support is [86400*d+1800*k,86400*d+1800*(k+1)); UTC geometry adds that support to
the parsed UTC epoch and must agree with DayIdentity.utc_date. Thermal interval
and cover proposal IDs are positive, globally unique across their combined
namespace, and disjoint from all hourly request interval IDs in the supplied
run; they cannot alias one another or an already consumed owner interval.
Day interval IDs retain their separate existing day namespace.

These are input/identity completion under INV-NATIVEPARAM-015/016 and
INV-NATIVEGROUND-038, not new process equations. Before owner installation,
reject missing/foreign cover provenance, invalid sigma, incorrect slot binding,
clock arithmetic overflow/duplicates, relative-time/UTC disagreement or ID
aliasing through the existing typed admission classes. Required tests include
arbitrary nonnumeric external IDs, foreign run with identical numeric slots,
day1 ordinal48 continuity, missing/invalid cover input and wrong epoch geometry.
V1 grammar, identity semantics and output remain unchanged.

### Revision 16 V2 ordinary input wire

`SuppliedNativeGroundRunV1` remains byte/schema-identical and is not widened.
`SuppliedNativeGroundRunV2` has the same schema string
`"openwepp.supplied-native-ground"`, `version:2`, recursively closed objects,
and the same required V1 top-level fields `run_binding`, `lane`, `initial`,
`hydraulics`, `plant_free`, and `days`, plus required
`cold_support:ColdSnowRawSupportV1`. Its `days` are
`DayV2={identity:DayIdentity,forcing_source:Provenance,requests:[Request;24],
rain_receipts:[Receipt;24],wb14:WB14,root_demand:RootDemand,
plant_free_day:PlantFreeDay,cold_snow:ColdSnowDayV1}`: precisely the V1 Day
fields plus required cold_snow. `cold_support.support_id==day.cold_snow.support_id`;
its site provider/area and every cold-day/run/day identity equal `run_binding`
and `DayIdentity`. Each DayV2 has exactly one globally unique, chronological
48-clock bijection onto its `[start_epoch_s,end_epoch_s)` interval; every clock
has duration 1800 s, and its IDs, calendar and sealed receipt supports equal
that DayV2. Before any V2 owner installation, complete all-days preflight
requires `n==10` across V2 native parameters, seed, hydraulic vectors, every
request/state projection, and each cold ledger; V1 retains its admitted
`n>=1` grammar. V2 begins from its required bare warm ten-layer seed; evolved
snow is carried only through the V2 day sequence thereafter.

An ordinary TOML run with neither pointer preserves its pre-existing
legacy/default selection unchanged. A supplied-native selection has exactly one
of `supplied_native_ground_v1` or `supplied_native_ground_v2`: the matching
wire version is selected; both pointers are a typed failure before owner
construction or mutation. RunV1/DayV1 publishes only `NativeDailySinkV1`.
Every committed DayV2, including a bare-only day, publishes exactly one
`NativeDailySinkV2`, with equal run/day identity, cold-support raw-basis digest,
ordered 48 clock IDs, and endpoint-receipt identities; no downgrade or
cross-version sink is permitted. The source/day/final-owner/cursor/output
transaction rolls back atomically on any failed publication. Version selects
this admission/output wire only, not a solver, fallback, date, source, or
response selector. Unknown version/schema crossover, either pointer inside the
other version, both pointers, missing cold support/day, V2 `n!=10`, mismatched
support/run/site/day identity, non-bijective clocks, wrong-version sink, source
mutation, or failed transaction rollback reject before owner mutation or output
publication.

`provenance` is the existing complete caloric provenance object: humidity
convention, conversion method/reference, source identity, support, and literal
Pa units; omission is typed ColdReceipt failure. For n illuminated clocks: n=2
retains original hourly group means in both clocks; n=1 gives the dark clock
zero and illuminated clock twice each mean; n=0 requires all four hourly groups
zero and evaluates no beam cosine. Every group’s two-clock energy equals its
hourly energy and 4/s versus 16/s daylight classification must agree.

Static admission validates raw shape/order/digest/material/site/units, support
identity and all 48 clock/solar/receipt identities. The retained 1--3 depletion
basis is a later full-B obligation, not qualified cold support. It cannot
construct an evolved response or admit a candidate mass domain. For each
clock only, candidate state supplies carried cover/material/T and actual forcing.
Generic UTC/site geometry is the equations in snow-package
`artifacts/sunrise/optics.py` SHA-256
`ec567ae958b6e022d70c8a7fa31a68c8bac76815535153686888796f3a56d433` and
horizontal-beam direction operator in `artifacts/custody/dry_boundary.py`
`direction`, SHA-256 `b63510f7d7d6a78b1411b640f2f713bd961ba7673618f8313fa597a0d5b6c6d1`:
use their NOAA geometry/quadrature with supplied UTC calendar/site operands,
not their historical hard-coded site/calendar constants: for each supplied
Gregorian UTC date use `D=365+is_leap(utc_year)`, `d=utc_day_of_year-1`, and
UTC clock hour/minute `m`; substitute
`g=2*pi/D*(d+(m/60-12)/24)` for the historical `2*pi/366*(121+(m/60-12)/24)`.
Longitude is admitted only as finite east-positive degrees in `[0,360)` and the
hour-angle substitution remains exactly `4*(longitude_deg-360)`; no modulo,
west/east guessing, or silent normalization is permitted. For each hourly
sample `t0+(i+1/2)/16`, positive elevation alone enters the effective-cosine
sum; when no sample is positive, `effective_cosine:null`, no beam cosine is
evaluated, and all four hourly SW groups must be zero. The delta-quadrature
slab is `artifacts/solar/slab.py::{response,join,boundary_response}`, SHA-256
`81f00f59b4b9e92bdb67f63c0553cf3867cced95c86547c5d1c5ca4bb653ea3a`; its
`boundary_response` takes horizontal beam irradiance directly. Prospectively,
its matrix exponential is one 256-bit binary round-to-nearest realization:
scale matrix until infinity norm <=1, fixed Taylor sum through degree 64,
transfer-to-boundary conversion and repeated slab doubling, retaining positive
denominator, passivity, split-layer and integrated-versus-face checks. There is
no fallback; independent numerical qualification is required before acceptance.
Thermal factors/channels are from `artifacts/resolved/table.py` SHA-256
`6bab558fc7963cf5c10b6caced1bdea83895e23ccab00d8d99d56fb645ca34b6` and
`artifacts/resolved/capture.py` SHA-256
`b7aae961beb3bdc9c5318aeef76aa818b6a43c082f4f209e6fd6fc7dcc1146a2`:
thermal axis is angular N/2N, level 1 is used with level 0 qualification, and
the capture operators are the exact raw-support `a,b,c,a_integral` equations.
SC-NATIVEGROUND-001 revision 23 supplies the
canonical Planck/slab equations; sky temperature is `(LW/sigma)^(1/4)` and is
not emission-fit bounded. The 1800-s clock remains one canonical adaptive RK4
source clock, not two physical 900-s clocks.

The frozen first control preserves admitted May initial state/hours 1--5 and
its first sealed endpoint; hours 6--24 hold `(Ta,q,u,v,p,LW,SW)=(271.8 K,
0.0027769600010000006,4.41 m s^-1,-0.27 m s^-1,81973.203125 Pa,213.7 W m^-2,
0)` and each has a fresh endpoint dry receipt with `m=0.0007199999999999999
kg m^-2`, `T=269.83492690887067 K`, `H=-5.0267116295411896 J m^-2`, density
100 kg m^-3 and grain radius 100 um. Every continued field, timing and phase is
`ASSUMED_FOR_EXECUTION`; each receipt/source/support ID is unique. This control
does not authorize or replace actual full-May/disappearance qualification.

`INV-NATIVEPARAM-015`: complete raw-support/static DTO and candidate-state
projection are separate; aliases/units above, 48-clock chronology, endpoint
receipt custody and sink projection validate before owner installation.
`INV-NATIVEPARAM-016`: `ColdSupport`, `ColdChronology`, `ColdReceipt`,
`ColdMassGap`, `ColdProjection`, or `ColdUnknownField` rejects missing/replayed/
foreign/late receipt, swapped profile/model, source mismatch, caller
qualification, or rate-to-point conversion without mutation. `ColdMassGap`
applies only to finite evolved occupied covered mass `S/f` before each
positive-duration solve (and the endpoint candidate before a later occupied
solve): it rejects `S/f<4` or `S/f>11`. It never applies to point deposition
P; the frozen `P=0.0007199999999999999 kg m^-2` remains valid. Static admission
cannot know future state and therefore cannot apply the candidate-domain test.
Tests: valid 100/100 support; each malformed axis/digest/unknown key; swapped
profile/model; bare-prefix/right-endpoint receipt; two disconnected mass nodes;
gap rejection; forcing/angle change changes projection; V1/V2 schema and
pointer crossover; neither-pointer legacy selection; both pointers; missing cold
support/day; V2 n=9/11 preflight; support/site/day identity mismatch; 48-clock
bijection failure; wrong-version sink; and source-mutation/rollback rejection.
Full actual-May and all transition cases remain HOLD.

### Revision 19. Frozen ordinary-daylight control (adopted static authority)

This revision changes no DTO grammar, source qualification, solver, default, or
publication permission. It freezes one separate, explicitly assumed control
for the next ordinary GenericCold handoff. The retained original dark input
SHA-256 `a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22`
is immutable and remains the dark control.

For the copied May 1 2024 V2 input, retain the initialization, hours 1--5,
non-solar forcing, hydraulics, and all sealed endpoint receipts exactly. For
hours 6--24, derive the qualified number `n` of illuminated 1800-s clocks from
the existing 16-samples-per-second NOAA midpoint quadrature and the admitted
site/date rules.
Let `Q=(7.250038311685556,32.971220909912844,23.51412552970429,
29.648274029753253) W m^-2` in (direct VIS, diffuse VIS, direct NIR, diffuse
NIR) order, copied from `artifacts/snow-input/point.txt` row 14. Store hourly
group forcing `(n/2)Q`: `n=0` for hours 6--12, `n=1` for hour 13, and `n=2`
for hours 14--24. The existing allocation therefore supplies Q to each
illuminated clock and zero to each dark clock, preserving every group’s hourly
energy without a sunrise doubling. This is `ASSUMED_FOR_EXECUTION`, not
actual-May or observed forcing; its total per illuminated clock is
`93.38365878105594 W m^-2`.

The preimplementation release-binary control must fail at the first occupied
illuminated clock as `Unsupported("occupied generic cold shortwave")`; it must
publish neither a native day nor a manifest and must leave no partial output.
Any later phase crossing remains a typed atomic failure, never a reason to
reduce Q or reuse a qualification claim. Contract-derived tests must prove the
fixed counts/allocation and require the positive-SW handoff before replacing
this expected failure.

## Adopted RME modeled hydraulic and initial-column branch

For this singleton only, the immutable producer also derives its hydraulic tuple
from the archived fine-earth sand, clay, loss-on-ignition SOM mass percent, and
observed coarse-fragment volume fraction.  This is a model prescription, not a
measured hydraulic observation or calibration.  It is the only RME hydraulic
branch admitted by this contract; external declarations remain available only
to exercise the pre-existing r5 parameter-provider boundary.

Using fractions `S=sand/100`, `C=clay/100`, reported loss-on-ignition
`OM=SOM mass percent` (for example `8.17`, not `0.0817`), and measured gravel
volume `v=gravel/100`, calculate the Saxton--Rawls (2006 Table 1) intermediate
and corrected fine-earth contents:

```text
wp_t = -.024*S + .487*C + .006*OM + .005*S*OM - .013*C*OM + .068*S*C + .031
wp   = wp_t + (.14*wp_t - .02)
fc_t = -.251*S + .195*C + .011*OM + .006*S*OM - .027*C*OM + .452*S*C + .299
fc   = fc_t + (1.283*fc_t^2 - .374*fc_t - .015)
p_t  =  .278*S + .034*C + .022*OM - .018*S*OM - .027*C*OM - .584*S*C + .078
p    = fc + (p_t + .636*p_t - .107 - .097*S + .043)
```

The represented whole-layer values are `(phi, FC33, WP1500)=(1-v)*(p,fc,wp)`.
Do not apply another air or coarse multiplier.  Define
`B=ln(1500/33)/ln(FC33/WP1500)`. For the conductivity evaluation retain the
algebraically direct Table-1 drain `d=1.636*p_t-.064-.097*S` rather than
forming `p-fc`, and use
`Ks=1930*d^(3-ln(fc/wp)/ln(1500/33))*2*(1-v)/(2+v)` mm h-1, converted exactly once to
`m s-1`; lateral/vertical conductivity ratio is one.  `Ks` is immutable
provenance for this native branch; it does not authorize SCON/CEC synthesis or
a legacy WB11 grid projection.  Require finite `0<WP1500<FC33<phi<1`,
`0<=v<1`, finite positive `B` and `Ks`, and fail closed without clipping,
fallback, or tolerance relaxation.

The prescribed initial column has `M_i=1000*dz_i*FC33_i` kg m-2.  Use the
frozen target grid in exact integer centimetres
`[0,5),[5,10),[10,20),[20,30),[30,50),[50,70),[70,90),[90,105),[105,122),[122,142)`
and the analysis intervals `[0,10),[10,40),[40,100),[100,200)` cm.  For each
overlap `ik`, `d_ik` is its integer-cm intersection divided by 100 and
`M_ik=M_i*d_ik/dz_i`.  With target-layer dry heat per depth
`Cdi=(1-phi_i)*c_solid_i`, all-liquid overlap energy is
`H_ik=Cdi*d_ik*(T_k-Tf)+M_ik*(Lf+Cw*(T_k-Tf))`; require exact integer coverage
`sum_k d_ik=dz_i` before `H_i=sum_k H_ik`.  Construct exactly one native
`(M_i,H_i)` seed per layer and perform exactly one canonical inversion through
`NativeGroundSeed`.  This preserves mass and enthalpy rather than averaging a
temperature across unequal supports.  Use the following closed analysis set for NOAA GFS sflux f000.
All analyses are DIAGNOSTIC_ONLY. Use soil temperature in depth order
and prescribe surface skin temperature as initial dry litter temperature.
The column hashes refer to the retained GRIB2 messages 7 through 24,
not the full forecast file or its index.

| Cycle UTC | Column SHA-256 | Soil temperatures (K) | Litter (K) |
|---|---|---|---|
| `20240501T00Z` | `40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8` | 280.23, 279.06, 277.79, 277.24 | 282 |
| `20240630T00Z` | `1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1` | 299, 289.8, 286.76, 283.74 | 307 |
| `20220622T00Z` | `2066a15fa92ee51cb2987815f4c1629789b1cd27948a3b31ebf1ebb0683a3929` | 292.90, 285.14, 283.79, 281.75 | 300.30 |

Source custody in work package 20261212-native-inputs-snow-composition-001
under `inputs/initial/column.grib2` and `inputs/summer/20240630/column.grib2`
uses point 1230876. [DIRECT][Static] The analysis supplies temperature only.
[INFERENCE] All dates use the same dry Napoly mass, zero water and
enthalpy `(.03*45*1926)*((T_centikelvin-27315)/100)` J m-2. Use integer
centikelvin subtraction for the litter temperature difference. This
prescription implies neither pit equivalence nor calibration.

The dated producer selects only an exact cycle and lowercase digest pair.
Missing, foreign, mixed or malformed keys fail with typed InitialAnalysis.
The caller supplies no physical fields. Preserve the original no-argument
May operation and its metadata. Bind the selected digest, initialization
method and Direct source ID `GFS-sflux-<cycle>-f000-diagnostic-only` to the
same immutable result. Selection by key cannot verify caller-owned file
bytes. Intake must authenticate the archive before supplying its identity.
No cold-start alias, zero-energy
default, phase inference, remap, clipping, or measurement claim is admitted.

For these warm initial states only, export the ten Direct subsurface
layers in source order. For thickness dz (m) and whole-layer dimensionless
WP, FC and phi, retain absolute residual WP, field capacity FC and porosity
phi. Form available initial water FC*dz − WP*dz, field capacity (FC−WP)*dz
and upper limit phi*dz − WP*dz in m in the indicated operation order.
Both frozen depths are zero. Use corrected Ks (m s-1) for both conductivities.
[INFERENCE][Static] Prescribe dimensionless coca=1 for this modeled soil
only. This owner-selected neutral entrapped-air convention gives zero
extra depth above FC in drfc and retains phi in the water-yield correction
under SC-SUBHYD-001 INV-SUBHYD-012/019. It supplies no measured air content
and makes no change to SCON, drainage equations or legacy selection.
Only the immutable modeled result can supply this export.

The result owns private `NativeGroundParameters`, a read-only provenance record
(profile/archive/member/method and the complete original hydraulic declaration
with every layer's index, canonical thickness, phi, FC, and WP), and read-only declared
limitations.  Its parameters cannot be detached from that metadata through a
mutable accessor.

The RME `Particle Density` field is density of coarse (>2 mm) particles and
shall not be used.  The fine-fraction bulk-density interpretation is ambiguous
and shall not be used.  Coarse-volume fractions (4.41--60.45%) are retained as
a limitation; no gravel mineralogy, conductivity, heat capacity, or mixing is
inferred.  The observed unbounded litter carbon is 2.55 kg C m^-2; Napoly's
prescribed dry litter mass is `.03*45=1.35 kg m^-2`.  The result labels this
as a model-prescription mismatch and never as site calibration.

## Algorithm

For every interval require finite `dz>0`, finite carbon `>=0`, finite sand and
clay fractions individually in `[0,1]`, and `sand+clay>0`.  Require the declared hydraulic vector to
have the same ordered grid and area, complete nonblank source/conventions, and
finite `0<WP_1500<FC_33<=phi<1`; it must declare absolute volumetric contents.
No missing-value fallback, clamp, normalization, density inference, or grid
remap is admitted.

Use `f=rho_C/130`; reject `f<0` or `f>1`.  Define, in this order,

```text
k_min = (8.80*sand + 2.92*clay)/(sand + clay)
k_solid = (1-f)*k_min + f*0.25
rho_d = 2700*(1-phi)
k_dry_min = (0.135*rho_d + 64.7)/(2700 - 0.947*rho_d)
k_dry = (1-f)*k_dry_min + f*0.05
cp_min = ((2.128*sand + 2.385*clay)/(sand + clay))*1e6
cp_solid = (1-f)*cp_min + f*2.5e6
B = ln(1500/33)/ln(FC_33/WP_1500)
psi_sat = (33000/(1000*9.80616))*(FC_33/phi)^B
```

All outputs/intermediates must be finite and `k_solid,k_dry,cp_solid,B,psi_sat`
strictly positive.  Output soil vectors preserve source order and use declared
`dz,phi`; litter is exactly `depth=.03 m`, `dry_density=45 kg m^-3`, and
`specific_heat=1926 J kg^-1 K^-1`.

## Variables and Units

| Symbol | API field | Units | Status |
|---|---|---|---|
| `dz,phi,FC_33,WP_1500` | `DeclaredHydraulicLayer` | `m,1,1,1` | producer input; declared external evidence only |
| whole-layer volume | `HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume` | enum | corrected-total FC/WP/phi on represented whole-layer bulk volume, including coarse/entrapped-air share; no multiplier/substitution |
| `c_solid,k_solid,k_dry,B,psi_sat` | `NativeGroundParameters` vectors | `J m^-3 K^-1,W m^-1 K^-1,W m^-1 K^-1,1,m` | existing `SC-NATIVEGROUND-001` aliases |
| litter depth/density/specific heat | `NativeGroundParameters` litter fields | `m,kg m^-3,J kg^-1 K^-1` | existing `SC-NATIVEGROUND-001` aliases |
| provenance and limitations | `NativeParameterProviderResult` read-only accessors | immutable metadata | no unit conversion/publication |

The producer adds no runtime/publication scalar boundary: its numerical result
uses the existing native parameter aliases and the declaration/provenance is
metadata.  Its Binding Exposure Index is the exported producer function,
immutable result, declared input types, contract-derived integration test, and
the `native-parameter-producer-*` impact-map entries.

### Revision 20. Ordinary full-May supplied-V2 input prescription (adopted static input authority)

[DIRECT][Static] This adopted input-admission increment applies only to the
separate artifact
`docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-full-may-control-r1/full-may-control-v2.json`,
SHA-256 `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`.
It is an `ASSUMED_FOR_EXECUTION` ordinary supplied V2 input prescription, not
observed forcing, source qualification, calibration, a runtime selector, or a
physical-trajectory result. It must remain distinct from the RME diagnostic
prefix authority in INV-NATIVEPARAM-012: that prefix retains its May-through-16
UTC scope and its "No later deposit" sentence unchanged.

The sole authenticated weather source is all 24 ordered rows of
`crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt`,
SHA-256 `17f7711f39fb9fe9c41d1a2c0d654a19b96c97bfa070bb26d78aecd9070f051c`.
For source hour `h` in `0..24`, copy that row's Ta (K), q (kg kg^-1), p (Pa),
LW and four SW groups (W m^-2) to V2 request `h`; map row components u/v
(m s^-1) only as `wind_m_s=hypot(u,v)` in that request's scalar wire. This is
a direct authenticated-weather copy with no row repetition, plateau
replacement, or later reinitialization. The vapor-pressure cross-reference is
the existing canonical conversion `e_a=p*q/(0.622+0.378*q)` (Pa), used only by
the external caloric producer.

[INFERENCE][Static] The row's nonnegative precipitation rate `r` (kg m^-2
s^-1) does not populate liquid forcing: `rain_kg_m2_s=0` and
`ground_snow_kg_m2=0`. If `r=0`, both matching half-clock dry-receipt fields
are null. If `r>0`, first-half is null and the single second-half right
endpoint carries a dry receipt with exact `mass_kg_m2=r*3600 s`. This timing
and dry phase are `ASSUMED_FOR_EXECUTION`, distinct from the directly
authenticated weather; no other receipt or rate-to-point conversion is
permitted. The 24-hour input consequently has 48 consecutive 1800-s clocks,
24 first-half nulls, and exactly the positive-rate second-half receipts.

[DIRECT][Static] The copied modeled initial state, material, cover, hydraulics and plant-free
state are exactly the validated original V2 hydraulic projection
`native-b-cold-control-v2-hydraulic-r3.json`, SHA-256
`a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22`; the
model-export source remains SHA-256
`7ebbbb54f70d98271dc3a33bdb6be4b519c43e2187eca140f555c4651e235512`.

[DIRECT][Static] For every positive dry point, the canonical external precipitation caloric
producer alone supplies the sealed T (K), signed H (J m^-2), and convergence
witness (Ta K, vapor pressure Pa, counts dimensionless, half-width K, residual
kg m^-3). The retained witness output is
`full-may-receipt-witnesses.json`, SHA-256
`b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd`.
No Python or Direct/runtime path regenerates, substitutes, or adjusts those
operands. Missing/unsupported external dry roots are input-preparation failure,
not permission to tune weather, phase, timing, or forcing.
For this existing V2 receipt-admission field, `provenance.source_identity` is
exactly the receipt's unique `receipt_id`; it is not a weather-row locator.
The weather row remains identifiable in `conversion_method` (hour-specific
P/q conversion), `conversion_reference` (the immutable May-point source), and
the clock/end support string. This is field-semantics alignment with the
existing fail-closed receipt guard, not a runtime-guard change.

This input authority changes neither SC-NATIVEGROUND phase equations nor the generic
physical guards, C3 exclusions, legacy default, DTO grammar, production
admission, publication, or solver selection. A first unsupported physical
state remains a typed expected failure. The artifact's 12 produced receipts and
source custody only establish preparation inputs; they do not establish a
trajectory, melt/refreeze/drainage/disappearance, receiver admission, or any
ordinary-run qualification. Independent correctness and QA review and current
contract gates admit this input prescription only; existing physical-domain
guards and runtime/result qualification remain independently mandatory.

`INV-NATIVEPARAM-019` (adopted): before owner installation, the full-May
artifact must bind every one of the 24 authenticated rows and all 48 clocks
with the exact chronology above; preserve the original V2 non-weather state;
use only canonical external positive-point P/H/T/witness operands and their
SI/provenance fields; and fail closed on a source hash, row, unit, chronology,
null/positive, identity, or witness mismatch. Dual review is complete for this
input prescription; it does not expand the admitted runtime physical domain.

## Symbol Alias Map

| Canonical symbol | Boundary/API name | Scope | Units check | Owner contract |
|---|---|---|---|---|
| `dz` | `DeclaredHydraulicLayer::thickness_m()` | declared external input/provenance | `m`, exact canonical source grid | SC-NATIVEPARAM-001 |
| `phi` | `DeclaredHydraulicLayer::porosity()` | declared external input and native parameter | dimensionless, `0<phi<1` | SC-NATIVEPARAM-001 / SC-SOIL-001 |
| `FC_33,WP_1500` | `DeclaredHydraulicLayer::{field_capacity_33_kpa,wilting_point_1500_kpa}()` | declared external input/provenance | dimensionless absolute volumetric content; `0<WP<FC<=phi` | SC-NATIVEPARAM-001 / SC-SOIL-001 |
| `c_solid` | `NativeGroundParameters.soil_solid_heat_capacity_j_m3_k` | producer result | `J m^-3 K^-1` | SC-NATIVEGROUND-001 |
| `k_solid,k_dry` | `NativeGroundParameters.{soil_solid_k_w_m_k,soil_dry_k_w_m_k}` | producer result | `W m^-1 K^-1` | SC-NATIVEGROUND-001 |
| `B` | `NativeGroundParameters.soil_b` | producer result | dimensionless positive exponent | SC-NATIVEGROUND-001 |
| `psi_sat` | `NativeGroundParameters.soil_suction_m` | producer result | `m`, positive | SC-NATIVEGROUND-001 |

## Invariants and guards

| ID | Requirement | Enforcement |
|---|---|---|
| INV-NATIVEPARAM-001 | Only the immutable ten-row IERCO00TW singleton source identity/content is admitted. | typed source/profile failure |
| INV-NATIVEPARAM-002 | Model-derived result retains private parameters and immutable source, method, hydraulic-declaration, and limitation records. | private fields/read-only accessors |
| INV-NATIVEPARAM-003 | Carbon-to-organic weighting and CLM5 equations use the printed units/order with no coarse multiplier or density substitution. | typed input/intermediate/output guards and reconstruction tests |
| INV-NATIVEPARAM-004 | Retention uses only declared absolute FC/WP on the exact grid/area and does not assert qualification or construct a Direct caller. | declaration/domain/grid guards; producer-only API |
| INV-NATIVEPARAM-005 | Generic Napoly litter is a prescription distinct from observed RME litter carbon and is never site-calibrated. | immutable limitation record and vector |
| INV-NATIVEPARAM-006 | The singleton modeled tuple uses exactly the adopted Saxton--Rawls equations, volume gravel correction, positive isotropic conductivity, and no SCON/CEC or density substitution. | typed model-domain guards and frozen-vector reconstruction |
| INV-NATIVEPARAM-007 | The modeled column retains frozen source/analysis provenance and enters native state via exact-overlap all-liquid `(M,H)` construction; dry litter uses the matching cycle temperature. | private result metadata, typed seed projection, independent overlap reconstruction |
| INV-NATIVEPARAM-008 | Both dated warm columns export whole-layer Direct water, limits, zero frozen stores, isotropic Ks and neutral coca exactly as specified. | closed modeled source and ten-layer reconstruction for each date |
| INV-NATIVEPARAM-009 | The external June runner intake authenticates both byte sequences before emitting one dated column and exactly 24 ordered snow-free requests and supplied rain receipts. | typed analysis, forcing, format, unit or caloric failure before return, no caller digest, no duplicate raw rain |
| INV-NATIVEPARAM-010 | Only the prescribed June management bytes and eight registered extrema messages together with INV-009 may construct the closed plant-free job and its one native daily result. | typed source, scenario, operand, result or Direct rejection, no alternate source |
| INV-NATIVEPARAM-013 | Ordinary supplied-native admission accepts only the complete versioned DTO defined in Revision 15: one lane zero, canonical initial inversion, complete static hydraulic join, one or more exact consecutive UTC day packets, and non-lossy request/receipt identity custody. It rejects schema/binding/grid/area/state/clock/receipt/plant mismatch before owner installation or mutation; a digest never qualifies a caller. | typed boundary errors named in Revision 15 and contract-derived admission tests; implementation/default activation HOLD |
| INV-NATIVEPARAM-014 | Ordinary supplied-native admission treats the supplied model as `ASSUMED_FOR_EXECUTION`; it derives no missing physics and claims no source qualification, empirical calibration, validation, transferability, or RME binding. Changed forcing must be demonstrated at the native receiver, not selected by date, hash, ordinal, fixture, or diagnostic control. | governance plus changed-forcing/negative-admission tests; implementation/default activation HOLD |
| INV-NATIVEPARAM-019 (adopted) | The separate ordinary full-May V2 preparation binds all 24 authenticated weather rows, 48-clock null/positive chronology, unmodified modeled state and canonical producer P/H/T/witnesses; it is not trajectory or runtime authority. | artifact self-check plus independent correctness/QA review complete; input authority only |

## INV-NATIVEPARAM-012. May first solid receipt

[INFERENCE][Static] Only the first five hours of 2024-05-01 under
INV-NATIVEGROUND-030 and hour six under INV-NATIVEGROUND-031 and INV-NATIVEGROUND-032, then the six dark hours through 12 UTC under INV-NATIVEGROUND-033 and hour 13 under INV-NATIVEGROUND-034, then hours 14 through 16 under INV-NATIVEGROUND-035. Bind the existing 20240501T00Z analysis and
whole-layer modeled column to the 24-row point SHA-256
`17f7711f39fb9fe9c41d1a2c0d654a19b96c97bfa070bb26d78aecd9070f051c`
and the empty dated management record SHA-256
`6f5556700c45f29a917f4a0a40339a9c1a60413485037e0ed9f4284cb3fb58e9`.
Use INV-011 site weights, non-solar support and strict cells. In the
first block retain prefixes 1 and 2 and intersect 3–6 with one common
fraction. Require dark hours starting 03 through 11 UTC. The exact
hourly rational solar authority in package 20261212-native-inputs-snow-composition-001
artifacts/snow-input/solar.json has SHA-256
`493f06b2249a4cfbc920bf283479a4406a96e04360fc19da6f53975c6c251a62`.
Use the existing daily PT equations with the following ordered 2 m
extrema at node 1230876 and the complete precipitation depth 0.00022032 m.
Keep daily forcing distinct from the five-hour material budget.

| End hour and statistic | K | SHA-256 |
|---|---|---|
| 6-max | 277.4 | `034669e40f0a027daa07e55b421bc0cbdb6e868543b597829cb0dbce625b0f37` |
| 6-min | 271.85 | `4d79de9f12b476bce6776592b7c6e0a1bdffdc309d2b585ee7a811dfe3c3f66d` |
| 12-max | 271.8 | `242ac98a21c93657518d93907a7cc800dc8687c6239e47ff81edde62f12123da` |
| 12-min | 269 | `8e5bb412536e984f1f03785836ddf4668edcb648d479dc934050ee5cfc3b45f3` |
| 18-max | 275.6 | `9e5ed55ff8ab227ff316ef7d4d6d7fdce817c58ddebc50e8106a82f32ef0824a` |
| 18-min | 269 | `36ab8af640cc78bc5e9843ea411a139e684a473c5a131059d6f9decff7f07268` |
| 24-max | 278.3 | `a6c2d736f963492a88c1c1045b8485ba84f6d1bfabd255c0b08cdde290e7b74a` |
| 24-min | 275.7 | `420d6e12f0574d3bceaa2afb7920cc0d01ac58cc845b8cebd0b886e71d7033dc` |

Require all complete message hashes before processing. Use the INV-010
bare plot with INV-PLANT-044, no rain, no operation and no plant.
For the prescribed dry hypothesis require the existing H&P solver
with the same vapor conversion and each hourly right endpoint, no
fallback. Hour 5 is the first positive receipt. Use only this receipt
for the first snow event. Apply the sixth-hour dry receipt only at second 21600 under INV-NATIVEGROUND-032. Apply the third dry receipt only at second 46800 under INV-NATIVEGROUND-034. Apply the following three dry receipts only at 50400, 54000 and 57600 s respectively under INV-NATIVEGROUND-035. No later deposit.
Reject missing, invalid or crossed input before result publication.
Do not claim observed timing, phase, density or site calibration.

## INV-NATIVEPARAM-011. Closed two-day RME site product

[INFERENCE][Static] This sole extension of INV-007 through INV-010 uses
GFS sflux 20220622T00Z f000 messages 7–24 above, and f001–048 of that
cycle only. The source region is pit IERCO00TW. Initial conditions use
the same ten layers, nearest node 1230876 and integer overlap prescription.
Require the SHA-256 of the complete analysis, 48-line 11-column point
product `a29ea616a743269c49e98f0aea872ad245fb1e5f91322b85a9b1130b41a54e35`,
dated empty management `3fce1463e6371098baac92e05edc5273411178d16311a97d49257146f7443d7d`
and every complete extrema message below before emission. Source files are
under package 20261210-native-ground-default-adoption-001, artifacts/spatial/20220622.
The management record spans 2022-06-22 00 UTC through 2022-06-24 00 UTC
exclusive, with the same empty plant, operation and tissue sets and dry
material as INV-010. Preserve INV-PLANT-044 throughout both days. Use
the daily PT, hourly caloric, WB14, wind, humidity, boundary and radiation
units and equations below independently on consecutive 24-hour slices.
Both days require zero precipitation, zero snow and no phase inference.
Hourly identities run from 1 to 48 with no clock reset. Use daily extrema
from each day's four six-hour pairs in forecast order.

[DIRECT][Static] Temperatures in K and SHA-256 of the sflux messages at
2 m, node 1230876. Authenticate in the listed order.

| End hour | Statistic | K | SHA-256 |
|---|---|---|---|
| 6 | max | 291.6 | `43ccc8e98aafccc03edc5065bdd9a5305fc44468794f15ae67585f0b0e6c4602` |
| 6 | min | 285.12 | `ba241600ef25ecda878de3c61da6a2ef66c59fd13b9878cbd8393279d11af9a5` |
| 12 | max | 285.1 | `6271364b209e238663c2ecc5b29f25bea5d502e0dc232b72b72e357e3bfe7d0c` |
| 12 | min | 283.9 | `0686fb854523a7d846e10449dec9da3fe7f1dcb10813c8fcb901a1c1362b8466` |
| 18 | max | 293.5 | `79f85c3f776cca3907a4c143860efc80a3f4e5e993fbb6c83c23138d435bc058` |
| 18 | min | 284.1 | `f9c80edc9b7fdf8d84ca20eeb102709a813b00955ff28643cc79cd1aad163ca4` |
| 24 | max | 297.6 | `1954c5fe6bcbbc626c0e369d50a536a3a831027af8d46b4aee36d1b41f1640a2` |
| 24 | min | 293.5 | `13d9fa0af6a78c384cd6fd33c5a5bbd8ecf3710334c87b7587430db959b2a412` |
| 30 | max | 297.3 | `4916d7eab7b479bad18b24a142cf14955be03386ad44b549f3f1f60e76c1a6d6` |
| 30 | min | 290.4 | `91e7bfbe194174c0ea35a91af396ef63ee177931945dc6e1ec8ce4ef9695fea4` |
| 36 | max | 290.9 | `f5cf528e1f326269230b928e5d8b9a4d5d35ece4331c6b3f9d7f24352966308a` |
| 36 | min | 288.0 | `77f950870e2041ed826168b04fcc6f95876f009e4705f33f698aaee150d7fb22` |
| 42 | max | 295.0 | `f7d5850dcbbf43bb7790d740f556855bdd2b6eb80a8c7bc13c39935f97f9f617` |
| 42 | min | 287.6 | `32a067fd79e7d8ea34e29ec8a96b67657f43c84a22b47ef7f94b998afe70b536` |
| 48 | max | 296.5 | `4fb45498f3df9c663c20a0ff9c1b2a3609a5af27c3510949634201f807afdf2b` |
| 48 | min | 294.9 | `705a0220baef1ec747117b6d9b2943db08b6977d01b2ac7461e1324dd848f20a` |

[INFERENCE][Static] External reconstruction only. Keep the INV-009
nearest-node convention for all fields except the four SW components.
For each SW component sample RME (43.068584402488334 N, 243.24110665529216 E)
by [geographic bilinear interpolation](https://confluence.ecmwf.int/download/attachments/55117807/interpolation.pdf?api=v2#page=12)
on surrounding Gaussian nodes 1230876, 1230875, 1227804, 1227803. Use
the two longitude and two latitude fractions and product weights w.
Require the original GRIB lattice and unique packed code. For each node,
the j-hour prefix integral is j times the mean in W h m^-2, with open
cell radius j times half the message quantum. Preserve nonnegative hourly
increments and enforce zero SW in hours starting 04 through 11 UTC on both
dates. Check UTC daylight at all nodes and site by the NOAA GML fractional
year geometry from the June diagnostic, including the next valid date.

At both sunsets retain the first three prefixes. For each node i, intersect
cells 4, 5, 6 with nonnegative support, endpoints L_i, U_i. The required
site total T is the weighted sum of the encoded hour-six integrals. Choose
the same fractional position t=(T−ΣwL)/(ΣwU−ΣwL) in all intervals. Use
L_i+t(U_i−L_i) for prefixes 4 through 6 only if each lies strictly inside
its three packing cells and increments are nonnegative. Reject an empty
intersection, tie, failed daylight or conservation check. This conserves
the encoded site total, without claiming each node's sixth decoded number
is the exact unrounded integral. Elsewhere keep node endpoints fixed and
apply the existing equal-weight monotone least-squares prefix reconstruction
under fixed endpoints and strict source cells. Require exact rational closure
of all 48 component blocks before binary64 encoding. Retain canonical hourly
rational rates in `exact.json` with SHA-256
`86ab6eae8f128a3a72e07db43aedca1b231f904567d0d1e92000c977d0bd1a95`.
Require every parsed point rate to equal the nearest-even binary64 projection
of that rate and record the exact signed block conversion error. Require
exact zero support. No residual redistribution. This product makes no
change to the one-node prescription. No site calibration is claimed.

The separate selector line `schema = "openwepp-rme-pair-v1"` plus LF
uses the same extension and paths as the singleton with all 16 extrema.
Require production Direct, no sidecars or fallback, and the same worker
selector checks. No user-provided physical overrides. Reject invalid
source digests, calendar, constructor or clock inputs with typed errors.
Require the INV-NATIVEGROUND-029 tests and nonpromotion boundaries.

## Plant-free daily job

[INFERENCE][Static] The owner's plant-free prescription is the literal
`artifacts/history/management.txt` in package 20261212-native-inputs-snow-composition-001,
SHA-256 `dbc78c7960a989a4a1bde1c8af9b4dbe173106aaac44bd0036322bf9e3f368a3`.
Admit this exact record only. Its 1 m unit slope length and width and
zero depression storage define a modeled unit plot. Apply the IERCO00TW
pit slope as tan(13.2 degrees). The full UTC date, no operations, empty
plant set, zero source terms and fixed 1.35 kg m^-2 dry mass, 0.03 m
depth, 2600.1 J m^-2 K^-1 dry capacity instantiate INV-PLANT-044.
Require INV-NATIVEGROUND-019. Closed private assembly permits no caller
packet, management, layer, demand, callback or state override.

[DIRECT][Static] For GFS 2024063000 sflux, the same node 1230876,
authenticate these complete GRIB2 messages by SHA-256 in the listed order.
Use the frozen decoded 2 m extrema in K. Each successive pair covers the
preceding six hours at the given end hour. The extraction and index spans
are in `artifacts/history/get1.jsonl` of the same package.

| End h | Statistic | K | SHA-256 |
|---|---|---|---|
| 6 | max | 299.1 | `032bd8a9586f0ac60bb7a0d8c16887608309f7a3c8b716b04d25891613d39c77` |
| 6 | min | 291.2 | `acdad2b2b5eb72f3dfd5751bd42f9ff62839150886eb2dd64eef437d92f26500` |
| 12 | max | 291.6 | `f24878f36f8f941d72ddd5a9173cd55d7130a570deeef57c10fefa6a37621cc0` |
| 12 | min | 286.7 | `4f4ce8fb9b2ae3aa9bcea45ff9a9c1d3f1be9a4bc4148de4ed47ab78173692cb` |
| 18 | max | 291.7 | `47ad4b1a28f88f0a32e808e0dde33705f55f0080cfeddb6c87222df90b4a7eaf` |
| 18 | min | 286.0 | `37a8f5203998fba6a50a12efc1027c06ffecc0d26c25a423a548f449c0411230` |
| 24 | max | 294.7 | `323443d9abc2fdfa339dbe5a8a149cfd4c54da48e4a641fe75dcccb082b60334` |
| 24 | min | 291.9 | `6ae6ca57b57a91a4bc4cad5e16ba849ab95087e7369e6a49d76e14d3a0791e48` |

[INFERENCE][Static] Use the maximum of maxima and minimum of minima
minus 273.15 for the daily °C inputs, and the actual 24 hourly incident
VIS and NIR energies V,N in J m^-2. Require V+N positive. Use the bare
scenario's energy-weighted salb=(0.10 V+0.18 N)/(V+N), radiation in
langley (V+N)/41840 and the existing runner Priestley–Taylor calculation
for LAI zero (SC-EVAP-001 INV-004). Carry the positive potential Eu
in the PT witness. The zero transpiration demand specified in the
record means Etp=Eu·min(LAI/3,1)=0, with Ep=0 and Ws=1. Use the existing unadjusted WB14 projection, actual
dated native column, 24 receipts and matching hydraulic exports.
Require the original unsupported publication result and unchanged state.
Use a private daily forcing carrier solely for the existing PT method.
Only the temperatures and radiation enter PT. For its ancillary fields
use the actual receipt mass divided by 1000 kg m^-3, the arithmetic
mean of 24 wind speeds and the meteorological bearing of the mean
wind vector atan2(−Σu,−Σv) in degrees modulo 360. Reject an undefined
direction. Use the arithmetic mean of hourly dew points from the
existing meteorology inverse water-saturation function with relative
humidity e/1000 divided by water saturation pressure in kPa, with e
from INV-009. Reject invalid conversion. Breakpoint vectors remain
empty because hourly precipitation enters solely through the receipts.
Never use this PT carrier as another precipitation or weather source.
No general climate decoder, site calibration, restart or routing adoption.

[INFERENCE][Static] Ordinary and supervised diagnostic entry requires
a runfile ending in `.rme-plant-free` containing only the ASCII line
`schema = "openwepp-rme-plant-free-v1"` followed by LF. The generated
worker selector must match. Resolve `column.grib2`, `forcing.txt`,
`management.txt` and `extrema/{6,12,18,24}-{max,min}.grib2` against
the request run directory, which for the worker is the source selector
directory. Require the same exact bytes, order and guards as the library
job. Reject sidecar discovery or any extra selector content. Require
ProductionDirect, no fallback, and no legacy PASS, LOSS, WAT, WAT5, HBP or
routing output. Revision 7 admits only the separate receipt-derived native
daily result defined by SC-NATIVEGROUND-001 revision 26. Preserve v1 hillslope
processing for ordinary runfiles.

## Authenticated external June point product

This operation is confined to the modeled 20240630T00Z bare litter
diagnostic. It neither admits arbitrary climate nor selects a management
branch. Require SHA-256 over both complete unmodified byte strings before
projection. The column uses the June digest specified above. The point
product digest is
`780b2ab912b1c76eb578e7aa8406dab5167a6b069164cdc21d30b5c5df13cc0c`.
Its reference encoding is the final 24 lines of artifacts/june/point.txt
in package 20261212-native-inputs-snow-composition-001. No normalization,
substitution, reordering or digest-only caller assertion. External preparation
retains the six separate accumulated fields, strict packing cells and exact
block endpoints audited in artifacts/june/audit.py. The adapter consumes
the frozen extraction, with no GRIB decoding or new reconstruction rule.

[DIRECT][Static] Each ASCII line in order of forecast hour ending 1..24
at GFS Gaussian node 1230876 has 11 finite decimal values. These are
2 m T (K), 2 m specific humidity (kg/kg), 10 m eastward and northward
wind (m/s), surface pressure (Pa), precipitation rate (kg m^-2 s^-1),
downward longwave and VIS beam, VIS diffuse, NIR beam, NIR diffuse
(all W m^-2). Use the six reconstructed means for their own hour.
[INFERENCE][Static] Hold the first five instantaneous right endpoints
over the preceding 3600 s and use vector speed hypot(u,v). Index intervals
1..24, start from zero seconds. Copy the dated column provider and area.
Set PAI and displacement zero, no canopy, neutral transfer, reference
height 10 m, both roughness lengths 0.01 m and emissivity 0.96 per
the CTSM bare choice (CanopyTemperatureMod.F90 lines 362–383 and
clm_varcon.F90 line 113, commit fdfc03a0abec838ec0b66663a6a2f5e619cd2611).
Use Napoly Table 2 Le Bray and A5 albedos 0.10/0.18 with the supplied
groups. No snow, terminal event or external canopy. This prescription
does not imply site calibration, subhourly spectra or a forest canopy.

Compute actual vapor pressure e=Pq/(0.622+0.378q) in Pa using the
[NOAA flux handbook](https://downloads.psl.noaa.gov/BLO/Air-Sea/wcrp_wgsf/flux_handbook/fluxhandbook_NOAA-TECH%20PSD-311v3.pdf)
with 0≤q<1, 0≤e<P. Preserve the conversion, point and hour lineage.
Only hours 15 and 16 have nonzero mass (rate times 3600 s), prescribed
liquid, respectively 0.04752 and 0.049248 kg m^-2. This is modeled
phase. Invoke SC-PRECIPCALORIC-001 v2 without altering its bracket or
convergence. Preserve supplied mass, temperature and enthalpy in the
SC-NATIVEGROUND-001 INV-008 receiver. For the explicit zero-mass result
use zero heat and the reference temperature 273.15 K solely as a vacant
receipt field. In every request raw rain is zero. Return the paired
result with private fields and read-only access. Reject either digest
mismatch and all material, format, unit or caloric errors atomically.

## Test-vector obligations

For INV-010 independently decode every message and compare with source
windows and sampled bounds. Verify the derived PT input and output,
dated plot, positive Eu with zero plant demand Etp, zero Ep, Ws=1,
dry litter and WB14 binding.
Reject missing, edited, reordered and conflicting source bytes, including
nonzero tissue, root or operation fields. Preserve late-failure rollback.

For INV-NATIVEPARAM-009 verify both June byte digests and all 24 ordered
intervals against the retained right endpoints and reconstructed means.
Check each forcing and boundary field, raw rain zero, positive masses
only in hours 15 and 16 at the specified amounts, original H&P humidity
provenance and convergence, and exact transfer into each receiver.
Reject mutated, truncated, reordered or foreign inputs atomically.

Verify both registered analyses, crossed and malformed keys, May identity,
and date-specific Direct exports. Retain binary64 comparisons of 8 ULP
for mass, 32 for layer enthalpy and 2 for litter enthalpy.


Tests independently reconstruct all ten adopted Saxton--Rawls hydraulic values
(`phi,FC,WP,Ks`), FC masses, exact-overlap enthalpies, dry litter enthalpy, and
Direct-column admission from frozen decimal vectors, with documented binary64
representation bounds. They separately reconstruct the retained r5 outputs
from source values and the frozen test-only declared hydraulic tuple. They verify exact
profile/archive/member identity, provenance/result privacy, prescribed litter,
the carbon-stock sum of 14.16 kg C m^-2, and finite positive outputs.  Negative
vectors reject altered profile content/order/depths, terminal/litter imports,
nonfinite or invalid carbon/texture/fraction/intermediates, `f>1`, every
hydraulic cardinality/grid/area/provenance/basis failure, and each strict
hydraulic inequality violation.  The test tuple is explicitly not evidence of
site qualification.  Since curated RME rows are immutable singleton data rather
than public inputs, their integrity test detects changed source constants; it
does not claim a public caller can supply and be rejected for alternative RME
raw values.  Independent review reconstructs formulas without calling the producer.

For Revision 15, contract-derived tests must admit one ordinary lane over
two consecutive distinct dates with changed supplied forcing reaching the native
receiver, and reject before mutation: an absent/second lane, missing column or
management declaration, inconsistent parameter/grid/area binding, invalid seed
inversion, missing units/provenance, non-24 request/receipt cardinality,
replayed chronology, altered receipt identity, and date/hash/fixture routing.
These are test obligations, not current implementation evidence.

## Non-promotable gaps

`GAP-NATIVEPARAM-001`: The model prescription is not empirical site hydraulic
qualification or calibration. `GAP-NATIVEPARAM-002`: forcing beyond the
authenticated June point product, optics, broader
native activation, watershed entry, and default rollout remain separately
required. Both are `OPEN`, `NON_PROMOTABLE`.

The authenticated job under INV-NATIVEPARAM-010 is the sole producer
admitted by SC-NATIVEGROUND-001 INV-NATIVEGROUND-027. The untrusted
orchestrator audit alone cannot establish source identity.

`GAP-NATIVEPARAM-003`: Revision 15 defines supplied-model schema and
fail-closed admission predicates only. Ordinary native execution, native sink,
restart, multi-OFE, watershed PASS, and default activation are not implemented
or qualified. For this path `science_implementation_status=NOT_IMPLEMENTED`,
`calibration_evidence_status=NOT_CALIBRATION_READY`, and
`identifiability_status=NOT_ASSESSED`.

### Revision 21: continuous low-mass raw response companion (prospective authority)

[DIRECT][Ran] `ColdSnowRawSupportV1` remains the sole caller-visible input grammar and retains its V1 digest, length, layout, and every `4<=m<=11` evaluation unchanged. The engine may additionally load only the separately owned `OPENWEPP_COLD_RAW_BASIS_V2` binary, SHA-256 `5fb0c7cacfa0adea2a9a71e627d5e5fd2dd9760bc888291573f562ad0f5ea223`, length `9227603`. Its no-padding preimage has the identical V1 layout and little-endian axis order, except the NUL-terminated identifier is V2 and the 33 Chebyshev covered-mass nodes span `[1,4]`. Its full-spectrum thermal source is `thermal-low-v2.npz` SHA-256 `80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb`; V1's solar property/weight tail is copied byte-for-byte as material primitive data, never as a low-mass response table.

[INFERENCE][Static] V2 is an engine-authenticated companion only: no caller may name, replace, hash-select, or supply it. Header, exact length, digest, finite layout, node support, and V1 immutability fail closed before preparation. Prepare V1 and V2 responses from the same actual forcing. At each ordinary RK stage use V2 only for `1<m<4`, V1 for `4<=m<=11`, and V1 exactly at 4. This is a continuous constitutive partition within one existing solver, not a clock/event boundary, fallback, restart, interpolation across supports, or a new input version.

V2 retains all 33 mass by 17 temperature thermal coefficients after qualified projection: it omits no low-support mass or temperature series coefficient. It retains the existing angular/face, spectral order, coarse/fine interpolation, reciprocal/passivity, and actual-four-group shortwave checks. Actual-May direct cosine and covered-fraction captures are evidence for their bound forcing only; broader direct-cosine support requires a separately qualified numerical bound. Any exterior support, nonfinite primitive, authentication mismatch, or unsupported phase remains typed failure. This prospective authority does not promote numerical qualification, trajectory, full B, release, or default activation.

`INV-NATIVEPARAM-020`: V1 digest/evaluation is frozen; V2 authentication and its complete low-series representation are mandatory; both are prepared before ordinary integration; current-stage selection is exact at the node-four join; two-sided within-clock crossing is continuous and no basis is extrapolated.

### Revision 22: bounded ordinary cover numerical support (prospective authority)

`SC-SNOWCOVER-001` retains its physical `0<=f<=1` cover domain. This revision
admits optical-response preparation only at finite `0<f<=0.1`; it is a
numerical-support bound, not a physical cover clamp, input adjustment, date
selector, alternate cover law, or solver fallback. At fixed `m=S/f`, snow,
floor and reflected/top terms retain exact affine tile mixing
`f*covered+(1-f)*bare`. Nonfinite, zero or `f>0.1` response preparation fails
typed and atomically before integration.

V2 is an atomic engine asset at
`crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v2.bin`, with
the Revision-21 length/digest. The existing caller/publication
`raw_basis_sha256` remains V1-only identity and must carry the frozen V1
digest; V2's digest/version is the separate internal engine binding. No
caller V2 selector or output grammar change is authorized. Qualification must
retain all existing absolute angular, face, spectral, interpolation,
omitted-series, reciprocal, passivity and closure limits at f=.1 and actual
May forcing/cover. V2 also requires dense prepared-thermal receiver and
reciprocal-posting reconstruction; V1 former-support outputs remain frozen.

`INV-NATIVEPARAM-021`: both authenticated bases are required for bounded
ordinary cover response; tests reject V2 length/header/digest/layout damage
and exterior f atomically, prove affine solar/reflection closure and dense V2
thermal reciprocity, and retain existing V1 output bytes for former support.

### Revision 23: supplied-V2 restart input binding (prospective authority)

The complete V2 document is immutable restart authority: a restart record must
bind its independently retained SHA-256 expectation to the exact runfile bytes
and entire V2 JSON bytes, including all future days, all 48-clock cold records,
caloric receipts, V1/V2 optical identities and plant-free declarations.  The
embedded digest is informational only and cannot qualify a record.  A resumed
process reparses and revalidates the whole document before it restores any
state; it does not select a day by date, hash, fixture or cursor, derive a
replacement forcing/receipt, or admit a partial document.  This is custody
authority only: the second-day continuation remains `ASSUMED_FOR_EXECUTION`,
not observed forcing, calibration, or general climate support.

`INV-NATIVEPARAM-022`: tests must reject a changed runfile, prior or future
day, cold clock, receipt, raw asset identity, binding, area, schema/version,
or expected digest before restore mutation, while accepting only an exact
complete-document requalification.

## Revision 24: bounded supplied-V3 vegetated annual demonstration (adopted static authority)

`supplied_native_ground_v3` is a new, closed wire alternative; V1 and V2
documents, qualification, bytes, plant-free declaration, sinks and restart
records remain unchanged.  It admits exactly one parsed management source,
its SHA-256 over complete bytes, one selected OFE index, and externally
supplied atmospheric/subcanopy/hydraulic operands under an explicit
`ASSUMED_FOR_EXECUTION` provenance.  The parser selects the source crop,
initial biological receipt, schedule and residue state; a caller cannot
supply a root depth, LAI, plant state, stress, biological action, potential
demand, actual uptake, decomposition result, or a replacement management
projection.

The V3 JSON root is closed (`additionalProperties:false`) and has exactly
`{schema,version,run_binding,lane,initial,hydraulics,vegetated,days}` where
`schema="openwepp.supplied-native-ground"` and `version=3`. `run_binding`,
`lane`, `initial` and `hydraulics` retain their V1 meanings, units and closed
subobjects. `vegetated` is exactly
`{management_utf8,management_sha256,management_ofe_index,provenance}`:
management is complete UTF-8 source bytes; its lower-case hexadecimal SHA-256
is recomputed before parse; `management_ofe_index` is one-based and exactly
one; provenance carries `ASSUMED_FOR_EXECUTION` where external model forcing
is used. It has no plant-state, stress, demand, residue-result or crop override
field. Each `days[i]` is closed and retains V1 `identity`, `requests`,
`rain_receipts` and `wb14`; it replaces V1 `plant_free_day` and `root_demand`
with exactly `{growth_weather,canopy_boundary,pmet_atmosphere}`. `growth_weather`
is `{temperature_max_c,temperature_min_c,radiation_mj_m2,monthly_temperature_max_c,
monthly_temperature_min_c}` (degC, degC, MJ m^-2 day^-1, twelve degC values,
twelve degC values); `canopy_boundary` is the externally sourced subcanopy
boundary only, with its units/support/provenance; `pmet_atmosphere` is the
existing typed PMET operand family but contains no root depth, LAI, potential
or actual plant amount. Day identity/support equals its 24 hourly requests.
All arrays have V1 cardinality and all finite/domain guards apply before any
parse-derived biology or native mutation. Unknown, null, missing, repeated or
foreign fields fail closed. V3 source provenance is the complete management
bytes/digest, selected OFE, parsed crop/schedule/initial biological receipt,
date/calendar and source binding; a parsed result is sealed to those identities
before growth and cannot be paired with another V3 input.

V3 is an explicitly modeled cold-start receipt at its selected date: `initial`
binds the dated parsed receipt and its units/identity, but asserts no evolved
January--May history. The same cold-start qualifier is mandatory in V5 and
restart; it is not a missing-history default. `growth_weather.radiation_mj_m2`
is truthful MJ m^-2 d^-1 and maps only in V3 through the named `/0.04184`
adapter to the shared historical raw-Ly field. The unchanged legacy raw-Ly operator multiplies by `.02092`
and all existing callers are unchanged. Thus `raw402Ly=16.81968 MJ` and the
source unit vector has `PAR≈2.419637614`; conversion mismatch fails before
biology.

Before every V3 native day, the selected shared annual biological calculation
receives only the sealed prior biological state and `Ws`, plus
the parser-derived management/weather operands.  Its immutable post-growth
root depth and LAI are the sole source of the native PMET witness.  A
disagreement with a supplied root-demand surface, a perennial or ambiguous
context, stale state, duplicate execution, or any legacy ET attachment fails
before hourly mutation.  The final native PMET/SWU result is the only
next-day stress source.  V3 records publish dated post-growth state, potential
demand, actual layer withdrawals, transpiration and sealed stress with units
and source/provenance identifiers; they are model results, not observations.

### Closed V3 source operands

The V3 root and common V1 fields above remain unchanged. This section replaces
the abbreviated V3 PMET/canopy definitions and the entire earlier V5/checkpoint
grammar in this revision. Every new object denies unknown and duplicate keys.
Fields are required, not nullable, unless an explicit union says otherwise.
`number` means finite binary64 round-trip JSON number, `nn` is nonnegative,
`positive` is strictly positive, `fraction` is in [0,1], `id` is a nonempty
printable ASCII string, `sha256` is 64 lower-case hexadecimal characters, and
`date` is a valid proleptic-Gregorian YYYY-MM-DD. Unit suffixes are normative.
Unqualified factors are dimensionless; source decay rates are d^-1.

`Binding`, `DayIdentity`, `Provenance`, `NativeParameters`, and `Hydraulics`
mean exactly the existing closed V1 objects in this contract's Revision15:
respectively `run_binding`, `Day.identity`, `provenance`,
`initial.native_parameters`, and `hydraulics`, with every field/domain/unit
unchanged. `N` is the cardinality of the requalified `Hydraulics.layers`, equal
to every `NativeParameters.soil_depth_m` length. All ordered N-vectors use that
same layer order, with zero-based indices 0 through N-1.

`CanopyBoundaryV3={canopy_provider_id:id,pai_1:positive,provenance:Provenance}`.
All 24 request boundaries have the same PAI and canopy-provider identity,
and their source/run/area/support match their own enclosing day. Positive
external PAI is prescribed boundary evidence, never an override of plant LAI.
`BoundaryV3` is exactly V1 Boundary except `pai_1:positive` and
`canopy_provider_id:id`. `RequestV3` is exactly V1 Request except
`boundary:BoundaryV3`. Both V3 input and V5 output use `[RequestV3;24]`;
all other fields, domains, units and identity joins are unchanged.

`PmetSourceV3={sidecar_utf8:string,sidecar_sha256:sha256,
management_crop_name:id,sidecar_crop_key:id,latitude_degrees:number,
elevation_m:number,dew_point_c:number,wind10m_m_s:nn,provenance:Provenance}`.
Require latitude in [-90,90] and existing pure-PMET finite/domain guards.
The management name equals the selected parsed crop name. The explicitly
associated sidecar key matches exactly one parsed record; reject absent or
duplicate matches and invalid source coefficients. This explicit association
is input provenance, not a filename/hash/fixture selector. Preserve the parsed
informational line index and label; sidecar presence selects the source PMET
mode, not the line-index column. Recompute SHA over complete sidecar UTF-8
bytes. All days bind the same management/OFE/crop and sidecar association.
Atmospheric operands belong to the enclosing DayIdentity; no separately dated
row is accepted. Its growth weather supplies Tmax/Tmin and true MJ m^-2 d^-1
solar radiation. Derive day-of-year from that identity/date and radpot from
source horizontal sunmap. Convert MJ to raw Ly once using `/0.04184`; the
unchanged shared growth equation multiplies raw Ly by `.02092`. Derive PMET
pressure, vapor pressures, RH, reference wind, ETo and adjusted Kcb using the
existing pure equations at `evapotranspiration.rs:707-740,996-1011` and actual
post-growth canopy height. No caller ETo, adjusted Kcb, demand, state, stress
or post-growth height is admitted. Qualify every source day before mutation.

The parsed management/OFE receipt supplies all residue genesis fields below.
For selected continuous `imodel=1`, preserve pinned
`infile.for:1381-1424,1442-1444` order: nonpositive rspace becomes1 m;
only nonpositive width receives the temporary-ridge (`rtyp=1`) .15 m default
or permanent-ridge (`rtyp=2`) rspace default; positive width is preserved;
then cap width at rspace. Covers at/above .999 become .999. Unsupported ridge
types fail. Retain raw and normalized operands. No arbitrary public seed or
replacement source rate may enter this producer.

### V5 daily record

`NativeDailySinkV5` has exactly the fields of adopted
`SC-NATIVEGROUND-001` `NativeDailySinkV1` section / INV-NATIVEGROUND-037, except version is5 and
plant_free is removed. Schema remains `openwepp.native-daily-sink`. Add exactly
`parameters_before:NativeParameters`, `parameters_after:NativeParameters`,
`vegetation:VegetationV5`, `material:MaterialHistoryV5`, and
`next_day_seed:BiologicalSeedV5`. This is a closed field-set extension, not a
fabricated plant-free record. The inherited Binding, DayIdentity, 24 requests
and rain receipts (requests use RequestV3 above), ColumnState, Authoritative, Diagnostics, HourlyDiagnostic,
HourlyLedger, Edge, Wb14Partition and Residuals are the exact exhaustive
NativeDailySinkV1 grammars. True initial/final native W/I/H/T, every hourly pre/post
state, gross edge/receiver, radiation/sensible energy and runoff remain visible.
V5 also replaces Authoritative with `AuthoritativeV5`, exactly the inherited
closed Authoritative object plus required
`material_product_enthalpy_out_j_m2:number`. This signed operand is Q_flat
from the current MaterialDayV5 flat receiver; both views must agree bitwise.
Only V5 replaces the no-crop/no-plant-export predicate with these sealed
vegetation/material obligations; V1 predicates and bytes are unchanged.

| New closed type | Exact required fields |
|---|---|
| `Bio9` | `{sumgdd:number,live_biomass_kg_m2:nn,interception_live_biomass_kg_m2:nn,canopy_height_m:nn,canopy_cover_fraction:fraction,leaf_area_index:nn,root_mass_kg_m2:nn,root_depth_m:nn,harvest_index:fraction}`; sumgdd is degC-d, LAI is m²/m². |
| `BiologicalSeedV5` | `{state:Bio9,water_stress:fraction,next_date:date}` |
| `InitialBiologyV5` | `{mode:"MODELED_COLD_START",binding:Binding,date:date,management_sha256:sha256,management_ofe_index:1,management_crop_name:id,state:Bio9,water_stress:1}` |
| `PmetEvidenceV5` | `{source:PmetSourceV3,line_index:u32,source_kcb:nn,source_rawp:fraction,source_label:string,radiation_ly:nn,radpot_ly:positive,pressure_kpa:positive,vapor_pressure_kpa:nn,relative_humidity_pct:number,reference_wind_m_s:nn,eto_mm_day:nn,kcb_adjusted:nn,potential_demand_m:nn,actual_transpiration_m:nn,management_pltol:number,witness_id:id}` |
| `LayerUptakeV5` | `{layer_index:u32,root_overlap_m:nn,pre_liquid_kg_m2:nn,pre_ice_kg_m2:nn,residual_water_m:nn,field_capacity_m:nn,upper_limit_m:nn,potential_uptake_m:nn,actual_uptake_m:nn,plant_enthalpy_j_m2:number,donor_id:id,receiver_id:id}` |
| `VegetationV5` | `{initial_source:InitialBiologyV5,prior:Bio9,post:Bio9,weather:GrowthWeatherV3,par_mj_m2:nn,potential_biomass_increment_kg_m2:nn,actual_biomass_delta_kg_m2:number,senescence_kg_m2:0,prior_water_stress:fraction,temperature_stress:fraction,growth_regulator:fraction,pmet:PmetEvidenceV5,uptake:[LayerUptakeV5;N],final_water_stress:fraction}` |
| `SplitMassV5` | `{total_kg_m2:nn,physical_kg_m2:nn,numerical_kg_m2:nn}` |
| `PoolOperationV5` | `{pool:"standing"|"rill"|"ridge"|"buried"|"root",cohort:1,source_residue_index:u32,before:SplitMassV5,decayed:SplitMassV5,floored:SplitMassV5,after:SplitMassV5,environment:fraction,rate_per_day:nn,fi:1,ps:1,x:nn,exp_factor:fraction,loss_factor:fraction,total_floor_addition_kg_m2:nn,fact:fraction,fact_debit:SplitMassV5,fact_credit:SplitMassV5,physical_loss_kg_m2:nn,split_residual_kg_m2:number,decay_residual_kg_m2:number}` |
| `MaterialGenesisV5` | `{management_sha256:sha256,management_ofe_index:1,initial_source_index:u32,source_residue_index:u32,imodel:1,rtyp:1|2,raw_rspace_m:number,raw_width_m:number,raw_ridge_cover:number,raw_rill_cover:number,cover_coefficient:positive,oratea_per_day:nn,orater_per_day:nn,fact:fraction,raw_dead_root_kg_m2:nn,raw_buried_kg_m2:nn,rspace_m:positive,width_m:nn,ridge_cover:fraction,rill_cover:fraction,interrill_weight:fraction,dry_density_kg_m3:positive,initial_pools:[SplitMassV5;5]}` |
| `DryProjectionV5` | `{physical_flat_mass_kg_m2:nn,depth_m:positive,dry_mass_kg_m2:positive,dry_capacity_j_m2_k:positive,density_kg_m3:positive,specific_heat_j_kg_k:positive,projection_residual_kg_m2:number}` |
| `FlatReceiverV5` | `{kind:"flat_mass_and_sensible_heat",receiver_id:id,source_pool_ids:[id;2],date:date,area_id:id,support_id:id,mass_kg_m2:nn,enthalpy_j_m2:number,consumed:true}` |
| `MassReceiverV5` | `{kind:"root_mass_only"|"buried_mass_only",receiver_id:id,source_pool_id:id,date:date,area_id:id,support_id:id,mass_kg_m2:nn,consumed:true}` |
| `WcfCellV5` | `{layer_index:u32,above_residual_liquid_m:nn,residual_reference_m:nn,residual_theta:fraction,depth_m:positive,frozen_depth_m:nn,porosity:fraction,total_liquid_contribution_m:nn,liquid_projection_residual_m:number}` |
| `MaterialDayV5` | `{identity:DayIdentity,math_implementation_id:id,tave_c:number,precipitation_m:nn,temperature_factor:fraction,standing_water_factor:fraction,wcf_cells:[WcfCellV5;4],wcf_support_m:0.20,flat_water_factor:fraction,operations:[PoolOperationV5;5],before:DryProjectionV5,after:DryProjectionV5,pre_native:ColumnState,post_native:ColumnState,donor_temperature_k:positive,reference_temperature_k:273.15,flat_receiver:FlatReceiverV5,buried_receiver:MassReceiverV5,root_receiver:MassReceiverV5,mass_residual_kg_m2:number,energy_residual_j_m2:number}` |
| `MaterialHistoryV5` | `{genesis:MaterialGenesisV5,days:[MaterialDayV5;D+1]}` where D is the enclosing sink's zero-based day ordinal. |

`GrowthWeatherV3` is exactly the five-field growth_weather object already
defined above, including twelve-entry monthly vectors. The five-pool order is
standing,rill,ridge,buried,root. Pool identities, cohort and source index agree
with reparsed management genesis. Only standing has a nonunit applied FACT;
flat/root/buried carry fact1 and zero FACT debit. Only flat recipients have FACT
credits. Intermediates are exactly NG50 operations; no posthoc N=T-P is allowed.
The flat receiver source IDs use rill/ridge local bases with retained weight.
Root/buried receiver kinds match their named fields. All three receiver IDs
are distinct and consumed exactly once, including zero-mass events; missing
entries are not zero events.

Material history is ordered, contiguous and complete from cold start throughD.
Each day's before pools equal predecessor after pools bitwise. True pre-native
equals the previous native final state (source initial state for day0); do not
use material poststate as daily initial state. Current material poststate equals
the first hourly prestate. Earlier history entries match immutable prior daily
records. Define `R_H_V1` by the inherited energy-balance equation evaluated using the
true pre-material daily initial state and actual final state/parameters. The V5
energy residual is exactly `R_H_V5=R_H_V1+Q_flat`, where positive Q_flat is
outward sensible energy. Its scale is `scale_H_V1+abs(Q_flat)`. Count Q_flat
once: the material receiver and AuthoritativeV5 are two custody views of the
same operand, not two exports.
Dry mass is a separate balance, never water mass. Root/buried exports do not
enter native mineral/litter heat closure. Parameters-before/after bind actual
geometry; optical boundary values remain in accepted inherited requests.

Revision 25 clarifies the native phase-based WCF projection in
SC-NATIVEGROUND-001 revision51. Retain exactly four aligned pre-material .05m
cells spanning upper .20m. Derive `L0=W_native/1000`, `Ra=min(L0,R0)`,
`above_residual_liquid_m=L0-Ra`, `residual_theta=Ra/depth_m`, and
`frozen_depth_m=0` from actual pre-material phases and immutable qualified
source geometry. This zero is the native hydraulic representation, not absence
of ice or a copied initial condition. Actual ice remains in `pre_native` and its
separate empirical/pore-volume projections; neither is a frost-front depth.
Retain source `R0` as `residual_reference_m`, independently of Ra. Source
porosity/depth/R0/FC0/UL0 and indices equal requalified references before initial
mutation and remain immutable across days/restart.

Evaluate `total_liquid_contribution_m=st+residual_theta*(depth_m-frozen_depth_m)`
in the displayed source order, then retain
`liquid_projection_residual_m=total_liquid_contribution_m-L0`.
Require exact primitive replay, finite results and unchanged physical mass bound
`abs(1000*residual)<=1e-9+1e-8*(abs(1000*contribution)+abs(W_native))`.
The residual is diagnostic, not a water flux or correction. Do not demand a
bitwise division/multiplication round-trip or modify water to force agreement.
Reject diagnostic bit substitutions, including signed zero; legitimately
recomputed signed zero remains valid. The four contributions and porosity-depth
terms reconstruct WCF without an available-water alias or stale packet water.

PmetEvidenceV5.management_pltol is the operative parsed plant tolerance,
exactly equal to the same retained management receipt; the caller cannot set
or replace it. Its existing canonical domain/normalization rules remain.
Layer uptake prestate is the actual hour24 uptake stage after the canonical
hydraulic prefix, not the initial-day column. Each actual debit/enthalpy matches
one inherited Plant edge and matched receiver. Source SWU uses prior actual
withdrawals. Final stress is the sealed canonical result. Day-one prior stress
comes from InitialBiologyV5; later prior stress and all nine prior biological
fields equal the preceding seed bitwise. The next seed copies actual post
state/final Ws and next calendar date, without another growth execution.

### V3 trusted checkpoint

`CheckpointV3={schema:"openwepp.supplied-native-ground.checkpoint",version:3,
binding:Binding,runfile_sha256:sha256,supplied_json_sha256:sha256,
management_sha256:sha256,sidecar_sha256:sha256,hydraulics:Hydraulics,
committed_day:DayIdentity,native_midnight_bytes:[u8;1..],
committed_daily:NativeDailySinkV5,published:[PublishedDayV3;D+1],
next_day_seed:BiologicalSeedV5,committed:true}`.
`PublishedDayV3={identity:DayIdentity,sink_sha256:sha256,
manifest_sha256:sha256}`. D is committed_day.day_ordinal; prefix entries are
consecutive from0. This bounded V3 restart retains the first-midnight limit:
D must equal0, with hourly IDs1 through24 and end time86400s; at least one
unconsumed day remains. `native_midnight_bytes` uses the named `NativeVegetatedMidnightV3` codec
(version3), a bounded extension under NG50 of the opaque Direct midnight
custody in NG Revision27/INV-NATIVEGROUND-028, including validated
native consumer, binding, sealed stress, cursor and exact static hydraulic
references. V3 additionally requires versioned consumer material-event IDs; a
legacy codec omitting these cannot be substituted. The byte field receives all
codec field/domain/cursor/consumed-ID checks, then comparison against requalified
external input and committed_daily terminal native parameters/state/stress and
material identities. For V3 only, sealed actual vegetation Ws replaces the
plant-free unit-stress condition and authenticated post-material parameters
replace the original initial dry geometry in the owner comparison. Neither
allows arbitrary stress/parameter override: compare against full V5 source and
material reconstruction before installation. Existing V1/V2 layouts and
plant-free restrictions stay exact.

The wrapper is closed; committed_daily uses full V5, including parsed biological
source and complete material history. The native codec is a validated typed byte
field, not an untyped JSON object or digest-only state. Its material-ID set
equals history's consumed flat receiver IDs; native hourly IDs/cursor equal the
published prefix. Requalify the entire supplied input and all source days before
restoring any owner. Verify immutable prefix sinks/manifests against retained
external bytes; identities, material history and biological seeds agree.
An independently supplied trusted checkpoint digest authenticates the wrapper;
embedded digests cannot authenticate themselves. Changed source, substituted
biology, omitted/duplicate receiver, inconsistent history/cursor/sink/parameters
or next seed fails atomically. Resume starts at the next unconsumed day and
never republishes or reexecutes a prefix. Existing final-day/checkpoint/replay
and late-failure restrictions remain binding.

`INV-NATIVEPARAM-023`: V3 tests must reject caller-selected biology/demand,
source or OFE substitution, stale/ambiguous state, root/LAI mismatch, legacy
ET attachment, gross-transfer omission, rounded net-zero aliases, duplicate
ridge/rill receiver credit, all unsupported operations, and changed restart
custody before mutation. They must independently reconstruct the selected
growth state, PMET witness and each material receiver from retained operands,
including positive-gross rounded-one decay accepted only via NG50.

## Revision 26: bounded V6 hydraulic witness and checkpoint custody

`NativeDailySinkV6` has exactly the V5 root keys and values, with schema
`"openwepp.native-daily-sink"`, `version:6`, and one additional root key
`hydraulic_witness`.  V5 remains closed: a V5 document is never decoded as V6,
and V6 is not a V5 compatibility projection. New V6 objects reject unknown,
duplicate, missing and null fields; arrays are dense and ordered. Binary64
floating values roundtrip bits, including signed zero; integer IDs use their
declared exact typed ranges and reject fractional or alias encodings.

`HydraulicWitnessV6={hours:[HydraulicHourV6;24],uptake:UptakeStagesV6}`.
`HydraulicHourV6={hour_ordinal:u8,interval_id:u64,thermal_post_state:ColumnState,
receipt_extra:ThermalReceiptExtraV6,tile_drainage_after_m:nn}`. Hour ordinals
are exactly 0 through 23 in order; interval_id equals the same-index inherited
request/rain/hourly diagnostic identity. `ColumnState` is the existing closed
state grammar: litter `{total_water_kg_m2:nn,capacity_state:"Free"|"CapacityActive",
liquid_kg_m2:nn,ice_kg_m2:nn,enthalpy_j_m2:number,temperature_k:positive}` and
source-ordered soil `[ {total_water_kg_m2:nn,liquid_kg_m2:nn,ice_kg_m2:nn,
enthalpy_j_m2:number,temperature_k:positive};N ]`. N equals the fresh source
parameter/layer count. Its domains are exactly the existing canonical native
state domains; no new temperature/contact tolerance is introduced.

`ThermalReceiptExtraV6={energy_ownership:"SeparateLitter",
inward_snow_drain_mass_kg_m2:0,inward_snow_drain_energy_j_m2:0}` is the fixed
admitted bare-regime physical operand view from the same accepted completed
thermal receipt. Both fixed zeros require positive-zero binary64 bits; a
negative-zero substitution rejects. `accepted_steps`, `capacity_contacts`, `top_conduction`, and
`internal_conduction` are private in every version and are rejected as unknown
V6 diagnostic fields. The supplement preserves existing closure arithmetic and
typed errors; it never fabricates or serializes a full receipt wrapper.

`UptakeStagesV6={hour_ordinal:23,interval_id:u64,demand_scratch_m:[nn;N],
pre_swu_scratch_m:[nn;N]}`. Demand scratch is captured after canonical
ingress/percolation and before demand/pore-cap. Pre-SWU scratch is captured
after pore-cap, drainage, lateral and top saturation, immediately before SWU.
They are original native-depth metre arrays, never mass/1000 inversions.
Its interval_id equals `hours[23].interval_id` and the same inherited hour-24
request, rain receipt, and hourly diagnostic identity.

The producer captures thermal poststate and supplement from the same accepted
`DirectNativeHourlyReceipt.completed.thermal` receipt that supplies the
inherited hourly prestate/request/rain/source/identity, and captures
the two hour-24 arrays at the named executor seams; failed candidates publish
no witness. The reader uses no thermal/caloric solver: it validates endpoint
state/phases and separate thermal/transport physical closures under NG52's
field-level exact-versus-bounded predicates, then uses fresh source/WB14 operands and one
zero-initialized `NativeDrainageLateralRun` through all 24 canonical hydraulic
calls. Its complete carried fields are tile drainage/target, lateral
flow/potential/target/capacity/water-yield/saturated-depth/unsaturated-depth,
`hourly_lateral_carry:[m;24]`, `hourly_saturation_carry:[m;24]`, and
`layer_withdrawal_m:[m;N]`; all start zero and are reconstructed/validated.
Only `tile_drainage_after_m` is captured and bit-compared as the original
carried scalar; other carried fields have no unavailable wire assertion.
No scratch/carry field enters the persistent frame.

`CheckpointV4` is a distinct closed wrapper with all `CheckpointV3` keys and
domains, `version:4`, and `committed_daily:NativeDailySinkV6`; its underlying
`NativeVegetatedMidnightV3` codec remains version 3 when its byte layout is
unchanged. V3 and V4 decoding/error mapping remain explicit. Ordinary
final-only recovery validates public V6 history and never decodes or installs
`native_midnight_bytes`; checkpoint resume retains its existing external trust
receipt. This revision creates no new cryptographic or historical-authenticity
claim for ordinary retry. V6 parsing reports typed errors in this global precedence:
root/version, closed new witness object, hour identity/order, physical operand
supplement, stage arrays, then source/edge/poststate joins. Complete each category
across all hours before entering the next; an earlier-hour supplement fault
cannot mask a later-hour identity fault. Inherited nullable
Edge fields retain their exact V5 grammar; null rejection applies only to new
V6 objects.

`INV-NATIVEPARAM-024`: capture must bit-join all 24 accepted thermal endpoints,
fixed physical supplements, IDs and carried drainage values; reject swapped/
missing/duplicate/nonfinite physical fields, forbidden diagnostic fields,
changed stage arrays, reset/compensated capacity, and failed-candidate witness
publication. A fixed V5 insufficiency control must
compare captured original demand/pre-SWU bits to V5's late uptake values and
report absence if originals are not yet captured; it must not fabricate a
measured bit loss. V6 implementation acceptance additionally requires the
existing material/source history checks, independent arithmetic, protected
V1/V2/snow bytes, frame bound, and separate independent review.

## Revision 27: two-OFE supplied-V4 connected-liquid authority

`supplied_native_ground_v4` is a distinct recursively closed ordinary input
alternative. V1--V3 and their output/checkpoint bytes stay exact. Its root is
exactly `{schema,version,topology,lanes}`, where
`schema="openwepp.supplied-native-ground"`, `version=4`, and `lanes` has exactly
two entries in upstream-to-downstream order. Each `LaneV4` is the V3 payload
with the V3 root wrapper `schema`/`version` omitted and `run_binding` renamed
`binding`; its parsed management, initial
column, hydraulics and complete day packets remain distinct. Both bindings have
the same `run_id`, unique `area_id`, `tile_id`, and `provider_id`, and finite
positive `area_m2`; all existing V3 native, hydraulic, biology, calendar,
request and caloric-rain rules apply per lane. No state, management result,
soil profile, rain receipt, or biology result is shared merely because OFEs
are connected.

`topology` is exactly `{edges:[{from_lane:0,to_lane:1}]}`. No other edge,
self-edge, duplicate edge, reversal, cycle, disconnected lane, foreign lane
ID, or caller-selected routing mode is admitted. Same-index lane days have
bit-identical UTC support. Before any frame exists, their complete
`growth_weather` and `pmet_atmosphere` objects must compare bit-identically on
every day; unequal biological-weather/PMET inputs are unsupported and reject,
never silently shared. Lane-specific caloric rain receipts remain distinct, so
the declared lower rain exclusion is not silently replaced by shared
precipitation. Every lane retains 24 contiguous ordered hourly requests. This
is the ordinary hourly-carry/WB14 route with active surface
routing off; a routed-surface source combined with daily-WB14 runon rejects
before any candidate frame exists.

For each accepted upstream day the engine creates exactly one private
`NativeInterOfeLiquidTransferV1`:
`{schema:"openwepp.native-inter-ofe-liquid-transfer",version:1,run_id,
from_binding,to_binding,day_identity,hours:[TransferHour;24]}`. Each
`TransferHour={hour_ordinal:u8,interval_id:u64,wb14_runoff_depth_m:nn,
top_saturation_depth_m:nn,lateral_depth_m:nn,wb14_runoff_mass_kg_m2:nn,
top_saturation_mass_kg_m2:nn,lateral_mass_kg_m2:nn,
wb14_runoff_enthalpy_j_m2:number,top_saturation_enthalpy_j_m2:number,
lateral_enthalpy_j_m2:number}` is on the donor horizontal-area basis. The
surface components are separately the actual WB14 `Q_partition` runoff and
the hourly top-saturation external-egress (`ui_SCrunf` lineage); lateral is
the hourly Lateral external-egress (`ui_LfCrf` lineage). Each mass is its
component depth times 1000 exactly once; the total transfer is their sum.
Each component enthalpy is its matched actual donor liquid-receipt energy,
never a temperature inferred from aggregate `Q`, precipitation, or a synthetic
heat proxy. Component-specific mass and enthalpy remain public so swapping or
compensating sources cannot pass a combined-total check. All components/sums
are finite and nonnegative except signed enthalpies, which are retained. This
transfer is not caller JSON and is not public rainfall.

The receiver consumes the matching transfer once before same-index WB14
partition. It converts every donor-area depth/mass/enthalpy to receiver-area
basis once by `A_from/A_to`, preserving all three source components and 24-slot
identity. A no-local-rain recipient with material transfer still obtains the
canonical 24-hour WB14 time base. Transfer is neither local precipitation nor
donor outlet flux. The V4 daily records publish donor/receiver-basis values,
identities and a non-additive transfer receipt; hillslope balance cancels only
matched donor debit and recipient credit in kg and J. Only outlet-lane export
is an external outlet term.

The public `openwepp-native-connected-day-pair-v1` record is closed as
`{schema,version,run_id,identity,lanes,lane_bodies,receiver_area_ratio,transfers,
hydraulic_outlet,whole_hillslope_budget}`.  `transfers` retains all 24 ordered
hour/interval identities and, for each of the three named components, donor and
receiver depth, mass and enthalpy values.  The pair reader admits bytes only:
it validates both closed lane bodies against the qualified V4 source and public
prefix, reconstructs donor WB14 runoff and TopSaturation/Lateral external
egresses from the upper public operands, then joins their area-scaled values to
the lower public component receipts.  It neither renders a result nor executes
a day solver.  `hydraulic_outlet` is the outlet lane's WB14 runoff plus terminal
TopSaturation and Lateral, reported separately and in kg/J totals.  The
`whole_hillslope_budget` reports area-scaled initial/final storage, rain,
vapor, plant export, deep loss, terminal hydraulic outlet and mass/energy
closure residual. Plant, deep and vapor terms remain distinct from the terminal
hydraulic outlet; matched inter-OFE transfer is internal and never appears as
an outlet term.  Reader reconstruction bit-joins every reported operand and
total and rejects missing, duplicate, nonfinite, swapped or compensated fields.

`CheckpointV5={schema:"openwepp.supplied-native-ground.checkpoint",version:5,
runfile_sha256:sha256,supplied_json_sha256:sha256,topology:TopologyV4,
lanes:[{binding:Binding,hydraulics:Hydraulics,management_sha256:sha256,
sidecar_sha256:sha256,native_midnight_bytes:bytes};2],committed_pair:bytes,
committed_pair_sha256:sha256,committed_day:DayIdentity,pending_transfer:[],
committed:true}` is distinct and closed. The empty `pending_transfer` array
asserts that both lanes completed the committed midnight and all same-day
transfers were consumed; no outstanding transfer is admitted at this checkpoint.
A missing or nonempty array is a typed pre-mutation rejection.
It binds the complete V4 source digest,
both bindings/hydraulics, topology, both lane midnight owners/biology seeds,
complete committed public pair, and pending transfer. Restore requalifies all
of them before replacing any owner. Missing, stale, replayed, duplicate,
nonfinite, wrong-day, wrong-hour, cross-bound, topology-altered, or foreign
transfer is a typed pre-mutation failure. A downstream candidate or paired-day
publication fault commits neither lane day nor transfer. A final run-manifest
fault may retain only authenticated complete paired-day records (both lanes and
transfer custody), never a partial pair or orphan; retry requalifies all
retained complete pairs and
installs the missing manifest without solver replay.

`INV-NATIVEPARAM-025`: V4 tests prove ordered two-lane construction, all-day
topology validation before mutation, separated 24-slot carry, one area
conversion, actual liquid-enthalpy custody, zero-local-rain WB14 receipt,
recipient response, per-OFE/hillslope kg/J reconstruction, and fresh-process
restart. They reject each named topology/receipt-custody violation and unequal
V4 biological-weather/PMET custody, while retaining V1--V3 bytes and dry/snow
controls.
They also prove fresh-process restart, atomic downstream and paired-day fault
recovery (neither lane nor transfer commits), and final-manifest recovery from
only complete authenticated paired-day records. A manifest retry requalifies
all retained complete pairs and installs the manifest without solver replay; no
partial pair or orphan is
retained.  Every named topology/receipt-custody violation and unequal V4
biological-weather/PMET input rejects, while V1--V3 bytes and dry/snow controls
remain retained.

## Revision 28: opt-in native watershed erosion handoff

The supplied-native V4 document remains a closed hydraulic/biology input: its
root and all existing V1--V4 input, daily-output, and native-only checkpoint
bytes are unchanged. A V4 run requesting a watershed PASS instead names a separate,
versioned `native_watershed_erosion_handoff_v1` descriptor in its runfile.
Absence is an explicit no-PASS selection; requesting PASS without the descriptor
rejects before a native candidate is run. The descriptor binds the exact
supplied-V4 SHA-256, watershed hillslope ID, both V4 bindings, and per-lane
canonical source text plus SHA-256 for WEPP soil and slope profiles. Management
authority remains the bound V4 `management_utf8`/SHA and cannot be duplicated.

Admission is restricted to the fixed directed V4 pair, snow/ice-free days, no
active disturbance, and the equal-width identity `W=A_i/L_i` for each lane
with matching finite positive W. Parsed terminal slope length must equal native
`L_i` in m; parsed field width must equal `A_i/L_i` in m; their product must
equal `A_i` in m2, and both lanes must have the same width. Parsed soil supplies texture, rock/organic fractions, `Ki`, `Kr`,
and `tau_c`; its canonical source parameters are an explicit
ASSUMED_FOR_EXECUTION physical parameter provenance, not an observation claim
about the generic native soil. The actual native hydraulic surface-layer
`field_capacity_theta` supplies `thetfc` for consolidation/frost adjustments;
it must be finite and in-domain but need not equal the unrelated parsed-soil
theta. No alternative hydraulic evolution, tuning, or hydration model is
introduced. The descriptor cannot carry derived particle classes, adjusted
erodibility, cover, roots, roughness, or defaults.

After the V4 hydraulic candidate succeeds, before composite commit, retained
actual receipts and biology/material custody are the only daily erosion
operands. Per hour, local
surface volume is terminal `WB14+TopSaturation`, with `runoff_depth=V/A`,
`peakro=runoff_depth/3600 s`, `efflen=slplen=L`, and `effdrn=3600 s`. Solve
upper then lower. Only upper surface `qout=V/(W*3600 s)` and
`qsout=S/(W*3600 s)`, with same-hour class fractions/final coefficients, enter
lower sediment inflow. V4 Lateral has its own hydraulic receipt. It remains
separate from WB14 surface, sediment qin and rainfall/interrill input. Random roughness is the
daily `soil.for:513-541` `rrc`, computed before that day's later `rfcum`
accumulation from parsed surface clay/organic-matter `scon.for:565-585` `rre`,
the carried prior `rfcum`, and the actual committed TOTAL buried-residue mass;
static `rrinit` is only its initial condition. Consolidation, frost, and
rill-width carry persist per lane. Native-only V4 checkpoints remain byte-exact;
the opt-in route uses the closed `openwepp.supplied-native-wave1-composite` v1
composite: descriptor SHA-256; exact embedded `CheckpointV5` bytes and hash;
committed `DayIdentity`; both binding-keyed `{rfcum_m,daydis,ifrost,rill_width_m}`
carries; committed erosion-day bytes/hash; cumulative HBP-prefix bytes/hash;
and ordered `{DayIdentity,native_pair_sha256,erosion_day_sha256}` prefix entries.
The pending-transfer set is empty and `committed=true`. Candidate native frames,
erosion carries, pair, erosion day and HBP prefix are rendered and revalidated
before the marker is installed last; only then are both live owners replaced.
Recovery revalidates an already-marked generation without replaying physics.
No partial erosion carry, PASS, or V4 owner may become visible after a failure.
The terminal day uses a distinct private capsule rather than a fabricated V5
successor: it retains exact final pair, erosion-day, and complete HBP bytes and
their digests with the current source/context identity.  Before repair every
existing terminal target is preflighted; only missing exact targets may be
created, and the terminal marker is create-only and last.  Corrupt, foreign,
nonregular, or conflicting capsule/target material rejects without solver
replay.  This terminal-recovery extension remains pending dual review.

For this opt-in composite only, the two embedded vegetated midnight records
in CheckpointV5 represent the same committed prefix of K complete days,
1 ≤ K < the supplied day count. K is the count, so the last ordinal is K−1.
The embedded codec retains its field layout. Validate each lane against
its supplied prefix and the authenticated sequence of public pairs. Require
the exact committed day identity, material cursor and history of K days,
the 24 K ordered hourly identities per lane and final epoch boundary, all consumed
rain and material receipt identities, source genesis, per-day weather and
precipitation, and the committed terminal parameters, state, biological
seed and stress. The next date is the supplied successor. Use checked
cursor arithmetic. Requalify the ordered pair and erosion objects and the
HBP prefix through K under SC-INFILE-HBP-001 §11 before installing either
lane. Any mismatch gives a typed custody failure without solver replay.
An explicit resume with stop advances exactly one further nonfinal day
when K+1 is less than the supplied day count. If only the terminal day
remains, reject resume with stop before advancement. Resume without stop
uses the terminal capsule protocol for that final day.
The standalone V3 first-midnight restriction, plant-free RME limit and
ordinary V4 publication behavior remain in force. Require four-day tests
through the second and third midnights with unchanged prefix files and
bit-identical scientific continuation, plus rejection of earlier-day and
terminal custody mutations. This clarification awaits dual review.

For this bounded snow-free erosion admission, phase eligibility is not selected
from signed/gross transport `soil_melt`/`soil_freeze` diagnostic ledgers:
those ledgers remain exact closure operands and may contain floating arithmetic
associations despite zero physical ice. Each retained hour exposes an
accepted-fine-stage warm/zero-ice witness. The thermal witness covers litter
and every soil layer; the transport witness covers every soil layer. Every
accepted fine Euler piece has start/end phase inversions with exactly zero ice
and temperature at or above physical `Tf`; its affine `H-Lf*M` relation then
certifies no hidden intermediate ice. Coarse proposals, rejected fine trials,
and localization scratch do not contribute a witness; empty transport derives
its witness from retained prestate. Snow forcing, retained endpoint phase-ice,
and nonzero `ifrost` remain hard exclusions. A missing/false witness rejects;
diagnostic melt/freeze values remain unchanged.

`INV-NATIVEPARAM-026`: source digests/bindings, geometry, actual committed
operands, hour-ordered handoff, lateral separation, restart carry, and terminal
capsule recovery are one
fail-closed obligation. Missing/changed source, unsupported snow/ice or
disturbance, geometry mismatch, duplicated water routing, stale carry, or PASS
requested without descriptor rejects. This is static interface authority only;
it makes no calibration claim. `[DIRECT][Static] + [INFERENCE][Static]`

## Binding Exposure Index

| Entry | Source | Status | Classification | Canonical IDs | Gate | Notes |
|---|---|---|---|---|---|---|
| `native-parameter-producer-module` | `crates/openwepp-hillslope-orchestrator/src/native_parameters.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-001, INV-NATIVEPARAM-002, INV-NATIVEPARAM-003, INV-NATIVEPARAM-004, INV-NATIVEPARAM-005` | `hard-invariant-native-ground-runtime-v1` | Immutable singleton producer, typed declaration guards, and retained result provenance. |
| `native-parameter-producer-public-api` | `crates/openwepp-hillslope-orchestrator/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-002, INV-NATIVEPARAM-004, INV-NATIVEPARAM-006, INV-NATIVEPARAM-007, INV-NATIVEPARAM-008` | `hard-invariant-native-ground-runtime-v1` | Narrow immutable producer and Direct-column packet export; no default/runtime activation is exposed. |
| `native-parameter-producer-tests` | `crates/openwepp-hillslope-orchestrator/tests/native_parameter_provider.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-001, INV-NATIVEPARAM-002, INV-NATIVEPARAM-003, INV-NATIVEPARAM-004, INV-NATIVEPARAM-005, INV-NATIVEPARAM-006, INV-NATIVEPARAM-007, INV-NATIVEPARAM-008` | `hard-invariant-native-ground-runtime-v1` | Independent all-ten-layer frozen-vector reconstruction, guards, provenance, and actual Direct-column admission. |
| `native-parameter-modeled-column` | `crates/openwepp-hillslope-orchestrator/src/native_parameters.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-006, INV-NATIVEPARAM-007, INV-NATIVEPARAM-008` | `hard-invariant-native-ground-runtime-v1` | Immutable RME Saxton--Rawls hydraulic/initial `(M,H)` producer for Direct admission. |
| `native-parameter-runner-projection-test` | `crates/openwepp-runner/src/hillslope/tests03/rme.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-007, INV-NATIVEPARAM-008, INV-NATIVEPARAM-009` | `hard-invariant-native-ground-runtime-v1` | Diagnostic June runner authority and guarded Direct test of the exported warm hydraulic column. |
| `native-parameter-runner-projection-forcing` | `crates/openwepp-runner/src/hillslope/tests03/rme_june.txt` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-007, INV-NATIVEPARAM-008, INV-NATIVEPARAM-009` | `hard-invariant-native-ground-runtime-v1` | June diagnostic forcing fixture for the guarded warm column regression only. |
| `rme-runner-paired-input` | `crates/openwepp-runner/src/rme.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-007, INV-NATIVEPARAM-009` | `hard-invariant-native-ground-runtime-v1` | Paired diagnostic input, no managed or default activation. |
| `rme-runner-paired-api` | `crates/openwepp-runner/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-009` | `hard-invariant-native-ground-runtime-v1` | External paired intake API. |
| `rme-plant-free-0` | `crates/openwepp-runner/src/hillslope/rme_plant_free.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-010, INV-NATIVEGROUND-027` | `hard-invariant-native-ground-runtime-v1` | Closed June job mints the sealed receipt-derived native result only. |
| `rme-plant-free-1` | `crates/openwepp-runner/src/hillslope/mod.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-010` | `hard-invariant-native-ground-runtime-v1` | Guarded June plant-free job only. |
| `rme-plant-free-2` | `crates/openwepp-runner/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-010` | `hard-invariant-native-ground-runtime-v1` | Guarded June plant-free job only. |
| `rme-plant-free-3` | `crates/openwepp-runner/src/hillslope/05_runner_execution_and_outputs.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-010` | `hard-invariant-native-ground-runtime-v1` | Guarded June plant-free job only. |
| `rme-plant-free-4` | `crates/openwepp-runner/src/watershed_supervisor.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-010` | `hard-invariant-native-ground-runtime-v1` | Guarded June plant-free job only. |
| `rme-plant-free-5` | `crates/openwepp-runner/src/hillslope/rme_runfile.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-010` | `hard-invariant-native-ground-runtime-v1` | Guarded June plant-free job only. |
| `rme-pair` | `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-hillslope-orchestrator/src/native_parameters.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-011` | `hard-invariant-native-ground-runtime-v1` | Exact dry pair only. |
| `rme-may-prefix` | `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-runner/src/hillslope/mod.rs`; `crates/openwepp-runner/src/lib.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-012` | `hard-invariant-native-ground-runtime-v1` | May through 16 UTC. |
| `ordinary-supplied-native-v1` | Revision 15 supplied-model boundary | `active` | `maps-to-existing-INV` | `INV-NATIVEPARAM-013, INV-NATIVEPARAM-014` | `flagged-binding-addition` | Static authority adopted after dual independent review; runtime/default qualification remains open. RME remains unchanged. |
| `ordinary-cold-control-v1` | Revisions 16–19 prescribed cold-control input and custody | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-015, INV-NATIVEPARAM-016` | `dual-review-complete` | Engine-owned raw support and state-dependent projection only; revision 19 freezes a separate assumed daylight input and expected old-binary rejection, with no observation, numerical/implementation qualification, full B or default claim. |
| `ordinary-full-may-control-v1` | Revision 20 artifact-only full-May V2 preparation | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-019` | `dual-review-complete` | Adopted input prescription only; no adopter, runtime-domain, trajectory, physical qualification, default, or C3 expansion authority. |
| `ordinary-cold-low-response-v2` | Revision 21 engine-owned V2 raw companion | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-020` | `prospective-review-required` | V1 input grammar/digest unchanged; V2 authenticates internally and remains qualification/default HOLD. |
| `ordinary-cold-cover-numerical-v1` | Revision 22 bounded f response and engine V2 asset | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-020, INV-NATIVEPARAM-021` | `prospective-review-required` | V1 publication field is caller identity only; V2 is internally authenticated. |
| `ordinary-supplied-v2-restart` | Revision 23 complete-document restart binding | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-022` | `prospective-review-required` | Whole supplied document and external expectations are requalified before restore; no climate/default claim. |
| `ordinary-supplied-v3-vegetated` | Revision 24 parsed-management vegetated input | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-023` | `dual-independent-review-complete` | Bounded one-OFE annual modeled path; V1/V2 stay closed; static authority adopted, runtime qualification remains HOLD. |
| `ordinary-supplied-v6-hydraulic-witness` | Revision 26 capture/readback schema | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-024` | `dual-independent-review-complete` | Bounded V6 capture/emission/readback, CheckpointV4 and ordinary final-only authority adopted for the existing vegetated V3 route only; implementation/runtime qualification HOLD pending the delivery gate. |
| `ordinary-supplied-v4-connected-liquid` | Revision 27 two-OFE connected-liquid schema | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-025` | `dual-independent-review-required` | Default-off fixed two-OFE topology; separate component water/enthalpy custody, restart and public closure are required before implementation qualification. |
| `native-watershed-erosion-handoff-v1` | Revision 28 V4-to-Wave-1 descriptor | `active` | `unpromoted-binding` | `INV-NATIVEPARAM-026` | `dual-independent-review-required` | Separate descriptor preserves V4 bytes; canonical source and committed native custody are both required. |

## Change log

| Date | Version | Change |
|---|---:|---|
| 2026-12-12 | 1 | Admitted one external model-derived RME Douglas Fir NRP 1 parameter producer with explicit declared-hydraulic and non-calibration limits. |
| 2026-12-12 | 2 | Adopted the bounded Saxton--Rawls whole-layer hydraulic model and exact-overlap FC/GFS-temperature/dry-Napoly initial-column prescription for the RME singleton. |
| 2026-12-12 | 3 | Bound two dated analysis keys to the shared initial-column projection and Direct provenance. |
| 2026-12-12 | 4 | Adopted Direct hydraulic layer export with neutral air correction for the two modeled warm RME columns. |
| 2026-12-13 | 5 | Bound the June external point product to the matching analysis and prescribed liquid rain receipts. |
| 2026-12-13 | 6 | Authenticated June extrema and the explicit plant-free management record for guarded Direct execution. |
| 2026-12-14 | 7 | Admitted the sealed receipt-derived daily RME result under SC-NATIVEGROUND-001 revision 26. |
| 2026-12-14 | 8 | Bound the dry RME pair and component-wise site conservation. |
| 2026-12-15 | 9 | Bind the five-hour May first arrival. |
| 2026-12-15 | 10 | Bind the first half of hour six for cold snow. |
| 2026-12-15 | 11 | Bind the second dry point source and complete hour six. |
| 2026-12-15 | 12 | Bind the May dark hours through noon. |
| 2026-12-15 | 13 | Bind the May first daylight hour. |
| 2026-12-15 | 14 | Bind three daylight hours after sunrise. |
| 2026-12-16 | 15 | Adopted static authority for default-off ordinary single-lane supplied-model schema with no caller qualification, source inference, legacy publication, or activation. |
| 2026-12-16 | 16 | Adopted static authority after dual review for the bounded ordinary cold-snow DTO, raw support, V2 admission/output wire and prescribed control; numerical/implementation qualification, full B and default remain HOLD. |

| 2026-12-17 | 17 | Completed pre-qualification V2 cover parameter/provenance, run-local numeric slot binding, global clock ordinal and relative-time custody; no physics/default promotion. |

| 2026-12-17 | 18 | Complete the PC4-required sealed dry-receipt solver witness and zero-result grammar; no physical input, solver or default change. Static authority dual-reviewed; implementation remains HOLD. |
| 2026-12-17 | 19 | Froze the separate assumed ordinary-daylight GenericCold control and its fail-closed preimplementation expectation; no solver, source qualification, or default change. |
| 2026-12-17 | 20 | Adopted dual-reviewed full-24-row May supplied-V2 input prescription and canonical external dry-receipt custody; runtime physical/result/default qualification remains separate. |
| 2026-12-18 | 21 | Prospective V2 low-mass raw companion authority: immutable V1 retention, full low series, continuous current-stage partition, and required authentication/qualification; no promotion. |
| 2026-12-18 | 22 | Prospective bounded ordinary cover numerical support and V2 engine-asset lineage; no physical cover-law or default promotion. |
| 2026-12-18 | 23 | Prospective complete-document supplied-V2 restart binding and requalification; no forcing or default promotion. |
| 2026-12-19 | 24 | Adopted static supplied-V3 vegetated annual authority after dual independent review: parsed management/OFE custody, actual shared biology to native PMET, stable gross-transfer diagnostics and versioned restart; no empirical/default promotion. |
| 2026-12-19 | 25 | Clarified native phase-based four-cell WCF, separate immutable R0 and liquid-projection residual, exact replay without water normalization; runtime/source qualification remains HOLD. |
| 2026-12-20 | 26 | Closed V6 thermal/hydraulic witness and V4-wrapper grammar, initially prospective and then adopted after complementary independent authority review for the existing bounded vegetated V3 route; predicates and V1–V5 unchanged, implementation/runtime qualification HOLD pending the delivery gate. |
| 2026-12-21 | 27 | Added static, default-off two-OFE supplied-V4 authority: closed directed topology, separated 24-hour surface/lateral transfer with actual liquid enthalpy, exact single area conversion, per-OFE/hillslope closure, and atomic restart/publication custody. |
| 2026-12-21 | 28 | Added static opt-in V4 watershed-erosion authority: source soil/slope digest custody, native hydraulic `thetfc`, equal-width geometry, ordered Wave-1 chain, separate lateral treatment, and persistent restart carry. |
| 2026-12-22 | 28 (draft clarification) | Specify K-day vegetated clock, cumulative receipt and source joins inside the opt-in composite. Standalone V3 remains first-midnight only. |
