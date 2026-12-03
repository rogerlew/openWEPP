---
contract_id: SC-INFILE-SOIL-001
title: Soil Input Parser Contract (.sol)
status: in_review
maturity: draft
owner: openWEPP
contract_version: 0.1.18
evidence_mode: Static
last_updated_utc: 2026-12-02T00:00:00Z
---

# SC-INFILE-SOIL-001 Soil Input Parser Contract

Status: `in_review`
Maturity: `draft`
Evidence mode: `Static`

## Evidence Anchors

- `[DIRECT][E-SPEC-SOL-01]` `/home/workdir/openWEPP/docs/specifications/wepp-input-files/specs/soil-file.spec.md` (canonical openWEPP soil input format and datver variants).
- `[DIRECT][E-SURVEY-SOL-01]` `/home/workdir/openWEPP/docs/planning/wepp-input-file-parser-survey.md` (`.sol` parser coverage and legacy/runtime provenance references).
- `[DIRECT][E-WF-SOL-01]` `/home/workdir/wepp-forest/src/infile.for` and `/home/workdir/wepp-forest/src/input.for` (legacy soil parse branches cited by survey).
- `[DIRECT][E-WF-SOL-02]` `/workdir/wepp-forest_260430_baseline/src/input.for:475-482` (legacy parser branch for `solwpv >= 7777` reads 8 OFE-header fields through `shcrit`, omitting `avke`).
- `[DIRECT][E-WF-SOL-03]` `/workdir/wepp-forest_260430_baseline/src/input.for:752-761,836-844,926-928`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` (legacy source-intent runtime conductivity projection: vertical `ssc1` accumulates inverse conductivity and hourly horizontal `ui_ssh1` accumulates thickness-weighted `ssc2*ui_anisrt`).
- `[DIRECT][E-WF-SOL-04]` `/workdir/wepp-forest_260430_baseline/src/input.for:668-675` and `/workdir/wepp-forest_260430_baseline/src/perc.for:186-213`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` (restrictive `kslast` is read without a positive-only rule; exact zero is retained and consumed as an impermeable lower boundary).
- `[DIRECT][E-WF-SOL-05]` `/workdir/wepp-forest_260430_baseline/src/infpar.for:615-647`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70` (`ksatfac` divides conductivity and `ksatrec` occurs only in exponential ratios, so both are dimensionless; `lkeff`/`keff` are mm h^-1).
- `[DIRECT][E-WP-SOL-01]` `/workdir/wepppy/wepp/soils/utils/wepp_soil_util.py` (`_parse_sol` parser surface cited by survey).
- `[DIRECT][E-OW-SOIL-SEAM-01]` `crates/openwepp-input-contract/src/parsers/soil.rs` and `crates/openwepp-hillslope-orchestrator/src/runtime_inputs/02_soil_slope.rs` (current parser and measured-theta runtime projection seam).
- `[DIRECT][E-AUTH-SOL-01]` `/home/workdir/openWEPP/docs/specifications/external-authority/required-suite-obligations.json` (`cas_l4_infile_soil_producer_contract_001` machine obligations for required symbol/order/arity and fixture-integrity guards).
- `[INFERENCE][E-PHYS-SOL-01]` Physical/common-sense invariants: positive layer depths, bounded volumetric fractions, non-negative conductivity and erodibility parameters.

## 1. Scope and Version Applicability

### 1.1 Scope

This contract governs parser behavior for surface `infile-soil-sol` (`.sol`) and typed handoff from source layer records into simulation-ready soil profile state.

### 1.2 Version/Datver Applicability Matrix

| Datver | Source-model stance | Simulation-model stance | Evidence |
| --- | --- | --- | --- |
| `97.5` | Accept. | Parse base profile+texture form. | `[DIRECT][E-SPEC-SOL-01]` |
| `2006.2` | Accept. | Parse base form + restrictive layer block. | `[DIRECT][E-SPEC-SOL-01]` |
| `7777` | Accept. | Parse extended layer hydraulic fields. | `[DIRECT][E-SPEC-SOL-01]` |
| `7778` | Accept. | Parse `7777` + anisotropy. | `[DIRECT][E-SPEC-SOL-01]` |
| `9002` | Accept. | Parse disturbed-land pre-layer controls + extended layer records. | `[DIRECT][E-SPEC-SOL-01]` |
| `9003` | Accept. | Parse disturbed-land + burn-code variant. | `[DIRECT][E-SPEC-SOL-01]` |
| `9005` | Accept. | Parse revegetation controls + extended layer records. | `[DIRECT][E-SPEC-SOL-01]` |
| `7778`, `9002`, `9003`, `9005` quoted OFE header form | Accept in strict and compatibility modes. | Header tokens may be single-quoted or double-quoted; trailing `avke` may be omitted and is normalized to `0.0` when omitted. | `[DIRECT][E-WF-SOL-01]`, `[DIRECT][E-WF-SOL-02]`, `[DIRECT][E-WP-SOL-01]` |
| `7778`, `9002`, `9003`, `9005` per-OFE restrictive-row form | Accept in strict and compatibility modes. | One restrictive-layer row may appear after each OFE layer block when all per-OFE rows are identical; normalized to one profile restrictive-layer state. | `[DIRECT][E-WP-SOL-01]` |
| unknown numeric | Strict reject. Compat reject unless explicitly allowlisted. | Emit typed `UnsupportedDatver`. | `[INFERENCE][E-SPEC-SOL-01]` |

## 2. Source Grammar and Source-vs-Simulation Model

### 2.1 Source Grammar (Normative Draft)

```ebnf
sol_file = datver_line solcom_line ntemp_ksflag_line ofe_block{ntemp} [restrictive_layer_line] ;

ofe_block = (policy_line line4_header | line4_header policy_line?) layer_row{nsl} [per_ofe_restrictive_line] ;

