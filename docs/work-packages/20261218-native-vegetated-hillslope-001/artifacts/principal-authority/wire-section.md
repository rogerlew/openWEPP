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
| `WcfCellV5` | `{layer_index:u32,above_residual_liquid_m:nn,residual_theta:fraction,depth_m:positive,frozen_depth_m:nn,porosity:fraction,total_liquid_contribution_m:nn}` |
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

For WCF, retain exactly the four aligned pre-material .05m cells spanning
upper.20m, with their actual canonical hydraulic projection. Each cell's
`above_residual_liquid_m` is source st, not total liquid. Independently evaluate
`total_liquid_contribution_m = st + residual_theta*(depth_m-frozen_depth_m)`
in source order and bind it to pre_native liquid water /1000. Retain actual
evolved frozen depth, not the initial input's zero, and validate it against the
same canonical native phase-to-hydraulic projection. Source porosity/depth and
indices equal the requalified layer references. The four contributions and
porosity-depth terms reconstruct WCF without an available-water alias.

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
