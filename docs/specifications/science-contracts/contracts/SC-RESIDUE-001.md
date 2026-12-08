---
contract_id: SC-RESIDUE-001
title: Residue Management Process Contract
status: in_review
maturity: draft
owner: openWEPP maintainers + hydrology reviewer
contract_version: 27
producer_scope:
  - Cropland residue and root decomposition state/flux surfaces (standing, flat, buried, root)
  - Cropland management-operation residue transitions (tillage, cutting/shredding, burning, removal)
  - Rangeland residue/litter and root decomposition state surfaces
  - Forest litter/residue mass-to-depth boundary state consumed by frost surface resistance
  - Residue cover boundary surfaces consumed by ET, runoff/erosion, and coupled domains
consumer_scope:
  - ET and water-balance consumers using residue mass/cover attenuation signals
  - Soil and erosion consumers using residue placement/cover effects on erodibility and transport
  - Plant-management and snow/freeze consumers requiring residue boundary continuity
evidence_level: Static
last_reviewed: 2026-12-08
supersedes: []
superseded_by: []
---

# SC-RESIDUE-001 Residue Management Process Contract

Status: `in_review`
Maturity: `draft`
Evidence mode: `Static`

## Purpose

Define top-down scientific authority for residue decomposition and residue-management
semantics in openWEPP, including mass-partitioning rules, management-operation
transitions, and coupling payloads consumed by ET, soil/erosion, and adjacent process
domains.

## Scientific Scope

In scope:
- Cropland residue partitioning and daily decomposition of standing, flat, buried, and root pools. `[DIRECT][Static]`
- Environmental modifiers and management-operation equations that update residue mass/cover states. `[DIRECT][Static]`
- Rangeland residue/litter and root decomposition semantics and management-coupled state behavior. `[DIRECT][Static]`
- Coupled boundary obligations for ET attenuation and erosion-facing cover/erodibility adjustment pathways. `[DIRECT][Static] + [INFERENCE][Static]`
- Dynamic litter/residue depth boundary semantics for snow/freeze surface heat resistance, including mass-to-depth conversion and recurring senescence deposition into the surface-residue pool. `[DIRECT][Static] + [INFERENCE][Static]`

Out of scope:
- Rust implementation details, field names, and data-structure choices. `[INFERENCE][Static]`
- Channel/watershed routing internals outside residue-management boundary payload semantics. `[INFERENCE][Static]`
- Plant-growth physiological production equations except residue-transfer interfaces crossing into this domain. `[INFERENCE][Static]`

## Authority Anchors

| Anchor ID | Source anchor | Contract use | Evidence |
|---|---|---|---|
| REF-RESIDUE-CH9-INTRO | `references/50201000/chap9.pdf` §9.1 | Declares residue decomposition/management domain boundaries and cropland/rangeland split. | `[DIRECT][Static]` |
| REF-RESIDUE-CH9-CROP-DECOMP | `references/50201000/chap9.pdf` §9.2 Eq. [9.2.1]-[9.2.13], Table 9.2.1 | Cropland residue partitioning, decomposition-day formulation, environmental factors, and standing-to-flat conversion/stubble updates. | `[DIRECT][Static]` |
| REF-RESIDUE-CH9-COVER | `references/50201000/chap9.pdf` §9.3 Eq. [9.3.1]-[9.3.11] | Flat/standing/total/ridge-rill residue-cover and ground-cover equations. | `[DIRECT][Static]` |
| REF-RESIDUE-CH9-CROP-SUMMARY | `references/50201000/chap9.pdf` §9.4 | Normative cropland update sequencing and management-date branching summary. | `[DIRECT][Static]` |
| REF-RESIDUE-CH9-MGMT | `references/50201000/chap9.pdf` §9.5 Eq. [9.5.1]-[9.5.11], Table 9.5.1 | Tillage-intensity mixing, standing-to-flat conversion under tillage, burial update, shredding/cutting, burning, and residue-removal equations. | `[DIRECT][Static]` |
| REF-RESIDUE-CH9-RANGE | `references/50201000/chap9.pdf` §9.6-§9.7 Eq. [9.7.1]-[9.7.7] | Rangeland litter/root decomposition, antecedent moisture index caps, and nondecomposable woody biomass handling. | `[DIRECT][Static]` |
| REF-RESIDUE-CH8-COUPLING | `references/50201000/chap8.pdf` §8.2.3 Eq. [8.2.9]-[8.2.13], §8.6 inputs summary | Plant senescence/management transfers into residue pools and required initialization/coupling surfaces. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-RESIDUE-CH5-ET | `references/50201000/chap5.pdf` §5.2 Eq. [5.2.13], §5.5 | Soil-evaporation attenuation uses plant residue mass (`Cr`) and daily coupling inputs include residue cover context. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-RESIDUE-CH11-EROSION | `references/50201000/chap11.pdf` §11.3 Eq. [11.3.7]-[11.3.10], §11.6 | Erosion adjustments include residue effects via soil-parameter adjustments and surface-cover semantics from plant/residue routines. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-RESIDUE-CH7-RIDGE-SOIL | `references/50201000/chap7.pdf` §7.6, §7.10, §7.11 | Ridge/furrow criteria and soil erodibility pathways coupled to residue placement/cover conditions. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-RESIDUE-LEGACY-ORATE-DOMAIN | `/workdir/wepp-forest_260430_baseline/src/infile.for:539-541`, `/workdir/wepp-forest_260430_baseline/src/decomp.for:575-633` | Legacy decomposition-rate domain authority: `oratea/orater` are consumed directly by exponential decay equations; zero-valued constants yield no-decay factors (`exp(0)=1`). | `[DIRECT][Static]` |
| REF-RESIDUE-LEGACY-ET-CUSTODY | `/workdir/wepp-forest_260430_baseline/src/input.for:688-718,946-952`, `tilage.for:610-621`, `infpar.for:237-265`, `decomp.for:408-414,470-484,538-605,645-661,664-680,698-707,714-724,730-815,819+`, `resup.for:202-264,285-365`, `watbal_hourly.for:531-559,944-947,1021`; openWEPP `crates/openwepp-hillslope-orchestrator/src/runtime_inputs/02_soil_slope.rs:1008-1023`; SC-SOIL-001#INV-SOIL-015 and SC-PERC-001#INV-PERC-013; commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` | Compatibility normalization supplies one complete `.20 m` direct WCF cell. The explicitly selected SC-INFILE-SOIL-001 `D-SOL-007` startup instead preserves the legacy first-two-layer `.10/.10 m` TILAGE operands. Both use `T=.20`, current liquid `W=Σ(theta_m+residual_theta*(depth_m-frozen_depth_m))`, `sumwat=W/T`, `avpor=Σ(porosity*depth_m)/T`, `optwat=.60*avpor`, then the existing lower/upper WCF ratio branch. No partial/fabricated cell model, zero fallback, profile mean, theta-only, `frozen_water_m` inclusion/substitution, or plant-stress alias is authorized. | `[DIRECT][Static]` |
| REF-RESIDUE-LEGACY-CUT-DEFECT | `/workdir/wepp-forest_260430_baseline/src/decomp.for:693-708`, `references/50201000/chap9.pdf` §9.2.1 p.9.2 and §9.5.4 Eq. [9.5.9]-[9.5.10], ADR-0024, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` | Chapter 9 is the physical selection authority: one last-crop standing pool and one cut event require one debit and cohort-1 placement. The baseline temporal-cohort loop repeats that credit and is non-authoritative source defect evidence; ADR-0024 records the source-intent disposition. The chapter-governed algorithm is `D=rmagt_post_fact*frcut`: debit standing once and credit `D` once to both ridge and rill cohort 1; older cohorts are unchanged. Preserve the source event, fraction, and timing semantics. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-RESIDUE-LEGACY-RESDEP-CONVERSION | `/workdir/wepp-forest_260430_baseline/src/winter.for:247-249`, `/workdir/wepp-forest_260430_baseline/src/res_dp.for:81-126`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` | Legacy residue-depth conversion authority for frost surface resistance: current ground residue mass and residue type are converted to `resdep` before frost consumes residue thickness. | `[DIRECT][Static]` |
| REF-RESIDUE-FOREST-LITTER-DECAY | Olson first-order litter decay model and forest-litter decomposition evidence (`research.fs.usda.gov/download/treesearch/55092.pdf`, long-term temperate deciduous forest-floor persistence; broadleaf forest syntheses report roughly `43%` first-year turnover, corresponding to `k≈0.56 yr^-1`) | Forest-litter fallback decay-rate class when a seasonal litter crop has recurring senescence input but zero crop-straw `oratea`; authorizes a moderate `k=0.5 yr^-1` first-order surface-litter fallback, not fixture tuning. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-RESIDUE-FROST-COVER-20260629 | `docs/work-packages/20260629-frost-residue-cover-implementation-001/` | FROST RESIDUE-COVER IMPLEMENTATION package: Phase-0 evidence showed seasonal `Dec_*` residue mass is flat under current inputs (`sumsrm_seed=0.5 kg m^-2`, `oratea=0`, no recurring leaf-drop input), requiring both senescence deposition into surface residue and dynamic mass-to-depth frost coupling. | `[DIRECT][Ran] + [INFERENCE][Static]` |
| REF-RESIDUE-PHYS-BOUNDS | Physical/common-sense invariant class | Non-negative biomass pools, bounded fractions, and mass-transfer closure across management/decomposition operations. | `[INFERENCE][Static]` |

## Variables and Units (Externally Relevant)

