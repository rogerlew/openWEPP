# Isolated source and interfaces

The contract-derived test target is `prototype/tests/numerical_expected_red.rs`.
Retained failed logs in `artifacts/` preserve the rejected earlier root-level
scaffold. The admitted preimplementation snapshot is retained separately. Numerical
entry points are now implemented; the crate remains detached from production.

`PreparedGeometry::new(GeometryInput)` and `PreparedForcing::new(ForcingInput)`
validate and own the complete immutable geometry or forcing identity once.
A stage takes only references to those prepared inputs plus
`StageCoordinate { values: [M_l,H_l,T_1,T_2,T_3] }`. Prepared values are not
copied into a timed stage. Output has numeric receipt/derivative vectors paired
with static name arrays, not allocated name strings, together with projected
litter/soil state, `dy_dz`, `jacobian_by_z`, and branch metadata.

```rust
ForwardStage::evaluate(&PreparedGeometry, &PreparedForcing, StageCoordinate)
RadauResidual::evaluate(y0, h, &already_evaluated_stage_1, &already_evaluated_stage_2)
BlockBandedRadau10::factor_solve(jacobian10, rhs10)
AugmentedDoubleFilter::apply(h, endpoint_jacobian, passive_k, raw_y, raw_passive)
linear_eval(LinearInput)
```

The fixed `64*f64::EPSILON` scaled-pivot rule is policy, not a public tuning
parameter. The shared factor core is length-parametric for five- and
ten-coordinate layouts. `InvalidInput` is a distinct source/domain guard; no
error has a fallback route.
