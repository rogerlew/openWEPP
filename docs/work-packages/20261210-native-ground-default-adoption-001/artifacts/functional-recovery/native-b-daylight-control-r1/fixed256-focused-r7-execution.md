# Fixed256 corrected subnormal-boundary execution

Source identity: `main` HEAD `dbdfb0df7b3d7b085d1cb61e8f8579fdfa2ad87b`; the
assigned `fixed256.rs` remains the sole source write.

Upstream source evidence, `astro-float-num-0.3.7/src/num.rs:811-855`: its
`from_f64` increments the encoded exponent only in the normal branch, then
subtracts the normalization shift in both branches. Thus its raw import for a
binary64 subnormal is a factor of two low under the documented universal raw
value `M * 2^(e-p)`. The converter therefore retains the universal subnormal
unit shift `p-e-1074`; `Fixed256::import` now decodes finite IEEE bits directly
through public `from_raw_parts`, normalizing binary64 subnormal fractions.

Command (from `/workdir/openWEPP-ecohydrology-reset`):

```bash
tools/dev/develop bash -eu -c 'cargo fmt -- crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/fixed256.rs; TMPDIR=/tmp/owng-_qmf9d08 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -E "test(fixed256)"'
```

Result: exit `100`; four tests passed and the new `sqrt(3)` raw-limb test failed
only because it incorrectly expected the irrational square root's `inexact` flag
to be false. Its raw limbs, sign and exponent assertions passed. Raw output:
`fixed256-focused-r7.log`. Tests include raw `e=-1073` minimum-subnormal, an
arithmetic-generated `min_normal / 2^52` minimum-subnormal control, and the
independent exact 256-bit nearest-even raw limbs for `sqrt(3)` from
`fixed256-exact-scalars-r1.json`. Earlier r1-r3 failures and the insufficient
r4/r5 output are retained unchanged.
