# Hillslope Binary Pass Input File Specification (`H<hillslope_id>.hbp`)

## 1. Header metadata
- `spec_id`: `SPEC-INFILE-HBP-001`
- `surface_id`: `infile-hillslope-binary-pass-hbp`
- `title`: `WEPP Hillslope Binary Pass Input Surface (HBP)`
- `status`: `draft`
- `owner`: `openWEPP`
- `spec_version`: `0.2.1`
- `last_updated_utc`: `2026-12-21T00:00:00Z`
- `evidence_mode`: `Static`

## Evidence anchors
- [DIRECT] Canonical HBP file-family contract (schema `1.x` and `2.x`, naming, invariants, layout, payload model).
  Evidence: `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md`.
- [DIRECT] Watershed reader contract (run-level rules, shard-set constraints, no text fallback).
  Evidence: `/workdir/wepp-forest/docs/contracts/watershed-hillslope-pass-reader-contract.md`.
- [DIRECT] Existing Rust reference reader behavior (`wepppyo3`) for schema parsing and invariant checks.
  Evidence: `/workdir/wepppyo3/wepp_interchange/src/hill_hbp.rs`.
- [DIRECT] openWEPP parser implementation target surface.
  Evidence: `/home/workdir/openWEPP/crates/openwepp-input-contract/src/parsers/hbp.rs`.

## 2. Surface scope and applicability
- File surface: `H<hillslope_id>.hbp`.
- Domain: process-mode hillslope binary pass shard consumed by watershed/replay boundaries.
- Applicability: parser surface is active whenever openWEPP consumes HBP shards.

[DIRECT] Process-mode contract requires direct HBP shard consumption and rejects fallback to legacy text pass files.
Evidence: `/workdir/wepp-forest/docs/contracts/watershed-hillslope-pass-reader-contract.md` (`Explicit Non-Goals`, `Pass Family Naming`, `HBP2-R08`).

## 3. Version / schema applicability matrix

| Case | File schema | Source behavior | openWEPP parser stance |
| --- | --- | --- | --- |
| A | `schema_major=1`, `schema_minor<=1`, or exactly `(1,2,process_profile=1)` | [DIRECT] daily payload region (`schema 1.x`) supported; minor `1` adds ADR-0036 hourly EVENT surfaces and minor `2` is the closed native watershed profile. | accept only under its profile-specific structural/invariant validation. |
| B | `schema_major=2`, `schema_minor<=1` | [DIRECT] compressed yearly payload blocks (`schema 2.x`) supported; day-slice payloads share the minor-gated EVENT field set. | accept under strict structural/invariant validation. |
| C | unsupported major | [DIRECT] rejected. | typed `UnsupportedSchemaMajor` failure. |
| D | supported major, higher unsupported minor (header or per-payload) | [DIRECT] rejected. | typed `UnsupportedSchemaMinor` failure. |

[DIRECT] Supported schema rules are explicitly defined in file-family contract and reader implementation.
Evidence: `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md`, `/workdir/wepppyo3/wepp_interchange/src/hill_hbp.rs`.

## 3a. Native watershed profile (`schema_major=1`, `schema_minor=2`)

Minor-2 is accepted only with `process_profile:u16=1` immediately after
`simulation_mode`, `payload_schema_minor=2` for every payload, `nofe=2`,
`npart=5`, equal positive actual layer counts, and physical
`simulation_mode=1`. It is a distinct body, not a legacy EVENT extension;
minor-0/1 bytes and reader behavior stay unchanged and major-2 remains
minor<=1.

The dimension block continues with canonical `native_context:string`, particle
count, and five f64 metre diameters. Context is compact canonical JSON with
ordered upper/lower lane bindings (IDs 0/1), resolved source identity/digests,
independent receiver-profile digest, ExpectedDay `{upper,lower}` chronology,
and `groundwater_reservoir:"disabled"`. It is bounded to 1 MiB, rejects
unknown/duplicate/missing fields, and reserializes byte-identically. Header
digests bind exact descriptor bytes and context bytes; producer digest and UTC
creation receipt are retry-stable header strings. The receiver hash must never
be inserted into a descriptor that participates in its own digest.

Context Binding fields are ordered `run_id:u64, source_id:String,
provider_id:String, tile_id:String, area_id:String, area_m2:f64,
calendar:String, epoch_utc:String`; DayIdentity fields are ordered
`source_id, provider_id, tile_id, area_id:String, day_ordinal:u64, utc_date:String,
start_epoch_s:u64, end_epoch_s:u64, day_interval_id:u64`. Management is exactly
the JSON string at `/lanes/{lane_id}/vegetated/management_utf8` in supplied-V4;
its digest is the post-JSON-token-decoding UTF-8 bytes. Receiver is the separate
runfile `[inputs] native_watershed_receiver_profile` key resolved relative to
the runfile and SHA-256 checked over exact file bytes; it is never descriptor
content. Event kind is 2 iff positive terminal surface, else 1 iff zero surface
and positive terminal lateral, else 0 iff both are positive-zero; all retain
the complete native body including actual sediment/state data.

