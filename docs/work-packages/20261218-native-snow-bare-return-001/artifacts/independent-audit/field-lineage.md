# Independent contact-energy lineage

Status: **FROZEN BEFORE MEASUREMENT** (2026-12-18 UTC).

| Operand | Unit/basis | Independent role | Prohibited alias |
| --- | --- | --- | --- |
| `S` | kg m^-2 tile | snow material store and event numerator | cover history `A`; covered-area mass |
| `f_pre` | 1 | elapsed-clock geometry and event denominator | post-endpoint or proposed fraction |
| `A` | kg m^-2 tile | cover recurrence only | snow material or water balance |
| `H_snow` | J m^-2 tile, signed | cold-content debit before melt | diagnostic heat sum |
| litter `M,W,I,H,T` | kg m^-2 / J m^-2 / K tile | common-node capacity and receiver state | warm dry-only capacity or snow store |
| contact heat | J m^-2 tile | paired internal snow debit/litter credit | external forcing |
| endpoint `P,H` | kg m^-2 / J m^-2 tile | one right-endpoint credit | rate or pre-event receipt |
| drainage | kg m^-2 tile | physical receiver; next-clock cover input | current cover-history credit |
| clock elapsed time | s, exact support | event localization and remainder | numerical trial count |

All balances remain tile-normalized.  Contact is retained with both signs before
combined-energy cancellation.  The accepted independent carry, not a producer
state, is the sole input state for later clocks.
