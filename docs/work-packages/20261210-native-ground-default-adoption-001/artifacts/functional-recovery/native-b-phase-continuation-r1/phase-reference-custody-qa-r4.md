# Secondary QA — phase-reference custody r4

**Evidence class: Static.** I inspected r8 source manifest and archived files:
reference `c6871e92e86535010130f16c09294766e0c14f0394aa3ca5832862e99cd4a3fa`,
selfcheck `242933b4bf49f5e7bb6590f9349a51594bdf761a44808d401f6b0ac5c7cde86d`,
and audit `3c36fb224bd9080b291377776221b509da0958cf650c5767a30a96078f20c8f9`.
I did not rerun the separately assigned r3 selfcheck or a trajectory.

## Findings

1. **HIGH — numerical-package custody is still version-only.**
   `native_b_phase_reference.py:985-987` records the Python executable hash and
   exact `LD_LIBRARY_PATH`, but records NumPy, SciPy and mpmath only by version.
   It does not bind the loaded module/wheel/shared-library bytes, module origin,
   `sys.path`/`PYTHONPATH`, or platform ABI. A replaced or shadowed same-version
   numerical module can therefore satisfy this manifest. Before a result-bearing
   reference execution, record and validate module origins and hashes (or pinned
   wheel/store identities) plus import path/ABI identity.

2. **HIGH — the independently assigned r3 selfcheck evidence was not present
   at review time.** `phase-reference-final-selfcheck-r3.{log,json}` was absent
   from the stated artifact location. This static review does not substitute for
   it; bind its eventual command/output to the r8 hashes before it supports an
   execution claim.

## Verified repairs

- The manifest now validates exact bytes for control, producer and thermal
  inputs; reference and adapter sources; all named local scientific helpers,
  audit, reconstruction and raw-basis asset; and rejects altered dependency,
  NumPy/mpmath-version, or Python-binary fields in the selfcheck controls.
- Direct path-only acceptance is no longer sufficient: content hashes are
  recomputed before result execution and the manifest schema rejects omitted or
  extra dependency names.

## Bounded verdict

**HOLD — custody improved but not result-execution complete.** No physics,
trajectory, producer comparison, phase publication, Rust gate, or default claim
is accepted. Close numerical import/ABI identity and attach the independent r3
execution record before any result-bearing phase-reference run.
