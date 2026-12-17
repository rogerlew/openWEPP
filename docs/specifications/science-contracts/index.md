# Science Contract Registry

Status: Active
Last updated: 2026-08-11

This is the canonical lifecycle registry for openWEPP science contracts.

## Governance Pointers

Kernel-process contract governance is mandatory and integrated through:

1. `docs/specifications/science-contract-authoring-procedure.md`
2. `docs/specifications/science-contracts/kernel-process-contract-profile.md`
3. `docs/specifications/unit-governance.md`
4. `docs/specifications/correctness-authority-model.md`
5. `docs/specifications/external-authority/README.md`
6. `docs/specifications/external-authority/suite-schema.md`
7. `docs/decisions/0017-re-pin-operational-distrust-comparator-is-flag-not-target.md`
8. `docs/governance/openwepp-release-procedure-draft.md`
9. `.github/workflows/release-gates.yml`

For kernel-affecting changes, missing profile/procedure compliance keeps
disposition in `HOLD`.

ADR0017 registry note: ADR-0017 is active comparator-governance authority: comparator agreement is a flag, not a target; comparator/ledger contracts must fail closed on unit or lineage-stage ambiguity, support `HARNESS-SURFACE-MISMATCH`, and require independent correctness authority before any `OPENWEPP-DEFECTIVE` verdict. Active invariant pointers: `SC-SNOWFREEZE-001#INV-SNOWFREEZE-039`, `SC-WATBAL-001#INV-WATBAL-087`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-040`, `SC-WATBAL-001#INV-WATBAL-088`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-041`, `SC-WATBAL-001#INV-WATBAL-089`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-042`, `SC-WATBAL-001#INV-WATBAL-090`, `SC-CLIMATE-001#INV-CLIMATE-015`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-043`, `SC-WATBAL-001#INV-WATBAL-091`, `SC-CLIMATE-001#INV-CLIMATE-016`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-044`, `SC-WATBAL-001#INV-WATBAL-092`, `SC-CLIMATE-001#INV-CLIMATE-017`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-045`, `SC-WATBAL-001#INV-WATBAL-093`, and `SC-CLIMATE-001#INV-CLIMATE-018`, `SC-SNOWFREEZE-001#INV-SNOWFREEZE-046`, `SC-WATBAL-001#INV-WATBAL-094`.

Unit governance remains mandatory for science contracts, runtime boundary symbols, conversions, output metadata, and work-package gates; see `docs/specifications/unit-governance.md`.

## Registry Fields

| Field | Required | Description |
|---|---|---|
| `contract_id` | Yes | Stable ID matching `SC-<DOMAIN>-<NNN>`. |
| `title` | Yes | Human-readable contract title. |
| `status` | Yes | Lifecycle status (`open`, `in_review`, `approved`, `retired`, `withdrawn`). |
| `maturity` | Yes | `proposed`, `draft`, `active`, or `deprecated`. |
| `owner` | Yes | Named maintainer or review group. |
| `path` | Yes | Relative path to canonical contract file. |
| `evidence_level` | Yes | Highest evidence level currently supporting the contract. |
| `last_reviewed` | Yes | UTC date or `pending`. |
| `replacement` | No | Replacement contract ID when deprecated. |
| `notes` | No | Short scope/lifecycle note. |

## Current Registry