line4_header = (slid texid nsl salb sat ki kr shcrit avke)
             | (quoted(slid) quoted(texid) nsl salb sat ki kr shcrit [avke]) ;
policy_line = (ksatadj luse stext ksatfac ksatrec)
            | (ksatadj luse burn_code stext lkeff)
            | (ksatadj luse burn_code stext texid_enum uksat lkeff) ;
per_ofe_restrictive_line = slflag ui_bdrkth kslast ;  (* accepted when rows are identical across OFEs *)
```

### 2.2 Two-Layer Model Contract

- Source model preserves datver-specific row shape exactly and records per-OFE raw layer rows.
- Simulation model normalizes to typed `SoilProfile` with:
  - canonical core OFE fields,
  - typed layer vector,
  - optional disturbed/revegetation policy block,
  - optional restrictive-layer block.

## 3. Variables and Units

| Symbol | Source-model field | Simulation-model field | Units | Type | Cardinality | Required | Datver applicability | Default/derivation | openWEPP alias |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `datver` | `header.datver` | `soil.version.datver` | none | real | 1 | yes | all | none | `soil.datver` |
| `solcom` | `header.solcom` | `soil.meta.comment` | text | string | 1 | yes | all | none | `soil.comment` |
| `ntemp` | `header.ntemp` | `soil.ofe_count` | count | int | 1 | yes | all | none | `soil.ofe_count` |
| `ksflag` | `header.ksflag` | `soil.mode.ks_adjust_enabled` | flag | int/bool | 1 | yes | all | bool derived | `soil.ksflag` |
| `slid` | `ofe[i].slid` | `soil.ofe[i].soil_id` | text | string | ntemp | yes | all | none | `soil_id` |
| `texid` | `ofe[i].texid` | `soil.ofe[i].texture_id` | text | string | ntemp | yes | all | none | `texture_id` |
| `nsl` | `ofe[i].nsl` | `soil.ofe[i].layer_count` | count | int | ntemp | yes | all | none | `layer_count` |
| `salb` | `ofe[i].salb` | `soil.ofe[i].albedo` | fraction | real | ntemp | yes | all | none | `albedo` |
| `sat` | `ofe[i].sat` | `soil.ofe[i].initial_sat` | m/m | real | ntemp | yes | all | none | `initial_sat` |
| `ki` | `ofe[i].ki` | `soil.ofe[i].ki_base` | kg*s/m^4 | real | ntemp | yes | all | none | `ki_base` |
| `kr` | `ofe[i].kr` | `soil.ofe[i].kr_base` | s/m | real | ntemp | yes | all | none | `kr_base` |
| `shcrit` | `ofe[i].shcrit` | `soil.ofe[i].tau_c_base` | N/m^2 | real | ntemp | yes | all | none | `tau_c_base` |
| `avke` | `ofe[i].avke` | `soil.ofe[i].avke_mm_h` | mm/h | real | ntemp | yes | all | quoted `7778/9002/9003/9005` forms may omit trailing field, normalized to `0.0` | `avke_mm_h` |
| `solthk` | `layer[j].solthk` | `soil.ofe[i].layers[j].depth_mm` | mm | real | sum(nsl) | yes | all | none | `depth_mm` |
| `sand` | `layer[j].sand` | `soil.ofe[i].layers[j].sand_pct` | % | real | sum(nsl) | conditional | all | none | `sand_pct` |
| `clay` | `layer[j].clay` | `soil.ofe[i].layers[j].clay_pct` | % | real | sum(nsl) | conditional | all | none | `clay_pct` |
| `orgmat` | `layer[j].orgmat` | `soil.ofe[i].layers[j].orgmat_pct` | % vol | real | sum(nsl) | conditional | all | none | `orgmat_pct` |
| `cec` | `layer[j].cec` | `soil.ofe[i].layers[j].cec_meq_100g` | meq/100g | real | sum(nsl) | conditional | all | none | `cec_meq_100g` |
| `rfg` | `layer[j].rfg` | `soil.ofe[i].layers[j].rock_frag_pct` | % vol | real | sum(nsl) | conditional | all | none | `rock_frag_pct` |
| `bd` | `layer[j].bd` | `soil.ofe[i].layers[j].bulk_density_g_cm3` | g/cm^3 | real | sum(nsl) | conditional | 7777+ | none | `bulk_density_g_cm3` |
| `ksat` | `layer[j].ksat` | `soil.ofe[i].layers[j].ksat_mm_h` | mm/h | real | sum(nsl) | conditional | 7777+ | none | `ksat_mm_h` |
| `anisotropy` | `layer[j].anisotropy` | `soil.ofe[i].layers[j].anisotropy_ratio` | ratio | real | sum(nsl) | conditional | 7778+ | default `1.0` when not present | `anisotropy_ratio` |
| `fc` (measured) | `layer[j].fc` | `soil.ofe[i].layers[j].fc_measured` | m^3/m^3 | real | sum(nsl) | conditional | 7777+ | none | `fc_measured` |
| `wp` (measured) | `layer[j].wp` | `soil.ofe[i].layers[j].wp_measured` | m^3/m^3 | real | sum(nsl) | conditional | 7777+ | none | `wp_measured` |
| `theta_r` | `layer[j].theta_r` | `soil.ofe[i].layers[j].theta_r_rosetta` | m^3/m^3 | real | sum(nsl) | conditional | 9002+ | none | `theta_r_rosetta` |
| `theta_s` | `layer[j].theta_s` | `soil.ofe[i].layers[j].theta_s_rosetta` | m^3/m^3 | real | sum(nsl) | conditional | 9002+ | none | `theta_s_rosetta` |
| `alpha` | `layer[j].alpha` | `soil.ofe[i].layers[j].alpha_vg` | 1/cm | real | sum(nsl) | conditional | 9002+ | none | `alpha_vg` |
| `npar` | `layer[j].npar` | `soil.ofe[i].layers[j].npar_vg` | none | real | sum(nsl) | conditional | 9002+ | none | `npar_vg` |
| `ks` | `layer[j].ks` | `soil.ofe[i].layers[j].ks_rosetta_cm_d` | cm/day | real | sum(nsl) | conditional | 9002+ | none | `ks_rosetta_cm_d` |
| `wp` (Rosetta) | `layer[j].wp_rosetta` | `soil.ofe[i].layers[j].wp_rosetta` | m^3/m^3 | real | sum(nsl) | conditional | 9002+ | appended field in 9002+ layer rows | `wp_rosetta` |
| `fc` (Rosetta) | `layer[j].fc_rosetta` | `soil.ofe[i].layers[j].fc_rosetta` | m^3/m^3 | real | sum(nsl) | conditional | 9002+ | appended field in 9002+ layer rows | `fc_rosetta` |
| `ksatadj` | `ofe[i].disturbed_hdr.ksatadj` | `soil.ofe[i].disturbed_policy.ksatadj` | flag | int | 0..ntemp | conditional | 9002+ | none | `ksatadj` |
| `luse` | `ofe[i].disturbed_hdr.luse` | `soil.ofe[i].disturbed_policy.luse` | enum/text | string | 0..ntemp | conditional | 9002+ | none | `luse` |
| `stext` | `ofe[i].disturbed_hdr.stext` | `soil.ofe[i].disturbed_policy.stext` | enum/text | string | 0..ntemp | conditional | 9002+ | none | `stext` |
| `ksatfac` | `ofe[i].disturbed_hdr.ksatfac` | `soil.ofe[i].disturbed_policy.ksatfac` | dimensionless ratio/divisor | real | 0..ntemp | conditional | 9002 | no conversion; legacy raw-field label `ksatfac_mm_h` is compatibility-only and does not declare units | `ksatfac` |
| `ksatrec` | `ofe[i].disturbed_hdr.ksatrec` | `soil.ofe[i].disturbed_policy.ksatrec` | dimensionless recovery-shape coefficient | real | 0..ntemp | conditional | 9002 | parser admission remains existing non-negative policy; active `solwpv=9001` use requires finite positive values; legacy raw-field label `ksatrec_per_day` is compatibility-only and does not declare units | `ksatrec` |
| `burn_code` | `ofe[i].disturbed_hdr.burn_code` | `soil.ofe[i].disturbed_policy.burn_code` | code | int | 0..ntemp | conditional | 9003+ | none | `burn_code` |
| `lkeff` | `ofe[i].disturbed_hdr.lkeff` | `soil.ofe[i].disturbed_policy.ksat_lower_mm_h` | mm/h | real | 0..ntemp | conditional | 9003+ | none | `ksat_lower_mm_h` |
| `texid_enum` | `ofe[i].reveg_hdr.texid_enum` | `soil.ofe[i].reveg_policy.texture_enum` | enum | int | 0..ntemp | conditional | 9005 | none | `texture_enum` |
| `uksat` | `ofe[i].reveg_hdr.uksat` | `soil.ofe[i].reveg_policy.ksat_upper_mm_h` | mm/h | real | 0..ntemp | conditional | 9005 | none | `ksat_upper_mm_h` |
| `slflag,ui_bdrkth,kslast` | `footer.restrictive` | `soil.restrictive_layer` | flag, mm, mm/h | record | 0..1 | conditional | 2006.2,7777,7778,9002,9003,9005 | when `slflag=1`, `ui_bdrkth>0` and finite `kslast>=0`; exact-zero `kslast` is an active impermeable boundary. Per-OFE rows are accepted for `7778/9002/9003/9005` when all rows are identical and normalize to one profile row | `restrictive_layer` |

## 4. Propagation Map Table

| Source symbol | Parser model field | Runtime state field | Owning module | Phase | Mutability | Downstream consumers | Guard IDs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `datver` | `header.datver` | `soil.version.datver` | `input::soil` | init | immutable | parser compatibility gate | `G-SOL-001` |
| `ntemp` | `header.ntemp` | `soil.ofe_count` | `input::soil` | init | immutable | OFE topology consistency checks | `G-SOL-002` |
| `ksflag` | `header.ksflag` | `soil.mode.ks_adjust_enabled` | `input::soil` | init | immutable | conductivity/frost coupling policy | `G-SOL-003` |
| `slid,texid,nsl` | `ofe[i].header` | `soil.ofe[i].id_and_counts` | `input::soil` | init | immutable | profile loader | `G-SOL-004` |
| `salb,sat,ki,kr,shcrit,avke` | `ofe[i].base_fields` | `soil.ofe[i].base_params` | `input::soil` | init | immutable | watbal, evap, erodibility initialization | `G-SOL-005` |
| `solthk,sand,clay,orgmat,cec,rfg` | `ofe[i].layers[j].texture_rows` | `soil.ofe[i].layers[j].texture_state` | `input::soil` | init,daily | immutable | watbal, evap, erosion, root-zone accounting | `G-SOL-006`, `G-SOL-007` |
| `bd,ksat,anisotropy,fc,wp (measured)` | `ofe[i].layers[j].hydraulic_rows` | `soil.ofe[i].layers[j].hydraulic_state` | `input::soil` | init,daily,event | immutable | infiltration, percolation, freeze-thaw conductivity logic, hourly lateral horizontal conductivity projection | `G-SOL-006`, `G-SOL-007`, `G-SOL-015` |
| `theta_r,theta_s,alpha,npar,ks,wp(rosetta),fc(rosetta)` | `ofe[i].layers[j].rosetta_rows` | `soil.ofe[i].layers[j].rosetta_state` | `input::soil` | immutable parser custody | immutable | no current runtime consumer established by the parser/projection seam; distinct measured-theta lineage remains authoritative | `G-SOL-006`, `G-SOL-008` |
| `ksatadj,ksatfac,ksatrec,lkeff` | `ofe[i].policy_hdr` | `soil.ofe[i].policy_state` | `input::soil` | init,daily,event | immutable | admitted disturbed-land conductivity projection | `G-SOL-008` |
| `luse` | `ofe[i].policy_hdr` | `soil.ofe[i].policy_state` | `input::soil` | init | immutable | forest land-use reconciliation where admitted | `G-SOL-008` |
| `stext,burn_code,texid_enum,uksat` | `ofe[i].policy_hdr` | parsed policy custody | `input::soil` | parse finalize | immutable | no current runtime consumer established; no lifecycle inference | `G-SOL-008` |
| restrictive layer row | `footer.restrictive` | `soil.restrictive_layer` | `input::soil` | init | immutable | percolation lower-bound condition | `G-SOL-009` |

## 5. State Ownership and Mutability

- `input::soil` owns source parse tree and normalized `SoilProfile` state. `[INFERENCE][E-SURVEY-SOL-01]`
- Parsed source records are immutable after parse success.
- Kernel modules may maintain mutable dynamic soil process state separately, but immutable parsed inputs cannot be mutated ad hoc.
- Forbidden mutation path: runtime hydrology/erosion modules overwriting parsed layer identity/ordering or datver-governed fields in place.

## 6. Derived Rules and Closure Hooks

| Derivation ID | Rule | Timing | Closure hook |
| --- | --- | --- | --- |
| `D-SOL-001` | Derive cumulative layer bottoms and verify strictly increasing `solthk` per OFE. | parse finalize | `C-SOL-001` |
| `D-SOL-002` | Normalize optional disturbed/reveg control blocks into one policy enum surface by datver. | per OFE parse finalize | `C-SOL-002` |
| `D-SOL-003` | Derive restrictive-layer effective presence from `slflag`; when active require positive finite thickness and finite non-negative `kslast`. Exact-zero conductivity preserves active presence and means an impermeable lower boundary. | footer parse finalize | `C-SOL-003` |
| `D-SOL-004` | For explicit-measured-payload families `7777`, `7778`, `9002`, `9003`, and `9005`, current runtime projection derives canonical hydrology `thetdr`/`thetfc` from measured `wp`/`fc` through the baseline-normalized corrected-layer and SCON/`cpm` lineage. Rosetta fields remain parsed custody only; they are not a current projection fallback or precedence source. Missing required measured values fail closed with typed normalization-input errors. | parser-to-runtime seam projection | `C-SOL-004` |
| `D-SOL-005` | Runtime export of disturbed-land conductivity-adjustment regime metadata is deterministic and fail-closed: `solwpv := datver_raw`; per-OFE policy aliases (`ofe{i}_ksatadj`, `ofe{i}_ksatfac`, `ofe{i}_ksatrec`, `ofe{i}_lkeff`) are projected when datver policy fields exist; primary OFE aliases (`ksatadj`, `ksatfac`, `ksatrec`, `lkeff`) mirror OFE1. `ksatfac` and `ksatrec` forward unchanged as dimensionless raw values despite legacy runtime field labels ending `_mm_h` and `_per_day`; `lkeff` remains mm/h. Existing parser admission remains non-negative; active `solwpv=9001` runtime use requires finite positive `ksatfac`/`ksatrec`. When policy is absent, `ksatadj := 0` and regime-only fields remain omitted. | parser-to-runtime seam projection | `C-SOL-005` |
| `D-SOL-006` | Runtime conductivity export across 200 mm normalized layers preserves the baseline split between vertical and hourly-horizontal conductivity: for normalized layers with bottom depth `<= 0.2 m`, the source `ksat` used for each overlapped source segment is the top source-layer `ksat`; below that top interval, vertical percolation `ssc` / `wb18_perc_ssc_####` is the layer thickness divided by `Σ(thickness_source / ksat_source)`, while hourly horizontal `ui_ssh` / `wb19_lateral_ssh_####` is the thickness-weighted arithmetic mean of `ksat_source * anisotropy_source`. The two surfaces may be equal for homogeneous layers but must not be aliased. | parser-to-runtime seam projection | `C-SOL-006` |
| `D-SOL-007` | The admitted selected baseline-IDAT startup is exactly `datver=9002`, one OFE, default `TILAGE(0.1,0.2 m)`, and binary parsed `ksflag`. It retains immutable INPUT-normalized vertical `ssc` and horizontal `ui_ssh` separately through the two leading 0.1 m TILAGE copies and SCON correction into the runtime seed. Both conductivity surfaces are finite positive values; horizontal `ui_ssh` derives from positive `ksat*anisotropy` and cannot be zero. `ksflag=0` disables only FROSTN dispatch; snow/WINTER remains independently dispatched. Any selected non-9002 mode, nonbinary `ksflag`, unsupported geometry, invalid conductivity source, or aliased lateral surface fails closed; compatibility projection is not a fallback. | selected startup parser-to-runtime seam | `C-SOL-007` |

