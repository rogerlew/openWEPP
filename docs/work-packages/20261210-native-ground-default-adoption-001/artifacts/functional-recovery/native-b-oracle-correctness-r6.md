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

## Same-primary publication-fold correction

**Static plus focused execution.** I reviewed the complete affected oracle diff
from the accepted `16b910...10c9` baseline. The frozen corrected
`native_b_oracle.py` SHA-256 is
`0f59765781771830a6820c1669daed48076dbc1bbc7754bcb921ca65a6236891`.
There are no Rust, producer, input, forcing, ODE, or tolerance changes in this
checkpoint.

No blocking finding remains. The correction maintains two distinct maps:

- the scientific snow and ground maps retain compensated `math.fsum`
  reconstruction, and the whole-day absolute-plus-relative closure is now
  evaluated against their compensated sum; and
- the publication map reconstructs the snow producer's exact binary64 grouping
  from raw clock operands, then adds it once to the already independently
  audited published ground scalar exactly as `v2_combined_residuals` does.
  Snow and combined publication fields are compared by binary64 identity.

The body and returned scientific values of `audit_v2_ground` are unchanged.
Published ground fields are used only after that independent audit succeeds and
only as the exact producer-side combined addend; they do not replace the
scientific ground map. Thus the fix neither converts producer output into its
own scientific oracle nor substitutes ordered arithmetic for compensated
closure.

The retained first failure is a legitimate checker RED: published snow
`energy_scale_j_m2` was the producer's exact ordered value
`0x1.47144ba7af599p+13`, while the former checker demanded the compensated value
`0x1.47144ba7af597p+13`, a two-ULP difference. The corrected selfcheck loads the
actual frozen output, executes the real fold, rejects substitution of the
compensated scalar, and rejects mutation of an active snow longwave operand.
The earlier absent-snow mutation failure is retained and superseded by this
active-clock negative.

**Ran independently:** the frozen oracle selfcheck against the pinned
`thermal.npz` completed successfully and printed both ground-posting and
bilateral-LW/endpoint/contact/soil-inverse PASS messages. The supplied
`native-b-oracle-scale-selfcheck-r4.log` SHA-256 is
`68a209513ff54bb3fe815ebd8264399cb0fb94b2aa774b61e9e662a95ce463b0` and
reports the same PASS.

**Bounded disposition: PASS for the artifact-only publication-fold correction.**
This permits rechecking the identical frozen producer output without rerunning
or changing the producer/input. It is not a numerical trajectory result and
does not qualify physical response, runtime, full B, or default adoption.
