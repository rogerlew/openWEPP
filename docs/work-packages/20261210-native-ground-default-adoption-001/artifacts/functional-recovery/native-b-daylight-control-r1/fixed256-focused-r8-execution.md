# Fixed256 focused execution after exact-boundary corrections

Source identity: `main` HEAD `dbdfb0df7b3d7b085d1cb61e8f8579fdfa2ad87b`; the
assigned `fixed256.rs` remains the sole source write.

Command (from `/workdir/openWEPP-ecohydrology-reset`):

```bash
tools/dev/develop bash -eu -c 'cargo fmt -- crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/fixed256.rs; TMPDIR=/tmp/owng-_qmf9d08 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -E "test(fixed256)"'
```

Result: exit `0`; nextest ran `6` tests, `6 passed`, `849 skipped`. Raw output:
`fixed256-focused-r8.log`. The exact-bit suite covers corrected raw IEEE imports,
normal/subnormal nearest-even boundaries, arithmetic-generated minimum subnormal,
independent 256-bit `sqrt(3)` limbs, and a `1 + 2^-200 > 1` comparison whose two
operands have identical binary64 output, plus abs/neg helpers.
