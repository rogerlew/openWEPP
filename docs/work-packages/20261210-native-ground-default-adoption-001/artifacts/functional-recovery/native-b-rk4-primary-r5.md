# Native B RK4 temporal-support diagnostic — primary correctness review R5

**Static:** same-review verification of only the R4 cumulative-label/arithmetic correction. **Supplied evidence:** inspected `native-b-rk4-postprocess-repair-r4.log`; I did not run Cargo, the ignored diagnostic, or a trajectory.

Reviewed hashes:

- unchanged accepted Rust solver: `f1fe08b4c115eb495bdc90af8f1c5b5ef7686fde731d110c6f26efdec7290496`
- `native_b_rk4_temporal_postprocess.py`: `e98487568608bc9c1de5736659021ce250e5b9303cc29241a072c791b7ef1ba5`
- `native_b_rk4_temporal_postprocess_test.py`: `b06cd5bcf04a2c9c07ac8b428b19b17db8a02fe92b358f8ed2b4d194214cd74d`

## Findings

No blocking findings in the bounded correction.

`cumulative_comparisons` now independently computes the producer clock-10-pre to clock-15-post change, each reference clock-9 to clock-15 change, and their producer-minus-reference cumulative-change delta. The report retains the distinct final-state producer/reference mass delta under `reference_final_mass_delta_kg_m2`; it no longer substitutes that scalar for the cumulative comparison.

The executable nonzero-offset control is discriminating: producer `20 -> 23` and reference `10 -> 12` must yield changes `3` and `2` and delta `1`. A final-state-only calculation would yield `11` and fail the control.

## Residual risk and disposition

All R3/R4 protocol blockers are closed on the reviewed hashes. The supplied log records Python compilation and the reporter test matrix PASS. Rust is unchanged from the accepted hash.

**PASS for the bounded pre-run diagnostic protocol.** This approves dispatch of the reviewed ignored three-arm diagnostic under its frozen inputs and custody; it is not evidence that the diagnostic has run or passed. No trajectory result, full-B qualification, performance qualification, or default-adoption claim is made.
