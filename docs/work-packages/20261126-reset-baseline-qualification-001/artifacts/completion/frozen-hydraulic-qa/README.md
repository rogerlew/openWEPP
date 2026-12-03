# Independent frozen-hydraulic oracle

Static/Ran: this artifact independently reconstructs the pinned legacy Fortran
at `/workdir/wepp-forest_260430_baseline` commit
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70`. The runnable source is
`reconstruct_baseline_frozen_hydraulics.py`; `baseline-oracle.json` is its exact
output from `.venv/bin/python`.

Source citations are embedded in both outputs: SAXPAR `src/saxpar.for:67-135`,
SAXFUN `src/saxfun.for:72-140`, FRSOIL `src/frsoil.for:77-145`, and
getFreezeCond `src/getfreezecond.for:39-70`.

Coverage is deliberately scalar and diagnostic: normalized regular soil,
SAXPAR's `tsaxwp=1e-16` branch, SAXFUN's conditional interpolation denominator,
ice threshold, low-varsm/heave, raw-SAXFUN retention/amplification, zero/tiny
conductivities and FRSOIL's arithmetic/harmonic fallback, plus every legacy
freeze-factor slot and precedence class.
