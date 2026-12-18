# Independent May bare-prefix reconstruction

Static and ran evidence.  This is a new input-only reference calculation, not
a producer-output audit and not an acceptance review.  Its source is
`bare_prefix_reference.py`; it imports no Rust or prior oracle module.

Frozen inputs were
`../20261217-native-phase-publication-001/artifacts/may-terminal-r11/run/full-may-control-v2.json`
(`9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`) and
`crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin`
(`183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`,
9,227,603 bytes).  The latter was hash/size checked before calculation; the
bare ODE does not consume the spectral payload.

The reference implements the native bare litter/ten-soil-column energy ODE
from `SC-NATIVEGROUND-001` / the admitted bare thermal equations.  It starts
solely from the supplied mass-temperature state and keeps separate 10-second
and 3-second DOP853 trajectories across clocks 0--9.  It also carries an
independent external-energy accumulator; column conduction cancels internally.
For dry litter it checks the canonical zero-vapor precondition at every RHS
call (`q <= qsat_water(T_l)`), and fails rather than silently omitting a
condensation branch.  It requires the supplied neutral, PAI-zero bare geometry.

Ran with:

```bash
LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu .venv/bin/python \
  docs/work-packages/20261217-native-snow-depletion-001/artifacts/independent-audit/bare_prefix_reference.py \
  docs/work-packages/20261217-native-phase-publication-001/artifacts/may-terminal-r11/run/full-may-control-v2.json \
  crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin
```

The retained exact dependency cache was used for the final run:
NumPy `2.2.6`, SciPy `1.15.3`, mpmath `1.3.0`; raw machine output is retained
as `bare-prefix-20261217-exact-env.json`.

The run passed.  It verifies all 48 clock identities and finds the first
right-endpoint receipt at clock 9.  Over bare clocks 0--9, the maximum carried
coarse/fine state difference is `1.601874828338623e-07 J m^-2`, and the maximum
column-energy closure residual is `9.487848728895187e-08 J m^-2`; both are
below the required `1e-6 J m^-2` support.  At the clock-9 right endpoint the
independent post-bare ground state has litter enthalpy
`580.5063460173425 J m^-2` and top-soil enthalpy
`5574448.833596938 J m^-2`.  Applying the sealed receipt exactly once after
that interval yields `S=0.0036 kg m^-2`, `H=-17.540609330314524 J m^-2`,
`f=0.0003599999844480009`, and `A=720279.3009522165 kg m^-2` (sigma-derived
`N=8`).

Hydraulic status is deliberately limited: the input has zero rain, ground
snow, melt/floor-drain receipt, and initial ice, with every layer's `theta_m`
at field capacity within `1e-15 m`.  No ingress edge is admitted by this
calculation.  A full independent baseline percolation/lateral pressure-gradient
reconstruction remains required before asserting hydraulic no-flow; it is not
claimed here.  Occupied clocks 10--35 and any comparison with the reported
ordinal-35 survivor remain unrun.