Closure hooks:
- `C-SOL-001`: layer-depth closure and count closure (`nsl` rows present).
- `C-SOL-002`: datver-policy-row arity closure.
- `C-SOL-003`: restrictive-layer field closure and domain checks.
- `C-SOL-004`: measured-family runtime theta lineage closure through baseline normalization and SCON/`cpm` correction (no Rosetta substitution or silent defaults when required measured values are missing).
- `C-SOL-005`: runtime `ksatadj` regime export closure (`solwpv` + policy aliases) with no silent fabrication of regime-only fields.
- `C-SOL-006`: runtime conductivity projection closure (top-200 mm source `ksat` rule, `ssc` harmonic/inverse-conductivity normalized below the top interval, `ui_ssh` arithmetic `ksat*anisotropy`, non-aliased split-layer tests).
- `C-SOL-007`: selected baseline-IDAT startup closure (authoritative mode/geometry/`ksflag` admission, finite positive vertical/lateral conductivity custody through TILAGE/SCON, and snow-versus-FROSTN dispatch separation).

## 7. Validation and Error Taxonomy

| Error ID | Class | Trigger |
| --- | --- | --- |
| `SOL-E-001` | syntax | numeric parse failure (`TokenParseError`) |
| `SOL-E-002` | syntax | insufficient rows for declared counts (`UnexpectedEof`/`RecordCountError`) |
| `SOL-E-003` | semantic | unsupported datver (`UnsupportedDatver`) |
| `SOL-E-004` | semantic | invalid OFE/layer counts (`FieldRangeError`) |
| `SOL-E-005` | semantic | invalid layer-domain values (negative depths, out-of-range fractions, negative conductivity) |
| `SOL-E-006` | semantic | datver row-shape mismatch (`VariantArityError`) |
| `SOL-E-007` | cross-file | OFE count mismatch vs slope/management topology (`CrossFileConsistencyError`) |
| `SOL-E-008` | cross-file | incompatible soil-version policy with required sidecar/frost mode (`CrossFileConsistencyError`) |
| `SOL-E-009` | runtime-guard | post-parse closure hook failure (`InvariantViolation`) |

