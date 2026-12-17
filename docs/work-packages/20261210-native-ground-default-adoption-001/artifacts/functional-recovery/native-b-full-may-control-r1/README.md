# Full-May ordinary V2 input, r1

Artifact-only preparation; it does not invoke a CLI or native trajectory.
`build_full_may_control.py prepare` maps all 24 immutable May weather rows into
the existing validated V2 control and creates exactly one candidate dry point
only at the right endpoint of each positive-precipitation hour.  The Rust
exporter calls the canonical external precipitation caloric producer for every
such receipt.  `seal` copies only producer T/H/witness output into the final
input.  `input_selfcheck.py` checks source custody and clock mapping.

Reproduce from the repository root:

```bash
d=docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-full-may-control-r1
export d
.venv/bin/python "$d/build_full_may_control.py" prepare
tools/dev/develop bash -eu -c 'export TMPDIR=/tmp/ow-full-may-r1; mkdir -p "$TMPDIR"; tools/dev/heavy rustc --edition=2024 "$d/full_may_receipt_witness_export.rs" -L dependency="$CARGO_TARGET_DIR/debug/deps" --extern openwepp_meteorology="$CARGO_TARGET_DIR/debug/deps/libopenwepp_meteorology-2584712a4070e926.rlib" --extern openwepp_unit_boundary="$CARGO_TARGET_DIR/debug/deps/libopenwepp_unit_boundary-9c4e3b0dbe9b91af.rlib" --extern serde_json="$CARGO_TARGET_DIR/debug/deps/libserde_json-4c835c70b0669458.rlib" -o "$TMPDIR/full-may-witness-export"; "$TMPDIR/full-may-witness-export" "$d/full-may-stage.json" > "$d/full-may-receipt-witnesses.json"'
.venv/bin/python "$d/build_full_may_control.py" seal
.venv/bin/python "$d/input_selfcheck.py"
```

The hard-coded rlib identities are the existing meteorology/unit/serde build artifacts used
by the prior receipt replay; if unavailable, build `openwepp-meteorology` under
the same pinned environment, then substitute the resulting exact rlib names.
