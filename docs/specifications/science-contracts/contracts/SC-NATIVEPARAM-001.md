---
contract_id: SC-NATIVEPARAM-001
title: Bounded External Native-Ground Parameter Producer Contract
status: approved
maturity: active
owner: openWEPP maintainers + land-surface-energy/soil reviewer
contract_version: 7
producer_scope:
  - model-derived thermal, hydraulic, initial-column, and generic litter parameters for RME Douglas Fir NRP 1 only
  - authenticated external June 30 2024 point forcing and supplied rain receipts for the bare RME scenario
  - authenticated June management and 2 m temperature extrema for the plant-free unit plot
consumer_scope:
  - explicit native-ground configuration assembly and one authenticated RME native daily result
evidence_level: static
last_reviewed: 2026-12-13
supersedes: []
superseded_by: []
---

# SC-NATIVEPARAM-001 Bounded external native-ground parameter producer

## Purpose and scope

This contract admits development of one pure, immutable external model-parameter producer for
the Reynolds Mountain East (RME) Douglas Fir NRP 1 profile (`IERCO00TW`).  It
produces the existing `NativeGroundParameters` plus inseparable model-derived
provenance and limitations.  Its adopted singleton branch also produces one
immutable Direct-admissible native initial column per selected analysis.  It is not a default,
calibration, site validation, spin-up, vegetation-transfer, legacy-WB11/SCON,
or general caller authority.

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
Both analyses are DIAGNOSTIC_ONLY. Use soil temperature in depth order
and prescribe surface skin temperature as initial dry litter temperature.
The two column hashes refer to the retained GRIB2 messages 7 through 24,
not the full forecast file or its index.

| Cycle UTC | Column SHA-256 | Soil temperatures (K) | Litter (K) |
|---|---|---|---|
| `20240501T00Z` | `40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8` | 280.23, 279.06, 277.79, 277.24 | 282 |
| `20240630T00Z` | `1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1` | 299, 289.8, 286.76, 283.74 | 307 |

Source custody in work package 20261212-native-inputs-snow-composition-001
under `inputs/initial/column.grib2` and `inputs/summer/20240630/column.grib2`
uses point 1230876. [DIRECT][Static] The analysis supplies temperature only.
[INFERENCE] Both dates use the same dry Napoly mass, zero water and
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

For these two warm initial states only, export the ten Direct subsurface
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

## Non-promotable gaps

`GAP-NATIVEPARAM-001`: The model prescription is not empirical site hydraulic
qualification or calibration. `GAP-NATIVEPARAM-002`: forcing beyond the
authenticated June point product, optics, broader
native activation, watershed entry, and default rollout remain separately
required. Both are `OPEN`, `NON_PROMOTABLE`.

The authenticated job under INV-NATIVEPARAM-010 is the sole producer
admitted by SC-NATIVEGROUND-001 INV-NATIVEGROUND-027. The untrusted
orchestrator audit alone cannot establish source identity.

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
