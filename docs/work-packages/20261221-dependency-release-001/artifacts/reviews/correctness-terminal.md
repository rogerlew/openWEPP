# Independent correctness review — terminal evidence

Reviewer: `/root/correctness_review`, the independent correctness reviewer that
reviewed the initial candidate, raised the Parquet footer-metadata gap and
accepted correction 02. Scope: terminal qualification, original-workflow
reproduction, scientific/public interoperability comparisons, and source/binary
binding.

Evidence class: **Static:** source and retained artifact inspection. **Ran:**
lightweight `git` identity/diff queries, `sha256sum`, `find`, `cmp`, `jq`, `rg`,
`sed` and `tail` over existing evidence only. I did not rerun builds, tests or
workflows; all execution results below are inspected producer evidence.

Reviewed identity:

- package base: `7e59ce7d4b24d8911acd7490fbdf3e148e129166`
- terminal source commit: `880924111ad84d9f1d748a78218245fe02d51e61`
- terminal source tree: `02f8da6d9288c170c50fe62d2a601bda41e14930`
- base-to-terminal binary patch SHA-256:
  `77182573fa4df2abcd507c1634a3c6e05fb9ddeb3efd9c3814651c1f479738ad`

The terminal source commit is the source reviewed in correction 02. Subsequent
worktree changes observed during this review were limited to `docs/ROADMAP.md`
and this package's documentation/evidence; no executable or build-input change
was present.

## Findings

### BLOCKER — mandatory dependency clearance still fails on chrono

`Cargo.lock:30` contains `chrono 0.4.44`. The exact retained command
`tools/dev/heavy cargo deny check` has exit 1 in
`qualification-02/dependencies.exit`. Its primary log identifies
`RUSTSEC-2026-0543`, states that every chrono version is affected and that no
safe upgrade is available, and shows the unconditional path through
`arrow-array 59.3.3`. The same log reports `bans ok, licenses ok, sources ok`;
the chrono advisory is the only clearance failure. Primary advisory:
<https://rustsec.org/advisories/RUSTSEC-2026-0543>.

No waiver is authorized. Therefore dependency clearance, package completion and
merge remain blocked even though the maintenance candidate and its local
reproduction are accepted below.

No additional correctness, serialization, authority or reproduction defect was
found.

## Accepted correction and qualification evidence

The correction-02 acceptance remains valid at the terminal source commit. In
particular, the compatibility test asserts every row-group/column Parquet footer
codec for seven new writes and three Arrow 54 fixtures; asserts IPC dataset
metadata at the `FileReader::schema()` serialization boundary; and retains
strict date, f64 precision/bit, ordering and null-position coverage. The three
manifest impact-map bindings remain exact-path bindings to the existing
management-YAML and routing authority, not new or broadened authority.

`qualification-02` contains 28 top-level `.exit` receipts. I counted 27 zero
exits and exactly one nonzero exit, the accepted dependency blocker above. The
retained full-workspace run reports 3,226/3,226 tests passing across 225
binaries, with 42 tests skipped. The dependency-consumer run reports 611/611
passing with four skipped; the root dependency contracts report 8/8 passing;
the additional affected-consumer run reports 78/78 passing. Admission,
anti-evasion, auth11, assurance, constitutive, release, release-feature, lint,
format, docs, placeholder, Python-import, whitespace and all freeze/build-record
receipts are zero.

The qualification's before/after source-identity JSON, HEAD, index diff, source
diff and driver SHA receipts compare byte-for-byte equal. Both HEAD receipts and
the final build record bind
`880924111ad84d9f1d748a78218245fe02d51e61`; the build record reports
`source_stable: true`.

## Original-workflow and scientific evidence

Both `qualified-04` and the clean-target `fresh-05` reproduction contain exactly
14 top-level workflow checks, all with exit 0: build stability, two connected
days, inventory build/runtime, late failure, parser build/runtime, protected
artifacts, receiver, restart, scientific mutations, source stability and
supervisor. Their before/after source records compare equal. Their independently
verified execution records each validate 31 materialized inputs and archived
binary checksums, and bind the same commit, driver SHA-256
`3b504293e1674d353dc8e99a441f4d0ab077b1a7593b7492fc5845ca720f8224`,
9,846 source files, 123 additional source files and 63 workflow files.