| Symbol | Units | Meaning | Producer | Consumer |
|---|---|---|---|---|
| `Mrt` | `kg m^-2` | Total above-ground residue mass at harvest (source for partitioning). | plant/residue handoff | cropland residue partitioner |
| `Ms`, `Mf`, `Mb`, `Mr` | `kg m^-2` | Standing, flat, buried, and dead-root residue masses for cropland pools. | residue state updater | ET attenuation + erosion cover coupling |
| `Cr` | `kg ha^-1` | Chapter-5 reference quantity only; it is not a required producer or ET runtime input on the owner-selected baseline `cv` path. | Chapter-5 reference relation | no migrated runtime consumer |
| `rmagt`, `rmogt[i]`, `cv` | `kg m^-2` | Baseline-compatible standing mass, up to three flat-on-ground cohorts, and ET snapshot `cv=rmagt+Σrmogt`. Buried and root pools are excluded. | residue update/management boundary | ET manual and PMET attenuation |
| `Fpc` | `fraction` | Harvest partition control for standing vs flat residue allocation. | plant+management inputs | residue partition updater |
| `Hcut`, `Hcm` | `m` | Harvest and canopy height controls used in partition factor Eq. [9.2.3]. | plant+management inputs | residue partition updater |
| `ORATEA`, `ORATER` | `kg m^-2 d^-1` | Optimum decomposition-rate constants for above-ground residues and roots. | residue parameter surface | daily decomposition updater |
| `ENVIND`, `WFCs`, `WFCf`, `WFCb`, `TFC` | `fraction` | Environmental decomposition factors and pool-specific moisture/temperature modifiers. | residue environment updater | decomposition equation pathway |
| `PRCP` | `m` | Daily precipitation input for standing-residue water factor branch. | climate forcing | residue decomposition factors |
| `θtill`, `θopt`, `φtill` | `fraction` | Soil moisture/porosity drivers for flat and buried residue water factors. | soil coupling | residue decomposition factors |
| `Tavg` | `degC` | Daily average air temperature used by decomposition temperature function. | climate forcing | residue decomposition factors |
| `Fct` | `fraction` | Standing-to-flat adjustment factor for wind/snow flattening. | residue state updater | standing/flat transition |
| `P`, `Pm` | `plants m^-2` | Stubble population state and harvest reference population. | residue state updater | management and cover pathway |
| `Crf`, `Crs`, `Crt`, `Crr`, `Crl`, `Cri`, `Cg`, `Ccf` | `fraction` | Flat/standing/total/ridge/rill/interrill/ground cover fractions used in coupling. | residue cover updater | ET + erosion + hydrology coupling |
| `frr`, `frl` | `fraction` | Ridge/furrow area fractions for weighted cover aggregation. | ridge-furrow residue pathway | erosion cover partition coupling |
| `Mrr`, `Mrl`, `ΔMw` | `kg m^-2` | Ridge/furrow residue masses and daily transferred mass under repositioning. | ridge-furrow residue pathway | erosion cover partition coupling |
| `Ti`, `Rmf` | `fraction`, `fraction` | Tillage intensity and derived residue-mixing factor for post-tillage cover. | management-event handler | residue mass/cover update pathway |
| `Fcut`, `Fbs`, `Fbf`, `Frm` | `fraction` | Event fractions for cutting/shredding, burning, and residue removal. | management-event handler | post-event residue pools |
| `Rg`, `Brt`, `Wn`, `Ra`, `Nd` | `kg m^-2` | Rangeland litter/root/nondecomposable woody/standing-dead state terms. | rangeland residue pathway | rangeland cover and management coupling |
| `Smi`, `Sr` | `m` | Antecedent moisture indices for rangeland litter/root decomposition. | rangeland environment pathway | rangeland residue/root decomposition |
| `Cn`, `αf`, `αr`, `ωL`, `χ`, `τ`, `ν` | `fraction` | Rangeland decomposition coefficients/factors and weighted-time terms. | rangeland environment pathway | rangeland residue/root decomposition |
| `FERIND`, `PSZIND` | `fraction` | Fertility and residue particle-size decomposition modifiers. | residue updater | cropland decomposition branch logic |
| `Bc` | `kg m^-2` | Daily disappearance of rangeland litter from insects/rodents. | rangeland updater | rangeland decomposition branch logic |
| `Mlit_in` | `kg m^-2 d^-1` | Daily above-ground senescence/litter input deposited into the surface-residue pool before residue depth is published for frost. | plant-growth/residue handoff | residue decomposition and frost-residue depth boundary |
| `residue_depth_m` | `m` | Dynamic residue/litter thickness derived from the current surface-residue mass through the authorized residue-depth conversion. | residue boundary publisher | snow/freeze frost surface heat resistance |

## Algorithm State Surfaces (PL12/PL16/PL17 Transition Execution)

### Required Inputs

| Surface | Symbols |
|---|---|
| Active-slot dispatch controls | `day`, `year`, `pl_schedule_slot_*`, `pl_growth_slot_*_imngmt` |
| Decomposition seed state | `iresd_seed`, `sumrtm_seed`, `sumsrm_seed` |
| Annual transition controls | `resmgt`, `jdherb`, `jdburn`, `jdslge`, `jdcut`, `jdmove`, `fbrnag`, `fbrnog`, `frcut`, `frmove` |
| Perennial transition controls | `mgtopt`, `ncut`, `ncycle`, `cutday[*]`, `gday[*]`, `gend[*]`, `animal[*]`, `bodywt[*]`, `area[*]`, `digest[*]` |
| Decomposition equation controls | `tmax`, `tmin`, `prcp`, `Ws`, `oratea`, `orater`, optional `surface_litter_input_kg_m2`, `residue_depth_conversion_m_per_kg_m2` |
| Baseline ET-custody decomposition controls | compatibility mode uses its pre-decomposition first complete normalized direct `.20 m` cell; selected SC-INFILE-SOIL-001 `D-SOL-007` startup uses exactly its two leading `.10 m` TILAGE cells. Both use current liquid `W=Σ(theta_m+residual_theta*(depth_m-frozen_depth_m))`, `T=.20 m`, `sumwat=W/T`, `avpor=Σ(porosity*depth_m)/T`, `optwat=.60*avpor`, plus `rspace`, `width`, `fact`, `oratea`, and explicit `ferind=pszind=1`. Exact selected geometry, finite positive depth/porosity (`<=1`), non-negative `theta_m`/`residual_theta`, and `0<=frozen_depth_m<=depth_m` are mandatory; raw declared management depths and `frozen_water_m` are irrelevant. |
| Growth transition controls | `jdplt`, `jdharv`, `jdstop`, `rw`, `mgtopt`, runtime day-window checks |
| Growth transition state surface | `sumgdd`, `vdmt`, `cancov`, `lai`, `rtmass`, `rtd`, `hia` |
| Ordering constraints | `pl_order_decomp_before_soil`, `pl_order_growth_after_decomp`, `pl_order_watbal_after_growth` |

### Required Outputs

| Surface | Output |
|---|---|
| Typed decomposition context | management class (`annual/fallow` or `perennial`), active slot/crop identity, runtime day, seed state, transition-control payload, active day transition selector, surface-litter input when produced by growth senescence, dynamic residue-depth boundary value, and equation-updated tracked seed-pool values |
| Typed growth context | management class (`annual/fallow` or `perennial`), active slot/crop identity, runtime day, growth transition-control payload, and pre/post transition state snapshot for key growth surfaces |
| Scheduler failure surface | typed hard-fail status when required transition-control inputs are missing/non-finite/out-of-domain/non-contiguous |

### Mutated State Surfaces

At scheduler transition-dispatch boundaries, mutation authority is limited to
typed transition-context assembly and typed failure reporting. PL17 extends this
authority to include equation-updated tracked decomposition seed-pool values
inside the typed payload, while direct global runtime-surface mutation remains
delegated to kernel handlers consuming the typed contexts.

## Algorithm Specification (PL12/PL16/PL17 Scheduler Transition Authority)

1. Resolve active PL slot/crop from schedule topology and runtime `day/year`
   controls.
2. Read `imngmt` and enforce supported management-class domain:
   - annual/fallow: `imngmt in {1,3}`;
   - perennial: `imngmt = 2`.
3. Enforce decomposition-order flags (`pl_order_decomp_before_soil`,
   `pl_order_growth_after_decomp`) and required seed-state finiteness
   (`iresd_seed`, `sumrtm_seed`, `sumsrm_seed`).
4. Annual/fallow branch:
   - read `resmgt` and branch-required annual control family;
   - enforce day/fraction domains and mutually exclusive event-family
     expectations;
   - compute deterministic same-day active annual transition selector
     (`none`, `herbicide`, `burn`, `silage`, `cut`, `remove`).
5. Perennial branch:
   - read `mgtopt`, `ncut`, `ncycle`;
   - enforce indexed-family closure (contiguous `1..N`, no holes, no overflow
     indices) for `cutday` and grazing payload arrays;
   - enforce grazing-window ordering (`gday[k] < gend[k]`) and positive payload
     domains (`animal`, `bodywt`, `area`, `digest`);
   - compute deterministic same-day active perennial selector:
     `none`, `cut(event_index)`, or `grazing(cycle_index, payload)`.
6. Impossible transfer/removal state domains (for example fractions outside
   `[0,1]`, non-positive grazing payload magnitudes, or invalid day windows)
   are typed hard failures and must not be silently clamped/defaulted.
7. Emit typed decomposition context for downstream kernel execution only after
   all guards pass.
8. Growth-transition dispatch consumes active slot/crop controls and runtime
   day, and validates key growth state surfaces:
   `sumgdd`, `vdmt`, `cancov`, `lai`, `rtmass`, `rtd`, `hia`.
9. Annual/fallow growth branch emits deterministic action signaling:
   - `planting_reset` on `day == jdplt`,
   - `harvest_reset` on `day == jdharv`,
   - `none` otherwise.
10. Perennial growth branch emits deterministic action signaling:
   - `planting_reset` on `day == jdplt`,
   - `stop_reset` on `day == jdstop` when `jdstop > 0`,
   - `none` otherwise.
11. For reset actions, scheduler emits typed growth transition payload with
    explicit post-transition zero state for:
    `sumgdd`, `vdmt`, `cancov`, `lai`, `rtmass`, `rtd`, `hia`.
12. On non-reset active-growth days, growth payload `state_after` must be
    equation-derived (GDD/stress/biomass/canopy/LAI/root updates) rather than
    pass-through/no-op or unconditional zero reset.
13. Growth transition payload domains are hard-fail validated (`cancov in
    [0,0.999]`, `hia in [0,1]`, remaining surfaces non-negative); silent
    clamping/default behavior is prohibited.
14. INT10 coupled replay closure requires that growth transition dispatch
    carries `order_watbal_after_growth = 1` and that scheduler progression into
    watbal/hydrology phases occurs only after successful decomposition and
    growth transition dispatch completion.

### PL17 Decomposition Runtime Update Addendum

1. Decomposition transition payload assembly must emit equation-updated tracked
   seed-pool values (`sumrtm_seed`, `sumsrm_seed`) with the active residue-type
   selector (`iresd_seed`).
