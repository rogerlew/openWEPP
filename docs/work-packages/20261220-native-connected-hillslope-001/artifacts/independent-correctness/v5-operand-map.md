# Independent V5 public-operand map

Evidence class: **Static**. This is an independent review map for the frozen
connected-hillslope reconstruction. It does not design a V4 schema and does not
claim that the connected result has run.

Inspected source identity:

- repository HEAD: `bb88f816e0547616330b2ec268adba570b897d88`
- source: `crates/openwepp-hillslope-output/src/native_daily_sink.rs`
- source SHA-256: `2dfc3d5d3542da89179e4953ac721f90b0c4e4fb36620ac15270b64d10a8b15f`
- Git blob: `5cfbafbe37221c9a5273cb40c9a99e297771126a`

## Area rule

Let `A = $.binding.area_m2` for the lane being reconstructed. Every public
mass or energy operand below is respectively `kg m^-2` or `J m^-2`. Its
absolute lane operand is exactly `public_value * A`, using that lane's own
area. Do not apply an inter-lane area ratio while reconstructing either public
side. The ratio belongs only to the producer's donor-to-receiver conversion.

For a matched transfer, compare the absolute values:

```text
donor_per_area * A_donor
receiver_per_area * A_receiver
```

This detects a missing, duplicate or reversed area conversion.

## Exact public operands

| Quantity | Public source | Absolute calculation | Physical/residual sign |
| --- | --- | --- | --- |
| Initial/final water storage | `$.initial_state` / `$.final_state`: `litter.total_water_kg_m2 + sum(soil[*].total_water_kg_m2)` | multiply each endpoint by `A`; `delta_M = M_final - M_initial` | `+delta_M` |
| Initial/final enthalpy storage | `$.initial_state` / `$.final_state`: `litter.enthalpy_j_m2 + sum(soil[*].enthalpy_j_m2)` | multiply each endpoint by `A`; `delta_H = H_final - H_initial` | `+delta_H` |
| Rain | `$.authoritative.rain_mass_in_kg_m2`, `rain_energy_in_j_m2` | value times `A`; cross-check against the sum of `$.diagnostics.hourly[h].ledger.rain_*` | input: minus in the residual |
| Vapor mass | sums of `$.authoritative.vapor_{liquid,ice}_mass_{in,out}_kg_m2` | each value times `A` | input minus; output plus |
| Vapor enthalpy | authoritative `liquid_energy_{in,out}_j_m2 + ice_energy_{in,out}_j_m2` | each value times `A` | input minus; output plus |
| Plant export | `$.authoritative.plant_export_{mass,energy}_debit_*`, cross-checked against credit and the sum of external-egress edges with `sink == "Plant"` | value times `A` | positive output / plus in residual |
| Deep percolation | sum of `$.diagnostics.hourly[h].edges` with `kind == "external_egress"` and `sink == "BottomPercolation"`; use `mass_kg_m2`, `enthalpy_j_m2` | component sums times `A` | positive output / plus in residual |
| Tile drain, if present | same edge path with `sink == "TileDrain"` | component sums times `A` | distinct positive external output; never silently fold into or drop from deep percolation |
| WB14 runoff | `$.diagnostics.wb14_partitions[h].runoff_kg_m2`, `runoff_j_m2` | each hour times `A` | positive output; already a subset of floor drain |
| Top-saturation export | external-egress hourly edges with `sink == "TopSaturation"` | sum mass/enthalpy times `A` | positive output; subset of aggregate external egress |
| Lateral export | external-egress hourly edges with `sink == "Lateral"` | sum mass/enthalpy times `A` | positive output; subset of aggregate external egress |

For every external-egress edge, retain `hour_ordinal`, `interval_id`,
`donor_layer`, `donor_lineage`, `receiver_lineage` and `sink`. Existing V5
requires lineage `soil-layer:{donor_layer}` to
`native-hydraulic-{sink}` and exact debit parity with the edge mass and
enthalpy. Join a WB14 row by `hour_ordinal` to the same-position hourly row and
request `interval_id`; the WB14 row itself has no interval ID.

`$.diagnostics.vapor_energy_{in,out}_j_m2` is a derived, non-additive custody
diagnostic. The authoritative phase-specific liquid/ice energy fields are the
vapor operands in the energy residual.

Plant debit/credit is likewise non-additive custody for the `Plant` subset of
external egress. Do not add plant export on top of aggregate external egress.
WB14 runoff is a partition of floor drain. Do not add runoff on top of the
complete floor-drain operand. WB14 ingress, infiltration and retention are not
outlet exports.

## Hillslope cancellation

Cancel only the matched upper-lane WB14-runoff, TopSaturation and Lateral
absolute kg/J against their receiver transfer custody. Do not cancel upper-lane
plant, deep, vapor, entire floor drain, aggregate external egress, WB14
ingress/infiltration/retention, or conductive/internal diagnostics. Only the
outlet-lane WB14-runoff, TopSaturation and Lateral exports are hillslope outlet
terms.

Complete per-lane energy reconstruction additionally retains
`authoritative.q_sw_j_m2` and `q_lw_j_m2` as inputs, native-signed
`sensible_j_m2` with a plus sign in the residual,
`material_product_enthalpy_out_j_m2` as output, and the hourly paired
conductive terms. None is an inter-OFE liquid transfer.

## Existing tolerances and exact checks

Per-area lane bounds are:

```text
abs(R_M), abs(R_W), abs(R_I) <= 1e-9 + 1e-8 * S_(M,W,I)
abs(R_H)                    <= 1e-6 + 1e-8 * S_H
```

The absolute-lane form multiplies both the absolute term and scale term by
`A`. Hourly WB14 ingress/floor partition checks use the same mass and energy
forms with their local scales. For a combined hillslope residual, the
conservative existing bound is the sum of the two area-scaled lane bounds; do
not invent or relax a tolerance.

Existing V5 edge debit/credit parity and plant debit/credit parity are
bit-exact. Revision 53 transfer identity, component custody and one-time
receiver scaling are exact: expected receiver basis is the donor value times
`A_from / A_to`. There is no new transfer tolerance.

## Existing V5 deficiencies for connected V4 evidence

1. `accumulate_native_daily_sink` rejects `lane_id != 0`; existing V5 cannot
   itself publish lane 1.
2. External ingress is hard-coded to lineage `native-wb14-ingress` and carries
   neither donor identity nor separate WB14-runoff, TopSaturation and Lateral
   custody. It cannot prove receiver component matching.
3. `authoritative.external_egress_*` aggregates all sinks. It cannot distinguish
   outlet, plant, deep and transferred flow; hourly sink-tagged edges are
   mandatory.
4. WB14 partition rows lack `interval_id` and require the positional/hour join
   described above.
5. Existing V5 has no non-additive two-area transfer view required by
   `SC-NATIVEGROUND-001` Revision 53.

These are public-readback gaps. They do not authorize inferred heat, changed
physics or an aggregate-only V4 transfer representation.
