# Native B independent oracle — primary correctness review r5

Reviewer: `/root/native_recovery_correctness`

Role: independent primary correctness/science reviewer

Oracle SHA-256: `ec44289b56e971577f8b7f03c896107f278bc7c8b4a0715f5913a9033dd0fa34`

Protocol SHA-256: `66a274de2ce879d798ab9f3e73c809794ef14d866741d8f733959ba178bcb23a`

Evidence class: **Static plus focused Python execution.** I reviewed the frozen
R5 oracle against my R4 findings and NativeGround 37, NativeParam 18,
PrecipCaloric 5, and SnowCover 2. I reused the accepted byte-identical ground
audit/posting body, bridge adjudication, geometry, RHS/daily predicates, H6
tail, and raw component without reopening them. I did not run a producer or a
physical/result-bearing trajectory.

## Findings

### HIGH — R4 complete recursive input-domain preflight remains open

`native_b_oracle.py:503-540` now rejects booleans where finite numbers are
required, but it does not enforce the normative NativeParameters or Seed
domains. It merely checks vector length and numeric type. It also only closes
the Percolation and Subsurface key sets; it does not validate their scalar,
enum, or boolean values. The required bitwise hydraulic/native/seed projection
joins are likewise absent.

**Ran against the frozen R5 oracle:** `extract_v2_control` accepted every one of
these independent NP18-invalid complete inputs:

- `litter_depth_m=-1`;
- `soil_porosity[0]=1`;
- `litter_total_water_kg_m2=-1`;
- `water_balance_cadence="daily"`;
- numeric `0` in place of
  `reconcile_legacy_soil_water_from_layers:boolean`;
- `subsurface.avg_slope_1=-1`; and
- a native `soil_depth_m[0]` changed independently of its hydraulic layer.

This is not a request to broaden the physical control. These are already
normative revision-15/18 admission domains and joins and must reject during the
all-days preflight, before selection or RHS construction. Add complete
contract-derived NativeParameters, Seed, Percolation, Subsurface, and
cross-projection validation plus focused negatives for each field class. The
current `parameter bool` and `layer bool` tests prove only JSON-number typing,
not the declared domains or joins.

### HIGH — PC5 positive-H and output receipt custody are not bit exact at signed zero

`native_b_oracle.py:458-459` compares supplied positive-mass H to the canonical
producer-order comparison using ordinary Python numeric equality. That treats
`-0.0 == +0.0`, contrary to NP18/PC5's required bit comparison.

**Ran against the frozen R5 oracle:** I constructed the canonical positive-mass
dry upper endpoint (`T=Ta=273.15 K`, `e_a=611.15 Pa`, evaluations 2,
midpoints 0, exact initial half-width and zero residual). Its canonical
producer-order H is `0x0.0p+0`. Supplying H as `-0x0.0p+0` was accepted by
`dry_receipt`.

The same custody hole persists at `validate_v2_join:952-963`: ordinary dict
equality treats an input zero-envelope P of `-0.0` as equal to an output P of
`+0.0`. Thus the input-only test that accepts canonical producer `-0.0` mass
does not prove that those bits survive SinkV2.

Use an explicit binary64-bit/hex equality for the validation-only H comparison
and for every P/H/T/witness float that the output receipt must reproduce. Add a
positive upper-endpoint `-0.0 H` rejection and an input `-0.0 P` to output
`+0.0 P` crossover rejection. Preserve canonical `-0.0 P,+0.0 H` itself; the
fix must not narrow the producer's valid zero-mass representation.

## Verified R4 fixes

- The oracle now evaluates the PC5 dry residual with the canonical constants
  and operation order, evaluates endpoints in order, enforces the strict
  bracket, supplied-T-selected dyadic path, exact count/midpoint/width/residual,
  40-step bound, earliest joint termination, and positive H comparison without
  invoking a replacement solve. The coherent retained midpoint-34-after-33
  vector now reaches the intended earlier-termination rejection.
- The present-zero branch requires null T/witness and positive-bit zero H while
  retaining canonical signed-zero mass. Null remains distinct. Bare and
  occupied zero envelopes preserve physical operands, do not create material,
  advance the cover cursor, and no longer bypass the following cover
  continuity check. The retained first zero-join failure and corrected evidence
  support that control-flow fix.
- The previously demonstrated boolean parameter/layer inputs, non-UTC site,
  and invalid caloric enum now reject. Sink request/rain/plant envelopes are
  recursively checked and exactly joined to the selected input day before
  reconstruction. The radiation arrays are constrained to four values before
  use.
- Supplied focused logs report PASS for input, sink, envelope, PC5, zero, and
  existing ground selfchecks. I inspected these logs as supplied execution
  evidence; the two findings above are cases those scripts do not exercise.

## Residual risk and evidence limits

All reviewer executions were input-only mutations in memory under the pinned
Python environment. Synthetic sink and zero fixtures remain grammar/custody
evidence, not physical trajectories. No V2 result-bearing output, numerical
response, runtime budget, full-B qualification, or default adoption is accepted.

## Verdict

**HOLD before the first result-bearing V2 measurement.** R4's PC5 path and
zero-carry mechanics are substantially corrected, but complete admission
domains/joins and exact signed-zero receipt custody remain blocking.
