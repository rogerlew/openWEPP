# Fixed256 focused execution

Source identity: `main` HEAD `dbdfb0df7b3d7b085d1cb61e8f8579fdfa2ad87b`; the
assigned `fixed256.rs` was untracked before and remains the sole source write.

Command (from `/workdir/openWEPP-ecohydrology-reset`):

```bash
tools/dev/develop bash -eu -c 'cargo fmt -- crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/fixed256.rs; TMPDIR=/tmp/owng-_qmf9d08 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -E "test(fixed256)"'
```

Result: exit `0`; nextest ran `4` tests, `4 passed`, `849 skipped`. Raw output:
`fixed256-focused-r4.log`. The first retained relevant failure is the r1 compile
failure for an unavailable `BigFloat::is_sign_negative` API (`EXIT=101`), followed
by r2/r3 exact-vector failures (`EXIT=100`); their raw logs are retained beside
the final result.
