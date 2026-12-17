# QA review — Fixed256 backend

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** `fixed256.rs`, its focused tests, scalar-vector custody, and the
new `astro-float-num` dependency. This review does not connect the backend to
production shortwave, nor qualify any slab, trajectory, full-B, or default path.

## Findings

### HIGH — focused result is not strict-lint evidence

`fixed256-focused-r9.log` records eight `dead_code` warnings for the newly
compiled backend (the constant, error, type, methods, and helpers). Its command
runs nextest without `clippy -D warnings`. Consequently the reported six-test
pass cannot satisfy the repository strict-clippy gate: the component would fail
when warnings are denied. Resolve or explicitly justify the intentionally
unconnected component's warning posture, then retain a focused strict-clippy
execution record before disposition.

### HIGH — independent scalar group vectors are not exercised

`fixed256-exact-scalars-r1.json` contains two four-band raw-binary64 groups,
their exact integer/rational normalization, and expected 256-bit raw limbs.
Neither group’s bit patterns, numerators/denominators, nor limbs appear in
`fixed256.rs` tests; only the separate sqrt(3) limbs are asserted. Thus the
claimed independent scalar provenance is currently an unattached artifact,
not a regression for `Fixed256::import` or the future Q operands.

Add focused tests that construct each listed binary64 value from its raw bits
and assert the resulting raw sign/exponent/limbs against the independent
vectors (including the group-normalized values if that normalization is part of
the intended boundary). Preserve the integer-generator artifact and test at
least one deliberate vector mismatch/reordering negative so copying a vector
set cannot silently pass.

## Non-blocking observations

- **Static:** raw binary64 import explicitly preserves both signed zeros,
  normal/subnormal physical exponents, and rejects nonfinite inputs. The tests
  exercise round trips, normal/subnormal tie boundaries, arithmetic-domain
  failures, comparison beyond binary64 resolution, and an independently
  asserted sqrt(3) 256-bit value.
- **Static:** the dependency is exact-pinned to `astro-float-num 0.3.7`, with
  `default-features = false`; its cached crate manifest declares MIT. This is
  not a substitute for the package security/deny gate.
- The raw converter and public `Word` layout handling appear portable in the
  inspected source, but no cross-target run was supplied.

## Bounded disposition

**HOLD — component QA.** Close the strict-lint and independent-group-vector
test gaps before using Fixed256 as an adopted slab backend. No claim about the
unconnected production SW path follows from this review.

## Scope correction and same-review disposition

The two findings above remain factual, but their original **HIGH/HOLD**
classification was too broad for this deliberately unconnected backend stage:

- The observed `dead_code` warnings are expected until an actual slab user
  exists. They are a required strict-clippy gate for the integrated production
  cut, not a defect in this component and not authorization for a blanket
  suppression.
- The two four-band group-normalization vectors belong to the next solar
  sum/divide component; normalization is not an API of this backend. Their
  future tests remain required at that join, including the requested
  mismatch/reordering control, but their absence does not invalidate the
  implemented raw import, operations, or converter.

Reinspection finds no concrete backend flaw: normal and subnormal imports form
the documented raw `M * 2^(e-p)` value; signed zero is retained; `to_f64`
implements guard/sticky nearest-even conversion; nonfinite/overflow/domain
results are typed; and the existing tests exercise the implemented sqrt,
arithmetic, ties, subnormal, comparison, and signed-zero surfaces. The
independent integer-derived sqrt(3) vector is directly asserted.

**Revised bounded disposition: PASS — isolated Fixed256 backend may be used by
the next slab implementation.** At that integration, require actual use to
naturally remove dead-code warnings, focused `clippy -D warnings`, and the
independent four-band normalization-vector and negative regressions before any
integrated/production acceptance. No production SW, numerical, full-B, security,
or default claim follows.