No silent fallback masking for invalid required inputs. `[DIRECT][E-SPEC-SOL-01]`, `[INFERENCE][E-SURVEY-SOL-01]`

## 8. Cross-File Consistency Constraints

1. `ntemp` must align with OFE partition for hillslope mode and with channel-count semantics when soil entries are channel-scoped. `[DIRECT][E-SPEC-SOL-01]`, `[INFERENCE][E-SURVEY-SOL-01]`
2. Soil layer records must satisfy declared `nsl` per OFE exactly. `[DIRECT][E-SPEC-SOL-01]`
3. Disturbed/revegetation policy fields (`9002+`) must be interpreted consistently with management/use-mode inputs and downstream disturbed-land logic. `[DIRECT][E-SPEC-SOL-01]`, `[INFERENCE][E-SURVEY-SOL-01]`
4. Restrictive-layer fields must be consistent with percolation subsystem expectations when `slflag=1`. `[DIRECT][E-SPEC-SOL-01]`, `[INFERENCE][E-PHYS-SOL-01]`
5. Topology authority is mode-scoped: hillslope runs validate `ntemp == nofe`; watershed/channel-scoped runs validate `ntemp == nchan` from watershed structure surfaces; mixed-scope inputs are rejected as `CrossFileConsistencyError`. `[DIRECT][E-SPEC-SOL-01]`, `[INFERENCE][E-SURVEY-SOL-01]`