2. On active decomposition days, compute legacy-aligned temperature and water
   modifiers:
   - `tave = (tmax + tmin) / 2`
   - `tmpfac = 0` outside `(-6.1, 49.2) degC`, else
     `tmpfac = t1 * (2*t2 - t1) / t2^2`, where `t1=(tave+6.1)^2` and
     `t2=1528.81`
   - `swatfc = 0` for `tave <= 0`, `swatfc = prcp/0.004` for
     `0 < prcp < 0.004`, else `swatfc = 1`
   - `fwatfc = clamp(Ws, 0, 1)` for transition payload update closure
3. Compute environmental indices and exponential decay factors:
   - `senvin = min(tmpfac, swatfc)`
   - `envinx = min(tmpfac, fwatfc)`
   - `surface_decay = exp(-envinx * oratea)`
   - `root_decay = exp(-envinx * orater)`
   - `oratea=0` and/or `orater=0` are valid and produce no-decay factors
     (`surface_decay=1` and/or `root_decay=1`) for the affected pool updates.
4. Apply decomposition kinetics to tracked pools:
   - `sumsrm_next = (sumsrm_prev + surface_litter_input) * surface_decay`
   - `sumrtm_next = sumrtm_prev * root_decay`
5. Apply same-day annual transition modifiers when active:
   - `burn`: `sumsrm_next *= (1 - fbrnog)`
   - `remove`: `sumsrm_next *= (1 - frmove)`
   - `cut`: explicit transition-pool transfer update
     `transfer = sumsrm_next * frcut`,
     `sumsrm_next -= transfer`, `sumrtm_next += transfer`
6. Apply same-day perennial transition modifiers when active:
   - `grazing(cycle)`: remove digest-dependent fraction from tracked surface
     pool, bounded to `[0,1]`.
7. Decomposition payload state domains are hard-fail validated:
   non-finite values, negative pool masses, invalid fraction domains, or
   non-finite exponential arguments are typed failures; silent
   clamp/default/fallback behavior is prohibited.
8. Growth and hydrology ordering obligations from PL16/INT10 remain unchanged:
   decomposition payload update completion is a prerequisite for downstream
   growth/watbal lane progression.
9. When the active plant-growth branch produces above-ground senescence or
   litterfall before the frost surface heat path is evaluated, the lost live
   biomass must be deposited into the tracked surface-residue pool as
   `surface_litter_input_kg_m2`. The transfer is a mass-conserving plant-to-
   residue handoff; it is not a fitted frost parameter and must not disappear
   from the residue ledger.
10. The dynamic residue-depth boundary is derived from the current
    `sumsrm_next` surface-residue mass using an authorized mass-to-depth
    conversion (`residue_depth_conversion_m_per_kg_m2`) established from the
    legacy `res_dp` lineage and the t0 residue type/packing state. The
    published `residue_depth_m` must be finite and non-negative and must track
    the current mass; the initial-condition seed is a t0 value, not a static
    season-long frost boundary once dynamic residue updates are active.

## Branch and Guard Table (PL12/PL16/PL17 Transition Controls)

| Branch ID | Trigger | Required symbols | Guard class | Failure posture |
|---|---|---|---|---|
| `BR-RES-PL12-ANNUAL` | `imngmt in {1,3}` | `resmgt` + annual transition controls | runtime | typed hard-fail on missing/non-finite/out-of-domain controls |
| `BR-RES-PL12-ANNUAL-BURN` | `resmgt=2` | `jdburn`, `fbrnag`, `fbrnog` | runtime | typed hard-fail on day/fraction domain violations |
| `BR-RES-PL12-ANNUAL-CUT` | `resmgt=4` | `jdcut`, `frcut` | runtime | typed hard-fail on day/fraction domain violations |
| `BR-RES-PL12-ANNUAL-REMOVE` | `resmgt=5` | `jdmove`, `frmove` | runtime | typed hard-fail on day/fraction domain violations |
| `BR-RES-PL12-PERENNIAL` | `imngmt=2` | `mgtopt`, `ncut`, `ncycle` | runtime | typed hard-fail on missing/non-integral/out-of-domain controls |
| `BR-RES-PL12-PERENNIAL-CUT` | `mgtopt=1` | `cutday[1..ncut]` | runtime | typed hard-fail on cardinality/index closure or day domain violation |
| `BR-RES-PL12-PERENNIAL-GRAZE` | `mgtopt=2` | `gday/gend/payload[1..ncycle]` | runtime | typed hard-fail on cardinality/index closure, day-window ordering, or payload domain violations |
| `BR-RES-PL12-PERENNIAL-DORMANT` | `mgtopt=3` | no indexed families | runtime | typed hard-fail if cut/graze payload symbols are present unexpectedly |
| `BR-RES-PL16-GROWTH-ANNUAL` | annual/fallow branch active | `jdplt`, `jdharv`, growth state surface, PL16 growth-physics symbol set | runtime | typed hard-fail on missing/non-finite/non-integral/out-of-domain growth controls/state |
| `BR-RES-PL16-GROWTH-PERENNIAL` | perennial branch active | `jdplt`, `jdharv`, `jdstop`, `mgtopt`, growth state surface, PL16 growth-physics symbol set | runtime | typed hard-fail on missing/non-finite/non-integral/out-of-domain growth controls/state |
| `BR-RES-PL16-GROWTH-RESET` | planting/harvest/stop action day | growth state surface | runtime | typed hard-fail if reset payload cannot be emitted from valid pre-state domain |
| `BR-RES-PL16-GROWTH-EQUATION` | active non-reset growth day | climate (`tmax/tmin/rad`), stress (`Ws`), projected crop-parameter symbols, growth state surface | runtime | typed hard-fail on missing/non-finite/out-of-domain equation symbols or non-equation fallback behavior |
| `BR-RES-PL17-DECOMP-EQUATION` | decomposition transition branch active | `sumrtm_seed`, `sumsrm_seed`, `tmax`, `tmin`, `prcp`, `Ws`, `oratea`, `orater` | runtime | typed hard-fail on missing/non-finite/out-of-domain decomposition equation inputs or non-equation fallback behavior |
| `BR-RES-PL17-DECOMP-EVENT-TRANSFER` | active annual/perennial decomposition management action day | `resmgt`/`mgtopt` action controls + event fractions/payloads | runtime | typed hard-fail on invalid event-domain/transfer behavior; no silent no-op fallback for covered event branches |
| `BR-RES-PL17-FROST-RESIDUE-DEPTH` | residue boundary feeds frost surface resistance | `sumsrm_seed`, `surface_litter_input_kg_m2`, `oratea`, `residue_depth_conversion_m_per_kg_m2` | runtime | typed hard-fail on non-finite/negative mass, negative litter input, invalid conversion, or static seed-depth reuse after dynamic residue mass changes |
| `BR-RES-INT10-ORDER` | coupled replay lane closure (`decomp -> growth -> watbal`) | `pl_order_decomp_before_soil`, `pl_order_growth_after_decomp`, `pl_order_watbal_after_growth` | runtime | typed hard-fail on missing/non-finite/out-of-domain ordering symbols; hydrology phase entry blocked |

## Invariants