The uniform native payload carries exact day identity and native-pair/erosion
JSON byte digests, separate terminal surface and lateral 24-hour vectors,
sediment 24-hour vector, f64 SI totals/peak/duration/class vectors, then state
registry IDs 1000..1007 (litter/soil M,H plus rfcum, daydis, rill width and
positive-zero ifrost). Surface is only lower-terminal external WB14+
TopSaturation egress; lateral is only lower-terminal external lateral receipt;
internal transfer, deep loss, and groundwater are excluded. Zero local surface
requires positive-zero peak/duration/concentrations but retains actual
sediment, detachment/deposition and fractions under INV-SED-016(g). Full field
grammar, tolerances, typed errors, parser/run-level ownership and legacy API
refusal are normative in `SC-INFILE-HBP-001` Section 3c.

## 4. Naming and pass-family policy

Canonical process-mode HBP naming:

```text
H<hillslope_id>.hbp
```

Invalid naming patterns:

```text
H<hillslope_id>.pass.hbp
H<hillslope_id>.pass.dat.hbp
```

Strict naming policy:
- Legacy deck path `H<hillslope_id>.pass.dat` is invalid input.
- No path derivation from `.pass.dat` to `.hbp` is permitted.
- Missing/invalid direct `.hbp` remains fatal (no text fallback).

[DIRECT] Naming and no-fallback policy are explicit.
Evidence: `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md` (`File Naming`), `/workdir/wepp-forest/docs/contracts/watershed-hillslope-pass-reader-contract.md` (`Pass Family Naming`, `HBP2-R08`).

## 5. Binary layout grammar

### 5.1 Shared prefix

```text
file_header
dimension_unit_block
hillslope_metadata_block
year_table
state_registry_block
day_directory
```

### 5.2 Schema `1.x`

```text
schema1_payload_region
footer
```

### 5.3 Schema `2.x`

```text
payload_block_table
payload_block_region
footer
```

[DIRECT] Layout structure is defined by contract.
Evidence: `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md` (`File Layout`).

## 6. Field dictionary (parser-governed boundary fields)

| Canonical symbol | Location | Units | Type | Required | Notes / constraints | openWEPP alias |
| --- | --- | --- | --- | --- | --- | --- |
| `magic` | file header | bytes | byte[8] | yes | must equal `WFPHBP01` | `hbp.magic` |
| `schema_major` | file header | none | u16 | yes | supported majors: `1`, `2` | `hbp.schema.major` |
| `schema_minor` | file header | none | u16 | yes | must be <= supported minor for major | `hbp.schema.minor` |
| `header_bytes` | file header | bytes | u32 | yes | exact serialized header length | `hbp.header_bytes` |
| `header_crc32c` | file header | checksum | u32 | yes | CRC over header with CRC field zeroed | `hbp.header_crc32c` |
| `hillslope_id` | dimension/unit block | none | u32 | yes | explicit one-based hillslope id | `hbp.hillslope_id` |
| `nyear` | dimension/unit block | count | u32 | yes | year-table cardinality basis | `hbp.nyear` |
| `npart` | dimension/unit block | count | u16 | yes | particle count; must close with particle vector | `hbp.npart` |
| `nofe` | dimension/unit block | count | u16 | yes | OFE axis cardinality for state arrays | `hbp.nofe` |
| `max_layers` | dimension/unit block | count | u16 | yes | soil-layer axis cardinality for layered states | `hbp.max_layers` |
| `simulation_mode` | dimension/unit block | enum | u8 | yes | schema `2.0` requires continuous mode | `hbp.simulation_mode` |
| `year_table[]` | year table | mixed | struct[] | yes | ordered, one-based `sim_year_index` | `hbp.year_table` |
| `state_registry[]` | state registry block | mixed | struct[] | yes | required state ids must be present exactly once | `hbp.state_registry` |
| `day_directory[]` | day directory | mixed | struct[] | yes | strict deterministic ordering | `hbp.day_directory` |
| `payload_block_table[]` | schema `2.x` | mixed | struct[] | conditional | required for `schema_major=2` | `hbp.payload_blocks` |
| `footer` | file footer | mixed | struct | yes | CRC + record-count + magic closure | `hbp.footer` |
| `event.hourly_runoff_volume_m3[24]` | runoff-EVENT payload (`payload_schema_minor >= 1`) | m³ | u32 count + f64[24] | conditional | hour-integrated exit runoff volume; `Σ =` event runoff volume; count exactly 24, finite, non-negative | `hbp.event.hourly_runoff_volume_m3` |
| `event.hourly_sediment_mass_kg[24]` | runoff-EVENT payload (`payload_schema_minor >= 1`) | kg | u32 count + f64[24] | conditional | hour-integrated exported sediment mass on the same time base; `Σ =` event exported mass | `hbp.event.hourly_sediment_mass_kg` |