## 9. Boundary Export Mapping

| Canonical symbol(s) | Internal runtime field | Boundary surface | Boundary field mapping | Notes |
| --- | --- | --- | --- | --- |
| `datver,solcom,ntemp,ksflag` | `soil.version`, `soil.meta`, `soil.mode` | hillslope/watershed parse result payload | same canonical names in metadata block | no parser-side coercion |
| `slid,texid,nsl,salb,sat,ki,kr,shcrit,avke` | `soil.ofe[*].base_params` | runtime initialization payload | aliases from Section 3; units preserved | shared across watbal/evap/erosion setup |
| `solthk,sand,clay,orgmat,cec,rfg,bd,ksat,anisotropy,fc,wp,theta_r,theta_s,alpha,npar,ks,wp(rosetta),fc(rosetta)` | `soil.ofe[*].layers[*]` | interchange/hydrology-state export | canonical symbol continuity with explicit alias names for duplicate `wp`/`fc` fields | measured vs Rosetta variants remain distinct in boundary schema |
| `wp(measured),fc(measured)` | `soil.ofe[*].layers[*]` | hillslope runtime seed projection (`thetdr`,`thetfc`) | for explicit-measured-payload `7777`/`7778`/`9002`/`9003`/`9005`, baseline normalization plus SCON/`cpm` derives `thetdr`/`thetfc` from measured `wp`/`fc`; Rosetta fields are not projected here | missing/non-finite measured inputs fail closed with typed normalization-input errors |
| `ksat,anisotropy` | `soil.ofe[*].layers[*]` | hillslope runtime conductivity projection (`ssc`,`wb18_perc_ssc_####`,`wb19_lateral_ssh_####`) | for normalized layers with bottom `<= 0.2 m`, use top source-layer `ksat` for overlapped source segments; below that interval, `ssc := thickness / Σ(thickness_source/ksat_source)` over each normalized runtime layer; `wb19_lateral_ssh := Σ(thickness_source*ksat_source*anisotropy_source)/thickness` for modern hourly horizontal conductivity | `ssc` and `wb19_lateral_ssh` are distinct runtime surfaces; `wb19_lateral_ssh` defaults source anisotropy to `1.0` only where the datver omits anisotropy |
| `ksatadj,ksatfac,ksatrec,lkeff` | `soil.ofe[*].policy_state` | admitted disturbed-policy runtime projection | exported only on the datver-scoped projection surface | missing datver-inapplicable fields are omitted, not default-filled |
| `luse` | `soil.ofe[*].policy_state` | forest land-use reconciliation | admitted separately where that reconciliation applies | no conductivity-law inference |
| `stext,burn_code,texid_enum,uksat` | `soil.ofe[*].policy_state` | parser/interchange custody | retained in parsed datver-scoped policy state; no current runtime export is asserted | HOLD remains for any future consumer/policy |
| `datver_raw,ksatadj,ksatfac,ksatrec,lkeff` | `soil.version.datver` + `soil.ofe[*].policy_state` | hillslope runtime seed projection (`solwpv`,`ksatadj`,`ksatfac`,`ksatrec`,`lkeff`) | `solwpv := datver_raw`; primary aliases mirror OFE1 policy; per-OFE aliases prefixed `ofe{i}_*`; `ksatfac`/`ksatrec` forward unchanged as dimensionless values and `lkeff` as mm/h | Compatibility implementation labels `ksatfac_mm_h` and `ksatrec_per_day` are raw-field names only, not unit conversions or public aliases; `ksatadj` defaults to `0` only when policy is absent; regime-only fields are not synthetic defaults |
| `slflag,ui_bdrkth,kslast` | `soil.restrictive_layer` | lower-boundary/percolation payload | exported as optional restrictive-layer object | present only when `slflag=1` |