| Invariant ID | Statement | Severity | Authority | Evidence |
|---|---|---|---|---|
| INV-RESIDUE-001 | Harvest partition closure invariant: at harvest, residue transfer from above-ground biomass must follow Eq. [9.2.1]-[9.2.3] so that standing (`Ms`) and flat (`Mf`) partitioning is explicitly controlled by `Fpc` and preserves signed transfer consistency. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-CH8-COUPLING | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-002 | Cropland decomposition invariant: daily pool updates for standing/flat/buried/root masses must follow Eq. [9.2.4] with explicit `ENVIND`, `ORATE`, `PSZIND`, and `FERIND` factors; emitted pool masses must be finite and non-negative within tolerance. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-003 | Environmental-factor invariant: `ENVIND = min(WFC, TFC)` per Eq. [9.2.5], with pool-specific WFC branches from Eq. [9.2.6]-[9.2.9], lower bound behavior, and temperature cutoffs applied explicitly. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP | `[DIRECT][Static]` |
| INV-RESIDUE-004 | Temperature-function invariant: `TFC` must follow Eq. [9.2.10] and branch rules (`TFC = 0` outside chapter-declared temperature bounds), with finite values bounded to valid factor range. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-005 | Standing-to-flat conversion invariant: conversion by wind/snow flattening must follow Eq. [9.2.11]-[9.2.12], and stubble-population updates must follow Eq. [9.2.13] with no silent standing-mass loss outside declared pathways. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-006 | Cover-mapping invariant: residue-cover computations for flat/standing/total/ridge/rill/ground cover must follow Eq. [9.3.1]-[9.3.11], preserving explicit area-weighted composition and bounded fraction semantics. | hard-fail | REF-RESIDUE-CH9-COVER, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-007 | Ridge-furrow transfer invariant: wind/tillage repositioning between ridges and furrows must preserve signed residue-transfer bookkeeping (`ΔMw`, `Mrr`, `Mrl`) and use Eq. [9.3.5]-[9.3.10] / Eq. [9.5.1]-[9.5.5] branch semantics explicitly. | hard-fail | REF-RESIDUE-CH9-COVER, REF-RESIDUE-CH9-MGMT, REF-RESIDUE-CH7-RIDGE-SOIL | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-008 | Tillage-management invariant: tillage-intensity updates (`Ti`, `Rmf`) and standing/flat/buried transitions must follow Eq. [9.5.1]-[9.5.5], including explicit handling of residue burial increments and no undeclared clamping of event effects. | hard-fail | REF-RESIDUE-CH9-MGMT | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-009 | Event-management invariant: shredding/cutting, burning, and residue-removal operations must follow Eq. [9.5.6]-[9.5.11] with valid fraction domains and deterministic event-date application. Chapter 9 selects one last-crop standing pool: after the day's decay, floors, and FACT transition, `D=rmagt_post_fact*frcut` debits `rmagt` once and credits `D` once to both ridge and rill cohort 1; older cohorts remain unchanged and the weighted ground gain is `D`. This replaces only the non-authoritative repeated temporal-cohort credit in `decomp.for:695-708`; source event/fraction/timing semantics remain unchanged. | hard-fail | REF-RESIDUE-CH9-MGMT, REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-LEGACY-CUT-DEFECT | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-010 | Rangeland decomposition invariant: litter/root update relations (Eq. [9.7.1]-[9.7.7]) must preserve documented antecedent-moisture behavior (including cap handling) and non-negative emitted state values. | hard-fail | REF-RESIDUE-CH9-RANGE, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-011 | Coupling payload invariant: ET and erosion payloads must be unit-consistent and temporally aligned with caller phase. For the baseline-compatible ET path, the residue publisher emits one finite non-negative `cv_kg_m2 = rmagt_kg_m2 + Σ_i rmogt_i_kg_m2` after the pre-ET `decomp` pass, including that caller's management/`resup` branch, and before ET. Only transfers from the post-ET `ptgrp`/`ptgra`/growth harvest caller first appear in the next day's snapshot; no blanket `resup` timing rule is permitted. `rmogt` is the current area-weighted rill/interrill ground mass for every active cohort; `sumsrm`, buried, root, cover fraction, canopy fraction, and intercepted water are not substitutions. The same snapshot serves manual and PMET ET branches; missing/stale/partial payloads hard-fail. | hard-fail | REF-RESIDUE-CH5-ET, REF-RESIDUE-CH9-CROP-SUMMARY, REF-RESIDUE-LEGACY-ET-CUSTODY, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-012 | Update-order invariant: daily residue updates must preserve explicit sequence from §9.4 (decomposition, standing-to-flat conversion, cover update, management-day branch, and harvest repartition) without silent reordering. | hard-fail | REF-RESIDUE-CH9-CROP-SUMMARY | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-013 | Governance-range invariant: when crop/operation parameters are applied outside chapter-declared tables or documented limits/assumptions, outputs are non-promotable unless labeled and dispositioned with explicit risk rationale. | governance-fail | REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-CH9-MGMT | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-014 | Growth transition state-domain invariant: scheduler growth transition payload assembly requires finite/non-negative growth state surfaces with bounded canopy and harvest-index domains (`cancov in [0,0.999]`, `hia in [0,1]`). | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-015 | Growth transition reset invariant: reset-class actions (`planting`, `harvest`, `stop`) emit explicit zero-state payloads for `sumgdd`, `vdmt`, `cancov`, `lai`, `rtmass`, `rtd`, `hia` and do not rely on implicit defaults. | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-CH9-CROP-SUMMARY | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-016 | INT10 coupled replay invariant: daily coupled transition/hydrology execution preserves `decomp -> growth -> watbal` ordering, with typed context and writeback state transfer observable by downstream hydrology phases; ordering-symbol violations are hard-fail with no silent fallback. | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-CH5-ET, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-017 | PL17 decomposition equation-update invariant: active decomposition payload assembly updates tracked seed residue/root pools (`sumsrm_seed`, `sumrtm_seed`) using explicit equation-driven exponential decay factors derived from environmental indices and decomposition-rate constants; pass-through/no-op fallback is prohibited for covered branches. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-CH9-MGMT, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-018 | PL17 decomposition required-symbol guard invariant: decomposition equation and event-transfer inputs (`tmax`, `tmin`, `prcp`, `Ws`, `oratea`, `orater`, event fractions/payloads) must be present, finite, and domain-valid or runtime must hard-fail as typed boundary error; `oratea/orater` are non-negative with zero-valued no-decay constants allowed, while negative values are invalid. Silent defaults/clamps are prohibited. | hard-fail | REF-RESIDUE-CH9-CROP-DECOMP, REF-RESIDUE-CH9-MGMT, REF-RESIDUE-LEGACY-ORATE-DOMAIN, REF-RESIDUE-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-019 | Dynamic frost-residue boundary invariant: when residue state is consumed by snow/freeze frost surface resistance, the published residue depth must be derived from the current surface-residue mass after same-day senescence/litter input and decomposition, using an authority-backed mass-to-depth conversion. Live above-ground biomass lost through deciduous/perennial senescence must be transferred to the surface-residue pool before the frost boundary is published; decomposition/removal/grazing are the only authorized losses. Compatibility perennial inputs without CP-GSI02 authority may retain the management-date pending bucket, but native `generalized_gsi_v1` forest litter is deposited on the physical GSI decline day and must never enter the `jdharv` window. The t0 `resdep` seed is conversion provenance, not a static later boundary. Zero `oratea` remains valid for inert/no-senescence residue; active recurring forest litter with zero `oratea` uses the authority-backed `k=0.5 yr^-1` fallback. | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-LEGACY-RESDEP-CONVERSION, REF-RESIDUE-FOREST-LITTER-DECAY, REF-RESIDUE-FROST-COVER-20260629, REF-RESIDUE-PHYS-BOUNDS, SC-PLANT-001#INV-PLANT-035 | `[DIRECT][Ran] + [INFERENCE][Static]` |
| INV-RESIDUE-020 | Ground-cover authority invariant (GAP-SED-009 closure, amended 2026-11-29): cropland interrill and rill ground-residue pools are runtime state. At day 0 only, `init1.for:295-297` may invert declared `inrcov`/`rilcov` and residue-plant `cf` to seed cropland ground pools; this canonical initialization is not a daily cover-to-mass proxy. Cropland standing flattening and cut debit persistent `rmagt` and credit ground cohorts, then `rmogt` is their area-weighted blend; burn/remove/grazing apply their source-owned fractions. Covers are re-derived daily by `covcal.for:160-176` (`1-exp(-cf*mass)`, bounded `[0,0.999]`); `cover_fraction` is its `rescov` blend. This cropland FACT/floor law does not apply to native litter: INV-RESIDUE-019/021/022 retain the authorized `k=0.5 yr^-1` native branch and exact-once parallel `S/I/R` recurrences. Native ET ground mass is exactly `G=w*I+(1-w)*R`, never surface `S`/`sumsrm`; current adopted native variants have no accepted standing donor/state under INV-RESIDUE-021/022/023, so their modeled-inventory `cv` contribution is exactly `G`. This supported absence is not a fallback for missing cropland/rangeland standing custody. A future native standing contribution requires a named retained state or accepted donor transfer—never canopy conversion or an implicit proxy. Neither path may use the superseded surface-pool cut proxy. | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-LEGACY-ET-CUSTODY, INV-RESIDUE-019, INV-RESIDUE-021, INV-RESIDUE-022, INV-RESIDUE-023, SC-SED-001#INV-SED-017 | `[DIRECT][Ran] + [INFERENCE][Static]` |
| INV-RESIDUE-021 | CP-GSI02 native leaf-off closure: after the no-transfer first realization, the residue-domain litter input for a native GSI forest equals the same day's `L_leaf` from `SC-PLANT-001#INV-PLANT-035`; it is added once to surface and ground litter pools before decomposition, residue-cover derivation, residue-depth conversion, and frost consumption. Cold-start aggregate-live-biomass loss, pending-date accumulation, duplicate transfer, and delayed publication are invalid. | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-PHYS-BOUNDS, SC-PLANT-001#INV-PLANT-035 | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-022 | Authenticated external forest-litter closure: same-day `Q=L_leaf+N_ext+W_ext` is projected exactly once into each parallel surface/interrill/rill areal recurrence before common decay and actions; the states are never summed as independent global masses. Surface drives depth/frost, interrill/rill drive cover/erosion, and external `N_ext+W_ext` remains labeled open-system influx without canopy debit. | hard-fail | REF-RESIDUE-CH8-COUPLING, REF-RESIDUE-PHYS-BOUNDS, SC-PLANT-001#INV-PLANT-039 | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-023 | Future vegetation retains live and standing-dead pools until one immutable accepted transfer crosses to residue/biogeochemistry. Donor and receiver independently reconstruct distinct interval-integrated dry-matter, carbon, and nitrogen operands exactly once; current CP-GSI02 and authenticated external litter authority remains active until atomic real-consumer cutover. | governance-hold | INV-RESIDUE-021, INV-RESIDUE-022, SC-VEGETATION-001#INV-VEGETATION-030, SC-VEGETATION-001#INV-VEGETATION-031 | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-RESIDUE-024 | Baseline cropland residue-custody invariant: persistent `rmagt`, `rigrm`, and `rilrm` are finite/non-negative. Cropland initializes `rmagt=0`; explicit rangeland initialization remains separate. At each active decomposition pass, after decay and before FACT, the baseline `1e-5 kg m^-2` standing/ridge/rill floors are applied and every resulting addition is recorded as numerical mass, never a physical transfer. Standing decay uses rainfall WCF. Compatibility flat decay uses its first complete normalized direct `.20 m` cell exactly as `sumwat=W/.20`, `avpor=porosity*depth/.20`, `optwat=.60*avpor`, then the lower/upper ratio branch. The explicitly selected SC-INFILE-SOIL-001 `D-SOL-007` baseline-IDAT startup is the sole exception: its authoritative first two contiguous `.10 m` TILAGE cells are the legacy first-two-layer operands from `infpar.for:237-265` and `decomp.for:470-484`, so the same `sumwat=(W1+W2)/.20`, thickness-weighted `avpor=(por1*.10+por2*.10)/.20`, and `.60*avpor` branch is required. Both paths use current evolving liquid and frozen-depth state; neither immutable source values, `frozen_water_m` substitution/inclusion, nor a partial/fabricated cell is permitted. Any other split geometry, raw declared depth, theta-only, plant `Ws`, or unselected geometry is a typed hard failure. `ferind=pszind=1` are baseline-owned constants. The current residue's `oratea(iresd(1))` applies across all active flat cohorts. FACT debits post-decay/floor standing and credits cohort 1's rill and ridge per-unit-area pools; its weighted `rmogt[1]` is reconstructed before the pre-ET snapshot. Pre-ET decomposition/management affects current-day `cv`; post-ET harvest first affects the next day's snapshot. For the deferred cut implementation, INV-RESIDUE-009's post-FACT single-debit/cohort-1 credit rule is the only exception to `decomp.for:695-708`; no other source operation ownership changes. | hard-fail | REF-RESIDUE-LEGACY-ET-CUSTODY, REF-RESIDUE-LEGACY-ORATE-DOMAIN, REF-RESIDUE-LEGACY-CUT-DEFECT, REF-RESIDUE-PHYS-BOUNDS, SC-INFILE-SOIL-001#D-SOL-007 | `[DIRECT][Static] + [INFERENCE][Static]` |

## Invariant Guard Map

