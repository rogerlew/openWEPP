---
contract_id: SC-SOIL-001
title: Soil State and Erodibility Process Contract
status: in_review
maturity: draft
owner: openWEPP maintainers + hydrology reviewer
contract_version: 31
producer_scope:
  - Soil-state evolution surfaces (roughness, ridge state, bulk density, porosity)
  - Infiltration-facing conductivity parameter surfaces (effective and saturated conductivity)
  - Erodibility and critical-shear parameter surfaces consumed by hillslope erosion routines
consumer_scope:
  - Runoff/infiltration consumers requiring valid roughness and conductivity semantics
  - Percolation and water-balance consumers requiring conductivity and storage-domain consistency
  - Erosion/hydraulics consumers requiring valid interrill/rill erodibility and shear-threshold surfaces
evidence_level: Static
last_reviewed: 2026-12-08
supersedes: []
superseded_by: []
---

# SC-SOIL-001 Soil State and Erodibility Process Contract

Status: `in_review`
Maturity: `draft`
Evidence mode: `Static`

## Purpose

Define top-down scientific authority for soil-state evolution and soil erodibility
semantics in openWEPP, including hydrology-facing conductivity behavior and
erosion-facing detachment-threshold behavior.

## Scientific Scope

In scope:
- Soil random roughness and ridge-height evolution after tillage and rainfall. `[DIRECT][Static]`
- Bulk-density, porosity, and conductivity update semantics that drive hydrology/percolation pathways. `[DIRECT][Static] + [INFERENCE][Static]`
- Interrill/rill erodibility and critical shear parameter semantics and temporal adjustments. `[DIRECT][Static]`
- Coupled boundary obligations for runoff partition, percolation, snow/freeze, and hillslope erosion consumers. `[DIRECT][Static] + [INFERENCE][Static]`

Out of scope:
- Kernel implementation details and Rust API naming. `[INFERENCE][Static]`
- Channel/watershed sediment-routing mechanics owned by channel/watershed contracts. `[INFERENCE][Static]`
- Plant-growth and residue-decomposition internals except for soil-parameter coupling inputs they provide. `[INFERENCE][Static]`

## Authority Anchors

| Anchor ID | Source anchor | Contract use | Evidence |
|---|---|---|---|
| REF-SOIL-CH7-INTRO | `references/50201000/chap7.pdf` §7.2.1-§7.2.2 | Declares the core soil-state and erodibility variables and their role in infiltration, runoff, and detachment. | `[DIRECT][Static]` |
| REF-SOIL-CH7-RR | `references/50201000/chap7.pdf` §7.5 Eq. [7.5.1]-[7.5.5] | Random roughness initialization/decay and roughness-driven critical-shear adjustment. | `[DIRECT][Static]` |
| REF-SOIL-CH7-RH | `references/50201000/chap7.pdf` §7.6 Eq. [7.6.1] | Ridge-height decay and explicit ridge-floor behavior for defined ridge-furrow systems. | `[DIRECT][Static]` |
| REF-SOIL-CH7-BD | `references/50201000/chap7.pdf` §7.7 Eq. [7.7.1]-[7.7.14] | Bulk-density updates from tillage, rainfall consolidation, and weathering consolidation. | `[DIRECT][Static]` |
| REF-SOIL-CH7-POR | `references/50201000/chap7.pdf` §7.8 Eq. [7.8.1]-[7.8.5] | Total/effective porosity and coarse-fragment/entrapped-air adjustments used in soil-water storage properties. | `[DIRECT][Static]` |
| REF-SOIL-CH7-KE | `references/50201000/chap7.pdf` §7.9 Eq. [7.9.1]-[7.9.22] | Effective/saturated conductivity semantics, temporal adjustment branches, and frozen-soil conductivity adjustment. | `[DIRECT][Static]` |
| REF-SOIL-CH7-KI | `references/50201000/chap7.pdf` §7.10 Eq. [7.10.1]-[7.10.15], Table 7.10.1, Table 7.10.4 | Baseline and adjusted interrill erodibility semantics and suggested domain limits for cropland/rangeland. | `[DIRECT][Static]` |
| REF-SOIL-CH7-KRTAU | `references/50201000/chap7.pdf` §7.11 Eq. [7.11.1]-[7.11.18], Table 7.10.1, Table 7.10.4 | Baseline and adjusted rill erodibility/critical shear semantics and suggested domain limits. | `[DIRECT][Static]` |
| REF-SOIL-CH4-DEPSTOR | `references/50201000/chap4.pdf` §4.3 Eq. [4.3.3]-[4.3.4] | Runoff partition consumes soil random roughness (`rr`) through maximum depression storage relation. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-SOIL-CH5-PERC | `references/50201000/chap5.pdf` §5.4 Eq. [5.4.3]-[5.4.4] | Percolation uses saturated/adjusted conductivity (`Ksi`, `Ksai`) semantics tied to Chapter-7 soil parameterization. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-SOIL-LEGACY-WB11 | `/workdir/wepp-forest_260430_baseline/src/watbal.for:960-967` (`dac3c950d8b16cc73774bf5ce2e7e11f80baac70`) | Baseline layer-storage to aggregate-water lineage authority (`st(i)`/`soilw(i)`/`watcon`) consumed by ET/soil-water closure surfaces. | `[DIRECT][Static]` |
| REF-SOIL-CH11-ERODE | `references/50201000/chap11.pdf` §11.2 Eq. [11.2.3], §11.3 Eq. [11.3.7]-[11.3.10] | Hillslope erosion equations consume adjusted interrill/rill erodibility and critical shear parameters. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-SOIL-CH7-FT | `references/50201000/chap7.pdf` §7.10.2.6, §7.11.2.4, §7.11.3.3 + `references/50201000/chap3.pdf` intro context | Freeze-thaw state and cycles influence soil erodibility and conductivity adjustments. | `[DIRECT][Static] + [INFERENCE][Static]` |
| REF-SOIL-LEGACY-SAXPAR-FRSOIL | `/workdir/wepp-forest_260430_baseline/src/saxpar.for:55-145`, `saxfun.for:61-140`, `frsoil.for:77-148`, `getfreezecond.for:36-67`, and `input.for:610,627-629`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` | Baseline-authoritative Saxton-Rawls parameterization, normalized organic matter, unsaturated conductivity, fine-layer aggregation, and plant-type coefficient selection. | `[DIRECT][Static]` |
| REF-SOIL-LEGACY-STARTUP-GRID | `/workdir/wepp-forest_260430_baseline/src/input.for:600-604,610-629,684-930,946-952`, `tilage.for:249-250,519-667`, `scon.for:165-166,394-395,501-505`, and `contin.for:438-505`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` | INPUT normalization/default depths/version conductivity floors, post-TILAGE startup grid, SCON thickness-sensitive correction and estimation selector, and startup ordering. | `[DIRECT][Static]` |
| REF-SOIL-PHYS-BOUNDS | Physical/common-sense invariant class | Non-negative depths/rates, bounded porosity fractions, and finite parameter domains. | `[INFERENCE][Static]` |

## Variables and Units (Externally Relevant)

| Symbol | Units | Meaning | Producer | Consumer |
|---|---|---|---|---|
| `RRi`, `RRt`, `RRo`, `Tds`, `Rc`, `Cbr` | `m`, `m`, `m`, `fraction`, `m`, `fraction` | Random-roughness initialization/decay state and tillage/rainfall modifiers from Eq. [7.5.1]-[7.5.3]. | soil state updater | runoff partition + shear adjustment pathways |
| `RHt`, `RHo`, `RINT` | `m`, `m`, `m` | Ridge-height state, post-tillage ridge height, and ridge spacing from §7.6 and Table 7.5.1. | soil state updater | runoff partition microrelief semantics |
| `ρt`, `ρc`, `Δρrf`, `Δρwt`, `daycnt` | `kg m^-3`, `kg m^-3`, `kg m^-3`, `kg m^-3`, `d` | Bulk-density state and consolidation increments from Eq. [7.7.1]-[7.7.14]. | soil state updater | infiltration/percolation parameter surfaces |
| `φt`, `Fa`, `Fcf`, `φe` | `fraction`, `fraction`, `fraction`, `fraction` | Total porosity and adjusted effective porosity from Eq. [7.8.1]-[7.8.5]. | soil state updater | soil-water storage parameterization |
| `Kb`, `Kec`, `Ke` | `mm h^-1` | Baseline, constant-input, and event-effective conductivity semantics from §7.9 branch modes. | soil conductivity pathway | runoff infiltration pathway |
| `Ksi`, `Ksai`, `Bi` | `m s^-1`, `m s^-1`, `fraction` | Saturated and adjusted layer conductivity surfaces used by percolation Eq. [5.4.3]-[5.4.4]. | soil/percolation coupling pathway | percolation routing |
| `saxwp`, `saxfc`, `saxpor`, `saxA`, `saxB`, `saxks`, `varsm`, `ssc`, `sscv` | `m^3 m^-3`, `m^3 m^-3`, `m^3 m^-3`, `kPa`, `dimensionless`, `m s^-1`, `m^3 m^-3`, `m s^-1`, `m s^-1` | Baseline Saxton-Rawls parameter and frozen-conductivity producer surfaces; `ssc` is arithmetic and `sscv` conditional harmonic. | pre-WINTER frozen-hydraulic producer | INFPAR/restricted-layer conductivity selection |
| `Kib`, `Kiadj` | `kg s m^-4`, `kg s m^-4` | Baseline and adjusted interrill erodibility from Eq. [7.10.1]-[7.10.15]. | soil erodibility pathway | hillslope erosion interrill delivery |
| `Krb`, `Kradj` | `s m^-1`, `s m^-1` | Baseline and adjusted rill erodibility from Eq. [7.11.1]-[7.11.11]. | soil erodibility pathway | hillslope erosion rill detachment |
| `τcb`, `τcadj` | `Pa`, `Pa` | Baseline and adjusted critical hydraulic shear from Eq. [7.11.2], [7.11.4], [7.11.12]-[7.11.16]. | soil erodibility pathway | hillslope erosion detachment threshold |
| `Ψsurf`, `cycles` | `kPa`, `count` | Surface-soil matric potential and freeze-thaw cycle count controlling freeze-thaw adjustment factors. | snow/freeze + soil coupling pathway | erodibility and conductivity adjustments |
| `rr`, `So`, `Sd` | `m`, `m m^-1`, `m` | Roughness/slope/depression-storage relation consumed by runoff partition Eq. [4.3.4]. | soil + topography boundary | runoff partition depression-storage branch |
| `Kiadj`, `Kradj`, `τcadj`, `Di`, `Df` | mixed | Soil erodibility outputs entering erosion continuity and detachment equations (Eq. [11.2.1]-[11.2.3], [11.3.10]). | soil boundary publisher | erosion continuity routines |
| `ProfileDepth` | `mm` | Full-profile depth publication aggregate from the normalized corrected-layer grid. | WB13 profile projection | WAT/profile closure consumers |
| `dg` | `m` | Per-layer thickness. Generic corrected-parser aliases retain parser/corrected provenance; unqualified WB11/WB18/WB19 consumers use only the normalized hydrology grid. | soil projection | constitutive and hydrology seed consumers |
| `solthk` | `m` | Cumulative depth to the layer lower boundary; `dg` is the distinct layer thickness. | soil parser projection | corrected-layer diagnostics and constitutive consumers |
| `thetdr` | `m^3 m^-3` | Per-layer wilting-point volumetric water content. | corrected soil projection | constitutive and profile-storage consumers |
| `thetfc` | `m^3 m^-3` | Per-layer field-capacity volumetric water content. | corrected soil projection | constitutive and profile-storage consumers |
| `por` | `m^3 m^-3` | Per-layer total porosity. | corrected soil projection | storage-capacity and constitutive consumers |
| `ssc` | `m s^-1` | Per-layer saturated hydraulic conductivity. | soil projection | percolation and conductivity consumers |
| `nsl` | `count` | Soil-layer count. | soil projection | WB11/WB19 and OFE-qualified layer consumers |
| `sat` | `dimensionless` | Soil saturation-state/control scalar. | soil projection | OFE-qualified soil consumers |

