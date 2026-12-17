# Native B V2 runfile QA R2 — snapshot and publisher verification

**Static plus inspected Ran evidence.** Same-review verification of R1's V2 snapshot finding and the bounded publisher consumer predicates. Reviewed frozen production `supplied_native_runfile.rs` SHA-256 `41156e122d1fefa5d5df46e319e6c1c1758572ca88ac81c3b5eb62905a30972f`, `supplied_native_publication.rs` SHA-256 `0cc4192f0c1ba7e20f1340d37b4160027e307f488468fb35c1482ff32b3d77d6`, and current runner DTO/test source SHA-256 `fbb328bd15168c440f7e8a3d7664f25813e53f78cb9069e9e780d267081622af`. Inspected `native-b-v2-runfile-qa-r6.log` (one V2 mutation/retry test PASS), `native-b-v2-publisher-regression-r3.log` (13 tests PASS), and `native-b-v2-publisher-negatives-r1.log` (one V2 negative test PASS). I did not run Cargo.

## Findings

No blocker remains for R1's raw-byte snapshot custody finding.

## Verified correction and bounded publisher coverage

- The V2 branch now rechecks the raw runfile and supplied JSON digests before every candidate, after candidate/before publication, and before final-manifest installation. It uses the V2-specific binding field, so failures report the closed typed `supplied_native_v2.binding_snapshot` predicate rather than silently publishing a manifest with stale named-input checksums.
- The V2 mutation/retry test covers four real-entry cases: supplied and runfile mutations after the final candidate, and supplied and runfile mutations just before final manifest. Each asserts E020/typed V2 binding failure, absence of final manifest, preservation of prior day-pair bytes, exact raw restoration, and successful exact retry with the existing day files retained. This is adequate evidence for the R1 repair.
- Publisher header admission is deliberately bounded to the private immediate typed-renderer boundary. It strictly rejects unknown, missing, and duplicate V2 top/cold fields; V1/V2 cold-body crossover; missing cold body; and unsupported version before filesystem mutation. It also requires exact top-level (14) and cold-body (9) key sets, then binds the header identity to the publication request and exact sink bytes/digests. A full body duplicate validator is not required at this private boundary because the opaque executor result feeds the typed renderer immediately before this publisher.

## Non-blocking follow-ups

- The V2 publisher helper still maps its admission/reporting labels through retained V1-named error helpers. This is the separately identified medium diagnostic-label cleanup, not a changed custody or output-transaction behavior.
- Add the already planned negative that removes one required inner `cold_snow` field individually. Current exact-set checks guarantee rejection, but the explicit case will make that coverage legible.

## Disposition

**PASS for R1 snapshot custody and this bounded V2 publisher header/key-set scope.** This does not claim full body-schema validation, first occupied CLI, complete rollback coverage beyond supplied evidence, full lint, B qualification, or default adoption.