| Invariant ID | Guard class | Enforcement path | Failure behavior | Gate impact | Evidence |
|---|---|---|---|---|---|
| `INV-RESIDUE-001` | runtime | Harvest residue partition updater | Typed hard error on malformed partition factors or transfer mismatch | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-002` | runtime | Cropland decomposition updater | Typed hard error on non-finite/negative pool states or malformed decomposition factors | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-003` | runtime | Environmental-factor calculator | Typed hard error on invalid branch/domain behavior for WFC/ENVIND | Tier-A/B gate | `[DIRECT][Static]` |
| `INV-RESIDUE-004` | runtime | Temperature-function branch calculator | Typed hard error on invalid TFC domain/output | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-005` | runtime | Standing-to-flat/stubble updater | Typed hard error on undeclared standing-mass loss or invalid stubble update state | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-006` | runtime | Residue-cover calculator | Typed hard error on malformed cover fractions or area-weighting violations | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-007` | runtime | Ridge-furrow transfer updater | Typed hard error on residue-transfer imbalance or invalid ridge/rill branch state | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-008` | runtime | Tillage-management updater | Typed hard error on invalid `Ti` branch update or burial accounting mismatch | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-009` | runtime | Event-management handler | Typed hard error on invalid event fractions/date semantics or resulting invalid pool states | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-010` | runtime | Rangeland residue/root updater | Typed hard error on invalid antecedent-moisture/domain behavior or negative outputs | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-011` | runtime | Residue boundary payload validator | Typed hard error on missing/invalid ET or erosion coupling residue payloads | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-012` | runtime | Daily update-order validator | Typed hard error on silent sequencing divergence from §9.4 workflow | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-013` | governance | Review/disposition/promotion checklist | Promotion `HOLD` when out-of-range use lacks explicit labeling/rationale | Governance gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-014` | runtime | Growth transition payload state validator | Typed hard error on invalid growth state domain for transition payload assembly | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-015` | runtime | Growth transition reset payload assembler | Typed hard error when required reset-class state projection is missing or malformed | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-016` | runtime | Coupled replay transition/hydrology lane-order guard and state-transfer boundary checks | Typed hard error on missing/non-finite/invalid ordering symbols or failed transition preconditions before watbal lane | Tier-A gate for INT10 coupled replay | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-017` | runtime | Decomposition transition payload equation updater (`state_after`) for tracked residue/root seed pools | Typed hard error when covered decomposition branches emit pass-through/no-op state in place of equation update | Tier-A gate for PL17 decomposition physics closure | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-018` | runtime | Decomposition equation/event input validator before payload update execution | Typed hard error on missing/non-finite/negative required decomposition symbols; zero-valued `oratea/orater` are valid no-decay constants | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-019` | runtime | Dynamic residue-depth publisher consumed by snow/freeze frost surface resistance | Typed hard error on stale static-depth reuse after mass changes, invalid litter input, invalid mass-to-depth conversion, or non-conserved plant-to-residue transfer | Frost-residue coupling gate | `[DIRECT][Ran] + [INFERENCE][Static]` |
| `INV-RESIDUE-021` | runtime | Native phenology-to-litter handoff before decomposition | Typed hard error on non-finite/negative/duplicate/delayed transfer; package `HOLD` if the fixed-date bridge carries native litter | CP-GSI02 conservation/consumer gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-022` | runtime + integration | External needle/fine-wood source ledger and parallel residue recurrences | Typed hard error on missing/duplicate source projection, downstream re-addition, external/internal mislabeling, parallel-state summation, or stale depth/cover/frost/erosion consumer | CANOPY-LITTER-SOURCE-AUTHORITY-01 conservation gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-023` | governance + future integration | Vegetation donor/residue receiver dual-reconstruction and cutover gate | Explicit `HOLD` on missing/duplicate transfer, dry-matter/C/N aliasing, receiver mutation before accepted receipt, duplicate old/new source, or cutover without real-consumer proof | VEGETATION-BOUNDARY-AUTHORITY gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-RESIDUE-024` | runtime | Baseline standing/ground custody, moisture-source, floor ledger, and ET-snapshot timing validator | Typed hard error on absent/invalid producer state, proxy-pool use, plant-stress moisture substitution, invalid baseline factors/floor ledger, or violation of post-ET harvest lag | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `OBL-RESIDUE-P-006` | runtime + governance | PL17 decomposition payload assembler and declared vector family | Typed failure for invalid covered payloads; broader regime implementation/conformance remains under the existing gap holds; `INV-RESIDUE-009` remains the superseding standing-cut rule where applicable | PL17 retained-clause exposure gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `OBL-RESIDUE-P-007` | static/test + runtime | ARCH22 typed production-symbol source migration plus payload validator | Source/compile migration gate rejects raw `&str` accessors where typed symbols exist; invalid payloads retain the separate existing typed-failure posture | ARCH22 retained-clause exposure gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `OBL-RESIDUE-P-008` | runtime + integration + governance | Authenticated forest-litter recurrence/publisher and independent reconstruction | Typed failure for invalid covered ledger/consumer lineage; broader implementation/conformance remains under existing companion and gap holds; `INV-RESIDUE-019` remains the superseding native depth regime | Forest-litter retained-clause exposure gate | `[DIRECT][Static] + [INFERENCE][Static]` |

## Symbol Alias Map

Canonical symbols in this contract use Chapter-9 notation. The alias map below
uses legacy WEPP variable tokens from §9.9 where available; openWEPP runtime
field names remain provisional and must preserve these mappings.

| Canonical symbol | Boundary/API name | Scope | Units check | Evidence |
|---|---|---|---|---|
| `Mrt`, `Ms`, `Mf`, `Mb`, `Mr` | `RESAMT`, `RMAG`, `RMOG`, `SMRM`, `RTM` | cropland residue mass pools | `kg m^-2` preserved | `[DIRECT][Static]` |
| `Fpc`, `Hcut`, `Hcm` | `PARTCF`, `CUTHGT`, `HMAX` | harvest partition controls | chapter-declared units preserved | `[DIRECT][Static]` |
| `ORATEA`, `ORATER`, `ENVIND`, `FERIND`, `PSZIND` | `ORATEA`, `ORATER`, `ENVIND`, `FERIND`, `PSZIND` | decomposition-rate controls | chapter-declared units preserved | `[DIRECT][Static]` |
| `PRCP`, `θtill`, `θopt`, `φtill`, `Tavg` | `PRCP`, `SUMWAT`, `OPTWAT`, `AVPOR`, `TMPAVE` | decomposition environmental drivers | chapter-declared units preserved | `[DIRECT][Static]` |
| `WFCs`, `WFCf`, `WFCb`, `TFC` | `WFC` (pool-specific), `TFC` | decomposition factor surfaces | fraction semantics preserved | `[DIRECT][Static]` |
| `Fct`, `Pm` | `FACT`, `POPMAT` | standing-flattening and stubble reference state | chapter-declared units preserved | `[DIRECT][Static]` |
| `P` | `P(t)` stubble-population state (Eq. [9.2.13]) | stubble-population runtime surface | `plants m^-2` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `Crf`, `Crs`, `Crt`, `Crr`, `Crl`, `Cri`, `Cg`, `Ccf` | `FLRCOV`, `STRCOV`, `RESCOV`, `RIGCOV`, `RILCOV`, `INRCOV`, `GCOVER`, `ROKCOV` | residue/ground cover coupling surfaces | fraction semantics preserved | `[DIRECT][Static]` |
| `frr`, `frl`, `Mrr`, `Mrl`, `ΔMw` | `1-WIDTH/RSPACE`, `WIDTH/RSPACE`, `RIGRM`, `RILRM`, `DELTRM` | ridge-furrow transfer surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `Ti`, `Rmf`, `Fcut`, `Fbs`, `Fbf`, `Frm` | `MFO`, `RMF`, `FRCUT`, `FBRNAG`, `FBRNOG`, `FRMOVE` | management-event controls | fraction semantics preserved | `[DIRECT][Static]` |
| `Rg`, `Brt`, `Ra`, `Nd`, `Wn` | `RMOG`, `RTMASS`, `RMAG`, `WOOD`, `DECOMP` | rangeland residue/woody/root state | chapter-declared units preserved | `[DIRECT][Static]` |
| `Smi`, `Sr`, `Cn`, `αf`, `αr`, `ωL`, `χ`, `τ`, `ν` | `AMC`, `AMC2`, `CN`, `ACA`, `AR`, `SMRATI`, `RPATIO`, `TAU`, `TAU2` | rangeland decomposition drivers/factors | chapter-declared units preserved | `[DIRECT][Static]` |
| `Cr` | no migrated runtime alias | Chapter-5 reference quantity only; the required ET coupling symbol on this path is `cv=rmagt+Σrmogt`. | `kg ha^-1`; not a `cv` conversion | `[DIRECT][Static]` |

## Allowed Degenerate States

| Degenerate state | Allowed condition | Rationale | Evidence |
|---|---|---|---|
| No effective decomposition day | `ENVIND = 0` due to moisture/temperature constraints. | Chapter equations allow zero decomposition fraction when environmental factors collapse. | `[DIRECT][Static]` |
| Standing residue saturation cap day | `WFCs = 1.0` when `PRCP >= 0.004 m`. | Standing-residue water factor is explicitly capped by rainfall threshold. | `[DIRECT][Static]` |
| Post-harvest no-management day | Daily updates run with no management branch if date does not match management schedule. | Section 9.4 step sequence uses explicit management-date check. | `[DIRECT][Static] + [INFERENCE][Static]` |
| Zero-change management fractions | `Fcut = 0`, `Fbs = 0`, `Fbf = 0`, or `Frm = 0` produce no event conversion/removal. | Event equations are multiplicative/additive and permit zero-effect fractions. | `[DIRECT][Static] + [INFERENCE][Static]` |
| Rangeland high-rainfall antecedent cap state | `Smi`/`Sr` are capped at 100 mm for decomposition weighting. | Chapter text explicitly caps antecedent moisture index to reduce decay-rate inflation. | `[DIRECT][Static]` |

## Invalid States

- Negative or non-finite residue pool masses (`Ms`, `Mf`, `Mb`, `Mr`, `Rg`, `Brt`) beyond tolerance. `[DIRECT][Static] + [INFERENCE][Static]`
- Invalid fraction domains for management parameters (`Fpc`, `Fcut`, `Fbs`, `Fbf`, `Frm`) or cover outputs outside bounded semantics. `[DIRECT][Static] + [INFERENCE][Static]`
- Silent residue mass creation/loss during standing-flat-buried transfers not explainable by declared equations/events. `[DIRECT][Static] + [INFERENCE][Static]`
- Missing/invalid `cv` residue custody required for ET attenuation, or missing erosion/cover adjustment payloads. `[DIRECT][Static] + [INFERENCE][Static]`
- Silent reordering of daily residue update stages relative to the §9.4 sequence. `[DIRECT][Static] + [INFERENCE][Static]`
- Negative decomposition-rate constants (`oratea`, `orater`) in decomposition payload surfaces. `[DIRECT][Static] + [INFERENCE][Static]`
- Static reuse of the initial frost residue depth after the tracked surface-residue mass or senescence/litter input has changed. `[DIRECT][Ran] + [INFERENCE][Static]`
- Negative, non-finite, or silently clipped surface-litter input or mass-to-depth conversion factors. `[INFERENCE][Static]`