## 10. Compatibility Policy

- Strict mode:
  - accept only allowlisted datver variants;
  - reject row-shape mismatches and policy-block arity violations;
  - accept `9002/9003/9005` policy rows in either policy-first or
    header-first order when row arity/order is canonical;
  - accept quoted `7778/9002/9003/9005` headers with optional missing trailing
    `avke` (`avke := 0.0`) and quote-tokenization preserved;
  - accept per-OFE restrictive rows for `7778/9002/9003/9005` when all
    per-OFE rows are identical;
  - reject unknown/ambiguous disturbed-land policy shapes.
- Compatibility mode:
  - does not silently rewrite between datver variants;
  - accepts the same quoted-token and row-ordering envelopes as strict mode;
  - for `7778/9002/9003/9005` quoted header forms, accepts either:
    - 9-token headers (`slid texid nsl salb sat ki kr shcrit avke`), or
    - 8-token headers (`slid texid nsl salb sat ki kr shcrit`) with explicit
      normalization `avke := 0.0`;
  - accepts `9002/9003/9005` policy rows in either canonical policy-first
    order (`policy -> header`) or legacy header-first order (`header -> policy`);
  - accepts `7778/9002/9003/9005` per-OFE restrictive rows when rows are
    pairwise identical before profile-level normalization;
  - accepts both single-quoted and double-quoted `slid`/`texid`/`luse`/`stext`
    tokens when quote-tokenization is lossless and arity/order remain canonical;
  - may allow explicitly configured legacy aliases only when row-shape mapping is lossless and documented.

Unsupported forms must fail with typed errors from Section 7.

## 11. Guard Map and Invariant Linkage

| Guard ID | Invariant / rule | Enforcement path | Failure behavior |
| --- | --- | --- | --- |
| `G-SOL-001` | datver allowlist | header parse | `SOL-E-003` |
| `G-SOL-002` | `ntemp` positive and bounded | header parse | `SOL-E-004` |
| `G-SOL-003` | `ksflag` enum/domain | header parse | `SOL-E-005` |
| `G-SOL-004` | per-OFE header arity and `nsl` domain | OFE header parse | `SOL-E-004`/`SOL-E-006` |
| `G-SOL-005` | base parameter domains (`sat`, `ki`, `kr`, `shcrit`, `avke`) | OFE header parse | `SOL-E-005` |
| `G-SOL-006` | layer record arity by datver | layer parse | `SOL-E-006` |
| `G-SOL-007` | monotone positive `solthk`, bounded fractions | layer closure | `SOL-E-005`/`SOL-E-009` |
| `G-SOL-008` | disturbed/reveg policy row validity, including compatibility quote-tokenization for whitespace-bearing `luse`/`stext` policy-row fields | policy parse | `SOL-E-006`/`SOL-E-005` |
| `G-SOL-009` | restrictive-layer closure: active rows require positive finite `ui_bdrkth` and finite non-negative `kslast`; zero conductivity remains active/impermeable | footer parse | `SOL-E-009` |
| `G-SOL-010` | quoted header parse (`7778/9002/9003/9005`) must unquote to exactly two identifier fields (`slid`,`texid`) and preserve numeric arity/order for remaining fields with either 9-token form (includes `avke`) or 8-token form (omits `avke`, normalized to `0.0`); single/double quotes are both accepted | OFE header parse | `SOL-E-006` |
| `G-SOL-011` | per-OFE restrictive-layer rows (`7778/9002/9003/9005`) must either be absent or pairwise identical before profile-level normalization | OFE/footer parse | `SOL-E-006` |
| `G-SOL-012` | for explicit-measured-payload `7777`/`7778`/`9002`/`9003`/`9005`, runtime theta lineage requires finite `wp_measured` and `fc_measured` for every required layer before baseline normalization and SCON/`cpm` correction; Rosetta fields cannot substitute and no silent default is permitted | parser-to-runtime seam projection | typed `MissingCorrectedLayerNormalizationInput` / non-finite normalization-input failure |
| `G-SOL-013` | runtime `ksatadj` regime metadata export closure requires finite `solwpv` and binary `ksatadj` aliases; active-regime fields (`ksatfac`, `ksatrec`, `lkeff`) must only be exported from datver-applicable policy records | parser-to-runtime seam projection | typed runtime seam failure (`HS-RUNTIME-E-*`) |
| `G-SOL-014` | required producer-contract anti-drift obligations for canonical symbols and datver row envelopes must pass via suite `cas_l4_infile_soil_producer_contract_001` (required/hard-fail) including fixture lock/provenance integrity | release-gate authority lane (`required`) | release gate hard-fail |
| `G-SOL-015` | runtime conductivity projection must reject missing, non-finite, or non-positive source `ksat`; normalized layers with bottom `<= 0.2 m` must apply the top source-layer `ksat` rule; split-source normalized layers below that interval must compute vertical `ssc` by inverse-conductivity weighting and hourly `ui_ssh` by arithmetic `ksat*anisotropy` weighting | parser-to-runtime seam projection | typed runtime seam failure (`HS-RUNTIME-E-*`) |
| `G-SOL-016` | selected baseline-IDAT startup requires exactly `datver=9002`, one OFE, default 0.1/0.2 m TILAGE, and `ksflag∈{0,1}`; it retains independent finite positive `ssc` and `ui_ssh` through the split grid and rejects every unsupported selected mode instead of using compatibility projection | selected startup parser-to-runtime seam | typed runtime seam failure (`HS-RUNTIME-E-*`) |

