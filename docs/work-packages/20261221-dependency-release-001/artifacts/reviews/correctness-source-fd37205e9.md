# Independent correctness review — frozen source

Reviewer: `/root/correctness_review`, independent of package authors and the
implementation writer. Scope: final source/test correctness, serialization
interoperability, dependency graph scope and supply-chain contract parity.

Evidence class: **Static** review of frozen commit
`fd37205e9ea425a9915d8a71e201f0239ce14aba`, its complete diff from base
`7e59ce7d4b24d8911acd7490fbdf3e148e129166`, retained generator sources and
locks, focused producer logs and independent PyArrow inspection JSON.
**Ran:** lightweight `sha256sum -c` verification of all 22 paths in
`artifacts/interop-evidence/SHA256SUMS`; all passed. No build, test, workflow or
heavy command was run by this reviewer while full qualification owned the host.

## Findings

### BLOCKER — mandatory dependency clearance remains impossible with published Arrow/Parquet

Locations: `Cargo.lock` and
`artifacts/execution-01/cargo-deny-final-freeze-candidate.log`.

The frozen source retains `chrono 0.4.44` through non-optional Arrow/Parquet
dependencies and the frozen deny result fails `RUSTSEC-2026-0543`. This is the
same accepted external blocker documented in `correctness-initial.md`: every
published chrono version is affected, no patched release exists, and the latest
published Arrow/Parquet line still requires chrono. Under the owner's no-waiver
acceptance, the package cannot claim dependency clearance, merge, release
readiness or activation.

### MEDIUM — the workspace codec regression does not directly assert the encoded compression metadata

Location: `tests/integration/dependency_parquet_codec_contract.rs`, the codec
loop in `parquet_and_ipc_roundtrip_retained_codecs_and_refuse_malformed_inputs`.

The regression requests each of SNAPPY, ZSTD, GZIP, BROTLI, LZ4, LZ4_RAW and
UNCOMPRESSED and proves each generated file can be read back with identical
schema values. It does not inspect the Parquet footer and compare each column's
recorded compression against the requested codec. Consequently the workspace
test could pass if a writer silently ignored a request or substituted another
encoding. The retained PyArrow inspection of isolated candidate-generator files
substantially reduces the current evidence risk, but it does not bind this
property to the delivered workspace test and lock on every regression run.

Disposition: accepted for strengthening after the currently running frozen
qualification. Add direct footer compression assertions for every column and
codec, preserving the legacy LZ4 versus LZ4_RAW distinction supported by the
Arrow/Parquet API. Rebind this reviewer to the exact bounded test diff and rerun
the affected target. The current full run remains historical evidence for
`fd37205e9`; it cannot serve as execution evidence for the corrected source.

## No additional source findings

- No production Rust source changed. The only new root `arrow-ipc` dependency
  is dev-only, already existed transitively, and supports the new IPC regression
  without broadening production features.
- The main lock change is confined to Arrow/Parquet 54 to 59 and their required
  transitive replacements/updates, `yaml_serde`/`libyaml-rs`,
  `pulldown-cmark 0.13.6`, `pin-project-lite 0.2.19`, the patched zstd chain and
  removal of packages no longer reachable from that graph. No blanket unrelated
  lock refresh was found.
- The Arrow59 workspace reads frozen Arrow54 IPC and
  snappy/zstd/uncompressed Parquet fixtures. The test binds field order, types,
  nullability, exact Date32 values, exact f64 bits, row order, units, dataset
  metadata for Parquet and malformed-input refusal. Retained independent
  PyArrow evidence additionally records precision metadata, IPC dataset and
  producer metadata, dates/nulls/values and generated-file compression.
- The YAML regression covers typed unit enums, floats, a quoted numeric string,
  serialization round-trip and duplicate-key rejection. Existing actual
  management YAML cases remain selected alongside it.
- All copied fixture, generator source and isolated-lock hashes match the
  committed `SHA256SUMS` manifest.
- Mirrored schema/batch logic across the historical generator, candidate
  generator and delivered-lock test is intentional and justified. The isolated
  lock workspaces must not share an Arrow dependency, while the root regression
  must bind the delivered graph. Centralizing this code would couple provenance
  arms and weaken the cross-version check; therefore no duplication finding is
  raised.

## Residual risk and missing tests

Terminal campaign and workflow evidence was still running and is not reviewed
here. The accepted codec-footer strengthening will change frozen source and
requires its own focused execution plus identity reconciliation. The inherited
workspace-wide Rust 1.85 inconsistency remains separate: newly changed
dependencies declare at most 1.85, but the baseline lock already contains
higher-MSRV packages, so Rust 1.95 execution does not prove a full 1.85 build.

## Source verdict

**BLOCKED.** The production-preserving dependency and compatibility-test design
has no additional correctness defect, but chrono prevents mandatory dependency
clearance and the accepted codec-metadata validation gap must be fixed and
verified before source review can close.