## Producer Obligations

- OBL-RESIDUE-P-001: Emit cropland and rangeland residue state surfaces using canonical symbols and declared units. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-P-002: Apply Chapter-9 equation branches explicitly for decomposition, cover, and management operations; no implicit fallbacks. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-P-003: Propagate invariant failures as typed errors; do not silently clamp materially invalid mass/cover states. `[INFERENCE][Static]`
- OBL-RESIDUE-P-004: Publish ET/erosion-consumable residue payloads with explicit units and timing semantics. The baseline-compatible ET payload is `cv_kg_m2` from persistent standing plus all current flat cohorts; it is captured after the pre-ET decomposition pass and before ET, while post-ET harvest is visible next day. It must not be synthesized from cover, interception water, `sumsrm`, buried/root pools, or a zero default. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-P-005: Publish frost-consumable dynamic `residue_depth_m` from current surface-residue mass, including same-day senescence/litter input where active, and preserve a residue mass/depth ledger showing deposition, decomposition, and removal terms. `[DIRECT][Ran] + [INFERENCE][Static]`
- OBL-RESIDUE-P-006: PL17 payload assembly must retain `iresd_seed`; the exact `tave`, `tmpfac`, `swatfc`, `fwatfc`, `senvin`, `envinx`, decay, tracked-pool, annual event, and perennial grazing clauses in the PL17 addendum; and typed validation. `INV-RESIDUE-009` supersedes only its conflicting standing-cut rule, and `INV-RESIDUE-019` governs the native depth regime. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-P-007: ARCH22 residue-coupled production surfaces must use `HillslopeProductionStateSymbol`/`HillslopeProductionFluxSymbol`, prohibit raw `&str` accessors where those typed symbols exist, and retain nominal/failure migration vectors. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-P-008: Authenticated forest-litter publication must retain exact `L/N/W` parallel recurrence operands and an independent reconstruction of pre-state, decay/action loss, post-state, `G`, cover, depth, frost, and erosion inputs. `[DIRECT][Static] + [INFERENCE][Static]`

## Consumer Obligations

- OBL-RESIDUE-C-001: Baseline-compatible ET consumers must apply the declared `cv_kg_m2` payload identically in manual and PMET branches and reject malformed or branch-divergent custody; Chapter-5 `Cr` must not be co-applied. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-C-002: Soil/erosion consumers must preserve residue cover and placement semantics that drive erodibility/shear adjustments and interrill/rill behavior. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-C-003: Plant-management consumers must provide deterministic handoff of biomass-to-residue transfers and event controls used by Chapter-9 branches. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-C-004: Snow/freeze and hydrology consumers must preserve residue boundary fields needed for coupled thermal/evaporation and cover pathways. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-RESIDUE-C-005: Snow/freeze consumers must reject missing, non-finite, or stale static residue-depth payloads when dynamic residue mass is available. `[DIRECT][Ran] + [INFERENCE][Static]`

## Boundary Disposition

| Invariant family | Detection point | Disposition | Comparator tier impact | Evidence |
|---|---|---|---|---|
| Harvest/decomposition mass updates (`INV-RESIDUE-001/002/003/004/005`) | residue daily update core | Hard error on invalid equations, factors, or mass domains | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Cover and ridge-furrow semantics (`INV-RESIDUE-006/007`) | residue cover and transfer stage | Hard error on malformed cover fractions or residue-transfer imbalance | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Management-event semantics (`INV-RESIDUE-008/009`) | management event handler | Hard error on invalid event-factor/date behavior or burial/removal mismatch | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Rangeland residue decomposition (`INV-RESIDUE-010`) | rangeland residue update stage | Hard error on invalid antecedent-moisture/domain or negative outputs | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Coupling payload and update order (`INV-RESIDUE-011/012`) | residue boundary publish and workflow validator | Hard error on missing payloads or sequencing divergence | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Dynamic frost-residue boundary (`INV-RESIDUE-019`) | residue-depth publish before frost thermal input construction | Hard error on static seed-depth reuse after dynamic mass changes, invalid conversion, or non-conserved litter input; otherwise frost consumes the dynamic depth as the current residue boundary | Frost residue-cover implementation gate | `[DIRECT][Ran] + [INFERENCE][Static]` |
| Parameter-range governance (`INV-RESIDUE-013`) | review/verification/promotion | Governance `HOLD` until explicit labeling/rationale is recorded | Governance gate | `[DIRECT][Static] + [INFERENCE][Static]` |

## Constants and Parameters Table

| Constant/parameter | Units | Domain | Contract use | Authority |
|---|---|---|---|---|
| `JULIAN_DAY_MIN` | day-of-year | `1` | lower bound for active transition days | REF-RESIDUE-CH9-CROP-SUMMARY |
| `JULIAN_DAY_MAX` | day-of-year | `366` | upper bound for active transition days | REF-RESIDUE-CH9-CROP-SUMMARY |
| `ZERO_SENTINEL` | day/count | `0` | inactive branch sentinel where explicitly authorized | REF-RESIDUE-CH9-CROP-SUMMARY, REF-RESIDUE-CH9-MGMT |
| `FRACTION_MIN` | fraction | `0.0` | lower bound for transition fractions (`Fcut`, `Fbs`, `Fbf`, `Frm`) | REF-RESIDUE-CH9-MGMT |
| `FRACTION_MAX` | fraction | `1.0` | upper bound for transition fractions (`Fcut`, `Fbs`, `Fbf`, `Frm`) | REF-RESIDUE-CH9-MGMT |
| `INDEX_ORIGIN` | index | `1` | first valid index for `cutday[*]` and grazing cycle families | REF-RESIDUE-CH9-CROP-SUMMARY |
| `FOREST_LITTER_FALLBACK_DECAY_RATE` | `d^-1` | `0.5 / 365.25` | First-order forest-litter turnover fallback when recurring seasonal litter input is active and `oratea=0`; not used for inert/no-senescence residue. | REF-RESIDUE-FOREST-LITTER-DECAY |
| `FOREST_LITTER_DROP_WINDOW_DAYS` | day | `45` | Width of the frost-visible fall litter-drop publication window ending on the management fall date for recurring perennial forest litter. | REF-RESIDUE-FROST-COVER-20260629 |

## Tolerance and Numeric Notes

This contract follows `docs/numerics/README.md` (semantic parity, not
bit-for-bit parity). `[DIRECT][Static]`

| Tolerance ID | Definition | Value | Notes | Evidence |
|---|---|---|---|---|
| TOL-RESIDUE-001 | Residue pool non-negativity tolerance (`Ms`, `Mf`, `Mb`, `Mr`, `Rg`, `Brt`) | lower bound `>= -1e-12 kg m^-2` | Hard-fail on material negatives; tolerance absorbs floating-noise only. | `[INFERENCE][Static]` |
| TOL-RESIDUE-002 | Cover fraction bounds tolerance (`Crf`, `Crs`, `Crt`, `Crr`, `Crl`, `Cri`, `Cg`) | `-1e-12 <= value <= 1 + 1e-12` | Applies to fraction surfaces at coupling boundaries. | `[DIRECT][Static] + [INFERENCE][Static]` |
| TOL-RESIDUE-003 | Environmental-factor bounds tolerance (`ENVIND`, `WFC*`, `TFC`) | `-1e-12 <= value <= 1 + 1e-12` | Branch formulas are bounded; out-of-range beyond tolerance is invalid. | `[DIRECT][Static] + [INFERENCE][Static]` |
| TOL-RESIDUE-004 | Exponential update argument finiteness (`Eq. 9.2.4`, Eq. [9.5.2]) | finite real required | Non-finite exponent inputs are invariant failures. | `[INFERENCE][Static]` |
| TOL-RESIDUE-005 | Management fraction domain tolerance (`Fpc`, `Fcut`, `Fbs`, `Fbf`, `Frm`) | `-1e-12 <= value <= 1 + 1e-12` | Parameters are fractions; out-of-domain beyond tolerance is invalid. | `[DIRECT][Static] + [INFERENCE][Static]` |

## Test-Vector Obligations

Minimum required scenario families for contract conformance:

1. Annual burn transition (`resmgt=2`) with same-day trigger and valid
   `fbrnag/fbrnog` fractions.
2. Annual cut transition (`resmgt=4`) with same-day trigger and valid `frcut`.
3. Annual removal transition (`resmgt=5`) with same-day trigger and valid
   `frmove`.
4. Perennial cutting transition (`mgtopt=1`) with contiguous `cutday[1..ncut]`
   and deterministic `cut(event_index)` selection on matching day.
5. Perennial grazing transition (`mgtopt=2`) with contiguous
   `gday/gend/payload[1..ncycle]`, valid `gday<gend`, and deterministic active
   grazing-cycle selection by day window.
6. Invalid-domain rejects for:
   - non-integral/out-of-range `resmgt`, `mgtopt`, `ncut`, `ncycle`;
   - missing indexed symbols within declared cardinality;
   - overflow indexed symbols above declared cardinality;
   - fraction-domain violations and non-positive grazing payloads;
   - invalid grazing window ordering (`gday>=gend`).
7. Failure-posture assertion: all invalid transition-control states surface
   typed hard failures with no silent clamp/default behavior.
8. Growth transition domain rejects for:
   - missing growth state symbols in transition payload assembly;
   - out-of-domain growth state values (`cancov > 0.999`, `hia > 1`,
     negative state surfaces);
   - non-integral runtime day and growth control day symbols.
9. Growth transition reset payload obligations:
   - annual `planting_reset` and `harvest_reset` emit explicit zero-state
     post-transition payloads;
   - perennial `stop_reset` emits explicit zero-state post-transition payload;
   - no implicit defaults are accepted for reset-class state zeroing.
