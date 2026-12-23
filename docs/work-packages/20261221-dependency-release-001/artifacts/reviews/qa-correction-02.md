# QA correction verification — codec assertions and admission bindings

Reviewer: `/root/qa_review`, same independent QA reviewer that raised the
codec-assertion finding in `qa-source-fd37205e9.md`. Scope: the dirty correction
against `fd37205e9`, its focused evidence, and the consequent admission-map
bindings. No source was edited by this reviewer.

Evidence class: **Static:** correction diff in
`tests/integration/dependency_parquet_codec_contract.rs`,
`tools/release/authority-policy/impact-map.json`, and `package.md`; retained
correction logs. **Ran:** no heavy command by this reviewer. Producer evidence
inspected: focused compatibility 6/6, auth11 3/3, authority-map guard 7/7,
admission, anti-evasion, format, and strict focused Clippy logs.

## Findings

No new blocking defect found in this correction.

## Fix verification

**ACCEPTED.** The previously missing codec proof is now in the delivered
workspace regression: `SerializedFileReader` traverses every row group and
column footer and requires the requested `Compression` value. It binds all
seven newly emitted formats and all three historical fixture formats. This
closes the silent-fallback path identified in the initial source review rather
than relying on the supplementary PyArrow inspection.

The strengthened data assertions retain exact float-bit checks and now make
null counts/positions and field `precision` metadata explicit. The correction
also correctly checks IPC dataset metadata through `FileReader::schema()`;
that is the appropriate Arrow IPC reader boundary after the failed
batch-schema-metadata experiments, which are retained rather than hidden.

The three impact-map additions are exact-path manifest bindings that duplicate
the applicable existing source ownership, contract, critical-risk floor, and
executable A1 witness (`SC-INFILE-MANAGEMENT-YAML-001` for landuse migration
and management schema; `SC-ROUTE-001` for watershed output). They strengthen
admission coverage for resolution changes and do not weaken a policy or alter
gate definitions, contracts, or production behavior. The supplied direct
admission result is A0 admitted, anti-evasion passes, and the live-map guard
passes 7/7.

## Bounded verdict

This correction is suitable for the second frozen qualification. The first
qualification's full profile and other successful checks bind only
`fd37205e9`; they are not evidence for this corrected dirty source until the
required second frozen run completes. The accepted all-version `chrono`
`cargo deny` failure remains a release/merge/activation blocker. Candidate and
fresh workflow/public-output evidence remains outstanding for terminal QA.