## Invariants

| Invariant ID | Statement | Severity | Authority | Evidence |
|---|---|---|---|---|
| INV-SOIL-001 | Random-roughness update invariant: post-tillage and post-rainfall roughness updates must follow Eq. [7.5.1]-[7.5.3], with explicit branch inputs (`Tds`, `Rc`, `Cbr`) and non-negative emitted roughness states. | hard-fail | REF-SOIL-CH7-RR, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-002 | Ridge-state invariant: ridge-height updates follow Eq. [7.6.1], and when a ridge-furrow system is classified by §7.6 criteria (`RH after tillage >= 0.1 m` and `0.6 <= RINT <= 1.4 m`), emitted `RHt` cannot decay below `0.1 m`. | hard-fail | REF-SOIL-CH7-RH, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-003 | Bulk-density sequencing invariant: tillage, rainfall-consolidation, and weathering-consolidation pathways must follow Eq. [7.7.1]-[7.7.14] with explicit ordering and finite density states; negative or non-finite densities are invalid. | hard-fail | REF-SOIL-CH7-BD, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-004 | Porosity-domain invariant: porosity relations from Eq. [7.8.1]-[7.8.5] must preserve bounded fraction domains (`0 <= φt, Fa, Fcf, φe <= 1` within tolerance) and explicit dependence on bulk-density/coarse-fragment terms. | hard-fail | REF-SOIL-CH7-POR, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-005 | Conductivity-mode invariant: conductivity mode selection (`Kb`-adjusted vs constant `Kec`) must be explicit and consistent with the declared mode flag semantics in §7.9; mixed/implicit mode use is invalid. | hard-fail | REF-SOIL-CH7-KE | `[DIRECT][Static]` |
| INV-SOIL-006 | Frozen-soil conductivity invariant: for the baseline-authoritative `FRSOIL` regime, each fine layer is either unfrozen (`slks = sscunf`) or uses `SAXFUN` at `varsm = saxpor - slsic/vardp`. The `kf*sscunf` floor applies directly only for `varsm <= 0.01`; otherwise it applies only when `sscunf > 1e-12` and `SAXFUN_K/sscunf < kf`. `ssc` is the thickness-weighted arithmetic mean and `sscv` is the conditional harmonic aggregate. In particular, neither `ssc <= sscunf` nor `sscv <= ssc` is an invariant: the pinned routine does not impose either upper cap, and it omits a fine contribution from the harmonic denominator whenever `abs(slks) <= 1e-12`. Invalid rather than merely surprising domains hard-fail. | hard-fail | REF-SOIL-CH7-KE, REF-SOIL-CH7-FT, REF-SOIL-LEGACY-SAXPAR-FRSOIL, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-007 | Interrill-erodibility invariant: interrill baseline/adjusted erodibility relations (Eq. [7.10.1]-[7.10.15]) must be applied with explicit adjustment-factor composition and bounded, non-negative outputs within declared cropland/rangeland limit policy. | hard-fail | REF-SOIL-CH7-KI, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-008 | Rill-erodibility/shear invariant: rill erodibility and critical shear updates (Eq. [7.11.1]-[7.11.18]) must preserve valid threshold semantics (`τcadj > 0`) and explicit factorized update branches; undefined or negative threshold outputs are invalid. | hard-fail | REF-SOIL-CH7-KRTAU, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-009 | Runoff-coupling invariant: roughness and conductivity boundary payloads consumed by runoff partition (`rr`, `Ke`, and derived `Sd` pathway) must remain unit-consistent with Chapter-4 equations and branch semantics. | hard-fail | REF-SOIL-CH4-DEPSTOR, REF-SOIL-CH7-RR, REF-SOIL-CH7-KE | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-010 | Erosion-coupling invariant: soil erodibility/shear boundary payloads (`Kiadj`, `Kradj`, `τcadj`) must be emitted with units/sign conventions compatible with Chapter-11 continuity/detachment equations. | hard-fail | REF-SOIL-CH11-ERODE, REF-SOIL-CH7-KI, REF-SOIL-CH7-KRTAU | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-011 | Update-order invariant: daily soil-state updates must retain explicit ordering across disturbance, consolidation/weathering, and freeze-thaw adjustments; no silent reordering is permitted. | hard-fail | REF-SOIL-CH7-INTRO, REF-SOIL-CH7-BD, REF-SOIL-CH7-KI, REF-SOIL-CH7-KRTAU | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-012 | Governance-range invariant: when empirical equations are used outside cited calibration ranges or suggested limits, outputs are non-promotable unless explicitly labeled and dispositioned with risk rationale. | governance-fail | REF-SOIL-CH7-KI, REF-SOIL-CH7-KRTAU, REF-SOIL-CH7-KE | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-013 | SIMIMPL21 soil-water alias-lineage invariant: ET/soil-water closure surfaces must preserve deterministic alias continuity from layer storage (`st(i)` / `Θi`) to aggregate publication lineage (`watcon`, `Total-Soil`, `SoilWaterTotal`) without projection-side surrogate reconstruction. | hard-fail | REF-SOIL-LEGACY-WB11, REF-SOIL-CH5-PERC, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-014 | AUTH03 constitutive FC/WP invariant: authoritative layer constitutive symbols must satisfy `por_i >= thetfc_i(-33kPa) >= thetdr_i(-1500kPa) >= 0` for every emitted layer interval, and profile aggregates (`Σ thetfc_i*dg_i`, `Σ thetdr_i*dg_i`) must remain finite and non-negative. | hard-fail | REF-SOIL-CH7-POR, REF-SOIL-CH7-INTRO, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-015 | HPHYS0254 normalized WB11 seed-grid invariant: hydrology-owned WB11/WB18/WB19 seed aliases must be emitted on the baseline-normalized corrected-layer grid used by `wb13_profile_depth_mm`/`wb13_profile_porosity_cap_mm`; parser-depth tail truncation or scalar tail compensation outside `st(i)` layer state is invalid, while generic constitutive `thetfc_####`/`thetdr_####` symbols retain AUTH03/AUTH05 authority. | hard-fail | REF-SOIL-LEGACY-WB11, REF-SOIL-CH7-POR, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-016 | HPHYS0255 MOFE storage-scope invariant: multi-OFE soil projection must preserve OFE-qualified parser/corrected-layer provenance (`ofeN_*`) separately from unqualified WB11/WB18/WB19 hydrology seed aliases. Unqualified hydrology aliases describe the active single WB11 runtime storage state until a future per-OFE hydrology-state migration promotes OFE-qualified dynamic state vectors. | hard-fail | REF-SOIL-LEGACY-WB11, REF-SOIL-CH7-POR, SC-WATBAL-001#INV-WATBAL-042 | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-017 | FQ1 corrected parser-layer coverage invariant: when a valid parser soil profile extends deeper than the baseline-normalized corrected-layer grid, parser-layer diagnostic/constitutive corrected symbols must extend the deepest normalized corrected interval to the parser profile bottom using that deepest corrected lineage. The normalized WB11/WB18/WB19 hydrology seed grid remains governed by `INV-SOIL-015`; missing, non-finite, or nonmonotone parser layers remain typed fail-closed states. | hard-fail | REF-SOIL-LEGACY-WB11, REF-SOIL-CH7-POR, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static] + [INFERENCE][Static]` |
| INV-SOIL-018 | Startup source-grid versus simulation-grid invariant: `INV-SOIL-015` remains the immutable INPUT-normalized source grid. For the admitted baseline-IDAT, single-OFE, default-initial-tillage route only, each source record retains its authoritative `dg=0.2 m` operand and cumulative bottom. All cumulative bottoms and the preceding bottom (initially 0 m) must be finite and strictly ordered. They are contiguous under only canonical binary accumulation: `abs(bottom_i-(bottom_(i-1)+dg_i)) <= 16 ulps(max(abs(bottom_i),abs(bottom_(i-1)),dg_i))`; For finite nonnegative binary64 magnitude x, `ulp(x)=2^-1074 m` at zero or subnormal magnitude, and `ulp(x)=2^(e-52) m` for a normal value with unbiased binary exponent e (including the largest finite exponent). The comparison requires finite operands and finite computed bound before comparison. This is a floating-representation bound in m, not a physical-depth normalization or a 0.001 m acceptance. Preserve admitted source cumulative bottom coordinates verbatim: simulation layer 2 retains source bottom 1, and each appended interval retains its own source bottom; do not recompute or snap those coordinates. `TILAGE` then replaces the first such interval by two simulation intervals `dg=(0.1,0.1) m`, copying its raw normalized properties (`sand`, `clay`, normalized `orgmat`, `thetfc`, `thetdr`, `rfg`, `cec`, `bd`, `ssc`); it appends source intervals 2..N in index order with their existing `dg`. Thus output cardinality is N+1 and the p313 1.2 m source vector is the particular seven-layer `[0.1,0.1,0.2,0.2,0.2,0.2,0.2] m` result, not a universal layer count. This post-TILAGE simulation grid is the only input to `SCON`: in particular `cecc=cec-orgmat*(142+170*dg)` (with `dg` in m) is evaluated after the split, before initial hydrology/frost stores are seeded, in `CONTIN` ordering. Retain source and simulation provenance separately; splitting corrected/evolved state, a conductivity-only shadow, fixture-name branch, or silent defaulting of nondefault startup management is invalid. Parsed `ksflag` remains the dispatch control except where SCON selects conductivity estimation: `solwpv>=2006` with `ssc*3.6e6<=0.00000010801 mm h^-1`, or `solwpv<2006` with `ssc*3.6e6<0.0701 mm h^-1`; for a selected top-two cropland layer it then sets `ksflag=1` after estimating/flooring the result. The `.2 mm h^-1` floor is not a selection predicate. If the selected branch cannot be represented, the route hard-fails as unsupported. | hard-fail | REF-SOIL-LEGACY-STARTUP-GRID, REF-SOIL-LEGACY-WB11, REF-SOIL-PHYS-BOUNDS | `[DIRECT][Static]` |

## Invariant Guard Map

