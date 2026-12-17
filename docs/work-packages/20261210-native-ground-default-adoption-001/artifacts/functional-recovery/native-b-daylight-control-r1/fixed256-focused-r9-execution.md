# Fixed256 portable focused execution

Source identity: `main` HEAD `dbdfb0df7b3d7b085d1cb61e8f8579fdfa2ad87b`; the
assigned `fixed256.rs` remains the sole source write.

The production boundary uses public `Word` and `WORD_BIT_SIZE` throughout.
Exact-vector tests now express fixed256 mantissas as canonical little-endian
`u64` limbs and split/reconstruct them through the public raw-word layout, so
they do not assume a 64-bit `Word` target.

Command (from `/workdir/openWEPP-ecohydrology-reset`):

```bash
tools/dev/develop bash -eu -c 'cargo fmt -- crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/fixed256.rs; TMPDIR=/tmp/owng-_qmf9d08 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -E "test(fixed256)"'
```

Result: exit `0`; nextest ran `6` tests, `6 passed`, `849 skipped`. Raw output:
`fixed256-focused-r9.log`.