| contract_id | title | status | maturity | owner | path | evidence_level | last_reviewed | replacement | notes |
|---|---|---|---|---|---|---|---|---|---|
| `SC-BIOGEOCHEM-001` | Vegetation Biogeochemistry Exchange and Receiving-State Contract | `approved` | `active` | openWEPP maintainers + forest biogeochemistry reviewer | `docs/specifications/science-contracts/contracts/SC-BIOGEOCHEM-001.md` | `static` | `2026-08-11` |  | Mineral-N arbitration and litter/CWD C/N/dry-material receiving boundary; transformations remain an explicit dependency. |
| `SC-CLIMATE-001` | Climate Forcing Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-CLIMATE-001.md` | `static` | `2026-12-08` |  | v24 native phase-temperature precipitation packet; no activation. |
| `SC-EVAP-001` | Evapotranspiration Stress Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-EVAP-001.md` | `static` | `2026-12-08` |  | v41 native material-enthalpy ET boundary; no default activation. |
| `SC-GWBASEFLOW-001` | Groundwater Reservoir Baseflow Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-GWBASEFLOW-001.md` | `static` | `2026-07-08` |  | M-T2A linear groundwater-reservoir baseflow authority; implementation follows in M-T2B. |
| `SC-HYDRAULICS-001` | Overland Hydraulics Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-HYDRAULICS-001.md` | `static` | `2026-05-25` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-IMPOUND-001` | Surface Impoundment Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-IMPOUND-001.md` | `static` | `2026-05-28` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-IRRIG-001` | Irrigation Event Coupling Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-IRRIG-001.md` | `static` | `2026-05-23` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-LANDSURFACEENERGY-001` | Land-Surface Energy-Balance Process Contract | `in_review` | `draft` | openWEPP maintainers + land-surface-energy/hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md` | `static` | `2026-12-08` |  | v3 bounded native litter/soil and cross-caloric terminal-receipt authority; implementation/default activation remains HOLD. |
| `SC-NATIVEGROUND-001` | Native Snow-Free Litter and Soil Receiving-Ground Contract | `approved` | `active` | openWEPP maintainers + land-surface-energy/soil reviewer | `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md` | `static` | `2026-12-17` |  | v40 static ordinary warming/draining and V3 custody adopted after dual review; implementation, full-B and default qualification remain open. |
| `SC-NATIVEPARAM-001` | Bounded External Native-Ground Parameter Producer Contract | `approved` | `active` | openWEPP maintainers + land-surface-energy/soil reviewer | `docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md` | `static` | `2026-12-17` |  | v20 adopted static ordinary full-May input prescription; no physical-domain, calibration, solver, runtime qualification, or default expansion. |
| `SC-OFEROUTE-001` | Hillslope OFE-by-OFE Overland-Flow Routing Process Contract | `approved` | `active` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-OFEROUTE-001.md` | `static` | `2026-07-11` |  | Ratified D4 prerequisite; amendment history lives in the canonical contract. |
| `SC-OFEROUTE-002` | Hybrid Implicit-Explicit Kinematic-Wave Stepping Contract | `withdrawn` | `deprecated` | openWEPP maintainers + hydrology reviewer | `abandoned/hybrid-implicit-stepping:docs/specifications/science-contracts/contracts/SC-OFEROUTE-002.md` | `static` | `2026-07-07` |  | Withdrawn by ADR-0037; contract deleted from main with final working state archived on branch `abandoned/hybrid-implicit-stepping` at `b1d5fd4410b700012d857ef4056000163e6aa6a0`. |
| `SC-OUTPUT-WAT5-001` | Five-Minute Hillslope Water Diagnostic Output Contract | `approved` | `active` | openWEPP maintainers + hydrology/output reviewer | `docs/specifications/science-contracts/contracts/SC-OUTPUT-WAT5-001.md` | `static` | `2026-08-10` |  | Optional version-1 sparse 300-second WB14/WB19 diagnostic; no peak, HBP, routing, or erosion-cutover authority. |
| `SC-PERC-001` | Percolation Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-PERC-001.md` | `static` | `2026-06-02` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-PLANT-001` | Plant Growth Process Contract | `approved` | `active` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-PLANT-001.md` | `static` | `2026-12-16` |  | v41 defines explicit ordinary plant-free custody; general biology and default qualification remain open. |
| `SC-PRECIPCALORIC-001` | External Prescribed-Phase Precipitation Caloric Producer Contract | `approved` | `active` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-PRECIPCALORIC-001.md` | `static` | `2026-12-17` |  | v5 validates supplied witness/H consistency; no default activation. |
| `SC-RESIDUE-001` | Residue Management Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-RESIDUE-001.md` | `static` | `2026-12-08` |  | v27 native dry-litter versus LSE water/energy custody; no activation. |
| `SC-ROUTE-001` | Watershed Routing and Channel Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-ROUTE-001.md` | `static` | `2026-07-10` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-RUNOFFPART-001` | Surface Runoff Partition Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-RUNOFFPART-001.md` | `static` | `2026-06-14` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-SED-001` | Hillslope Erosion Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-SED-001.md` | `static` | `2026-12-08` |  | v64 bounded native class-wise canopy-response CK; no activation. |
| `SC-SNOWCOVER-001` | CTSM Source-Defined Fractional Snow-Cover and History Contract | `approved` | `active` | openWEPP maintainers + snow-process reviewer | `docs/specifications/science-contracts/contracts/SC-SNOWCOVER-001.md` | `static` | `2026-12-17` |  | v3 static phase-receipt/next-clock drainage custody adopted after dual review; source law unchanged and runtime/default qualification remains open. |
| `SC-SNOWENERGY-001` | Snow-Surface Energy and Sub-Canopy Longwave Contract | `in_review` | `draft` | openWEPP maintainers + snow-process reviewer | `docs/specifications/science-contracts/contracts/SC-SNOWENERGY-001.md` | `static` | `2026-12-08` |  | v14 bounded native terminal material/unallocated-energy receipt authority; existing production and activation remain HOLD. |
| `SC-SNOWFREEZE-001` | Snow and Freeze Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-SNOWFREEZE-001.md` | `static` | `2026-12-08` |  | v139 bounded native terminal/soil thermal receipt; production/cutover remain excluded. |
| `SC-SOIL-001` | Soil State and Erodibility Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-SOIL-001.md` | `static` | `2026-12-08` |  | v31 bounded native shared-grid enthalpy/impedance authority; no activation. |
| `SC-SUBHYD-001` | Subsurface Hydrology and Drainage Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-SUBHYD-001.md` | `static` | `2026-12-08` |  | v40 bounded native frozen-impedance packet boundary; no activation. |
| `SC-SYSTEM-001` | System Integration Boundary and Watershed Assembly Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-SYSTEM-001.md` | `static` | `2026-06-14` |  | Lifecycle-only row; amendment history lives in the canonical contract. |
| `SC-VEGETATION-001` | Native Vegetation State and Cross-Domain Boundary Contract | `in_review` | `draft` | openWEPP maintainers + forest ecohydrology/hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-VEGETATION-001.md` | `static` | `2026-12-08` |  | v6 `OPENWEPP_NATIVE_C3_ENTHALPY_V1` bounded global-radiation and enthalpy amendment; default activation and implementation remain HOLD. |
| `SC-WATBAL-001` | Water Balance Process Contract | `in_review` | `draft` | openWEPP maintainers + hydrology reviewer | `docs/specifications/science-contracts/contracts/SC-WATBAL-001.md` | `static` | `2026-12-08` |  | v189 native litter liquid-partition and withdrawal custody; no activation. |

## Entry Order

Sort rows by `contract_id`.
