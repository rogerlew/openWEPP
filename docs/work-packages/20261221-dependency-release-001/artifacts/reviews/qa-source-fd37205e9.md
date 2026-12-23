# Independent QA review — frozen source `fd37205e9`

Reviewer: `/root/qa_review`, independent of the parent, implementation writer,
and correctness reviewer. Scope: exact frozen diff, compatibility-test strength,
fixture/evidence custody, and qualification coverage. This is static source
review while qualification is running; executed qualification and production
workflow results require a later rebind.

Evidence class: **Static:** clean committed source
`fd37205e9ea425a9915d8a71e201f0239ce14aba` against base
`7e59ce7d4b24d8911acd7490fbdf3e148e129166`; test and fixture sources;
interop checksums/logs; package record; and qualification driver. **Ran:** no
heavy build, test, workflow, or qualification command. Earlier retained focused
logs remain producer evidence only.

## Findings

### HIGH — the delivered codec regression does not prove that requested codecs were emitted

Location: `tests/integration/dependency_parquet_codec_contract.rs`,
`parquet_and_ipc_roundtrip_retained_codecs_and_refuse_malformed_inputs`.

The seven-codec loop configures `WriterProperties::set_compression`, but then
only proves that Arrow 59 can read the file's schema and values. It never
inspects Parquet row-group/column metadata to assert the emitted codec equals
the requested `SNAPPY`, `ZSTD`, `GZIP`, `BROTLI`, `LZ4`, `LZ4_RAW`, or
`UNCOMPRESSED`. A writer fallback to another readable codec would therefore
pass. The isolated-generator PyArrow inspection is explicitly supplementary,
so it cannot close the delivered-workspace test gap.

Before final QA acceptance, add direct workspace assertions over each generated
file's Parquet metadata and, preferably, bind each legacy fixture to its
expected SNAPPY/ZSTD/UNCOMPRESSED metadata as well. Re-run the focused target
and carry the change through the frozen full qualification/review cycle.

## Non-blocking evidence assessment

- Root dev dependencies now include `arrow-ipc` 59.3.3, enabling the delivered
  workspace test to read the frozen Arrow 54 IPC fixture rather than relying
  only on the isolated generator. The test covers old IPC plus three old
  Parquet fixtures, schema/type/nullability, dates, exact float bits, nulls,
  ordering, units, metadata, new IPC/Parquet readback, and malformed IPC and
  Parquet refusals.
- `SHA256SUMS` binds the four committed fixtures and both isolated generator
  sources/locks/outputs; its retained verification log reports all entries OK.
  Those artifacts are useful provenance, but not a substitute for the
  workspace-lock regression or pending actual-production-output comparison.
- YAML coverage remains proportional: typed scalar, enum, serialization
  roundtrip, duplicate-key rejection, native management parse, and existing
  migration/assurance consumer selection. Focused producer logs report the
  compatibility target and root selection passing, but are not full-profile
  evidence.
- `qualify.sh` uses `--locked` for Cargo correctness, Clippy, doctests,
  authority, affected consumers, root contracts (including the new codec test),
  and release build. It preserves strict freeze checks. The required full
  profile, real candidate/fresh workflow, and public-table comparison are still
  pending at this review cut.
- The all-version `chrono` advisory remains an accepted blocking failure under
  the no-waiver package policy; no merge/release/activation is acceptable.

## Static verdict

**BLOCKED on the codec-assertion gap and the accepted chrono requirement.** No
production Rust behavior change or silent manifest feature removal is visible
in the frozen source. Rebind this reviewer after the codec fix and after frozen
qualification/workflow results are available.
