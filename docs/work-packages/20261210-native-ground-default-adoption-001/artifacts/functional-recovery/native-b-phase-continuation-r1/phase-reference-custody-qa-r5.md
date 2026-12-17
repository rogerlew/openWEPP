# Secondary QA — phase-reference custody r5

**Evidence class: Static.** I inspected r9 reference
`081cfcafaeb2bef3e01c0a5bff18ca694fcbda7dc8b53f5299ca06f0f3d612ed`,
selfcheck `0213165b57bdeb5503d5d6db9e8ed04ea6f54d8a9412c2fd24423bd30225dc7d`,
unchanged audit `3c36fb224bd9080b291377776221b509da0958cf650c5767a30a96078f20c8f9`,
and r9 source manifest. I did not run the independently assigned r4 selfcheck
or a trajectory.

## Findings

None blocking in the bounded r8 custody-fix scope. The prior version-only
numerical-package custody finding is closed: `_package_custody` records each
loaded NumPy/SciPy/mpmath module's resolved origin and an ordered aggregate
SHA-256 over its package tree plus sibling `.libs` files. The execution
manifest now requires exact equality for those records, Python implementation/
cache-tag/ABI flags, `sys.path`, `PYTHONPATH`, and the existing executable hash
and `LD_LIBRARY_PATH`. The source computes all values from the actual imported
modules before execution.

The selfcheck includes discriminating corruptions for package origin, package
aggregate hash, and ABI; existing checks retain dependency, Python-binary and
numerical-version mutations. A future housekeeping enhancement could add direct
mutations of `sys.path` and `LD_LIBRARY_PATH`, but exact source-level equality
already validates both and this is not a blocker.

## Bounded verdict

**PASS — static r9 import/dependency custody repair.** Await the separately
assigned r4 current-source execution record before treating the repair as ran
evidence. Mixed-day/hydraulic/global-ground limitations, physical trajectory,
publication, Rust gates, security and default qualification remain HOLD.

## Same-review runtime-evidence verification

**Evidence class: Supplied Ran evidence, independently inspected.**
`../../phase-reference-final-selfcheck-r4.json` records one independent r9
component run from `2026-12-17T17:10:01.945Z` through
`17:10:16.830Z`, exit 0, with the declared `.venv` command and Nix
`LD_LIBRARY_PATH`. Its raw output log SHA-256 is
`4bef824f9e754e721e759de00d12d44b9b95fa5548b4fd8033533c9873b7f31e`.
The recorded before/after reference, selfcheck and audit hashes exactly match
the r9 snapshot and my current hash inspection.

**Disposition:** PASS for the bounded runtime evidence of r9 component custody
controls. The output itself states `trajectory:"NOT_RUN"`; this does not close
mixed hourly/hydraulic/global reconstruction, an authentic trajectory,
publication, Rust gates, security or default qualification.