| Invariant ID | Guard class | Enforcement path | Failure behavior | Gate impact | Evidence |
|---|---|---|---|---|---|
| `INV-SOIL-001` | runtime | Roughness state updater | Typed hard error on invalid roughness branch/domain state | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-002` | runtime | Ridge-state updater | Typed hard error when ridge-floor rule or decay branch is violated | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-003` | runtime | Bulk-density update sequencer | Typed hard error on non-finite/negative density or invalid update ordering | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-004` | runtime | Porosity calculator | Typed hard error on out-of-domain porosity fractions or malformed adjustment terms | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-005` | runtime | Conductivity mode selector/validator | Typed hard error on inconsistent `Kb`/`Kec` mode semantics | Tier-A gate | `[DIRECT][Static]` |
| `INV-SOIL-006` | runtime | Frozen-soil conductivity branch | Typed hard error on invalid input/fine-state/geometry or Saxton logarithm/power domain; no unproved frozen-vs-unfrozen or harmonic-vs-arithmetic clamp | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-007` | runtime | Interrill erodibility updater | Typed hard error on invalid adjustment-factor composition or out-of-domain erodibility | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-008` | runtime | Rill erodibility/critical shear updater | Typed hard error on invalid threshold/erodibility state | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-009` | runtime | Soil-to-runoff boundary payload validator | Typed hard error on units/sign/missing-field mismatch for runoff consumers | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-010` | runtime | Soil-to-erosion boundary payload validator | Typed hard error on malformed erodibility/shear payload semantics | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-011` | runtime | Cross-driver soil update-order validator | Typed hard error on silent branch reordering across daily update drivers | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-012` | governance | Review/disposition/promotion checklist | Promotion `HOLD` when range-exceedance labels/rationale are missing | Governance gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-013` | runtime + governance | Soil layer-to-aggregate alias-lineage validator for ET/soil-water publication surfaces | Typed hard error / explicit `HOLD` when layer storage aliases and aggregate lineage cannot be traced from runtime-owned state | SIMIMPL soil-water lineage gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-014` | runtime + governance | Constitutive layer-domain validator for FC/WP symbols and profile aggregates | Typed hard error / explicit `HOLD` when `por_i >= thetfc_i >= thetdr_i >= 0` or aggregate finite/non-negative closure is violated | AUTH03 Level-4 constitutive gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-015` | runtime + governance | Soil runtime projection validator for normalized WB11 hydrology seed cardinality/depth and corrected threshold aliases | Typed hard error / explicit `HOLD` when emitted hydrology seed aliases do not span normalized profile depth or use parser-depth fallback under normalized lineage availability | HPHYS0254 WB11 seed-grid closure gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-016` | runtime + governance | MOFE soil projection validator separating OFE-qualified parser provenance from active unqualified WB11 hydrology state | Typed hard error / explicit `HOLD` when OFE-qualified diagnostic symbols overwrite active hydrology aliases or when unqualified storage is silently treated as area-weighted static MOFE storage | HPHYS0255 MOFE storage projection gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-017` | runtime + governance | Corrected parser-layer coverage validator extending the deepest normalized corrected lineage to a valid parser-profile bottom while leaving the hydrology seed grid unchanged | Typed hard error / explicit `HOLD` for missing normalized lineage, non-finite/nonpositive thickness, nonmonotone depth, or relaxed parser-depth coverage | FQ1 corrected parser-layer coverage gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| `INV-SOIL-018` | runtime + governance | Baseline-IDAT single-OFE default-startup grid projection validator | Typed hard error / explicit `HOLD` for nonuniform/noncontiguous 0.2 m source geometry, missing raw normalized operands, unsupported startup tillage, an unrepresented SCON estimation selection (`solwpv`/SSC threshold and land-use branch), or any SCON/store publication before simulation-grid projection | frozen-startup projection gate | `[DIRECT][Static]` |

## Symbol Alias Map

Canonical symbols in this contract use Chapter-7 and Chapter-11 WEPP notation.
Concrete runtime mappings are recorded below where established; identity aliases
remain only for Chapter-7 surfaces whose non-hydrology runtime mapping is still
pending under `GAP-SOIL-002`.

| Canonical symbol | Boundary/API name | Scope | Units check | Evidence |
|---|---|---|---|---|
| `RRi`, `RRt`, `RRo`, `Tds`, `Rc`, `Cbr` | identity names | roughness-update state surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `RHt`, `RHo`, `RINT` | identity names | ridge-state surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `ρt`, `ρc`, `Δρrf`, `Δρwt`, `daycnt` | identity names | bulk-density state and consolidation surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `φt`, `Fa`, `Fcf`, `φe` | identity names | porosity and storage-parameter surfaces | fraction semantics preserved | `[DIRECT][Static]` |
| `Kb`, `Kec`, `Ke` | identity names | effective-conductivity mode surfaces | `mm h^-1` preserved | `[DIRECT][Static]` |
| `Ksi`, `Ksai`, `Bi` | identity names | per-layer conductivity surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `st(i)` / `Θi` | `wb18_perc_theta_####` | ET/soil-water layer-storage coupling surface | `m` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `watcon` lineage | `wb11_soil_water` -> `Total-Soil` / `SoilWaterTotal` | aggregate soil-water publication lineage surface | runtime `m` -> publication `mm` with declared conversion | `[DIRECT][Static] + [INFERENCE][Static]` |
| `FSa`, `Fθ`, `θf`, `θfc`, `Kfrozen` | identity names | frozen-soil conductivity adjustment surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `Kib`, `Kiadj`, `Krb`, `Kradj` | identity names | erodibility state surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `τcb`, `τcadj` | identity names | critical-shear threshold baseline/adjusted surfaces | `Pa` preserved | `[DIRECT][Static]` |
| `Ψsurf`, `cycles` | identity names | freeze-thaw control surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `rr`, `So`, `Sd` | identity names | runoff-coupling roughness/depression-storage surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `Di`, `Df` | identity names | erosion continuity coupling surfaces | chapter-declared units preserved | `[DIRECT][Static]` |
| `ProfileDepth` | `ProfileDepth`; `hillslope_wat.ProfileDepth`; `wb13_profile_depth_mm`; `hillslope_wat.ProfileDepth:mm` | normalized WB13/WAT profile-depth publication | `mm` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `dg` | `dg_{idx4}`; `ofe{ofe}_dg_{idx4}` | corrected-parser per-layer thickness; OFE-qualified provenance remains distinct from the normalized hydrology seed grid | `m` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `solthk` | `solthk_{idx4}`; `ofe{ofe}_solthk`; `ofe{ofe}_solthk_{idx4}` | parsed/corrected cumulative lower-bound depth provenance; `dg` remains the distinct per-layer thickness surface | `m` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `thetdr` | `thetdr_{idx4}`; `ofe{ofe}_thetdr_{idx4}` | corrected-parser wilting-point provenance | `m^3 m^-3` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `thetfc` | `thetfc_{idx4}`; `ofe{ofe}_thetfc_{idx4}` | corrected-parser field-capacity provenance | `m^3 m^-3` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `por` | `por_{idx4}`; `ofe{ofe}_por_{idx4}` | corrected-parser porosity provenance | `m^3 m^-3` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `ssc` | `ssc_{idx4}`; `ofe{ofe}_ssc_{idx4}` | corrected-parser saturated-conductivity provenance | `m s^-1` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `nsl` | `wb11_nsl`; `wb19_nsl`; `ofe{ofe}_nsl` | normalized hydrology layer count (`wb11`/`wb19`) and OFE-qualified parser provenance | `count` preserved | `[DIRECT][Static] + [INFERENCE][Static]` |
| `sat` | `TypedSoilWb11RuntimeProjection.sat`; `ofe{ofe}_sat` | primary-OFE initial-storage/profile saturation control and OFE-qualified provenance | `dimensionless` preserved; it is not a corrected-layer overlap output | `[DIRECT][Static] + [INFERENCE][Static]` |

## Allowed Degenerate States

| Degenerate state | Allowed condition | Rationale | Evidence |
|---|---|---|---|
| No-disturbance day | `Tds = 0` and roughness/bulk-density updates proceed through non-tillage branches only. | Disturbance term explicitly scales tillage effects in Eq. [7.5.1] and Eq. [7.7.1]. | `[DIRECT][Static]` |
| Fully satisfied freeze-cycle cap state | `cycles > 10` and freeze-thaw cycle factor uses capped constant value (`acyc = 1.31`). | Explicit cycle-cap behavior in Eq. [7.10.12] text. | `[DIRECT][Static]` |
| Frozen-layer partial-thickness state | Only a fraction of layer thickness is frozen, and weighted frozen/unfrozen conductivity is used. | Explicit weighted-thickness conductivity rule in §7.9.7. | `[DIRECT][Static] + [INFERENCE][Static]` |
| Zero-rill-detachment threshold crossing | `τf <= τc`, giving zero rill detachment despite nonzero runoff. | Explicit threshold behavior in Eq. [11.2.3] narrative. | `[DIRECT][Static] + [INFERENCE][Static]` |
| Low-event depression retention state | Event rainfall excess does not exceed `Sd`, yielding no routed runoff while storage infiltrates. | Explicit depression-storage condition in Eq. [4.3.3] and related text. | `[DIRECT][Static] + [INFERENCE][Static]` |

## Invalid States

- Negative roughness/ridge-height or non-finite roughness/bulk-density states emitted by soil updates. `[DIRECT][Static] + [INFERENCE][Static]`
- Out-of-domain porosity fractions (`φt`, `Fa`, `Fcf`, `φe`) beyond tolerance. `[DIRECT][Static] + [INFERENCE][Static]`
- Mixed or contradictory conductivity mode semantics (`Kb`-adjusted and constant `Kec` behavior simultaneously active). `[DIRECT][Static] + [INFERENCE][Static]`
- Frozen conductivity branch with missing/invalid fine state, geometry, crop/root factor, or Saxton logarithm/power domain; neither `frozen <= unfrozen` nor harmonic `<=` arithmetic is an inferred validity bound. `[DIRECT][Static] + [INFERENCE][Static]`
- Negative or non-finite adjusted erodibility/shear outputs used in erosion coupling (`Kiadj`, `Kradj`, `τcadj`). `[DIRECT][Static] + [INFERENCE][Static]`
- Missing required soil boundary fields for runoff or erosion consumers. `[DIRECT][Static] + [INFERENCE][Static]`
- Silent reordering of disturbance/consolidation/freeze-thaw update paths. `[DIRECT][Static] + [INFERENCE][Static]`

## Producer Obligations