10. PL16 growth-equation obligations:
   - active non-reset annual day (`jdplt < day < jdharv`) emits equation-derived
     `state_after` updates for `sumgdd`, `vdmt`, `cancov`, `lai`, `rtmass`,
     `rtd`, `hia`;
   - active non-reset perennial day (not `jdplt` and not `jdstop`) emits
     equation-derived `state_after` updates with perennial LAI/root-depth
     branch behavior;
   - missing/non-finite/out-of-domain required equation symbols
     (`tmax`, `tmin`, `rad`, `Ws`, projected crop parameters) are typed hard
     failures; no fallback reset/pass-through is accepted.
11. INT10 coupled replay obligations:
   - canonical annual replay preserves scheduler order
     `decomp -> growth -> watbal`;
   - decomposition/growth writeback state emitted in transition phases is
     observable by hydrology phases;
   - missing/non-finite ordering-symbol vectors fail with typed status and
     prevent watbal-lane completion.
12. PL17 decomposition equation/update obligations:
   - active annual non-reset decomposition day emits equation-updated
     `state_after.sumsrm_seed` and `state_after.sumrtm_seed` values;
   - active perennial non-reset decomposition day emits equation-updated
     `state_after.sumsrm_seed` and `state_after.sumrtm_seed` values;
   - covered event-action days (`burn`, `cut`, `remove`, grazing) apply explicit
     transfer/removal updates to tracked pools in addition to daily decay.
13. PL17 decomposition required-symbol guard obligations:
   - missing `pl_decomp_slot_*_oratea` or `..._orater` fails with typed status;
   - zero-valued `oratea`/`orater` are accepted and preserve no-decay behavior;
   - negative `oratea`/`orater` values fail with typed domain status;
   - non-finite `prcp` or out-of-domain `Ws` fails with typed status;
   - active branch does not silently default missing decomposition symbols.
14. Dynamic frost-residue boundary obligations:
   - a seasonal deciduous/perennial fixture shows recurring litter input into
     `sumsrm_seed` during senescence rather than a flat initial seed only;
   - `residue_depth_m` changes consistently with current surface-residue mass
     and remains finite/non-negative;
   - an inert/no-senescence fixture remains identity-stable against its t0
     residue-depth seed;
   - frost thermal inputs consume the dynamic `residue_depth_m` on the real
     downstream path, not a producer-only shadow counter.
15. Baseline ET-custody obligations:
   - a zero-standing cropland initialization receives the first-decomposition
     `1e-5 kg m^-2` numerical floor addition with a named ledger entry, then
     remains unchanged absent a floor or modeled transfer;
   - a standing-flattening/cut vector debits standing and credits the owned
     ground cohorts without using the surface-litter proxy;
   - manual and PMET consume the same pre-ET `cv`; a post-ET harvest changes
     the following day's, not the current day's, `cv`;
   - missing/non-finite producer mass, a negative pool, or use of `sumsrm`,
     buried/root mass, cover, or canopy as `cv` fails closed.
16. Baseline factor and floor-ledger obligations:
   - standing rain WCF and flat WCF independently select their temperature-limited
     environmental factors; compatibility flat WCF uses the first complete
     normalized direct `.20 m` cell, while the explicitly selected
     SC-INFILE-SOIL-001 `D-SOL-007` startup uses exactly its leading `.10/.10 m`
     TILAGE pair. Every other split geometry is rejected, and varying `Ws` alone
     does not change either factor;
   - the `1e-5 kg m^-2` standing/ridge/rill floors are independently exercised
     and every positive numerical addition is exposed as an added-mass ledger
     term, not relabeled as physical deposition;
   - `FACT` transfers its standing debit into cohort 1's rill and ridge
     per-unit-area pools, after which the weighted `rmogt[1]` is reconstructed.
17. Annual caller-phase discriminator: a `decomp`-phase management `resup`
    changes current-day `cv`, while a harvest `resup` reached through the
    post-ET `ptgrp`/`ptgra`/growth caller changes only next-day `cv`.
18. Native-inventory discriminator: an adopted native `S/I/R` producer vector
    publishes `cv=G=w*I+(1-w)*R` with no standing term; the same absent-standing
    treatment is rejected for cropland/rangeland when their required standing
    state/custody is missing.
19. Deferred cut custody discriminator: with floors and decay isolated, cut
    vectors for active cohort counts 1, 2, and 3 (including nonzero older and
    unequal spatial cohorts) verify `frcut=0`, an interior fraction, and `1`;
    standing is debited once, only cohort 1 receives the equal ridge/rill
    credits, weighted ground gain is exactly `D`, mass closes, and the same-day
    `cv` reflects the single transfer. A nonidentity FACT plus interior `frcut`
    vector proves sequential composition: `D` uses post-decay/floor,
    post-FACT standing while older cohorts remain unchanged.
20. PL17 retained-clause vector: vary `iresd_seed`, temperature/rainfall/`Ws`,
    zero and positive decay rates, pools, annual events, and perennial grazing;
    reconstruct every named modifier, decay, and resulting pool, while applying
    the INV-RESIDUE-009 cut supersession only to its standing-cut clause.
21. ARCH22 retained-clause vector: static typed-symbol access proof plus nominal
    and malformed residue-boundary vectors demonstrate typed publication and
    typed failure without raw `&str` accessors.
22. Authenticated forest-litter retained-clause vector: independently recover
    `S/I/R` pre-state, decay/action loss, post-state, `G=w*I+(1-w)*R`, cover,
    depth, frost input, and erosion input, with `N+W` retained as external influx.

## ARCH22 Typed Production-Surface Addendum

### Typed Runtime Surface Authority

1. Covered production kernel interfaces that consume residue-coupled boundary
   payloads must use typed ARCH22 symbol surfaces:
   `HillslopeProductionStateSymbol` and `HillslopeProductionFluxSymbol`.
2. Covered production guard/accessor helper signatures must not accept raw
   `&str` symbol identifiers where typed ARCH22 symbols exist.
3. Typed migration must preserve PL17 and INT10 typed hard-fail posture for
   missing/non-finite/domain-invalid residue-coupled payloads.

### Contract-Derived Migration Vectors

1. Static migration proof: covered residue-coupled production guard accessors
   use typed symbol families, not stringly `&str` symbol parameters.
2. Nominal migration vector: residue-coupled hydrology execution preserves
   deterministic state/flux publication semantics with typed symbols.
3. Failure migration vectors: missing/non-finite/domain-invalid residue-coupled
   symbols still emit typed hard-fail boundary classifications and IDs.

## Authenticated External Forest-litter Boundary Addendum

Let `L` be internally debited CP-GSI02 leaf-off and `N`/`W` authenticated
external needle/fine-woody ground deposition from
`SC-PLANT-001#INV-PLANT-039`. Define `Q=L+N+W`, all in
`kg dry mass m^-2 d^-1`.

For prior surface, interrill-ground, and rill-ground areal states `S`, `I`,
and `R`, same-day other authorized additions `O_*`, common surface decay
factor `f`, and typed management/action operators `A_*`:

```text
S_pre = S + Q + O_s       S_next = A_s(S_pre * f)
I_pre = I + Q + O_i       I_next = A_i(I_pre * f)
R_pre = R + Q + O_r       R_next = A_r(R_pre * f)
```

These are parallel per-unit-area representations. They are not summed as
three global source masses. `Q` appears exactly once inside each recurrence.
`S_next` drives mass-to-depth and frost; `I_next` and `R_next` drive
interrill/rill cover and erosion, with
`G_next=w*I_next+(1-w)*R_next`.

Independent reconstruction must recover each pre-state, decay/action loss,
post-state, weighted ground state, cover, depth, frost input, and erosion
input. Plant-plus-residue open-system closure cancels internal `-L/+L`;
`N+W` remains external influx. Missing or duplicate projection, downstream
re-addition, parallel-state summation, or portrayal of external input as
generated canopy mass hard-fails.

## Native litter custody amendment (v27)

`OPENWEPP_NATIVE_C3_ENTHALPY_V1` separates persistent dry litter material from
litter water/energy. RESIDUE remains sole owner of dry mass, C/N, composition,
depth input `dz_l`, dry density `rho_ld`, dry heat capacity `c_ld`, and declared
optics/emissivity. LSE exclusively owns litter `W,I,H_l,T_l`, vapor exchange,
phase, conductive receipt, and overflow. No ET component, wet store, or water
partition is duplicated into residue; hydrology alone owns liquid drainage
partition and withdrawals. Missing declared litter floor is typed unsupported,
not a zero-residue default. This is native-only; existing residue paths remain.

| ID | Requirement | Guard |
|---|---|---|
| `INV-RESIDUE-025` | Dry-mass state is never used as or silently replenishes litter water/energy state. | `RESIDUE-E-027` |
| `OBL-RESIDUE-P-009` | LSE receipt references preserve tile/basis/lineage and read RESIDUE geometry without mutation. | `RESIDUE-E-027` |

## Binding Exposure Index

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `RESIDUE-NATIVE-V27` | joint authority package | `active` | `flagged-binding-addition` | `INV-RESIDUE-025, OBL-RESIDUE-P-009` | dual review | `dz_l[m],rho_ld[kg m^-3],c_ld[J kg^-1 K^-1]`, optics/emissivity are required caller fields; LSE owns W/I/H. |

This index exposes the retained addendum clauses through existing core bindings
without relocating addendum narrative, changing physics, or asserting lifecycle
promotion. Historical version 26 remains `approved`/`active` at its previously
accepted bounded scope. Version 27 is `in_review`/`draft`; the gap register and
companion holds remain binding.

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `PL17-DECOMPOSITION-RUNTIME-UPDATE` | `SC-RESIDUE-001.md#pl17-decomposition-runtime-update-addendum` | `active` | `maps-to-existing-INV` | `OBL-RESIDUE-P-006, INV-RESIDUE-016, INV-RESIDUE-017, INV-RESIDUE-018, INV-RESIDUE-019` | `none` | Bounded dual review accepted 2026-12-02; exact PL17 selectors, modifiers, decay/pool/event/grazing clauses and vector 20 exposed; INV-RESIDUE-009/019 scoped supersessions remain. |
| `ARCH22-TYPED-PRODUCTION-SURFACE` | `SC-RESIDUE-001.md#arch22-typed-production-surface-addendum` | `active` | `maps-to-existing-INV` | `OBL-RESIDUE-P-007, INV-RESIDUE-016, INV-RESIDUE-017, INV-RESIDUE-018` | `none` | Bounded dual review accepted 2026-12-02; exact typed State/Flux symbols, raw-`&str` prohibition, and vector 21 exposed; no implementation/lifecycle claim. |
| `AUTHENTICATED-EXTERNAL-FOREST-LITTER-BOUNDARY` | `SC-RESIDUE-001.md#authenticated-external-forest-litter-boundary-addendum` | `active` | `maps-to-existing-INV` | `OBL-RESIDUE-P-008, INV-RESIDUE-019, INV-RESIDUE-020, INV-RESIDUE-021, INV-RESIDUE-022` | `none` | Bounded dual review accepted 2026-12-02; exact reconstruction including weighted `G` and all downstream operands is exposed by vector 22; no lifecycle or runtime promotion. |

