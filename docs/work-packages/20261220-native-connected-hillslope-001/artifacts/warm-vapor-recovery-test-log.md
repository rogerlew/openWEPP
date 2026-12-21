# Warm-vapor test recovery log

Source: detached base `bb88f816e0547616330b2ec268adba570b897d88` plus the
uncommitted warm-vapor draft in `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`.

At 2026-12-21 06:00 UTC, the focused command
`TMPDIR=/workdir/.cache/openwepp/connected-20261220-scratch tools/dev/develop bash -lc 'export TMPDIR=/workdir/.cache/openwepp/connected-20261220-scratch CARGO_TARGET_DIR=/workdir/.cache/openwepp/connected-20261220-implementation; tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator warm_wet --no-fail-fast'`
first produced four failures of pre-existing tests which asserted the now
superseded `Unsupported("warm wet active vapor")` behavior. This is recovery
evidence only, not contract-first red evidence: the draft behavior was already
present when the command was run. Those assertions are being replaced with
adopted active-vapor admission and excluded-regime assertions. The exact
terminal result is retained in the orchestrator transcript; no external wet
runner arm has been run after the numerical draft.

`cargo check -p openwepp-hillslope-orchestrator` passed after the draft's Rust
literal corrections. A `warm_vapor` focused nextest subset passed before the
subsequent excluded-cold assertion adjustment. Re-run terminal results remain
required before acceptance.