- OBL-SOIL-P-001: Emit soil-state and erodibility surfaces using canonical symbols and declared units. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-002: Apply Eq. [7.5.*], [7.6.*], [7.7.*], [7.9.*], [7.10.*], and [7.11.*] branch logic explicitly; no implicit fallbacks. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-003: Propagate invariant failures as typed errors; do not silently clamp materially invalid states. `[INFERENCE][Static]`
- OBL-SOIL-P-004: Publish coupling-ready payloads for runoff/percolation/erosion domains with explicit unit/sign semantics. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-005: Preserve ET/soil-water alias-lineage surfaces (`st(i)`/`Θi` to `watcon` to WB13 aggregates) so downstream publication closure checks remain layer-authoritative. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-006: For the standard frost regime selected by `SC-SNOWFREEZE-001#INV-SNOWFREEZE-009`, preserve immutable parsed/default controls `wintRed`, `fineTop`, `fineBot`, `ksnowf`, `kresf`, `ksoilf`, `kfactor1`, `kfactor2`, `kfactor3`, and `frost_file_present`, plus runtime `dfrost`, `dthaw`, `nft`, `ws_frz`, `infcap_frz` and soil `ssc`/`sscv`/`Ke`/`Ksi`/`Ksai`. Require finite `dfrost`/`dthaw` within profile depth, non-negative finite `nft` (count), `ws_frz` (m), and `infcap_frz` (m s^-1); frozen-output upper bounds are governed only by `INV-SOIL-006`/`OBL-SOIL-P-020`, not a scalar `infcap_frz <= ssc` proxy. `Ke` remains the distinct effective-conductivity surface. Standard-mode file absence alone is not an inactive selector, snow alone is not a frost trigger, and nonstandard modes retain their own activation authority. Missing, non-finite, or out-of-domain active-coupling surfaces hard-fail; retained active/missing/non-finite/domain vectors apply. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-020: Baseline frozen-hydraulic producer and custody. At the pre-`WINTER` seam retain the ordered normalized layers and their exact carried fine state; each record binds `layer_index`, normalized `sand`, `clay`, `orgmat=min(raw_orgmat_percent,10)/100` (fraction, applied before normalized-layer thickness weighting; pinned `input.for:610,627-629,791-792,872-873`), `dg` (m), unfrozen `sscunf` (m s^-1), and ordered `fgfrst`, `slfsd` (m), `slsic` (m), `slsw` (m3 m^-3), `sltime` (s). `SAXPAR` uses `sw1500=-.024sand+.487clay+.006om+.005sand*om-.013clay*om+.068sand*clay+.031`; `sw33=-.251sand+.195clay+.011om+.006sand*om-.027clay*om+.452sand*clay+.299`; `sws33=.278sand+.034clay+.022om-.018sand*om-.027clay*om-.584sand*clay+.078`; `spaen=-21.67sand-27.93clay-81.97s33+71.12sand*s33+8.29clay*s33+14.05sand*clay+27.16`; then `saxwp=1.14sw1500-.02`, `saxfc=sw33+1.283sw33^2-.374sw33-.015`, `s33=1.636sws33-.107`, `saxenp=spaen+.02spaen^2-.113spaen-.70`, `saxpor=saxfc+s33-.097sand+.043`, `saxB=(ln1500-ln33)/(ln saxfc-ln_tsaxwp)` where `ln_tsaxwp=ln(saxwp)` if `saxwp>0`, otherwise `ln(1e-16)`, `saxA=exp(ln33+saxB ln saxfc)`, and `saxks=1930(saxpor-saxfc)^(3-1/saxB)/3.6e6` m s^-1. The scoped producer uses only the `SAXFUN` conductivity: `saxks*(varsm/saxpor)^(3+2saxB)` below porosity and `saxks` at/above it; water-potential publication is outside this producer scope. The invocation binds the pre-`WINTER` `frdp` (m), ordered `nsl` layers, frozen-bottom index `LNfrst` in `0..=nsl`, and integer `nfine(i)` equal to the exact carried fine-record count for each in-zone layer. Layer indices are `1..=nsl`; fine indices are contiguous `1..=nfine(i)`, with `nfine(i)>=1` in-zone. Missing, duplicate, out-of-range, or cardinality-mismatched custody is a typed failure. Pinned `soil.for:655-657` calls `FRSOIL` only when `frdp>0`; otherwise conductivity retains the preceding SOIL producer values rather than inventing frozen processing. `FRSOIL` applies its fine aggregation only through `LNfrst`: a layer deeper than that frozen bottom publishes `ssc=sscv=sscunf`. For an in-zone layer, `vardp=dg/nfine`; where `slsic>.001 m`, set `varsm=saxpor-slsic/vardp`, choose `kf` exactly as `getFreezeCond`: use crop semantics only when the resolved crop-type flag `iplant(itype(nowcrp,iplane))==1`; then `diam>.10` uses `kfactor3`, otherwise positive `rtmmax` uses `kfactor2`, otherwise `kfactor1`. For non-crop type, positive grass or shrub height uses `kfactor2`, otherwise positive tree height uses `kfactor3`, otherwise `kfactor1`. Then set `slks=kf*sscunf` for `varsm<=.01`; otherwise call `SAXFUN` and use `kf*sscunf` only when `sscunf>1e-12` and `SAXFUN_K/sscunf<kf`, else use `SAXFUN_K`. Where `slsic<=.001 m`, `slks=sscunf`. Publish `ssc=sum(vardp*slks)/dg` and, only when `abs(slks)>1e-12`, add `vardp/slks` to the harmonic denominator; publish `sscv=dg/sum(vardp/slks)` if its absolute value exceeds `1e-12`, otherwise `ssc`. Do not add an upper clamp (`frozen<=unfrozen`, harmonic<=arithmetic, or otherwise), substitute a scalar frost-depth proxy, raw-percent texture, or omit the baseline denominator rule. Missing/nonfinite input, duplicate/out-of-range ordering, no fine state for an in-zone layer, nonpositive `dg`/`vardp`, negative `sscunf`, invalid `kf`, or invalid log/power/intermediate output is a typed hard failure before publication. The final `INFPAR`/`IRS` consumer may use only this final producer output and existing admitted crop/root operands; this obligation authorizes neither GRNA/qinf nor general crop/root/cover/management migration. Vectors include Saxton coefficients, frost-heave lower-bound, unfrozen fine layer, mixed arithmetic/harmonic aggregation, the regular `ssc>sscunf` counterexample, denominator omission, exact slot selection, deeper-than-`LNfrst`, and each typed guard. `[DIRECT][Static]`
- OBL-SOIL-P-021: Pre-`WINTER` frozen-hydraulic location-receipt custody. `LNfrst`/`FLNfrs` are the paired last actually executed baseline `FROSTN` ingress receipt, assigned before that hour's freeze/thaw/water redistribution by `locate(frdp,tpbtfg=0)`; final `frdp`, total ice, and post-WINTER state are invalid proxies. `None` is valid for a zero-lifetime execution history; after the first executed dispatch the paired receipt is required and persists across skipped hours/days, carry, restart, and rollback. Bind producer OFE/day/hour identity, source `frdp`, ordered profile/fine geometry, and paired indices. Equivalence is restricted to a proved single-OFE (`nelem=1`) path; cross-OFE shared-scalar baseline behavior is neither repaired nor generalized. Vectors cover `.100 m -> layer 2`, `.200 m -> layer 3` when present, forward/backward crossings, `.099 -> .101 m` last-called retention, skipped/no-call carry, restart/rollback, and exact pre-WINTER producer identity. `[DIRECT][Static]`
- OBL-SOIL-P-022: Startup-grid producer. On the narrow baseline-IDAT, single-OFE, default-initial-tillage route, consume the immutable INPUT-normalized source intervals with exact `dg=0.2 m`, their cumulative bottoms (the 16-ULP accumulation relation of `INV-SOIL-018`), and raw normalized operands (`sand`, `clay`, `orgmat`, `thetfc`, `thetdr`, `rfg`, `cec`, `bd`, and `ssc`). Publish both that source-grid lineage and a post-`TILAGE` simulation grid: two 0.1 m copies of source interval 1 followed by source intervals 2..N in order. Run `SCON` only against that simulation grid, including `cecc=cec-orgmat*(142+170*dg)` (`dg` m), and seed initial `st=((sat*por)*cpm-thetadr)*dg` (m) only from its resulting layer properties; retain exact layer identity through hydrology/frost state. Reject source `dg` other than 0.2 m, a cumulative relation outside the stated ULP bound, missing/non-finite raw operands, unsupported nondefault tillage, multi-OFE use, and any unrepresented SCON estimation selection: `solwpv>=2006 && ssc*3.6e6<=0.00000010801 mm h^-1` or `solwpv<2006 && ssc*3.6e6<0.0701 mm h^-1`; a selected top-two cropland layer sets `ksflag=1` only after baseline estimation/flooring, and `.2 mm h^-1` is not the selector. Otherwise parsed `ksflag` remains the separate frost-dispatch control and is never inferred from temperature, snow, or conductivity. `INV-SOIL-015` retains its existing compatibility source-grid binding; this obligation only cross-binds the admitted startup simulation grid after projection. Vectors retain the representable `0.6000000000000001 m` cumulative bottom and reject an altered `0.199 m` `dg`. `[DIRECT][Static]`
- **Startup supersession boundary:** Only for baseline-IDAT, single-OFE, admitted default-startup execution, `INV-SOIL-018`/`OBL-SOIL-P-022` supersede the `INV-SOIL-015` normalized source-grid requirement for WB11/WB18/WB19 seed/store layers after the documented TILAGE projection. The immutable source grid and all compatibility/nondefault/multi-OFE paths remain governed by `INV-SOIL-015`; this is not a broad replacement of source-grid authority. Provenance is pinned to `input.for:600-604,946-952`, `tilage.for:249-250,519-667`, `scon.for:165-166,394-395,501-505`, and `contin.for:438-505` at `dac3c950d8b16cc73774bf5ce2e7e11f80baac70`. `[DIRECT][Static]`
- OBL-SOIL-P-007: Preserve SIMIMPL21 `st(i) -> soilw(i) -> watcon -> Total-Soil/SoilWaterTotal` lineage through runtime-owned layer state; aggregate publication cannot use a projection-side surrogate. Missing lineage hard-fails, and vectors cover layer-to-aggregate reconstruction plus malformed or synthetic aggregate rejection. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-008: Publish all HPARITY02 profile-capacity seed clauses from corrected/normalized producer lineage: `wb13_profile_depth_mm`, `wb13_profile_porosity_cap_mm`, `wb13_profile_fc_store_mm`, and `wb13_profile_wp_store_mm`; no publication-time placeholder or raw-theta substitute is allowed. The measured FC/WP rule applies only to AUTH12 families `7777`, `7778`, `9002`, `9003`, and `9005` that carry explicit measured payloads, with their required runtime `cpm` pairing; it does not broaden the rule to `solwpv >= 7778` or alter other families' existing authority. Runtime profile publication remains layer-authoritative; corrected `thetfc`/`thetdr` use the normalized mapping, missing normalized lineage hard-fails, and normalized-tail handling is completed by `OBL-SOIL-P-015`/`OBL-SOIL-P-016` under `INV-SOIL-014/015`. Missing, non-finite, or domain-invalid seeds hard-fail. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-009: Execute HPHYS0203 robustness evidence across profile (`ProfileDepth`, `ProfilePorosityCap`, `ProfileFCStore`, `ProfileWPStore`), liquid soil-water (`Total-Soil`, `SoilWaterTotal`), and subsurface-loss (`latqcc`, `Dp`) families. Require `SoilWaterTotal=Total-Soil`, the separate frost audit `Total-Soil+frozwt`, profile ordering, finite/non-negative domains, and retained deterministic bounded perturbation with typed failure for invalid input; semantic parity remains diagnostic only. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-010: Publish HPHYS0208 normalized-grid `wb19_por_####`, `cpm_####`, `wb19_thetfc_####`, `wb19_thetdr_####`, and `wb19_dg_####` from one corrected-layer overlap mapping. Publish `sat` separately from the admitted profile/OFE saturation-control source; it is not a layer-overlap output. Mixed raw/corrected layer inputs, missing/non-finite/domain-invalid thresholds, or surrogate FC/WP repair hard-fail. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-011: Keep HPHYS0254 hydrology aliases on the baseline-normalized grid, including common `wb11_nsl` cardinality and `Σ(wb19_dg_####)*1000 = wb13_profile_depth_mm`; generic parser/corrected constitutive symbols remain separate AUTH03/AUTH05 authority. Tail truncation, scalar tail compensation outside `st(i)`/`soilw(i)`, or overwrite of generic constitutive symbols hard-fails. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-012: Keep HPHYS0255 OFE-qualified parser/corrected provenance distinct from the one active unqualified WB11/WB18/WB19 storage state. Multiple profiles do not authorize static/area-weighted aggregate storage synthesis; promotion needs separately defined per-OFE dynamic state vectors. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-013: Preserve FQ1 valid deepest parser-layer coverage by deterministic extension of the deepest normalized corrected interval to the parser bottom, while retaining the normalized hydrology seed grid. Missing normalized lineage, non-finite/nonpositive thickness, nonmonotone depths, or relaxed coverage guards hard-fail. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-014: Retain HPHYS0209 `ProfileWPStore` as normalized corrected-layer `wb13_profile_wp_store_mm` lineage. An isolated stable residual is diagnostic expected-process-correct evidence only—not independent process correctness or lifecycle acceptance—when ProfileDepth/ProfilePorosityCap do not regress and guard posture remains fail-closed; it never authorizes raw-theta/parser-depth substitution. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-015: Publish the HPHYS0216 emitted-layer FC component `Σ(thetfc_i*dg_i)*1000`; `wb13_profile_fc_store_mm` remains solely diagnostic/reconciliation. Corrected-layer lineage and fail-closed guards remain mandatory. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-016: Publish HPHYS0216D `ProfileFCStore = Σ(thetfc_i*dg_i)*1000 + wb13_profile_fc_tail_mm`, where the tail is finite and non-negative; retain `wb13_profile_fc_store_mm` as diagnostic/reconciliation only, and retain `ProfileWPStore` as the direct normalized WP aggregate. Missing/invalid tail, tail truncation, or raw-theta fallback hard-fails. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-017: Enforce AUTH03 required `cas_l4_soil_fc_minus33_001` and `cas_l4_soil_wp_minus1500_001` suites, jointly enforcing `INV-SOIL-004` porosity-domain and `INV-SOIL-014` constitutive-ordering/finite-aggregate closure, fixture registry custody, and typed rejection of missing/non-finite/domain-invalid `thetfc`, `thetdr`, `por`, or `dg`; both suites remain required/hard-fail. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-018: Retain AUTH11 anti-evasion controls—fixture/provenance locks, required anchors/cardinality, per-case `within`/`exceeds` threshold classification, rock-bucket classification, and promotion-protocol evidence. AUTH12 supersedes AUTH11 only for the former periodic/investigation lane posture; it does not retire these controls. Their omission hard-fails required-suite custody. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-P-019: Apply AUTH12 direct-theta cohort required/hard-fail posture to `cas_l4_soil_fc_direct_theta_minus33_cohort_001`, preserve AUTH11 anti-evasion controls, and limit measured FC/WP-plus-`cpm` authority to `7777`, `7778`, `9002`, `9003`, `9005` when they carry explicit measured payloads. Required anchors `valid_9002_reference` and the rocky H1 anchor must each report the declared status field `within` against the declared relative threshold field `0.35`; constitutive ordering and finite aggregates remain mandatory. `[DIRECT][Static] + [INFERENCE][Static]`

