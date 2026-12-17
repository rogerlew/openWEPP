# Native B V2 sink QA R3 — opaque public-render evidence

**Static plus inspected Ran evidence.** Same consumer/sink review. Inspected frozen test source `crates/openwepp-runner/src/hillslope/supplied_native.rs` at SHA-256 `de6221938c80a66f3028ffaba4705e654768626cfdb45f03b53ffce30f03aba9`, output sink source previously accepted at `6089fe49da9b13119256e58697e31e0faad37afad3868d4496b2474ab6f9852b`, and the private wrapper/executor construction in `03_executor.rs` (current inspected SHA-256 `c7ab21c0e26eb2d515b1a316908b7d678e6e891bea5f47ff64a05172b690ccd6`). Supplied `native-b-v2-public-render-r1.log` reports the real runner test passed. I did not run Cargo or a CLI. The mutable runfile source was not reviewed; its current SHA differs while its author adds a separate rollback test.

## Findings

No new blocker in the bounded public-render/opaque-join scope.

## Verification

- `executes_valid_ten_layer_warm_null_v2_day_zero` obtains a real `DirectV2DailyResult` only from `DirectFrameExecutor::run_supplied_native_v2_daily_packet`; it does not construct or deserialize a result, clock array, or custody triple.
- It renders via the public V2 renderer and verifies all 14 V2 top-level fields, `version:2`, 24 hourly records, 48 detailed clocks, all nine `cold_snow` fields, and bit-exact ordered detailed-contact aggregation for every hour.
- It proves origin separation at the public boundary: the V1 renderer rejects the real V2 result. A real V1 executor result renders as version 1, lacks `cold_snow`, and retains literal zero hourly contact.
- `DirectV2DailyResult` has private fields and no public constructor; the executor binds its result, detailed clocks, and cloned admitted custody into one wrapper. The test builds a separately admitted batch with distinct immutable support/site and disjoint IDs, proves `run_seal` rejects it before mutation, then successfully continues with the original qualified batch. This closes the R1 concern about a caller pairing independently supplied foreign result/clocks/custody at the renderer boundary.

## Remaining evidence limits

- A byte-for-byte V1 golden from the frozen built CLI remains open. The real V1 render here is a meaningful schema/origin crossover but not a golden-byte compatibility proof.
- The runner-owned V2 failure/rollback test is still being added and was not claimed or reviewed in this record.
- This is not an actual cold trajectory, full gate/lint, full V2 consumer review, B qualification, or default-adoption disposition.

## Disposition

**PASS for the bounded opaque public-render/schema and foreign-pairing evidence.** The specific V1 golden-byte and rollback evidence limits above remain open.
