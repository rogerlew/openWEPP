# r12 bridge audit v2 reassessment 01

Evidence class: Ran (repository-local Python version) + Static (candidate source
and retained intermediate raw JSON). This is not HBP acceptance and does not
authenticate a frozen source cut.

## Corrected findings

1. **High — `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:5455`: retained.**
   SC-SED-001 `INV-SED-016(b)` requires the prior erosion `qout_h` in the
   handoff. The day-1 receipt has independently recomputed `qin` values rather
   than exact upper `qout`: h0 is `3.184046525039662e-05` versus
   `3.1840465250396626e-05`; h1 is `4.7380259432975716e-05` versus
   `4.738025943297572e-05`. The source calculates the receipt with
   `native_surface_qin_m2_s(surface[0][hour], seeds[0].slplen_m)`, rather than
   using `upper_state.qout_m2_s`. No tolerance was added or applied.

2. **High — `native-wave1-erosion/day-2.json`: an auditable no-dispatch receipt is absent.**
   This is not a missing 24-element set of fabricated received operands. Source
   at `supplied_native_runfile.rs:5349-5378` computes one global passby gate and
   returns 24 inactive states plus an empty receipt vector before lower dispatch.
   Independent reconstruction from the retained connected pair gives lane surface
   totals `[0.0, 2.3522948669476725e-24] m`, `runmax=2.3522948669476725e-24 m`,
   `pkrmax=3.4465858856376155e-28 m/s`; both are below the canonical constants
   `0.010 m` and `2.78e-6 m/s` in `erosion_continuity.rs:83-85`, so the global
   `wave1_day_routes_sediment` result is false. The output nevertheless has no
   branch-status/gate receipt. Minimum future emitted evidence is the computed
   `runoff_depth_m`, `peakro_m_s`, the two fixed threshold values or their named
   authority version, and `global_passby_bypass/no_lower_dispatch`; it must not
   invent 24 receipt operands.

3. **Withdrawn — `native-wave1-erosion/day-1.json` lower scalar inflow equality.**
   Exact equality of receiver `inflow_sediment_kg_m` and upstream serialized
   `exported_sediment_kg_m` is not an authority requirement. The receiver's
   `wave1_totals` derives its scalar from `grid.load[0] * denorm` after the
   required receiver-side `strldn` normalization (`erosion_continuity.rs:2268-2278`;
   `INV-SED-016(c)`). `TOL-SED-007` governs the receiver's denormalized endpoint
   and cell telescoping closure in kg/m, not cross-object bit identity. The
   day-1 exact `qsout` receipt transfer remains the required handoff evidence and
   passed all 24 hours. No alternative scalar comparison or new tolerance is
   proposed.

## Environment correction

The prior relative `.venv/bin/python` failure occurred after `cd` into the
package directory, which has no `.venv`; it was not a broken repository venv.
From `/workdir/openWEPP-native-watershed-20261221`, `.venv/bin/python --version`
returned `Python 3.12.14`. The first cwd-relative failure remains retained and
is not recharacterized as a Python installation failure. The alternate
`/workdir/openWEPP/.venv` retry is not needed for subsequent work.

## Non-blocking evidence already confirmed

Day 1 source IC carry, exact cross-day carries, chronology, distinct lane
bindings, and day-1 `qsout`, fractions, source slopes, and end coefficients
remain independently confirmed. Per-class incoming mass is still absent, so a
full per-class hill-chain budget remains unproved.
