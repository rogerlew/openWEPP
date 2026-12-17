# V2 supplied-native publication — primary fix verification R2

Static plus supplied execution evidence: same-review verification of the R1
wire-surface diagnostic correction and missing-inner-key negative only. I reused
the accepted snapshot, publisher, manifest, and V1 behavior and did not reopen
physics, owner, solver, or sink arithmetic. I inspected source and the retained
focused log; I did not run Cargo.

Reviewed identities:

- `hillslope/supplied_native_runfile.rs` — `04598f5efa58419f9b98ddccfa743583f0025c5485791c9dc124110d82c7c612`
- `hillslope/supplied_native_publication.rs` — `c08e49bb3cc1f4292191f7699705e11eef7f5b5815580ef16c3d5e157e497afb`
- `native-b-v2-diagnostics-r1.log` — `8dabfd627c3b9a7116fcb159b79381ce7b8ebf962df347b31b909a0070164861`, reports the focused V2 diagnostics test PASS.

## Findings

No source blocker remains in the bounded R1 fix scope.

## Same-review dispositions

- **V2 parse surface:** closed. V2 legacy-sidecar and parsed-runfile failures use
  `ParseFailure { surface: "supplied_native_v2", ... }`; V1 still uses the
  existing V1 surface. `relabel_parse` rewrites only `ParseFailure` and returns
  every other error variant unchanged, so it cannot turn I/O or another common
  error into a parse failure.
- **V2 day-render/publication surface:** closed. Both the V2 renderer and private
  day publisher map through `sink_commit_wire(..., "supplied_native_v2")`, which
  retains the existing `SinkCommit` class and stores the V2 field. The underlying
  `Display` text is still captured by the existing bounded-detail helper; conflict,
  primary/cleanup, and publication causes are not discarded or reclassified.
- **V2 final-manifest surface:** closed. Timestamp, create-only publication,
  existing nonregular/corrupt/invalid/conflicting manifest paths all receive the
  selected V2 sink-commit field. Raw filesystem I/O and manifest serialization
  keep their existing non-SinkCommit variants. V1 call sites explicitly pass the
  V1 wire and therefore retain prior classification.
- **No incorrect common-error rewriting:** closed. Snapshot failures continue to
  use the version-specific Binding field; Direct runtime failures remain Direct;
  input decoding/admission remains in the shared closed admission taxonomy. The
  focused test exercises V2 parse, injected day-publication conflict, and corrupt
  existing final manifest and observes the intended V2 fields.
- **Missing inner cold key:** present in source. The publisher negative matrix now
  removes `cold_snow.clocks` and requires `InvalidRequest` before the day directory
  exists. This is the requested header/key-set negative and does not claim full
  body science validation.

The retained V1/V2 transaction duplication remains temporarily justified by the
package's functional-recovery sequencing and guarded shared helpers/workflow
tests. I found no additional concrete divergence in this narrow fix; this verdict
does not approve indefinite duplication beyond the recorded recovery scope.

## Residual risk and evidence limits

- The supplied diagnostics log binds the three V2 runfile error paths. The new
  missing-inner-key case is statically present, but no separately attributable
  exact-source publisher log was supplied in this checkpoint; include it in the
  final bounded publisher run.
- The exact V1 byte golden, strict lint, full regression, sink reconstruction,
  physical cold execution, performance, full B, and default adoption remain
  separate.

## Verdict

**PASS for the bounded R1 production correction. The MEDIUM V2 diagnostic-field
finding is closed, and the LOW header/key-set correction is present in source.**
The missing-inner-key execution remains a final evidence item, not a production
source blocker. This is not physical trajectory, full-B, or default-adoption
approval.
