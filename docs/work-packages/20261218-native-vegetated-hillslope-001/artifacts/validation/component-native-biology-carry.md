# Native biological-carry component evidence

Source identity: `44f07f194e4905eba2d18ee423701b548e5ce2ac` plus the current
uncommitted carry correction in
`crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs`
and its focused assertion in `03_executor.rs`.

This is component evidence only.  It does not qualify vegetated supplied-native
admission, source biology, PMET demand, or a CLI job.

## First local compilation failure

Command:

```text
tools/dev/develop bash -lc 'tools/dev/heavy cargo test -p openwepp-hillslope-orchestrator direct_runtime::03_executor::tests::native_direct_run_commit_then_seed_preserves_column_cursor_and_sealed_ws --lib'
```

Exit: `101`.

The initial test incorrectly referenced a nonexistent field:

```text
error[E0609]: no field `plant_growth_state` on type `direct_runtime::DirectDayFrame`
 --> crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:6004:22
```

The assertion was corrected to inspect the next-day annual input's
`state_before` surface.

## First behavioral red

Command:

```text
tools/dev/develop bash -lc 'tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator native_direct_run_commit_then_seed_preserves_column_cursor_and_sealed_ws --status-level fail'
```

Exit: `100`.

The test injected a nonzero active annual post-growth state only to expose the
carry boundary.  It failed because the next day was seeded with zero roots and
LAI rather than the committed native state:

```text
assertion `left == right` failed: the next day seeds growth from the atomically committed native state
left:  ... leaf_area_index: 0.0, root_depth_m: 0.0 ...
right: ... leaf_area_index: 1.25, root_depth_m: 0.35 ...
```

## Corrected focused check

The same Nextest command exited `0` after the correction:

```text
Summary [0.029s] 1 test run: 1 passed, 959 skipped
```

The correction carries the active annual/perennial `state_after` atomically
with the native owner and sealed stress, and seeds both next-day growth inputs'
`state_before` from that lane state.  This matches
`SC-NATIVEGROUND-001#INV-NATIVEGROUND-018` and
`SC-PLANT-001#INV-PLANT-042/043`.