## 12. Symbol Alias Map

Canonical soil symbols are preserved (`datver`, `solcom`, `ntemp`, `ksflag`, `slid`, `texid`, `nsl`, `salb`, `sat`, `ki`, `kr`, `shcrit`, `avke`, `solthk`, `ksat`, `anisotropy`, `fc`, `wp`, `ksatadj`, `luse`, `stext`, `ksatfac`, `ksatrec`, `burn_code`, `texid_enum`, `uksat`, `lkeff`, `slflag`, `ui_bdrkth`, `kslast`).

| Canonical symbol | Boundary/API name | Scope | Units check | Owner contract | Evidence |
| --- | --- | --- | --- | --- | --- |
| `datver`, `ksflag` | `TypedSoilWb11RuntimeProjection.solwpv`, selected-startup parsed `ksflag` | parsed header and datver/compatibility selection | `datver` is a unitless version scalar and `ksflag` a binary flag; neither is converted | `SC-INFILE-SOIL-001` | `[DIRECT][Static]` |
| `solthk` | `TypedSoilWb11LayerRuntimeProjection.solthk_m`; `TypedSoilWb11RuntimeProjection.solthk_m` | cumulative lower-bound depth on the normalized WB11 seed grid, not layer thickness | parsed `mm` cumulative depth is projected as `m` by `/1000`; per-layer `dg_m` remains the distinct thickness surface | `SC-INFILE-SOIL-001`, `SC-SOIL-001` | `[DIRECT][Static]` |
| `ksat`, `anisotropy` | `TypedSoilWb11LayerRuntimeProjection.ssc_m_s`; `TypedSoilWb11LayerRuntimeProjection.lateral_ssh_m_s`; `wb19_lateral_ssh_####` | normalized vertical and hourly-horizontal conductivity projection | source `ksat` `mm/h` is converted to `m/s` by the declared projection; `ui_ssh` applies dimensionless anisotropy and remains a separate horizontal surface | `SC-INFILE-SOIL-001`, `SC-PERC-001`, `SC-SUBHYD-001` | `[DIRECT][Static]` |
| `ksatfac`, `ksatrec` | `TypedSoilWb11RuntimeProjection.ksatfac_mm_h`, `TypedSoilWb11RuntimeProjection.ksatrec_per_day` | disturbed-policy projection | dimensionless raw values are forwarded without conversion; historical Rust suffixes do not declare dimensions | `SC-INFILE-SOIL-001` | `[DIRECT][Static]` |
| `lkeff` | `TypedSoilWb11RuntimeProjection.lkeff_mm_h` | disturbed-policy projection | `mm/h` is preserved | `SC-INFILE-SOIL-001` | `[DIRECT][Static]` |
| `wp`, `fc` (measured) | `TypedSoilWb11LayerRuntimeProjection.thetdr`; `TypedSoilWb11LayerRuntimeProjection.thetfc` | parser-to-runtime hydraulic projection | for explicit-measured-payload `7777`/`7778`/`9002`/`9003`/`9005`, each output is baseline-normalized and SCON/`cpm`-corrected from measured input while preserving `m^3/m^3`; Rosetta fields have no current projection alias | `SC-INFILE-SOIL-001`, `SC-SOIL-001` | `[DIRECT][Static]` |

## 13. HOLD Gap Register

| Gap ID | Statement | Evidence | Disposition |
| --- | --- | --- | --- |
| `SOL-GAP-001` | `D-SOL-004` identifies the actual measured-family parser-to-runtime lineage: canonical `thetdr`/`thetfc` derive from measured `wp`/`fc` through baseline normalization and SCON/`cpm`; missing required measured inputs fail typed normalization. Source inspection establishes no current executable Rosetta-theta consumer at this seam; Rosetta parser fields are custody only. The residual prospective policy scope is parsed `97.5`/`2006.2` base rows lacking measured theta: future runtime admission needs separately authorized inputs and consumer policy, not inferred Rosetta precedence. `SC-SOIL-001#OBL-SOIL-P-019` and AUTH12 retain measured-theta authority for `7777`, `7778`, `9002`, `9003`, and `9005` with explicit payloads. | `[DIRECT][E-SPEC-SOL-01]`, `[DIRECT][E-OW-SOIL-SEAM-01]`, `[DIRECT][SC-SOIL-001#OBL-SOIL-P-019]` | `runtime seam RESOLVED; prospective policy HOLD` |
| `SOL-GAP-002` | `ksflag` frost/freeze suppression behavior remains unformalized as a portable parser-contract compatibility rule. `SC-SNOWFREEZE-001#OBL-SNOWFREEZE-P-074` admits only its fully evidenced `9002` single-OFE, default-no-operation, zero-initial-frost, SCON-override-absent conjunction; it does not close or generalize this gap. | `[DIRECT][E-SPEC-SOL-01]`, `[INFERENCE][E-WF-SOL-01]` | `HOLD` |
| `SOL-GAP-003` | `9005` parser custody is concrete in `DisturbedPolicy::V9005 { texid_enum, uksat_mm_h, lkeff_mm_h, ... }`. Current typed projection consumes shared `ksatadj` and `lkeff_mm_h`; forest land-use reconciliation separately consumes `luse`. No current projection field or admitted consumer is established for `texid_enum` or `uksat_mm_h`, and no distinct 9005 revegetation conductivity law is established. | `[DIRECT][E-SPEC-SOL-01]`, `[DIRECT][E-WP-SOL-01]`, `[DIRECT][E-OW-SOIL-SEAM-01]` | `HOLD` |

