# Independent authority reconstruction run log

- Evidence owner: `/root/joint_correctness`; independent correctness reviewer.
- Working directory: `/workdir/openWEPP-ecohydrology-reset`.
- Command: `python3 docs/work-packages/20261208-joint-ownership-authority-refreeze-feasibility-001/artifacts/independent_authority_reconstruction.py`
- Interpreter: `Python 3.14.4`.
- Script SHA-256: `2c321ded9e23e007777cba556ff595200d468cb4cf9982654e6fd67c7a0dbd3a`.
- Final exit status: `0`.
- Final stderr: empty.
- Final stdout: retained byte-for-byte as `independent_authority_reconstruction.results.json` plus one terminal newline.
- Scope: reviewer reconstruction only. It does not implement, select, validate,
  or activate a production model.

The first development execution stopped on an exact floating-point equality in
the vapor-temperature poison assertion. The assertion was changed to compare
the independently derived magnitude with an absolute `1e-12 J m^-2` numerical
tolerance; no equation, input, or expected value changed. The recorded final
run is the post-correction successful execution.

Poison discrimination in the final result:

- local lower-stratum sunlit restart differs from the global screened path by
  `0.52548840035893` area units;
- terminating the upper longwave segment at a pseudo-ground changes top upward
  flux by `5.163118227564041 W m^-2`;
- reversing longwave receipt sign leaves `155.12451356130444 W m^-2` residual;
- duplicating `Lf` changes a 1 kg m^-2 liquid-at-freezing receipt by
  `333600 J m^-2`;
- recomputing a 0.002 kg m^-2 vapor receipt at 270 K instead of its 280 K donor
  temperature changes it by `-36.92000000000007 J m^-2`.