## Consumer Obligations

- OBL-SOIL-C-001: Runoff-partition consumers must treat roughness/conductivity surfaces consistently with Chapter-4 depression-storage and infiltration equations. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-C-002: Percolation consumers must enforce Chapter-5 conductivity semantics (`Ksi`, `Ksai`) and reject malformed soil-conductivity states. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-C-003: Erosion consumers must reject invalid erodibility/shear payloads and preserve Chapter-11 sign/unit conventions. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-C-004: Snow/freeze and management consumers must preserve freeze-thaw and disturbance signals needed by soil adjustment branches. `[DIRECT][Static] + [INFERENCE][Static]`
- OBL-SOIL-C-005: Hydrology/publication consumers must reject aggregate soil-water surfaces that are not traceable to runtime layer-storage lineage. `[DIRECT][Static] + [INFERENCE][Static]`

## Boundary Disposition

| Invariant family | Detection point | Disposition | Comparator tier impact | Evidence |
|---|---|---|---|---|
| Roughness/ridge update semantics (`INV-SOIL-001/002`) | soil microrelief update stage | Hard error on branch/order/domain failure | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Bulk-density/porosity semantics (`INV-SOIL-003/004`) | soil physical-state update stage | Hard error on invalid density/porosity states | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Conductivity and frozen-layer semantics (`INV-SOIL-005/006`) | soil conductivity pathway | Hard error on mode/domain/branch violations | Tier-A/B gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Erodibility/shear semantics (`INV-SOIL-007/008`) | erodibility updater stage | Hard error on invalid erodibility/shear outputs | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Cross-domain payload completeness (`INV-SOIL-009/010/011`) | soil boundary publish stage | Hard error on malformed or incomplete coupling payloads | Tier-A gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| Empirical-range governance labeling (`INV-SOIL-012`) | review/verification/promotion | Governance `HOLD` until range-exceedance handling is explicit | Governance gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| SIMIMPL21 soil-water alias-lineage closure (`INV-SOIL-013`) | ET/soil-water boundary publication stage | Hard error / `HOLD` when `st(i)`/`Θi` to aggregate publication lineage is incomplete or synthetic | SIMIMPL soil-water lineage gate | `[DIRECT][Static] + [INFERENCE][Static]` |
| AUTH03 FC/WP constitutive closure (`INV-SOIL-014`) | constitutive suite boundary and layer-profile publication stage | Hard error / `HOLD` when authoritative FC/WP/porosity ordering or aggregate finite/non-negative closure is violated | Level-4 constitutive gate | `[DIRECT][Static] + [INFERENCE][Static]` |

## Tolerance and Numeric Notes

This contract follows `docs/numerics/README.md` (semantic parity, not
bit-for-bit parity). `[DIRECT][Static]`

| Tolerance ID | Definition | Value | Notes | Evidence |
|---|---|---|---|---|
| TOL-SOIL-001 | Roughness/ridge non-negativity comparator tolerance | lower bound `>= -1e-12 m` | Runtime hard-fails on material negatives; tolerance only for floating-noise interpretation. | `[INFERENCE][Static]` |
| TOL-SOIL-002 | Porosity bounds tolerance (`φt`, `Fa`, `Fcf`, `φe`) | `-1e-12 <= value <= 1 + 1e-12` | Maintains bounded fraction semantics while allowing tiny floating deviations. | `[DIRECT][Static] + [INFERENCE][Static]` |
| TOL-SOIL-003 | Conductivity non-negative tolerance (`Ke`, `Ksi`, `Ksai`, `Kfrozen`) | lower bound `>= -1e-12` in declared units | Negative values beyond tolerance are invariant failures. | `[INFERENCE][Static]` |
| TOL-SOIL-004 | Critical shear positivity tolerance | `τcadj >= 1e-12 Pa` | Prevents undefined detachment-threshold branch behavior near zero. | `[DIRECT][Static] + [INFERENCE][Static]` |
| TOL-SOIL-005 | Suggested limit enforcement tolerance for cropland/rangeland `Ki`, `Kr`, `τc` | `<= 1e-9` relative tolerance at policy boundaries | Used for governance/range-label checks, not for replacing model equations. | `[DIRECT][Static] + [INFERENCE][Static]` |

## CLIM06 Frost-State Conductivity Coupling Addendum

### CLIM06 Required Coupling Surfaces

| Surface | Symbols |
|---|---|
| Parsed frost controls | `frost.options.wintRed`, `frost.options.fineTop`, `frost.options.fineBot`, `frost.options.ksnowf`, `frost.options.kresf`, `frost.options.ksoilf`, `frost.options.kfactor1`, `frost.options.kfactor2`, `frost.options.kfactor3`, `frost.options.frost_file_present` |
| Soil conductivity surfaces | `ssc`, `Ke`, `Ksi`, `Ksai` |
| Frozen-state outputs | `frost.runtime_dfrost`, `frost.runtime_dthaw`, `frost.runtime_nft`, `frost.runtime_ws_frz`, `frost.runtime_infcap_frz` |

### CLIM06 Deterministic Coupling Rules

1. Parsed frost controls are immutable runtime inputs; soil/runtime kernels must
   not rewrite `frost.options.*` values in place.
2. Standard CLIM06 activation and parsed/default control provenance follow
   `SC-SNOWFREEZE-001#INV-SNOWFREEZE-009`; `frost_file_present` absence alone
   is not inactivity and snow presence alone is not a frost trigger. Active
   standard coupling constrains effective infiltration conductivity by bounded
   frozen-state surfaces. Nonstandard frost modes retain their own activation
   authority and must not be silently reclassified as standard CLIM06.
3. CLIM06 frozen-state outputs are bounded and non-negative:
   - `0 <= Dfrost <= profile_depth`
   - `0 <= Dthaw <= profile_depth`
   - `Nft >= 0`
   - `Ws_frz >= 0`
   - `InfCap_frz` is finite/non-negative (`m s^-1`); its upper behavior is
     exclusively `INV-SOIL-006`/`OBL-SOIL-P-020`, not `<=ssc`.
4. Missing/non-finite/out-of-domain active-coupling frost symbols are typed
   hard-fail states; no silent defaults/clamping are allowed at this boundary.

### CLIM06 Contract-Test Vectors

1. Standard parsed/default-active and inactive vectors publish the appropriate
   bounded frozen-state outputs and baseline FRSOIL conductivity coupling;
   nonstandard activation remains a separate regime.
2. Missing active-coupling frost symbol hard-fails with typed missing-input
   posture.
3. Non-finite active-coupling frost symbol hard-fails with typed non-finite
   posture.
4. Out-of-domain active-coupling frost symbol/state hard-fails with typed
   domain posture.

## SIMIMPL21 WB11 Soil-Water Alias-Lineage Addendum

1. Soil-layer storage alias continuity for ET/soil-water closure is explicit:
   canonical `st(i)`/`Θi` layer states map to WB18 runtime layer-storage
   surfaces (`wb18_perc_theta_####`) consumed by ET extraction and aggregate
   lineage checks.
2. Aggregate soil-water publication lineage is explicit and layered:
   `st(i)` -> `soilw(i)` -> `watcon` -> WB13 aggregate fields
   (`Total-Soil`, `SoilWaterTotal`).
