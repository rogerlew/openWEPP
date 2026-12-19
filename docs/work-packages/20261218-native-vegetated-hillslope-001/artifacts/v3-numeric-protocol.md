# Historical V3 engineering-probe inputs — NOT QUALIFIED

Principal disposition: this record lacks a source-supported atmospheric PMET
derivation, a physically bound canopy/PAI basis and a frozen limited/sufficient
comparison. Preserve it as failed engineering-probe history, not the accepted
scientific protocol. No values may be tuned using this probe's outcomes.

Frozen before crop trajectory. Management is `canonical_rotation_nonzero_98_4.man`
SHA-256 `45b9d4e249c8371344c396ec05a9ca24ede4d59d0631e3b1c56907d2a011fd1d`,
OFE 1, modeled cold start dated 1990-05-05. Weather is p4.cli SHA-256
`d8383269904154c75e1e2fb1180522ae33c2cbb11c0659112c5653d2343d5a49`:
DOY125 18.9/7.8 C, 402 Ly, 3.7 m/s, dewpoint 7.8 C; DOY126 20/5 C,
604 Ly, 3.7 m/s, dewpoint 5.2 C; rain zero. Radiation conversion is
0.04184 MJ m-2 Ly-1.

Residue masses use parsed init1 cover inversion and regional
`w=(rspace-width)/rspace`; physical litter is weighted ground mass only.
Pinned res_dp hollow factor .3 gives rho=30 kg m-3 and depth=M/rho.
Roots/buried pools are external ledgers, not native thermal inventory.

The only WCF support is the source-defined pre-event upper .20 m: selected
complete .10+.10 m cells, using total liquid/porosity, not residual-water
availability. Growth is pure once/date; post-growth root/LAI bind PMET.
Canopy/PMET are `ASSUMED_FOR_EXECUTION`, shared between water arms.  The
frozen supplied candidate is `runs/v3-first/input.json` SHA-256
`52efc4495d3b179a3460d455c762818da49ebc9d4844697fb9e72883fc949dc2`.

The hydraulic source is two 0.10000000000000000 m layers with porosity 0.45,
residual theta 0.05, field-capacity theta 0.25, field-capacity depth
0.020000000000000004 m and upper-limit depth 0.04000000000000001 m.  Both
begin at 0.025 m liquid water (25 kg m-2) and 280 K.  The selected WCF grid is
therefore exactly these upper 0.20 m of source liquid/porosity support; it is
not an available-water replacement.  The V3 native column derives litter
geometry from the parsed weighted ground mass and rho=30 kg m-3, rather than
accepting input geometry as a tuning operand.

For 1990-05-05 the external boundary is PAI 0.2 and PMET is ETo 3 mm day-1,
Kcb 0.8, RAWp 0.5.  Day two retains those canopy/PMET operands and changes
only the already-selected weather row (20/5 C and 25.27136 MJ m-2).  These are
explicit modeled-execution assumptions, not observations or post-result
calibration.  The thermal request sequence is the retained source fixture
clock shape, with zero rain; it is not yet a source-qualified Preston hourly
meteorological reconstruction.

The first CLI preflight failed before any accepted day result because the
initial candidate encoded noncanonical hydraulic depth operands.  The current
hash above corrects field capacity and upper limit to the exact required
producer operation order.  A subsequent run reaches the cropland dry-residue
handoff and fails closed at `native_daily_inventory.prior_owner`; it produces
no accepted daily sink. Hourly calculation may have occurred before the
commit rejection; absence of publication does not prove no trajectory execution.
Subsequent scientific protocol must be independently source-derived, never fitted
to this failure or unreported intermediate results.