The primary comparison evidence independently establishes:

- `old-public.json` and `fresh-public.json` each report `PASS`, no errors and 26
  tables. Every table asserts schema/metadata, ordered values/nulls, physical
  schema and compression. Both reconstruct the same signed outlet delta,
  `0.23568598088577514 m3`.
- `protected.log` reports `PASS` for 20 enumerated daily artifacts. Both builds
  preserve the whole-run and lower-response comparisons, and their build-input
  maps are equal.
- `structural.json` reports `same-path-check-v3` `PASS` with no errors. Four HBP
  artifacts each preserve two days; independent header/context/footer checks
  bind all producer digests to the hill executable. Event and control normalized
  hashes match between qualified and fresh runs, with only the explicitly
  described UTC/context/CRC normalization.
- `challenges.log` reports `PASS` for nine fail-closed challenges: different
  producer, record count, whole-file CRC, payload, header CRC, missing manifest,
  manifest digest mismatch, path escape and unexpected absolute path.
- all seven comparison receipts are zero, and the comparison input snapshots
  compare byte-for-byte equal.

The common qualified/fresh pair also preserves before/after source, hash and
driver records. Its local records report `PASS` with no errors. The retained
receiver evidence exercises the expected rejection surface; restart evidence
reports equal raw scientific bytes, equal decoded HBP scientific bits, preserved
committed prefix and creation custody, and successful terminal-publication
repair. Scientific mutation evidence reports `PASS`.

## Build and reproduction binding

The qualification, qualified-workflow and fresh-workflow build records bind the
same terminal source and the same three executable hashes:

- `openwepp-cli-hill`:
  `1fa9f56c141c4e6ab19848637eadc65c37ac3cbd4d0049d5a8409610c59f04bc`
- `open_wepp_runner`:
  `3ae1186cc052aaa03cafbcb796f465cf13307d55c5c7927703db9e43ea988a25`
- `openwepp-cli-watershed`:
  `a6ae6575f58c3f1b97c7b0db80258eb16ef15037cac592ab4bd91fd677caa935`

The fresh build command used a separate initially empty
`/tmp/openwepp-dependency-release-20261223-fresh-target` through the pinned Nix
development path. Its release receipt is zero, source identity is unchanged and
`fresh-binary-identity.json` reports all three fresh executables byte-identical
to the candidate executables. The top-level original-workflow, fresh-workflow,
common-pair, comparison, fresh-build, LFS and binary-identity receipts are all
zero. The reproduction driver has exit 0 and identical before/after SHA-256
`d46be6068874ea3f8d41eedfa349fb930a6a54cea5a36c6ad9122b707696128b`.

## Residual risk and missing tests

- There is no remaining test gap attributable to the accepted dependency
  maintenance diff in this review. The earlier codec-footer gap is resolved and
  the terminal campaign exercises both frozen old-format reads and new writes.
- Workspace-wide Rust 1.85 compatibility is not established by this campaign.
  The changed dependencies selected by this package declare no newly raised
  floor above 1.85, but the baseline lock already contains higher-MSRV packages
  and execution used the unchanged pinned Rust 1.95 toolchain. This is the
  previously documented inherited MSRV inconsistency, not a new regression or a
  broader MSRV claim.
- The chrono blocker is not residual uncertainty: it is a known, reproduced
  release blocker with no qualified published resolution in the reviewed graph.

## Verdict

**Maintenance/local reproduction ACCEPTED; overall package BLOCKED.** The
terminal source preserves compatibility, serialization contracts, scientific
outputs and original workflows, and the clean rebuild is reproducible at the
executable boundary. There is no new correctness blocker beyond chrono.
However, the requested no-waiver dependency clearance is not achieved, so this
package must not merge or be represented as cleared while
`RUSTSEC-2026-0543` keeps `cargo deny` nonzero.
