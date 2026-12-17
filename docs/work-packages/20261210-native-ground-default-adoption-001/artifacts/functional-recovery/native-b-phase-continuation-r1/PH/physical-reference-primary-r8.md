# Physical phase-reference primary review R8

**Evidence class: Static + ran focused self-check.** I reviewed only execution-manifest order and custody on reference SHA-256 `c6871e92e86535010130f16c09294766e0c14f0394aa3ca5832862e99cd4a3fa`, self-check `242933b4bf49f5e7bb6590f9349a51594bdf761a44808d401f6b0ac5c7cde86d`, and unchanged V3 audit `3c36fb224bd9080b291377776221b509da0958cf650c5767a30a96078f20c8f9`. I ran the exact pinned command once; it exited 0 with `trajectory: NOT_RUN`. The bound record is `phase-reference-final-selfcheck-r3.json`, and its program-output log has SHA-256 `4bef824f9e754e721e759de00d12d44b9b95fa5548b4fd8033533c9873b7f31e`.

## Findings

### HIGH — Numerical-package custody remains version-only and permits same-version shadowing

`native_b_phase_reference.py:985-987` seals the resolved Python executable bytes, full Python version, `LD_LIBRARY_PATH`, and only the `numpy`, `scipy`, and `mpmath` version strings. It does not bind each imported package's resolved origin/content, nor the compiled NumPy/SciPy extension/ABI provenance that supplies result-bearing interpolation and integration. A different or shadowed module can report the same `__version__` and pass this seal. The self-check mutates version strings, `mpmath`, and the interpreter hash, but has no origin/content/ABI mutation.

Required correction: seal the resolved origins and content identities of the imported numerical packages and the result-bearing compiled extension/ABI set (or an equivalently immutable environment identity), then exercise same-version origin/content and ABI/environment corruption through `validate_execution_manifest`. The correction must remain prospective and must not change equations, tolerances, or trajectory inputs.

## Verified custody portions

- The manifest schema is closed and binds exact bytes for control, producer V3 output, thermal basis, the reference and endpoint adapter, daylight oracle/optics, solar reference, V3 audit, reconstruction helper, and raw basis asset.
- The CLI invokes `validate_execution_manifest` before either 10 s or 3 s numerical arm. It parses the immutable control and producer into a non-executing plan first, but no physical arm, comparison, or result publication occurs before the seal.
- Python executable bytes, full version string, and exact `LD_LIBRARY_PATH` are compared. Dependency/environment mismatch is typed `PhaseUnsupported` and fails closed.
- The independent R3 run reproduced the component PASS. The earlier overwritten initial-keyword failure remains an evidence-custody limitation; it is not represented as a retained raw failure log.

## Residual risk and verdict

Mixed 48-clock request/rain/hydraulic joins, global daily/prefix folds and scales, authentic mixed producer output, and a physical phase trajectory remain open. The present self-check is not a producer comparison or workflow run.

**HOLD for final execution custody because numerical-package origin/content/ABI provenance is incomplete. All previously verified physical-reference fixes remain unchanged; no full-B, security, or default qualification is granted.**