## Gap Register

| Gap ID | Statement | Impact | Promotability | Evidence |
|---|---|---|---|---|
| GAP-RESIDUE-001 | Comparator vectors for per-pool residue transitions and management-event delta checks are not yet curated as reusable fixtures. | Limits automated acceptance breadth for residue-specific invariant replay. | promotable-with-risk | `[DIRECT][Static]` |
| GAP-RESIDUE-002 | Core daily residue boundary aliases and the selected ET `cv` consumer are concretely bound; management/harvest/standing-identity and non-selected runtime payload aliases remain incomplete. | Symbol continuity is bounded for the admitted daily ET route but provisional across unresolved producer regimes and implementation boundaries. | non-promotable for general residue closure | `[DIRECT][Static] + [Ran] + [INFERENCE][Static]` |
| GAP-RESIDUE-003 | `SC-SED-001`, `SC-HYDRAULICS-001`, and `SC-SUBHYD-001` are authored and registered but remain `in_review`/`draft` with coupled implementation/conformance gaps. | Full erosion/hydrology coupling governance cannot be treated as closed-loop; the condition is companion lifecycle/evidence closure, not absent contract authorship. | non-promotable | `[DIRECT][Static] + [INFERENCE][Static]` |
| GAP-RESIDUE-004 | Rangeland management-option mechanics are delegated to Chapter 8 and not fully restated as residue-specific executable policy tests in this cycle. | Rangeland branch governance is partially documented but not yet comparator-ready. | promotable-with-risk | `[DIRECT][Static] + [INFERENCE][Static]` |

## Revision History

| Date UTC | Version | Author | Change |
|---|---|---|---|
| `2026-12-08` | `27` | `Codex` | Bounded native dry-litter versus LSE water/energy custody; no activation. |
| `2026-12-02` | `26` | `Codex` | Bounded dual-review acceptance clears only the three RESIDUE BEI review gates; all scoped supersessions, implementation, companion, lifecycle, and qualification holds remain. |
| `2026-12-02` | `25` | `Codex` | Correctness repair: exposes exact retained PL17, ARCH22, and authenticated forest-litter clauses through new flagged obligations, guard rows, and vectors; scoped INV-RESIDUE-009/019 supersessions remain. No physical law, runtime, or lifecycle change. |
| `2026-12-02` | `24` | `Codex` | Added the Binding Exposure Index for the retained PL17, ARCH22, and authenticated external forest-litter addenda, mapping every binding clause to existing invariants/obligations. No physical law, runtime, review-gate, or lifecycle change. |
| `2026-12-02` | `23` | `Codex` | R0 lifecycle reconciliation corrects stale alias and companion-authorship gap wording; selected daily ET binding remains bounded and no residue lifecycle promotion follows. |
| `2026-12-01` | `22` | `Codex` | STARTUPGRID01 narrow selected-mode amendment: preserves compatibility's complete `.20 m` residue WCF, while the explicitly selected 9002 default-TILAGE route reconstructs the same current liquid/frozen and porosity operands from exactly its leading `.10/.10 m` cells; all other split geometry remains a hard failure. |
| `2026-11-29` | `21` | `Codex` | Deferred-cut amendment: Chapter 9 §9.2.1/§9.5.4 physically selects one post-FACT standing debit and cohort-1-only ridge/rill credit; ADR-0024 records `decomp.for:695-708`'s repeated temporal-cohort credit as a non-authoritative source defect. |
| `2026-11-29` | `19` | `Codex` | Corrective authority cut: binds liquid `soilw` alias and two-layer WCF, records numerical floors, separates pre-ET management from post-ET harvest callers, reconciles `Cr` as reference-only, and preserves native `S/I/R` ownership without importing cropland FACT/floor behavior. |
| `2026-11-29` | `20` | `Codex` | Corrects the direct operand mapping: baseline raw `.10/.20 m` depth overwrite/tillage makes the flat-WCF integral exactly the first complete normalized direct `.20 m` cell; records complete-cell/frozen-domain guards and excludes a second direct layer, raw management depths, and partial-cell substitutes. |
| `2026-11-29` | `18` | `Codex` | Owner-authorized baseline ET-custody amendment: binds `rmagt`, all area-weighted `rmogt` cohorts, and post-update/pre-ET `cv` timing; excludes submerged/buried/root/cover proxies. In-review pending dual independent review and implementation evidence. |
| `2026-08-08` | `17` | `Codex` | VEGETATION-BOUNDARY-AUTHORITY amendment: established exact-once future vegetation dead-material custody with distinct dry-matter/C/N operands while retaining current litter owners until cutover. |
| `2026-07-20` | `15` | `Codex` | CP-GSI02 review amendment: the first native realization has no fabricated litter and aggregate PL live biomass cannot seed a cold-start leaf-off transfer. |
| `2026-07-28` | `16` | `Codex` | CANOPY-LITTER-SOURCE-AUTHORITY-01 amendment: added `INV-RESIDUE-022` for authenticated external needle/fine-wood influx, exact source-before-decay surface/interrill/rill parallel recurrences, open-system closure, and real depth/frost/cover/erosion consumers. |
| `2026-07-19` | `14` | `Codex` | CP-GSI02 amendment: native GSI leaf-off litter is a same-day exact plant-to-residue transfer before decomposition, cover, depth, and frost; the `jdharv` pending window remains compatibility-only. |
| `2026-07-05` | `13` | `Claude Code` | Codex round-1 corrections: the Cut ground-pool rule fixed to the source-true ADDITION (`decomp.for:689-693`; the rev-12 "Cut does not apply" was source-inaccurate — cut mass joins both ground pools; cut-mass basis labeled as the surface transfer in our standing-mat-free topology); ground-pool seeds + `cf` validated at the decomposition input boundary; the composite `cover_fraction` computed as the `rescov` blend (was still zero-hardcoded despite the package claim). |
| `2026-07-05` | `12` | `Claude Code` | GAP-SED-009 closure amendment: added `INV-RESIDUE-020` — interrill/rill ground-residue pools seeded from the DECLARED IC covers (`init1.for` inverse), evolved by the surface decay law + litter input (+ Burn/Remove/Grazing), covers re-derived daily via the `covcal.for` forward form; `strcov` labeled unmodeled (additive-only). Closes the pathway where erosion covers were hardcoded zero. |
| `2026-05-20` | `0` | `Codex` | Initial canonical stub created by SCI-11 work-package prep. |
| `2026-05-20` | `1` | `Codex` | Full draft authored with Chapter-9 residue authority anchors, invariant/guard map coverage, alias map, obligations, tolerances, and gap register for SCI-11 review cycle. |
| `2026-05-20` | `2` | `Codex` | Post-review amendment pass: added explicit `Cr` variable coverage, replaced mixed-unit rows with explicit unit declarations, and mapped canonical symbols to legacy Chapter-9 variable tokens. |
| `2026-05-20` | `3` | `Codex` | Verification-fix amendment: completed alias-map coverage for `P` stubble-population state and `Wn` rangeland woody biomass symbol. |
| `2026-05-23` | `4` | `Codex` | PL12 amendment: added scheduler decomposition-transition algorithm authority, branch/guard table for PL11 payload consumption, constants table, and PL12 test-vector obligations. |
| `2026-05-23` | `5` | `Codex` | PL13 amendment: added growth-transition branch/reset authority, growth state-domain invariants (`INV-RESIDUE-014/015`), and PL13 growth transition test-vector obligations. |
| `2026-05-23` | `6` | `Codex` | INT10 amendment: added coupled replay lane-order authority (`decomp -> growth -> watbal`), explicit branch/guard and invariant coverage (`INV-RESIDUE-016`), and INT10 ordering/state-transfer test-vector obligations. |
| `2026-05-23` | `7` | `Codex` | PL16 amendment: aligned growth transition authority to reset-only (`planting/harvest/stop`) plus equation-driven non-reset payload behavior, added explicit PL16 growth-equation guard branch, and updated PL16-oriented test-vector obligations/failure posture. |
| `2026-05-23` | `8` | `Codex` | PL17 amendment: added decomposition equation/update addendum with legacy-aligned environmental factors and decay forms, introduced decomposition payload equation-updated seed-pool authority and event-transfer update obligations, added `INV-RESIDUE-017/018` plus guard-map rows, and expanded PL17 test-vector obligations for decomposition kinetics and required-symbol failure posture. |
| `2026-05-23` | `9` | `Codex` | ARCH22 amendment: added typed production-surface authority requiring residue-coupled production interfaces to consume boundary symbols via ARCH22 typed symbol families while preserving PL17/INT10 typed failure semantics under migration. |
| `2026-05-25` | `10` | `Codex` | MOFE11 amendment: added legacy `oratea/orater` domain authority (`infile.for` direct read + `decomp.for` exponential usage), revised PL17 required-symbol domain semantics to allow zero-valued no-decay constants, and updated guard/test vectors to typed-reject negative decomposition-rate constants. |
| `2026-06-29` | `11` | `Codex` | FROST RESIDUE-COVER IMPLEMENTATION amendment: added dynamic frost-residue boundary authority (`INV-RESIDUE-019`), Phase-0 evidence that current `Dec_*` residue mass is flat under zero-rate/no-input fixtures, required senescence/litter input into the surface-residue pool, bound `residue_depth_m` to current surface-residue mass through legacy `res_dp`-lineage conversion, added the narrow `k=0.5 yr^-1` forest-litter turnover fallback plus fall litter-drop publication window ending on the management fall date for recurring seasonal litter with zero `oratea`, recorded the fixed management-date anchor as a known limitation until the physical frost/daylength phenology backlog lands, and required real frost consumers to read the dynamic depth rather than the t0 seed. |
