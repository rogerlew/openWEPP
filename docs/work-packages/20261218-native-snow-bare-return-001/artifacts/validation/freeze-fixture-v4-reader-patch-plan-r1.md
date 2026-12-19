# Freeze-held correction plan

No tracked source was changed while the full-workspace source freeze was active.

## Direct fixture correction

The two failing Direct fixtures both begin with `native_hour()`'s exact-zero
rain receipt and `q=0.001`.  After their first qualified rain transaction,
their free warm litter start has active vapor and now correctly fails SC45.

Apply this exact fixture-only adjustment in both established loops which already
set `boundary_temperature=280 K` and `lw_down=348.532965888 W m^-2`:

```rust
const CERTIFIED_ZERO_VAPOR_Q: f64 = 0.004;
request.forcing.specific_humidity_kg_kg = CERTIFIED_ZERO_VAPOR_Q;
```

At 101325 Pa, liquid `q_sat(280 K)=0.006111286185114329` and
`q_sat(Tf)=0.0037606034230973635`.  The fixed, prospective 0.004 input is
inside the zero-vapor support band at the prescribed 280 K fixture state.
Retain each existing positive hydraulic/export and cursor/Ws assertion; add an
explicit fixture-regime assertion over retained hourly thermal receipts that
both `vapor_energy_in` and `vapor_energy_out` are zero.

## V4 strict-reader work held for source release

The current V4 reader only validates the continuation wrapper and three elapsed
values.  The release patch must reject unknown keys at every V4 nested object,
require a single identical canonical five-digest basis object for continuation
and every common-node clock, order/uniquely bind `clock_ids` to common clocks,
reconstruct pre/event/post and each prefix/common/bare segment join, and reject
nonfinite or out-of-scale common-node, daily and gross closure residuals.
V1/V2/V3 dispatch must remain byte-identical.

`render_native_daily_sink_v4` must gate each `common_node_balance` result at
the renderer boundary before serializing residuals, using the established
absolute-plus-relative closure scale rather than emitting report-only residuals.
