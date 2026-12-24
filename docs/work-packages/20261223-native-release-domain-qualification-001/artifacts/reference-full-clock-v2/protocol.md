# Full-clock independent reference v1 — preparation only

This external producer extends only the retained lower-phase-v5 observation:
the cold solve starts at the accepted lower endpoint and lands at elapsed
`1800.0 s` exactly.  It preserves actual frozen input/owner, retained guarded
upper/lower localizers, two DOP853 arms, controls, RHS, tolerances, pin set and
all physical guards.  It is component numerical evidence, not a release,
publication, restart, common-node, or calibration claim.

`--prepare` performs custody/schema/import validation only.  It never builds a
thermal basis, evaluates an RHS, localizes events, or integrates.  `--execute`
is intentionally unrun and requires dual review/freeze.  It writes create-only
raw arm files before cross-arm comparison and retains a failure receipt.

The 43 coordinates are the inherited caloric-state/ledger coordinates: litter
`H` is caloric chart/state enthalpy.  The separately reported physical-energy
integral is a discrepancy/closure assertion, not an additional integrated
physical coordinate.  Zero SW is explicit outside the 43-coordinate vector.
