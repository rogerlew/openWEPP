# Native B V2 ordinary runfile QA R1

**Static review.** Reviewed frozen production V2 entry code in `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs` (SHA-256 `37bc447e4a20581b283c7e621f717ee68d7f6923779654bb8679f9b1b43847ea`) and `supplied_native.rs` (SHA-256 `de6221938c80a66f3028ffaba4705e654768626cfdb45f03b53ffce30f03aba9`). Also inspected the unchanged publisher at `26d4e9835ed0e8e138b2b8e0176b04559de15aed4e05c563ccc60f5b0df28859`. No Cargo was run. The runner fixture/test section may evolve after this review; this record covers the stated production paths only.

## Findings

1. **HIGH — V2 omits raw-byte snapshot rechecks before publication and manifest commit** (`supplied_native_runfile.rs:102-201`). The preserved V1 branch rechecks runfile and supplied-input SHA-256 before each candidate, after candidate/before each day publication, and immediately before final manifest creation. V2 hashes both inputs once but executes and publishes every V2 day, then writes the final manifest, with no `recheck_snapshot` at any boundary. A post-admission runfile or supplied JSON replacement can therefore leave already-published V2 day manifests and the final manifest claiming initial digests that no longer match the named files. Restore the same V1 recheck ordering around each V2 candidate/publication and before final manifest, using the existing typed binding-snapshot failure and preserving day-1/retry semantics.

Required evidence: V2 entry tests that mutate each raw input after a candidate and before final-manifest commit; assert typed binding failure, no later/orphan output or final manifest, prior committed bytes unchanged, then restoration/retry equals uninterrupted output. This is a consumer custody requirement, not a request for a second simulation or a new fixture format.

## Static checks accepted

- Runfile dispatch is closed: exactly one of V1/V2 pointers is required, both pointers reject, and V2 is selected only by its explicit key. There is no date, fixture, or legacy fallback dispatch.
- V2 decodes/header-validates before a lossless move projection. It applies common nullable/header/warm/canonical request/receipt validation and constructs all packets, envelopes, plant proofs, and the all-days `DirectGenericColdRunInput` before creating the owner frame.
- The production executor returns the opaque `DirectV2DailyResult`; V2 rendering consumes that wrapper, and the normal create-only day publisher plus stable `SinkCommit` mapper is retained. The V2 day manifest receives the actual supplied/runfile byte digests and the V2 pointer string.
- The ordinary transaction advances `frame` only after successful sink publication; executor and renderer failures are mapped before assignment. Final manifest uses the same output-digest enumeration as V1.

## Disposition

**HOLD** pending restoration and evidence of V2 raw-byte snapshot custody. No bypass of the qualified cold batch, fixture/date dispatch, output publication cause propagation, or opaque-render boundary was found in this bounded review. This is not a first occupied CLI, full B, or default-adoption acceptance.
