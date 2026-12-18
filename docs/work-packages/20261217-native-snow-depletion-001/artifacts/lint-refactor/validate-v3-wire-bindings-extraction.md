# `validate_v3_wire_bindings` staged extraction

Base source is `wire-live-base.rs` (`a00f962e88aeb6df37ad3eddecb3ed7c2c1d43812c78d0c1954a824c0e3d4c68`).
The apply-able proposal is `validate-v3-wire-bindings-extraction.patch`.

The refactor moves the six immutable field-name lists to module constants, keeps
the existing outer validator responsible for exact-object checks, request
boundary presence, hourly/partition retrieval, and the 24-item cardinality
check, in that order.  It then calls `validate_v3_wire_typed_and_hourly`, which
preserves the former typed decode, published-parts validation, qualified-plant
validation, cross-object joins, and clock-by-clock wire checks in their original
order.

Every failure still constructs the same `InvalidRequest("sink V3 wire bindings")`
value; `v3_wire_object` failures remain at their original evaluation points.
After rustfmt, the outer function is 36 source lines and the helper is 87 source
lines. `git apply --check` passes against the recorded base. No live source was
modified for this staging assignment, and Cargo validation was intentionally not
run because the root owns live source and Cargo.
