# Independent receiver reconstruction run log

- Evidence owner: `/root/joint_correctness`; independent correctness reviewer.
- Working directory: `/workdir/openWEPP-ecohydrology-reset`.
- Command: `python3 docs/work-packages/20261208-joint-ownership-authority-refreeze-feasibility-001/artifacts/independent_receiver_reconstruction.py`
- Interpreter: `Python 3.14.4`.
- Script SHA-256: `2a8acec556ed1d6f28f1950a53ee60b807620723cef99837fe4e801f02dca6b8`.
- Exit status: `0`; stderr: empty.
- Stdout: retained byte-for-byte as `independent_receiver_reconstruction.results.json` plus one terminal newline.
- Scope: independent equation/guard reconstruction only; not production implementation,
  calibration, activation, or evidence that omitted canonical text exists.

Executed checks:

- `7001` ordered soil temperatures over `250..320 K`; strictly monotone
  enthalpy, with minimum adjacent increment `1725.7639271221124 J m^-2` for
  the deliberately phase-active case;
- cold soil enthalpy round-trip to `260.00000000001364 K`;
- an initially unfrozen `Tf` soil layer receiving `1 kg m^-2` and
  `333600 J m^-2` remains liquid at `273.15000000000055 K`;
- `Sr>1` is rejected; 9/9 soil input/constitutive poison cases reject;
- dry and phase-active soil conductivity branches and an example litter+soil
  explicit conduction bound reconstruct numerically;
- rain at `Tf` adds `Lf*m` material and zero thermal increment;
- first snow on an empty receiver preserves the sealed packet enthalpy across
  unequal `ci=2106` and Stage-3 `cp_ice=2100`, producing the independently
  visible `-60.9 J m^-2` cross-caloric thermal increment;
- sublimation material plus thermal parts sum once to `m*hv`; retaining old
  `Ls*m` as well produces a `283686.31 J m^-2` duplicate debit;
- 6/6 precipitation interval/rate/temperature/density poison cases reject;
- a store-empty dry surface at `260 K` under the selected canopy vapor state
  requires the unsupported dew/frost guard;
- mixed liquid/solid capacity overflow reconstructs distinct mass and enthalpy
  packets.
