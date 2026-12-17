# Native B V2 sink QA R2 — R1 fix verification

**Static:** same-review verification only of R1 findings in frozen `crates/openwepp-hillslope-output/src/native_daily_sink.rs`, SHA-256 `6089fe49da9b13119256e58697e31e0faad37afad3868d4496b2474ab6f9852b`. Inspected supplied `native-b-v2-sink-qa-r2.log`, reporting ten focused output tests passed. I did not run Cargo, a public opaque V2 render, a physical trajectory, or a full gate. R1 remains the original finding record.

## Findings

No new source blocker in the three corrected R1 locations.

## Verified R1 corrections

1. **Hourly contact join — PASS.** `v2_contact_scales` now reads all 24 sealed result contacts and invokes `v2_hourly_contact_scale` for each detailed pair. The helper requires finite operands and a finite ordered `first + second`, compares it bit-for-bit with the public hourly contact, and separately returns `abs(first) + abs(second)`. The targeted test proves an opposite-sign pair retains the uncancelled scale and rejects both value and signed-zero aggregate mismatches. This preserves the required distinction between signed receiver residual contact and the two absolute scale operands.

2. **Combined finite fold — PASS.** `v2_combined_residuals` now materializes both sums, checks each with `finite`, and only then serializes. Focused negatives cover finite-operand overflow in a residual and in a scale, with the existing typed non-finite failure.

3. **V1 arithmetic separation — PASS.** `closure` has distinct V1 and V2 energy expressions. The V1 branch is the prior expression with no contact addition; `add` rejects nonzero V1 contact and does not accumulate signed negative zero. The focused signed-zero/nonzero test covers both conditions. This resolves R1's source-level signed-zero regression risk.

## Remaining evidence limits

- The ten focused tests exercise helpers, not the public renderer. Required R1 evidence remains open: an actual sealed `DirectV2DailyResult` public render asserting V2 schema/header, 24/48 cardinalities, and every hourly aggregate; plus a real V1 byte/key-set fixture and origin crossover. The promised runner-owned opaque-render test is the appropriate next evidence, not a reason to reopen these corrected helpers.
- The new opaque `DirectV2DailyResult` signature removes the prior independently supplied triple from this public boundary. Its construction/custody and the real render are outside this same-fix source review and remain unaccepted until that integration evidence is supplied.

## Disposition

**PASS for R1 fixes 1--3 at this exact source hash.** This does not close the R1 public-render/schema/custody evidence hold, does not claim a global lint pass (the supplied orchestrator clippy run still fails elsewhere), and is not full B or default-adoption acceptance.
