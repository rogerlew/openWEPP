# Native B RK4 temporal-support diagnostic — primary correctness review R4

**Static:** same-review verification of only the frozen R3 Python corrections. **Supplied evidence:** inspected `native-b-rk4-postprocess-repair-r3.log`; I did not rerun Cargo, the ignored diagnostic, or any trajectory.

Reviewed hashes:

- unchanged accepted Rust solver: `f1fe08b4c115eb495bdc90af8f1c5b5ef7686fde731d110c6f26efdec7290496`
- `native_b_rk4_temporal_postprocess.py`: `ae314a9f4166c66adb30650f854de8590cb97eae2221ffabcc0f081d213343e2`
- `native_b_rk4_temporal_postprocess_test.py`: `c0cf6f42f187a89b2eae7f3504fb4255c35b9bbcf8eb7ee7e55d97e9170bcb19`

## Finding

### HIGH — the reported producer/reference cumulative-change delta is still a final-state delta

At `native_b_rk4_temporal_postprocess.py:157`, `final_deltas` is populated from each comparison's `mass_delta`, which is `producer_post_mass(clock) - reference_post_mass(clock)`. After the loop it therefore contains only the clock-15 final-state mass difference. Line 160 publishes that value as `reference_producer_change_delta_kg_m2`.

That is not the requested cumulative-change comparison. The required value for each reference is:

`(producer_final - producer_initial) - (reference_final - reference_initial)`

using producer clock-10 pre through clock-15 post and reference clock-9 post through clock-15 post. Compute it directly from the already reported producer and reference changes; do not reuse the final per-clock comparison. Add an exact test where the initial producer/reference offset is nonzero, so a final-state delta cannot masquerade as a cumulative-change delta.

## Verified closed from R3

- The cumulative producer predicate and published sum now use the same `math.fsum` result.
- `reference_final_minus_initial_kg_m2` now contains each reference's actual clock-15 minus clock-9 mass change.
- Inverse-history comparison is marked inapplicable when either the producer or the corresponding reference canonical pre-cap quotient reaches the cap; the focused reference-only-cap and uncapped controls cover both dispositions.
- The corruption matrix now includes a cumulative-only inconsistency and a present-but-byte-altered pinned reference that reaches the exact custody mismatch.

## Residual risk and disposition

The remaining error does not alter the Rust harness or producer, but it would misstate the central cumulative refinement comparison in the first result report whenever the producer/reference initial masses differ.

**HOLD for the bounded pre-run protocol.** The ignored diagnostic and all trajectories remain unrun; no full-B, performance, or default-adoption claim is made.
