# Active positive-source raw attribution

Source: `36c97783ae7186bed2bce225f790242627b5e374` plus the in-progress
transactional provenance correction. Invocation and first failure are retained
in `routing-20261129-transactional-active.log`.

The existing one-lane positive CQR fixture (`theta=0.700 m`, area `100 m2`,
precipitation/RM `0.050 m`) reaches the new raw-soil pre-publication check with:

| Operand | Value |
| --- | ---: |
| raw liquid+frozen soil delta | `-0.20000032955618757 m` |
| RM | `0.05000000000000000 m` |
| deep percolation | `0.00000864000000000 m` |
| ET return / frost net / frozen exchange / watpdg | `0 m` each |
| interception / Ep / Es / Er / Tile | `0 m` each |
| soil release | `24.999134567146434 m3` |
| actual solver local injection | `24.999134567145344 m3` |
| actual solver upstream inflow / clamp | `0 m3` each |
| actual solver outflow / mesh delta | `24.977652512542168 / 0.021482054603230317 m3` |

The raw soil control-volume remainder is `0.0000343884723252863 m3`
(`0.000343884723252863 mm` on the 100 m2 lane), exceeding
`TOL-WATBAL-007 = 1e-11 mm`.  Soil release versus actual injection differs
only by about `1.09e-12 m3`; the router identity also closes from its recorded
outflow and mesh delta.  There is no incoming routed flow, ET return,
frost/frozen adjustment, lateral export, clamp, or area conversion term in
this fixture that accounts for the remainder.

Static attribution: this is upstream of the active solver ledger.  The
nonzero difference is between raw pre/post soil storage plus RM/Dp and the
soil-side release; it is not an active-router mass defect.  The existing
reconciled soil-storage field must not be substituted, because that would
make the raw evidence residual-derived.  No physical law, timing policy, or
tolerance was changed by this attribution.

## Correction

Subsequent independent inspection established that the listed remainder is the
fixture's terminal lateral transfer omitted from the first local `rsoil`
implementation.  The observed operand table and failed invocation above remain
unchanged evidence.  The correction is accounting placement only: local
`rsoil` includes `+L_in-L_out`, while the combined identity uses the base soil
balance and subtracts terminal lateral exactly once.
