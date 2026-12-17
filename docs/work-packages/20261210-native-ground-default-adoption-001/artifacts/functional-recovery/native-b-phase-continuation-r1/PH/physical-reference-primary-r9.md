# Physical phase-reference primary review R9

**Evidence class: Static + ran focused self-check.** I same-review verified only the R8 numerical-environment custody finding on reference SHA-256 `081cfcafaeb2bef3e01c0a5bff18ca694fcbda7dc8b53f5299ca06f0f3d612ed`, self-check `0213165b57bdeb5503d5d6db9e8ed04ea6f54d8a9412c2fd24423bd30225dc7d`, and unchanged V3 audit `3c36fb224bd9080b291377776221b509da0958cf650c5767a30a96078f20c8f9`. I ran the exact pinned command once from 17:10:01.945Z through 17:10:16.830Z; it exited 0 with `trajectory: NOT_RUN`. The execution record is `phase-reference-final-selfcheck-r4.json`; raw program-output SHA-256 is `4bef824f9e754e721e759de00d12d44b9b95fa5548b4fd8033533c9873b7f31e`.

## Findings

No blocker remains in the affected R8 custody correction.

## Same-review fix verification

- **Numerical-package origin/content custody — CLOSED.** `_package_custody` binds the resolved `__file__` origin and a deterministic aggregate over every non-`__pycache__` file in each NumPy, SciPy, and mpmath package tree. It also includes sibling wheel `.libs` trees, covering packaged native libraries rather than only Python initializer bytes.
- **Interpreter ABI/import path custody — CLOSED.** The seal now includes implementation name, cache tag, ABI flags, exact `sys.path`, and `PYTHONPATH`, in addition to the previously accepted resolved Python executable hash, full version, and `LD_LIBRARY_PATH`.
- **Meaningful negatives — CLOSED.** The self-check changes a same-version package origin, package aggregate hash, and Python ABI cache tag through the actual `validate_execution_manifest` path; each is rejected before either numerical arm.
- The manifest remains closed-schema and all new comparisons fail with typed `PhaseUnsupported`. No equation, tolerance, input, comparator, or execution branch changed in this custody-only repair.

## Residual risk and verdict

Mixed 48-clock request/rain/hydraulic joins, global daily/prefix folds and scales, authentic mixed producer output, and a physical phase trajectory remain open. The executed evidence is a component self-check, not a producer comparison.

**PASS for the R8 execution-custody correction. Overall physical-reference and full-B qualification remain HOLD; no security or default acceptance is granted.**
