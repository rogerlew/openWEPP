# Isolated Rust schema and CLI

This source contract describes the standalone proof prototype, not
production code. `GeometryInput` carries the complete three-layer
geometry/material/mass packet from `inputs/physical.json`; `ForcingInput`
carries provider/canopy-provider/area/interval identity and every atmospheric/boundary operand.
`PreparedGeometry` and `PreparedForcing` are immutable exact-identity holders
validated at construction. Cache identity is exact over all fields; construction
is outside timed-stage cost and a stage still checks its coordinate and derived
values.

`StageOutput` is serializable for the physical diagnostic path and has
`y`, `f_y`, `jacobian_by_z`, `dy_dz`, numeric `receipts` plus static
`receipt_names`, numeric passive-derivative rows plus static
`passive_derivative_names`, projected litter/soil `T/W/I/H`, and
`branches { litter, soil[3], vapor[2], conductivity[3] }`. Static names avoid
per-stage metadata allocation. Serde derives cover input packets and all
projected/output payloads required by the CLI.

Proof-only CLI:

```text
native-ground-radau-proof physical-eval --input CASE.json
native-ground-radau-proof linear-eval --input CASE.json
native-ground-radau-proof benchmark --input timing.json --protocol cost-protocol.json
```

`physical-eval` emits the StageOutput fields above. `linear-eval` consumes
`{case_id,h,a[5][5],b[5],k_receipts[P][5],c_receipts[P],y0[5],a0[P]}` and emits
`high_y`, `passive_receipts`, `raw_defect_y`, `raw_defect_passive`,
`estimated_error_y`, and `estimated_error_passive`, or a typed error. Neither
command implies an integrator, controller, commit, or production path.

The benchmark serializes every calibration and measurement batch. Complete
output checksums and empty-loop costs remain included, without subtraction;
these are conservative measured costs, not a claim that observation overhead
is zero. A repeated physical Jacobian at both Radau stages is used solely for
primitive timing, not as a nonlinear support solution.