## 14. Revision History

| Date UTC | Version | Change |
| --- | --- | --- |
| `2026-12-02` | `0.1.18` | Corrected stale Rosetta-precedence claims: explicit measured-payload families derive theta through baseline normalization and SCON/`cpm`, while Rosetta fields remain parser custody without a proven runtime consumer. Identified concrete V9005 parser/projection/land-use surfaces and retained prospective `texid_enum`/`uksat_mm_h` and non-runtime-policy HOLD. No parser, runtime, unit, or lifecycle change. |
| `2026-12-02` | `0.1.17` | Re-exposed the existing field specification and legacy/runtime alias material under canonical `Variables and Units` and `Symbol Alias Map` headings. This is a schema-only repair: parser semantics, units, aliases, guards, bindings, lifecycle and BEI applicability are unchanged. |
| `2026-12-01` | `0.1.16` | COMPATFROST01 amendment records that the `SC-SNOWFREEZE-001#OBL-SNOWFREEZE-P-074` compatibility exception is a pinned runtime conjunction, not portable `ksflag` parser semantics; `SOL-GAP-002` remains HOLD. |
| `2026-12-01` | `0.1.15` | STARTUPGRID02 amendment: makes selected-startup `ssc`/`ui_ssh` finite-positive domain explicit, retaining baseline `ksat>0` and anisotropy `>0` authority and requiring layer-indexed failure before TILAGE/SCON publication. |
| `2026-12-01` | `0.1.14` | STARTUPGRID01 amendment: admits only the selected `9002` single-OFE default-TILAGE lane, carries independent normalized vertical `ssc` and horizontal `ui_ssh` through the split/SCON seed, makes `ksflag` binary and separates its FROSTN effect from snow/WINTER; unsupported selected modes fail closed without compatibility fallback. |
| `2026-12-01` | `0.1.13` | Corrected baseline-authoritative `ksatfac`/`ksatrec` dimensions to dimensionless and documented historical raw-field labels as no-conversion compatibility spelling; active-9001 positivity is runtime-only. `lkeff`/`keff` remain mm/h. No parser, runtime, or public input-token behavior changed. |
| `2026-07-13` | `0.1.12` | INTVAL restrictive-boundary amendment: explicitly locked the parser/runtime domain already accepted by the typed parser and pinned baseline—active `kslast` is finite non-negative, with exact zero preserved as an impermeable lower boundary. |
| `2026-06-18` | `0.1.11` | BASECOND01 amendment: made 200 mm runtime conductivity projection explicit: top normalized interval applies the baseline top source-layer `ksat` rule, vertical `ssc` / `wb18_perc_ssc_####` below that interval uses inverse-conductivity normalization, while modern hourly `ui_ssh` / `wb19_lateral_ssh_####` remains arithmetic from `ksat*anisotropy`; added closure hook `C-SOL-006` and guard `G-SOL-015`. |
| `2026-06-01` | `0.1.10` | SOILAUTH03 amendment: added required producer-contract anti-drift authority linkage (`G-SOL-014`) to `cas_l4_infile_soil_producer_contract_001` machine obligations in `required-suite-obligations.json` with release-gated hard-fail fixture-integrity posture. |
| `2026-06-01` | `0.1.9` | SOILAUTH02 amendment: reconciled canonical producer envelopes into strict+compat parser authority by accepting `9002/9003/9005` policy-first ordering, quoted header parsing with optional missing `avke` normalization, per-OFE restrictive-row normalization for `7778/9002/9003/9005`, and single/double quote tokenization where parsing is lossless. |
| `2026-05-28` | `0.1.8` | HILLSTAB02 amendment: ratified compatibility acceptance of quoted disturbed-policy rows (`9002/9003/9005`) where `luse`/`stext` carry embedded whitespace and quote-tokenization is lossless. |
| `2026-05-26` | `0.1.7` | SIMIMPL36 amendment: extended compatibility-only quoted OFE-header authority (`G-SOL-010`) to disturbed datver families (`9002/9003/9005`) with the same optional trailing `avke` normalization (`avke := 0.0`) already ratified for `7778`. |
| `2026-05-25` | `0.1.6` | MOFE13 amendment: added deterministic parser-to-runtime export authority for `solwpv`/`ksatadj` regime metadata (`ksatfac`,`ksatrec`,`lkeff`) including primary + per-OFE aliases and fail-closed closure hook `C-SOL-005`. |
| `2026-05-25` | `0.1.5` | MOFE09 amendment: ratified parser-to-runtime theta export precedence (`theta_r_rosetta -> wp_measured` fallback for `thetdr`; `fc_rosetta -> fc_measured` fallback for `thetfc`) with explicit fail-closed guard linkage (`D-SOL-004`, `G-SOL-012`). |
| `2026-05-25` | `0.1.4` | MOFE07 compatibility amendment: accept legacy `7778` per-OFE restrictive-layer row placement in compatibility mode when rows are identical; normalize to one profile restrictive layer (`G-SOL-011`). |
| `2026-05-25` | `0.1.3` | MOFE07 compatibility amendment: accept quoted legacy `7778` 8-token OFE headers missing trailing `avke`, with explicit normalization `avke := 0.0`; added baseline evidence anchor `E-WF-SOL-02`. |
| `2026-05-25` | `0.1.2` | MOFE07 addendum: compatibility-only authority for quoted OFE header identifiers in legacy soil forms (`'slid' 'texid' ...`) with explicit guard linkage `G-SOL-010`. |
| `2026-05-21` | `0.1.1` | Expanded per-field coverage for 7777+/9002+/9005 layer and policy fields, added boundary export mapping, and clarified `ntemp` mode-scoped topology authority. |
| `2026-05-21` | `0.1.0` | Initial parser-contract draft authored for INFILE02. |