3. Contract-derived tests in SIMIMPL22 must fail closed when aggregate
   publications cannot be traced to runtime-owned layer storage surfaces.
4. This addendum closes contract-authority ambiguity for ET/soil-water alias
   lineage without asserting production implementation completion.

## HPARITY02 WB13 Profile-Capacity Seed Projection Addendum

1. Soil runtime adapters may publish WB13 profile-capacity seed symbols:
   `wb13_profile_depth_mm`, `wb13_profile_porosity_cap_mm`,
   `wb13_profile_fc_store_mm`, `wb13_profile_wp_store_mm`.
2. These symbols must be derived from baseline-authoritative preprocessing
   lineage (input-layer depth normalization plus `scon.for` porosity/theta
   correction families), not synthesized publication-time placeholder formulas.
3. For AUTH12 measured-theta families `7777`, `7778`, `9002`, `9003`, and
   `9005` with explicit measured field-capacity/wilting payloads,
   authoritative profile-capacity seeds consume measured `fc`/`wp` lineage
   (`thetf2`/`thetd2`) with the required baseline `cpm` correction and guard
   posture. No broad `solwpv >= 7778` selector is authorized.
4. Missing/non-finite/domain-invalid seed derivations remain fail-closed and do
   not authorize silent substitution from unrelated publication surfaces.
5. HPHYS0202 narrows publication authority so WB13 profile-storage publication
   is runtime-owned and must not be synthesized from placeholder formulas.
6. HPHYS0205 requires authoritative runtime `thetfc_####`/`thetdr_####`
   symbols to carry the same baseline-corrected lineage family used by
   profile-capacity correction (`scon`-equivalent moisture corrections), not
   raw parser theta values when corrected lineage is available.
7. HPHYS0206 requires those authoritative `thetfc_####`/`thetdr_####` symbols
   to be projected from the same baseline-normalized corrected-layer set used
   by profile-capacity lineage (`wb13_profile_depth_mm`,
   `wb13_profile_porosity_cap_mm`) before OFE layer publication mapping.
8. HPHYS0206 prohibits raw-theta fallback for authoritative FC/WP layer
   publication when normalized corrected-lineage projection is required; missing
   normalized lineage or mapping closure is a typed fail-closed runtime
   boundary condition.
9. HPHYS0207 closes depth-authority mismatch for profile-storage seed lineage
   by making `wb13_profile_fc_store_mm`/`wb13_profile_wp_store_mm`
   runtime-owned, baseline-corrected, normalized-profile storage symbols
   aligned with `wb13_profile_depth_mm`/`wb13_profile_porosity_cap_mm`.
10. HPHYS0207 normalized-tail handling remains authoritative for seed lineage:
    residual normalized depth beyond OFE layer publication depth must be
    consumed into `wb13_profile_fc_store_mm`/`wb13_profile_wp_store_mm` as
    diagnostic/projection surfaces (no silent tail truncation).

## HPHYS0203 Soil-Water Robustness Validation Addendum

1. Contract-derived robustness vectors for soil-water publication lineage must
   include deterministic checks for:
   - `Total-Soil` publication from runtime-owned `wb11_soil_water` lineage,
   - liquid alias `SoilWaterTotal = Total-Soil`; frost-active total-storage
     audits use `Total-Soil + frozwt` separately under
     `SC-WATBAL-001#INV-WATBAL-095` and FDHP01,
   - non-negative and finite publication-domain behavior for
     `Total-Soil`/`SoilWaterTotal`.
2. Robustness vectors must include deterministic perturbation checks that
   preserve aggregate closure and ordering continuity when bounded
   storage-domain inputs are perturbed.
3. Missing/non-finite/domain-invalid storage lineage symbols remain typed
   fail-closed boundary states and are not eligible for projection-side
   surrogate reconstruction.

## HPHYS0208 WB11 Seed Threshold-Lineage Projection Addendum

1. Soil runtime projection must publish canonical WB11 seed threshold-lineage
   symbols for each emitted layer:
   - `wb19_por_####` from normalized corrected-layer porosity authority,
   - `cpm_####` from normalized corrected-layer coarse-fragment correction
     authority,
   - `wb19_thetfc_####`, `wb19_thetdr_####`, and `wb19_dg_####` from the same
     normalized corrected-layer mapping authority,
   - profile saturation control `sat`.
2. `wb19_por_####`/`cpm_####` authority must share deterministic normalized-layer
   overlap mapping with `wb19_thetfc_####`/`wb19_thetdr_####`; mixed raw/corrected source
   publication is invalid.
3. Missing/non-finite/domain-invalid threshold-lineage projection symbols are
   fail-closed runtime-boundary states and must not be repaired by surrogate
   FC/WP seed reconstruction.

HPHYS0254/INV-WATBAL-041 and SC-SOIL-001#INV-SOIL-015 resolve these
equation symbols on the normalized hydrology grid: `wb11_nsl`,
`wb19_solthk_####` and the named hydrology aliases share cardinality, with
`Σ(wb19_dg_####)*1000=wb13_profile_depth_mm` under existing tolerance.
Generic constitutive FC/WP symbols retain AUTH03/AUTH05 corrected-parser
authority; no overwrite, tail truncation or scalar tail compensation is allowed.

## HPHYS0254 WB11 Normalized Seed-Grid Addendum

1. The "emitted layer" set for WB11/WB18/WB19 hydrology seeding is the
   baseline-normalized corrected-layer grid used by
   `wb13_profile_depth_mm`/`wb13_profile_porosity_cap_mm`.
2. Hydrology seed aliases `wb11_nsl`, `wb19_dg_####`, `wb19_solthk_####`,
   `wb19_thetfc_####`, `wb19_thetdr_####`, `wb19_por_####`,
   `cpm_####`, `wb19_coca_####`, `ssc_####`, and WB18 percolation
   store/threshold aliases must share the normalized layer cardinality, so
   `Σ(wb19_dg_####)*1000 == wb13_profile_depth_mm` within numeric tolerance.
3. Generic constitutive `thetfc_####`/`thetdr_####` symbols remain governed by
   AUTH03/AUTH05 corrected-parser-layer authority and must not be overwritten
   to satisfy WB11 hydrology seeding.
4. OFE-qualified parser provenance symbols may remain available for diagnostics,
   but hydrology WB11 seed aliases cannot truncate normalized-tail depth or rely
   on scalar tail compensation outside `st(i)`/`soilw(i)` layer state.

## HPHYS0255 MOFE Storage-Scope Addendum

1. Multi-OFE soil projection must retain OFE-qualified corrected/parser-layer
   symbols (`ofe1_*`, `ofe2_*`, ...) as contributor provenance.
2. Unqualified WB11/WB18/WB19 hydrology seed aliases remain the active single
   WB11 runtime storage state in the current architecture and must not be
   overwritten by later OFE parser rows.
3. The presence of multiple OFE-qualified soil profiles does not authorize
   publication-side area-weighted storage synthesis for `Total-Soil`,
   `SoilWaterTotal`, or WB13 profile stores.
4. A per-OFE dynamic storage migration must define OFE-qualified hydrology
   state vectors separately from parser/corrected-layer diagnostics before any
   aggregate-storage publication claim can be promoted.

## FQ1 Corrected Parser-Layer Coverage Addendum

1. Disturbed/SURGO parser profiles may retain a valid deepest parser layer that
   extends below the baseline-normalized corrected-layer grid produced by the
   `scon.for`-equivalent preprocessing lineage.
2. Generic parser-layer corrected diagnostic symbols (`thetfc_####`,
   `thetdr_####`, `por_####`, `cpm_####`, `coca_####`) must cover every valid
   parser layer by deterministic overlap mapping. When the parser profile
   bottom exceeds the normalized grid bottom, the deepest normalized corrected
   interval extends to the parser profile bottom.
3. This extension is not hydrology seed-grid authority. WB11/WB18/WB19 seed
   aliases remain on the baseline-normalized grid required by `INV-SOIL-015`.
4. Missing normalized corrected lineage, non-finite parser depths, nonpositive
   layer thickness, or nonmonotone parser depth still hard-fail with typed
   runtime errors; FQ1 does not authorize silent defaults or coverage guard
   loosening for invalid soils.

## HPHYS0209 ProfileWP Near-Closed Adjudication Addendum

1. Soil authority for `ProfileWPStore` publication lineage remains the
   normalized corrected-layer family consumed by
   `wb13_profile_wp_store_mm` under HPHYS0207.
2. Near-closed adjudication does not authorize any alternate raw-theta or
   parser-depth surrogate for `ProfileWPStore`; canonical authority remains
   baseline-corrected normalized-profile storage projection.
3. Isolated stable `ProfileWPStore` comparator residuals may be treated as
   diagnostic expected process-correct evidence only when `ProfileDepth` and
   `ProfilePorosityCap` remain non-regressing and runtime guard posture remains
   fail-closed.

## HPHYS0216 ProfileFC Layer-Authority Realignment Addendum

1. The emitted-layer component of `ProfileFCStore` is the
   baseline-authoritative aggregation `Σ(thetfc_i * dg_i) * 1000`, not
   `wb13_profile_fc_store_mm`; the public total additionally consumes the
   normalized-tail contribution under HPHYS0216D.
2. `wb13_profile_fc_store_mm` remains a diagnostic carry/projection symbol and
   may diverge from published `ProfileFCStore` when normalized-tail depth is
   present.
3. Realignment does not relax corrected-layer lineage requirements for
   authoritative `thetfc_####` symbols or fail-closed domain guards.

## HPHYS0216D ProfileFC Normalized-Tail Contribution Addendum

1. Soil runtime projection must publish `wb13_profile_fc_tail_mm` as the
   normalized-profile residual FC storage depth not represented by emitted
   parser-layer aggregation (`Σ(thetfc_i * dg_i) * 1000`).
2. `wb13_profile_fc_tail_mm` must be finite and non-negative. Missing,
   non-finite, or negative tail contribution symbols are typed fail-closed
   runtime-boundary violations.
3. Public `ProfileFCStore` must equal
   `Σ(thetfc_i * dg_i) * 1000 + wb13_profile_fc_tail_mm`; the distinct
   `wb13_profile_fc_store_mm` remains a diagnostic/reconciliation profile
   surface for that same total.
4. This addendum preserves corrected-layer normalization/mapping authority and
   does not authorize raw-theta fallback publication.

## AUTH03 Level-4 FC/WP Constitutive Authority Addendum

AUTH03 introduces the first blocking external-authority constitutive suites for
FC/WP process-law adjudication independent of legacy parity signatures.

1. Level-4 required suites are:
   - `cas_l4_soil_fc_minus33_001`
   - `cas_l4_soil_wp_minus1500_001`
2. Canonical invariant linkage for these suites is mandatory:
   - `SC-SOIL-001#INV-SOIL-014`
   - `SC-SOIL-001#INV-SOIL-004`
3. Constitutive gate semantics are blocking (`gate_lane=required`,
   `failure_class=hard-fail`); suite failures are acceptance blockers.
