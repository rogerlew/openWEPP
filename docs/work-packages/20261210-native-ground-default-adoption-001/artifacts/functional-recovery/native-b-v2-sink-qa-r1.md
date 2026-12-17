# Native B V2 sink QA R1

**Static review.** Reviewed frozen `crates/openwepp-hillslope-output/src/native_daily_sink.rs` at SHA-256 `a8bdec56e2e09f096f2302423aff42317799ca2af2bb73659dea6a3964726e79`, against base `5ce66ca8a51b4b15c2224efb08fa03769347a347` and SC-NATIVEGROUND-001 revision 36--37 (contract SHA-256 `8b983829974c17cbc05f83ec59de07207094f65a815d97d5421947bdabe59ded`). Inspected supplied `native-b-v2-sink-matrix.log`: it reports seven focused helper tests passing. I did not run Cargo; no physical trajectory, complete V2 wire integration, or full gate is claimed.

## Findings

1. **HIGH -- the V2 hourly aggregate is neither constructed nor verified** (`native_daily_sink.rs:476-485, 489-546`). SC-NATIVEGROUND-001 requires `HourlyDiagnosticV2[h].snow_contact_out_j_m2` to be the ordered sum of detailed clocks `2h` and `2h+1`. The shared renderer instead publishes the supplied daily-result receipt contact, while detailed contacts are used only for the scale; there is no equality check between those two values. Thus a separately paired result can publish one contact in `diagnostics.hourly`, a different contact in `cold_snow.clocks`, and internally inconsistent receiver residuals. Make the V2 boundary fail closed on a bit-exact ordered aggregate mismatch for every hour, and add a full-render negative with a valid 48-clock sequence whose one aggregate differs from the daily receipt.

2. **HIGH -- combined residual/scale additions are not finite-guarded** (`native_daily_sink.rs:720-741`). Each operand is finite, but their `+` can overflow. The `serde_json::json!` construction then receives a non-finite result rather than the required typed rejection. Compute each ordered sum into a local, apply `finite`, and return `NativeDailySinkError::Invalid` (or the existing typed equivalent) before serialization. Add adversarial finite operands that overflow both a residual and a scale.

3. **HIGH -- the refactor alters V1 residual arithmetic without the required byte regression** (`native_daily_sink.rs:250-255, 856-906, 1171-1184`). V1 now accumulates a skipped `snow_contact_j_m2` and unconditionally adds it to the energy residual. Though V1 rejects nonzero contact, adding `+0.0` is not byte/arithmetic neutral for signed zero. This contradicts the authority's explicit preservation of V1 residual arithmetic and bytes. Keep V1 on the pre-V2 residual expression (or make the V2 contact term structurally unreachable from V1) and add an origin-crossover fixture that proves V1 byte equality, exact top-level/hourly key grammar, and rejection of nonzero contact. The current seven helper tests do not invoke either public renderer.

4. **HIGH / known integration custody HOLD -- no full binding joins the three V2 inputs** (`native_daily_sink.rs:462-469, 543`). The public renderer accepts `result`, `clocks`, and raw endpoint JSON independently; it checks only run/day plus the first clock ordinal and merely parses each endpoint string. It does not validate all 48 clock identities/supports against the day, endpoint schema/provenance, or the result-to-clock binding. This is the already disclosed opaque-interface gap, not a newly requested output-only redesign. The eventual opaque typed custody object must make foreign/reordered/malformed endpoint or clock/result pairings unrepresentable or reject them before publication, with a full-render foreign-pairing negative.

## Non-blocking follow-up

- The focused matrix has useful helper negatives (per-clock/prefix continuity, clock contact-pair mismatch, and scale endpoint counting), but it is not evidence for the public V2 JSON schema: no full 48-clock render asserts V2 key set, V1/V2 header dispatch, origin crossover, or exact aggregate contact.
- `native-b-v2-sink-matrix.log` is focused execution evidence only; it is not a replacement for the required V1 byte/schema regression or V2 consumer integration evidence.

## Disposition

**HOLD.** The V2 output implementation cannot qualify until findings 1--3 are corrected and independently rechecked. Finding 4 remains explicitly open at the caller/interface boundary. Previously accepted Oracle, raw-optics, and PC5 scopes were not reopened.
