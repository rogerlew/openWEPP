# Independent two-day snow audit field lineage

Status: **FROZEN FIELD ROLES; INPUT LOCATORS PENDING IMPLEMENTER FREEZE**
(2026-12-17 UTC).

| Field / ledger operand | Unit and basis | Authoritative source role | Independent use | Explicit non-alias |
| --- | --- | --- | --- | --- |
| `S` snow water | kg m^-2 tile | joined snow-material state | material water storage | `A` history; covered-area mass |
| `H` snow heat | J m^-2 tile | joined snow-material state | snow energy storage | litter/soil heat; diagnostic flux sum |
| `f` cover fraction | 1, tile geometry | SC-SNOWCOVER committed cover state | elapsed flux weighting (carried value) | proposed/post-endpoint fraction |
| `A` snow history | kg m^-2 tile | SC-SNOWCOVER committed history | cover-map recurrence only | material storage / water balance |
| `P` snowfall receipt | kg m^-2 tile, integrated | sealed clock receipt | exact one-time material credit at specified timing | precipitation rate or history credit |
| `D_current` | kg m^-2 tile, integrated | completed current snow process | current material debit/litter receipt | `D_prev`, which affects next cover map only |
| snow-litter contact | W m^-2 tile then J m^-2 tile | physical exchange pair | opposite-sign paired energy terms | external energy input |
| litter/soil enthalpy | J m^-2 tile | ground state | ground storage/change and combined closure | snow heat / covered-area intensity |
| external radiation, sensible, latent, rain terms | W m^-2 tile / integrated J m^-2 tile | supplied forcing or sealed process receipts | external-energy ledger | internal contact terms |
| hydraulic drainage / runoff | kg m^-2 tile, integrated | accepted material process receiver | water closure receiver | cover history / diagnostic flow |
| `clock_ordinal`, start/end | ordinal; exact s | frozen calendar/boundary registry | chronological and restart lineage | numerical substep count |

All balances are tile-area quantities unless a supplied field expressly gives a
different basis and the conversion is retained.  The audit records denominator
and conversion before using every such field.  Day-one public output, checkpoint
schema and checkpoint digest are diagnostic comparison/trust-boundary evidence
only; none are inputs to independent propagation.