Minor-1 EVENT placement: both hourly arrays sit immediately before the
reserved trailing `2 × i64` of the runoff-EVENT payload, written and read in
identical order (strict cursor consumption). Full field-block semantics:
`SC-INFILE-HBP-001` Section 3a (including the `npart = 5` per-class
production basis and the `peak_runoff_m3_s` true-volumetric basis from
minor 1).

## 7. Conditional branches and mode-specific requirements
1. Schema branch:
- `schema_major=1`: payload references direct daily payload offsets.
- `schema_major=2`: payload references raw day slices inside compressed yearly blocks.

2. Schema `2.0` year-table rules:
- `days_in_year = 366`
- `first_julian_day = 1`
- `last_julian_day = 366`
- `single_storm_flag = 0`

3. Schema `2.0` block/day rules:
- one block per represented year,
- block/day slot mapping must be contiguous and gap-free,
- payload codec must be zlib.

[DIRECT] These branches and invariants are contract-governed.
Evidence: `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md` (`Schema Profiles`, `Year Table`, `Payload Block Table`, `Reader Invariant Catalog`).

## 8. Cross-file consistency and coupling dependencies
1. HBP shard-set coupling:
- parser-local file checks feed run-level shard-set closure checks.

2. Required registry coupling:
- state registry must include all required canonical state IDs expected by downstream routing/replay paths.

3. Year-table/day-directory coupling:
- directory keys must stay within year-table ranges and remain deterministic.

4. Footer and CRC coupling:
- directory/table/file CRC fields are closure-authoritative for load acceptance.

[DIRECT] Coupling rules are explicit in the contracts and reference reader.
Evidence: `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md`, `/workdir/wepp-forest/docs/contracts/watershed-hillslope-pass-reader-contract.md`, `/workdir/wepppyo3/wepp_interchange/src/hill_hbp.rs`.

## 9. Defaulting and missing-file behavior

| Condition | policy |
| --- | --- |
| invalid HBP name family | typed failure |
| direct `.hbp` missing | typed open failure |
| legacy `.pass.dat` path provided | typed naming failure |
| malformed/truncated file | typed format failure |

[DIRECT] No text fallback is permitted on missing/invalid HBP.
Evidence: `/workdir/wepp-forest/docs/contracts/watershed-hillslope-pass-reader-contract.md` (`Explicit Non-Goals`, `HBP2-R08`).

## 10. Example references
- Canonical path examples:
  - `H1.hbp`
  - `H24.hbp`
- Invalid family examples:
  - `H1.pass.hbp`
  - `H1.pass.dat.hbp`

## 11. Gap/conflict register

| Gap ID | Statement | Evidence | Status |
| --- | --- | --- | --- |
| `HBP-GAP-001` | Schema `2.x` single-storm encoding is not defined in current contract; single-storm remains schema `1.x`. | [DIRECT] `/workdir/wepp-forest/docs/contracts/hillslope-binary-pass-format.md` (`Schema Profiles`) | `NOTE` |

## 12. Parser-contract handoff map (`SC-INFILE-HBP-001`)

| Contract area | Source requirement | Parser-contract expectation |
| --- | --- | --- |
| Naming policy | Sections 2, 4 | enforce canonical naming and reject forbidden suffixes and legacy `.pass.dat` paths. |
| Schema selection | Sections 3, 5, 7 | strict major/minor gating, deterministic schema branch selection. |
| Structural invariants | Sections 5, 6, 7 | header/year-table/registry/directory/payload/footer closure via typed failures. |
| Cross-file closure handoff | Section 8 | parser emits typed metadata for downstream shard-set orchestration checks. |
| Defaulting behavior | Section 9 | no silent defaulting and no text fallback. |

- `parser_contract_id`: `SC-INFILE-HBP-001`
- `canonical_contract_path`: `docs/specifications/science-contracts/contracts/SC-INFILE-HBP-001.md`
- `handoff_status`: `ready-for-contract-authoring`