4. Missing/non-finite/domain-invalid constitutive symbols (`thetfc_####`,
   `thetdr_####`, `por_####`, `dg_####`) are fail-closed states and must not
   be repaired with silent defaults, clamping, or surrogate projection.
5. Suite fixture authority and metadata registry are canonicalized in:
   - `docs/specifications/external-authority/registry.yaml`
   - `docs/specifications/external-authority/suites/`

## AUTH11 FC Direct-Theta Promotion Guard Addendum

AUTH11 introduces explicit anti-evasion guard posture for direct-theta FC
cohort governance. Its former periodic/investigation lane posture is
superseded by AUTH12 only; fixture, threshold, cardinality, and promotion
controls remain binding.

1. External suite:
   - `cas_l4_soil_fc_direct_theta_minus33_cohort_001`
2. Historical lane/failure posture before AUTH12:
   - `gate_lane=periodic`
   - `failure_class=investigation`
3. Required anchor fixtures/cases must remain present in cohort obligations,
   including `valid_9002_reference`.
4. Cohort diagnostics must classify per-case threshold status (`within` or
   `exceeds`) using the declared relative threshold (`0.35`) and validate
   weighted rock-fragment bucket classification.
5. Fixture provenance for this suite is mandatory via:
   - `fixtures.sha256`
   - `fixtures.provenance.yaml`
6. Promotion/demotion posture changes must satisfy:
   - `docs/specifications/external-authority/promotion-protocol.md`
   - `docs/specifications/external-authority/required-suite-obligations.json`

## AUTH12 FC Rocky-Soil Closure and Promotion Addendum

AUTH12 closes the direct-theta FC discrepancy for rocky-soil anchors and
promotes direct-theta cohort governance back to blocking Level-4 posture.

1. External suite:
   - `cas_l4_soil_fc_direct_theta_minus33_cohort_001`
2. Lane/failure posture after closure:
   - `gate_lane=required`
   - `failure_class=hard-fail`
3. Measured-theta datver families with explicit measured FC/WP payloads
   (`7777`, `7778`, `9002`, `9003`, `9005`) must treat measured
   `fc_measured`/`wp_measured` as authoritative whole-soil layer water-content
   inputs for FC/WP publication lineage. Production runtime correction must
   apply the baseline `cpm` multiplier family to those measured FC/WP values.
4. This rule is grounded by the WEPPpy SSURGO producer contract in
   `/workdir/wepppy/wepppy/soils/ssurgo/ssurgo.py`, where measured FC/WP are
   published in a pre-`cpm` corrected basis:
   `field_cap = (0.01*wthirdbar_r)/(1-min(50,rock)/100)` and
   `wilt_pt = (0.01*wfifteenbar_r)/(1-min(50,rock)/100)`. openWEPP must
   preserve the paired producer/runtime contract by applying runtime `cpm`
   (legacy `scon.for` basis) rather than bypassing it.
5. For these families, FC/WP publication lineage remains fail-closed and must
   continue to satisfy `porosity >= theta_fc >= theta_wp >= 0` and finite
   aggregate storage invariants (`INV-SOIL-014`).
6. Direct-theta cohort anchors (`valid_9002_reference` and rocky H1 anchor)
   must classify `within` threshold (`0.35`) before posture promotion.
7. Promotion retains AUTH11 anti-evasion controls:
   fixture obligations, threshold/cardinality controls, and promotion protocol
   evidence must remain mandatory.

## Native finite-volume enthalpy amendment (v31)

For `OPENWEPP_NATIVE_C3_ENTHALPY_V1` only, soil uses the corrected hydrology
layer grid. Hydrology owns `M=W+I [kg m^-2]`; soil owns `H [J m^-2]` and
jointly derives `W,I,T`. Require `dz>0`, `0<phi<1`, `c_solid>0 J m^-3 K^-1`,
`psi_sat>0 m`, `B>0`, and provenance-qualified `k_solid,k_dry>0`.
`Cdry=dz(1-phi)c_solid`. Below `Tf`,
`X=Lf(Tf-T)/(g*T*psi_sat)`, `W=min(M,rho_w dz phi X^(-1/B))`; otherwise
`W=M`, `I=M-W`, and
`H=Cdry(T-Tf)+Ici(T-Tf)+W[Lf+cw(T-Tf)]`. Invert `[250,320] K` by bisection
(96 max), bracket `<=1e-10 K`, residual `<=max(1e-6 J m^-2,1e-12 sumabs)`;
failure is atomic `SOIL-E-031`. `Sr` must be `0..1`; no heave/pore creation.

`G_i=(T_i-T_{i+1})/[dz_i/(2k_i)+dz_{i+1}/(2k_{i+1})]`, bottom `G_N=0`, and
`H_i+=h(G_{i-1}-G_i)+sumHin-sumHout`. Liquid transfers carry upwind
`m*h_l(Tdonor)`. Native impedance is
`Ksat_native=10^(-6 thetaI/phi)Ksat_unfrozen` once; legacy front mapping is
not used by this model. Current production is unchanged.

Trial mass is `M_next=M+sum(m_in)-sum(m_out)` before enthalpy inversion; reject
movement beyond liquid/pore capacity. For `M=0`, use `T=Tf+H/Cdry`; below
freezing compare `log(rho_w dz phi)-log(X)/B` to `log(M)` before exponentiating.
Initial native state is either compatible `(M,H)` or `(M,T)` on this curve;
there is no legacy-front conversion. The old frost phase writer is disabled
only for this native model, with no fallback.

Use `rho_w=1000`, `rho_i=917 kg m^-3`, `g=9.80616 m s^-2`,
`k_water=.57`, `k_ice=2.29 W m^-1 K^-1`; retain `ci=2106`, `cw=4218`,
`Lf=333600`. Set `thetaW=W/(rho_w dz)`, `thetaI=I/(rho_i dz)`,
`Sr=(thetaW+thetaI)/phi`. For `Sr<=1e-7`, `k=k_dry`; otherwise
`fW=thetaW/(thetaW+thetaI)`,
`ksat=k_solid^(1-phi)*k_water^(phi*fW)*k_ice^(phi*(1-fW))`,
`Ke=Sr` below freezing and `max(0,1+log10 Sr)` at/above freezing, then
`k=k_dry+Ke(ksat-k_dry)`. `Sr>1` is fixed-grid/no-heave typed unsupported.
The conductive admission is `h<=.5 min_a(Cdry_a/sum_incident K_ab)` with
`K=1/resistance`; the minimum is over both declared litter and soil control
volumes, zero sums omitted, plus existing 60-s and snow bounds.

| ID | Guard |
|---|---|
| `INV-SOIL-031` | shared-grid inversion and internal-G cancellation; `SOIL-E-031` |
| `OBL-SOIL-P-023` | hydrology supplies actual liquid receipts and consumes native impedance; HOLD |

### Native input and guard map

`dz,phi,c_solid,psi_sat,B,k_solid,k_dry` are caller inputs with the domains
stated above and layer basis; `M,H` are typed state. Unbracketed inversion,
nonconvergence, nonfinite input, `Sr>1`, or old-front mutation is `SOIL-E-031`.

## Binding Exposure Index

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `SOIL-NATIVE-V31` | Niu & Yang (2006) Eq. 3--4; CLM 5 Table 2.2.7 and 6.52/6.76/6.78/6.83/6.84 | `active` | `flagged-binding-addition` | `INV-SOIL-031, OBL-SOIL-P-023` | dual review | Fixed hydrology grid, no heave; native-only. |

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `CLIM06-FROST-STATE-CONDUCTIVITY-COUPLING-ADDENDUM` | `SC-SOIL-001.md#clim06-frost-state-conductivity-coupling-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-006` | `none` | Existing standard activation, nonstandard separation, guards, and vectors remain binding; no lifecycle/runtime promotion. |
| `SIMIMPL21-WB11-SOIL-WATER-ALIAS-LINEAGE-ADDENDUM` | `SC-SOIL-001.md#simimpl21-wb11-soil-water-alias-lineage-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-007, INV-SOIL-013` | `none` | Existing lineage, producer, and vector obligation is retained. |
| `HPARITY02-WB13-PROFILE-CAPACITY-SEED-PROJECTION-ADDENDUM` | `SC-SOIL-001.md#hparity02-wb13-profile-capacity-seed-projection-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-008, OBL-SOIL-P-015, OBL-SOIL-P-016, INV-SOIL-014, INV-SOIL-015` | `none` | Existing seed lineage, layer authority, tail, guards, and measured-family/`cpm` scope; only the broad selector is superseded. |
| `HPHYS0203-SOIL-WATER-ROBUSTNESS-VALIDATION-ADDENDUM` | `SC-SOIL-001.md#hphys0203-soil-water-robustness-validation-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-009` | `none` | Existing WATBAL P037 liquid/frost/profile/loss scope is retained. |
| `HPHYS0208-WB11-SEED-THRESHOLD-LINEAGE-PROJECTION-ADDENDUM` | `SC-SOIL-001.md#hphys0208-wb11-seed-threshold-lineage-projection-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-010` | `none` | Existing corrected-grid thresholds remain distinct from generic constitutive aliases. |
| `HPHYS0254-WB11-NORMALIZED-SEED-GRID-ADDENDUM` | `SC-SOIL-001.md#hphys0254-wb11-normalized-seed-grid-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-011, INV-SOIL-015` | `none` | Existing grid/cardinality and no-tail-substitution guard is retained. |
| `HPHYS0255-MOFE-STORAGE-SCOPE-ADDENDUM` | `SC-SOIL-001.md#hphys0255-mofe-storage-scope-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-012, INV-SOIL-016` | `none` | Existing single-state and anti-synthesis scope is retained. |
| `FQ1-CORRECTED-PARSER-LAYER-COVERAGE-ADDENDUM` | `SC-SOIL-001.md#fq1-corrected-parser-layer-coverage-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-013, INV-SOIL-017` | `none` | Existing parser-coverage guard retains separation from hydrology-grid expansion. |
| `HPHYS0209-PROFILEWP-NEAR-CLOSED-ADJUDICATION-ADDENDUM` | `SC-SOIL-001.md#hphys0209-profilewp-near-closed-adjudication-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-014` | `none` | Existing diagnostic-only WATBAL P036 scope is retained. |
| `HPHYS0216-PROFILEFC-LAYER-AUTHORITY-REALIGNMENT-ADDENDUM` | `SC-SOIL-001.md#hphys0216-profilefc-layer-authority-realignment-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-015` | `none` | Existing FC emitted-layer authority remains distinct from tail obligation. |
| `HPHYS0216D-PROFILEFC-NORMALIZED-TAIL-CONTRIBUTION-ADDENDUM` | `SC-SOIL-001.md#hphys0216d-profilefc-normalized-tail-contribution-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-016` | `none` | Existing layer-plus-tail FC and direct WP scope is retained. |
| `AUTH03-LEVEL-4-FCWP-CONSTITUTIVE-AUTHORITY-ADDENDUM` | `SC-SOIL-001.md#auth03-level-4-fcwp-constitutive-authority-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-017, INV-SOIL-004, INV-SOIL-014` | `none` | Existing porosity ordering and finite guard remains binding. |
| `AUTH11-FC-DIRECT-THETA-PROMOTION-GUARD-ADDENDUM` | `SC-SOIL-001.md#auth11-fc-direct-theta-promotion-guard-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-018` | `none` | AUTH12 supersedes only periodic/investigation posture; existing anti-evasion controls remain active. |
| `AUTH12-FC-ROCKY-SOIL-CLOSURE-AND-PROMOTION-ADDENDUM` | `SC-SOIL-001.md#auth12-fc-rocky-soil-closure-and-promotion-addendum` | `active` | `maps-to-existing-INV` | `OBL-SOIL-P-019, INV-SOIL-014` | `none` | Existing measured-family, `cpm`, anchor, fixture, and required-suite posture remains binding. |

