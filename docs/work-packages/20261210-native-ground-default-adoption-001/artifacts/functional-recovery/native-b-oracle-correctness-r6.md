# Native B independent oracle — primary correctness review r6

Reviewer: `/root/native_recovery_correctness`

Role: same independent primary reviewer, affected-fix verification

Oracle SHA-256: `16b910fbafc166a9253c9355044a31322ca41815bdaf1efc7d291d1a87110c9c`

Corrected prospective input SHA-256: `a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22`

Evidence class: **Static plus focused Python execution.** I inspected only the
two R5 HIGH corrections and the associated premeasurement input correction. I
reused the previously accepted ground audit, bridge, geometry, RHS/daily, tail,
raw-optics, PC5-path, and zero-carry scopes unchanged. I did not run Rust,
execute a producer, or run a physical/result-bearing trajectory.

## Findings

No remaining blocker in the affected oracle/input-custody scope.

## Fix verification

### Complete initial and hydraulic admission

`native_b_oracle.py:503-568` now enforces the complete relevant NP18 domains:

- positive litter and native soil material parameters, open-unit soil
  porosity, nonnegative seed water, and the exact nullable freezing-fraction
  condition;
- hourly percolation cadence, exact integer substeps, true boolean types,
  nonnegative inputs, and the enabled restrictive-layer thickness condition;
- Subsurface finite domains, exact integer/boolean fields, positive geometry,
  and nonnegative slope/capacity;
- ten Layer values with all open/closed thresholds, thawed initial state, and
  exact depth, porosity, field-capacity, upper-limit, and seed-theta projections;
  and
- ordered binary64 joins from native depths to aggregate soil depth and from
  layer theta values to initial soil water.

The ordering and expressions match the canonical Rust admission, including the
unreassociated upper-limit expression. The former invalid aggregate draft now
rejects before day selection.

**Ran:** `native_b_input_wire_selfcheck.py` passed the corrected complete input
and rejected the former aggregate draft plus every listed native, seed,
percolation, subsurface, layer, and exact-join corruption. I also independently
confirmed that the corrected aggregate values bit-match explicit left folds.

### Signed binary64 receipt custody

`dry_receipt:458` now compares the validation-only positive H using binary64
hex identity, so the freezing endpoint cannot substitute `-0.0` for canonical
`+0.0`. `exact_wire_equal:1633-1646` recursively compares wire numeric values
as binary64 while retaining schema/type distinctions, and both the endpoint
receipt join and selected-day request/rain/plant joins use it.

**Ran:** `native_b_signed_custody_selfcheck.py` accepted the canonical positive
upper endpoint and canonical `-0.0 P,+0.0 H` zero envelope, rejected positive-
mass `-0.0 H`, and rejected an output change from input `-0.0 P` to `+0.0 P`.
The retained RED log demonstrates both former false accepts.

### Prospective fixture correction

I recursively compared `native-b-cold-control-v2-witness.json`
(`c132c1d79405007bf792017ce42079529629fd22fd76acb995cd0a458b9a3f61`)
to the corrected r3 input. Exactly two values differ:

- `hydraulics.percolation.soil_water_initial_m` is the ordered left fold of the
  ten existing layer `theta_m` values, hex `0x1.06a7d364244abp-3`;
- `hydraulics.subsurface.soil_depth_m` is the ordered left fold of the ten
  unchanged native depths, hex `0x1.6b851eb851eb7p+0`.

The correction changes no layer, seed, forcing, P/H/T receipt, support,
predicate, or tolerance. Because no result-bearing measurement existed, this
repairs two malformed derived aggregate projections rather than retuning a
trajectory.

Supplied r6 sink/envelope/PC5/zero/signed/prescription logs also report PASS. I
inspected those as supplied evidence; my own executions were the input-domain
and signed-custody selfchecks identified above.

## Residual risk and verdict

**Bounded primary oracle PASS before first measurement.** Both R5 HIGH findings
are closed, and the corrected prospective input is internally bit-consistent.
Synthetic grammar/custody checks are not a physical trajectory. Numerical
response, runtime cost, full B, and default adoption remain unqualified and are
not accepted by this review.
