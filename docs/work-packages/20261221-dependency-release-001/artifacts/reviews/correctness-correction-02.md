# Independent correctness review — correction 02

Reviewer: `/root/correctness_review`, the same independent correctness reviewer
that raised and accepted the codec-metadata finding. Scope: bounded fix
verification, authority-map binding legitimacy and readiness for a second frozen
qualification.

Evidence class: **Static** review of the worktree delta from
`fd37205e9ea425a9915d8a71e201f0239ce14aba`, the applicable science contracts,
the retained failed experiments and correction logs. **Ran:** lightweight
`git diff --check` and JSON parse/entry extraction only. Build/test results below
are inspected producer evidence, not commands run by this reviewer.

Reviewed tracked delta:

- `tests/integration/dependency_parquet_codec_contract.rs`
- `tools/release/authority-policy/impact-map.json`
- `docs/work-packages/20261221-dependency-release-001/package.md`

The base-to-worktree binary patch over those three paths had SHA-256
`607f453ef01d3d49525d446e85e84161d1ec3d8f865f3ad150c7b9fc2692ec4c`.
The final commit identity remains to be assigned by the orchestrator.

## Findings

### BLOCKER — chrono still prevents mandatory dependency clearance

The correction does not and cannot remove the accepted
`RUSTSEC-2026-0543` blocker. No waiver is authorized. This remains a package
disposition blocker, but it does not invalidate the bounded codec/authority
correction or prevent running a second frozen qualification for the other
requirements.

No new correctness or authority finding was found in correction 02.

## Same-reviewer fix verification

The prior MEDIUM codec-metadata finding is **RESOLVED in source and focused
evidence**:

- `assert_parquet_compression` opens each file with
  `SerializedFileReader`, requires at least one row group and column, and checks
  every column in every row group against the expected `Compression` value.
- The assertion covers all seven newly written modes: SNAPPY, ZSTD, GZIP,
  BROTLI, legacy LZ4, LZ4_RAW and UNCOMPRESSED.
- It also verifies the three frozen Arrow54 Parquet fixtures: SNAPPY, ZSTD and
  UNCOMPRESSED.
- Field `precision=f64`, exact null counts/non-null positions, exact f64 bits,
  date values and ordering remain bound.
- Dataset metadata for IPC is correctly asserted through
  `FileReader::schema()`. The retained failed experiments show why asserting
  top-level metadata through each returned `RecordBatch` was incorrect: the
  batch schema omits it while the reader schema preserves it. The final test
  checks the correct serialization boundary for both old and candidate IPC.

The retained final focused run reports 6/6 passing across the codec and YAML
targets. Strict focused Clippy, formatting, admission, anti-evasion and auth11
logs pass; the live authority-map guard target additionally reports 7/7 passing.
The earlier 4/6 failures remain visible and truthfully document the two rejected
IPC metadata assertion locations.

## Authority-binding verification

The three exact-path manifest bindings are legitimate and minimal:

- `crates/openwepp-landuse-migrate/Cargo.toml` copies the existing
  `landuse-migrate/src/convert.rs` ownership, semantic surface, owning package,
  `SC-INFILE-MANAGEMENT-YAML-001` contract and
  `hard-invariant-native-canopy-management-v1` gate. Replacing its YAML parser
  dependency can alter canonical migration output and therefore affects the
  typed schema and fail-closed obligations in contract sections 1–8.
- `crates/openwepp-management-schema/Cargo.toml` copies the existing schema
  implementation binding to the same management-YAML contract and gate. This
  manifest directly selects the parser that enforces document identity, typed
  operands, strict rejection and runtime-consumer compatibility.
- `crates/openwepp-watershed-output/Cargo.toml` copies the existing watershed
  loss writer binding to `SC-ROUTE-001` and
  `hard-invariant-native-watershed-handoff-v1`. Changing its Arrow/Parquet
  serialization dependencies can affect the chronological, schema, null and
  publication obligations of `INV-ROUTE-024` / `BEI-ROUTE-010`.

These additions bind changed consumer manifests to existing authority; they do
not amend contracts, guard logic, gate definitions, physics or acceptance
thresholds. Admission now reports `A0_ADMITTED`, while anti-evasion, auth11 and
the seven live-map contract tests pass. The map remains valid JSON and each new
entry uses a unique exact path and entry ID.

## Prior qualification evidence and residual risk

The first frozen source at `fd37205e9` has retained primary evidence of
3,226/3,226 full tests with 42 reported skips, 611/611 dependency-consumer tests
and 8/8 root dependency contracts, plus the other recorded zero-exit gates. Its
admission failure is preserved and explained by the three missing manifest
bindings now corrected.

That first full run predates this correction and cannot be relabeled as execution
evidence for the corrected source. The second clean committed freeze must rerun
the applicable campaign and preserve exact argv/source identity. Terminal real
workflow and clean-reproduction evidence also remains outside this review and
must return to this reviewer. The correction logs identify targets and results,
but do not themselves embed exact argv; the frozen qualification receipts must
supply that canonical command evidence.

## Verdict

**ACCEPTED FOR SECOND FREEZE.** The codec-metadata finding is fixed, the
authority bindings are accurate and no additional correction defect was found.
Package completion and merge remain blocked by chrono and by pending terminal
qualification/workflow review.