## Gap Register

| Gap ID | Statement | Impact | Promotability | Evidence |
|---|---|---|---|---|
| GAP-SOIL-001 | Per-invariant comparator vectors for soil-state transitions and erodibility adjustment factors are not yet curated in this package. | Limits immediate automation depth for invariant-specific acceptance checks. | promotable-with-risk | `[DIRECT][Static]` |
| GAP-SOIL-002 | SIMIMPL21 closes ET/soil-water alias-lineage authority, but full soil-domain runtime alias finalization (including non-hydrology consumers) remains incomplete. | ET/soil-water contract authority is explicit; broader soil-boundary alias harmonization remains open. | promotable-with-risk | `[DIRECT][Static] + [INFERENCE][Static]` |
| GAP-SOIL-003 | `SC-RESIDUE-001` is approved/active, eliminating the stale absent/draft companion-contract claim; it does not prove soil-residue process conformance. `SC-SED-001` is authored but remains `in_review`/`draft`; coupled soil-to-sediment proof remains provisional. | Existing residue authority and drafted sediment authority do not establish cross-domain process conformance. | non-promotable | `[DIRECT][Static] + [INFERENCE][Static]` |
| GAP-SOIL-004 | Chapter-7 empirical equations include documented calibration ranges and suggested limits; enforcement strategy for out-of-range operational runs is not yet wired to comparator policy artifacts. | Promotion-risk labeling is available, but implementation-level policy automation is incomplete. | promotable-with-risk | `[DIRECT][Static] + [INFERENCE][Static]` |

## Revision History

| Date UTC | Version | Author | Change |
|---|---|---|---|
| `2026-12-02` | `30` | `Codex` | Reconciled Binding Exposure Index mappings to existing authority, added the omitted `INV-SOIL-017` FQ1 guard-map row, corrected stale frozen-conductivity, `solthk`, saturation, and normalized-layer claims, and narrowed GAP-SOIL-003 to the remaining cross-domain proof hold. No equation, lifecycle, runtime, fixture, registry, or dependency change. |
| `2026-12-01` | `29` | `Codex` | Added baseline-IDAT single-OFE default-startup source-to-simulation grid authority (`INV-SOIL-018`/`OBL-SOIL-P-022`): uniform 0.2 m INPUT source intervals split/copy to two 0.1 m intervals then append source 2..N before SCON/store seeding; retained compatibility source-grid binding and parsed/SCON-overridden ksflag provenance. |
| `2026-12-01` | `28` | `Codex` | Added P-021 last-executed FROSTN location receipt custody for the single-OFE pre-WINTER producer; no final-state reconstruction or cross-OFE equivalence. |
| `2026-12-01` | `27` | `Codex` | Added the baseline SAXPAR/SAXFUN/FRSOIL frozen-hydraulic producer and exact pre-WINTER layer/fine-state custody obligation. It preserves normalized texture lineage, typed failure, and narrow final-INFPAR consumption; no GRNA/qinf, general crop/root/management, solver, tolerance, fixture, or dependency authority is added. |
| `2026-11-30` | `26` | `Codex` | Added Binding Exposure Index and exact existing-authority obligations for retained SOIL addenda; clarified standard frost scope, measured-family/`cpm` authority, and AUTH12-only supersession of AUTH11 periodic posture. No equation, lifecycle, runtime, fixture, registry, or dependency change. |
| `2026-11-30` | `25` | `Codex` | Added the existing canonical unit-registry declarations and aliases for profile-depth, layer, constitutive, conductivity, count, and saturation symbols; no equation, lifecycle, runtime, or Binding Exposure Index change. |
| `2026-11-30` | `24` | `Codex` | Correct HPHYS0203 liquid alias under WATBAL095/FDHP01 and resolve H0208 normalized seed aliases under HPHYS0254; preserve parser constitutive aliases and separate frozen-store audits. |
| `2026-06-07` | `23` | `Codex` | FQ1 amendment: added `INV-SOIL-017` requiring valid parser-layer corrected diagnostics to cover parser profile depth by extending the deepest normalized corrected interval, while preserving normalized hydrology seed-grid authority and fail-closed invalid-layer guards. |
| `2026-06-02` | `22` | `Codex` | HPHYS0255 amendment: added `INV-SOIL-016` separating MOFE OFE-qualified soil provenance from unqualified active WB11 hydrology seed aliases and prohibiting static per-OFE storage synthesis. |
| `2026-06-02` | `21` | `Codex` | HPHYS0254 amendment: added `INV-SOIL-015` requiring hydrology WB11/WB18/WB19 seed aliases to use the baseline-normalized corrected-layer grid while preserving AUTH03/AUTH05 generic constitutive FC/WP symbols. |
| `2026-06-01` | `20` | `Codex` | AUTH12 follow-up amendment: expanded measured-FC/WP contract scope to all measured-theta datvers (`7777/7778/9002/9003/9005`) and grounded producer/runtime pairing authority to WEPPpy SSURGO producer equations plus runtime `cpm` application (legacy `scon.for` basis). |
| `2026-05-31` | `19` | `Codex` | AUTH12 amendment: ratified rocky-soil FC closure posture, set direct-theta cohort back to Level-4 required/hard-fail after closure criteria, and codified measured FC/WP authority for disturbed-policy (`9002/9003/9005`) families without additional FC/WP `cpm` multiplier application. |
| `2026-05-31` | `18` | `Codex` | AUTH11 amendment: added direct-theta FC anti-evasion/promotion guards, restored anchored discrepancy-case requirements, and re-anchored suite posture to periodic/investigation pending promotion-protocol closure. |
| `2026-05-31` | `17` | `Codex` | AUTH10 amendment: promoted direct-theta FC cohort suite to Level-4 required/hard-fail constitutive gate (`cas_l4_soil_fc_direct_theta_minus33_cohort_001`), removed inversion-prone discrepancy pinning, and retained explicit fixture lock/provenance requirements. |
| `2026-05-31` | `16` | `Codex` | AUTH07 amendment: added independent FC authority cohort addendum (`cas_l5_soil_fc_direct_theta_minus33_cohort_001`) with periodic/investigation lane posture, explicit thresholded model-vs-direct FC residual classification, and mandatory fixture lock/provenance sidecars. |
| `2026-05-31` | `15` | `Codex` | AUTH03 amendment: added Level-4 FC/WP constitutive gate authority (`INV-SOIL-014`), linked required external-authority suites (`cas_l4_soil_fc_minus33_001`, `cas_l4_soil_wp_minus1500_001`), and codified blocking fail-closed gate posture. |
| `2026-05-31` | `14` | `Codex` | HPHYS0216D amendment: added explicit `wb13_profile_fc_tail_mm` runtime projection authority for normalized-tail FC closure, required finite/non-negative fail-closed guard posture, and required reconciliation with `wb13_profile_fc_store_mm`. |
| `2026-05-31` | `13` | `Codex` | HPHYS0216 amendment: realigned `ProfileFCStore` publication authority to baseline layer aggregation (`Σ(thetfc_i*dg_i)*1000`), retained `wb13_profile_fc_store_mm` as diagnostic seed/projection surface, and preserved corrected-layer lineage + fail-closed guard requirements. |
| `2026-05-20` | `0` | `Codex` | Initial canonical stub created by SCI-10 work-package prep. |
| `2026-05-20` | `1` | `Codex` | Full draft authored with Chapter-7 soil authority anchors, coupling invariants, guard map, alias map, obligations, tolerances, and gap register for SCI-10 review cycle. |
| `2026-05-20` | `2` | `Codex` | Post-review amendment pass: normalized evidence-mode token casing, strengthened freeze-thaw anchor specificity/path consistency, added `τcadj` alias coverage, and evidence-tagged all degenerate-state claims. |
| `2026-05-23` | `3` | `Codex` | CLIM06 amendment: added frozen-soil conductivity coupling authority from parsed frost controls, bounded `Dfrost/Dthaw/Nft/Ws_frz/InfCap_frz` runtime-state requirements, and typed active-coupling guard posture. |
| `2026-05-25` | `4` | `Codex` | SIMIMPL21 amendment: added WB11 ET/soil-water alias-lineage authority (`INV-SOIL-013`) with explicit layer-storage to aggregate publication mapping and downstream SIMIMPL22 gating obligations. |
| `2026-05-29` | `5` | `Codex` | HPARITY02 amendment: added WB13 profile-capacity seed-projection authority (`wb13_profile_*_mm`) anchored to baseline preprocessing/correction lineage and fail-closed derivation posture. |
| `2026-05-29` | `6` | `Codex` | HPHYS0202 amendment: clarified WB13 publication authority split where FC/WP adapter seeds remain diagnostic carry surfaces and canonical `ProfileFCStore`/`ProfileWPStore` publication must use layer-authoritative runtime aggregation. |
| `2026-05-29` | `7` | `Codex` | HPHYS0205 amendment: bound authoritative runtime `thetfc_####`/`thetdr_####` symbols to baseline-corrected moisture lineage (no raw-theta authority when corrected lineage is available). |
| `2026-05-30` | `8` | `Codex` | HPHYS0206 amendment: required authoritative FC/WP layer symbols to originate from baseline-normalized corrected-layer lineage with deterministic publication mapping and typed fail-closed posture when normalized correction lineage is unavailable. |
| `2026-05-30` | `9` | `Codex` | HPHYS0207 amendment: ratified WB13 FC/WP depth-authority alignment to normalized-profile runtime storage symbols (`wb13_profile_fc_store_mm`, `wb13_profile_wp_store_mm`) and added explicit normalized-tail consumption policy authority. |
| `2026-05-30` | `10` | `Codex` | HPHYS0203 amendment: added soil-water robustness validation obligations for `Total-Soil`/`SoilWaterTotal` lineage, deterministic closure-preserving perturbation vectors, and explicit fail-closed non-finite/domain posture requirements. |
| `2026-05-30` | `11` | `Codex` | HPHYS0208 amendment: required soil runtime projection to publish coupled WB11 threshold-lineage symbols (`sat`, `por_####`, `cpm_####`, `thetfc_####`, `thetdr_####`, `dg_####`) from shared normalized corrected-layer authority with explicit fail-closed posture. |
| `2026-05-30` | `12` | `Codex` | HPHYS0209 amendment: codified near-closed `ProfileWPStore` adjudication posture as diagnostic-only expected process-correct evidence when isolated and stable, while preserving normalized corrected-layer authority and fail-closed guard posture. |
