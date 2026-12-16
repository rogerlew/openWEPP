# Native A kernel JOIN QA review R2

**Reviewer:** independent QA reviewer (`/root/native_qa`)

**Scope:** bounded generic native core/helper correction only. It excludes
ordinary CLI wiring, strict complete JSON admission, ordinary sink/output, and
whole-A acceptance.

**Review timing:** start unmeasured; terminal static verification
`2026-12-16T01:51:19Z`. The shared root effort ledger is unchanged.

**Frozen source:** the seven hashes checked match
`native-a-kernel-r2-freeze.sha256`, including the public cursor-end getter in
`native_ground.rs`.

## Findings

- HIGH — terminal formatting gate remains failed. The retained
  `native-a-kernel-r2-fmt.log` records actual `cargo fmt --all -- --check`
  exit 1. In particular, the newly extended
  `03_executor.rs::run_supplied_native_daily_packet` remains a dense one-line
  method and the new `lib.rs` exports are not formatted. The earlier local
  readability finding is therefore not closed.
- MEDIUM — `tests/fixtures/native_supplied/two_days.json` has
  `run_binding.area_m2 = 1.0`; the test only asserts that the lane equals that
  fixture field. This is not the required non-unit-area regression and cannot
  detect an accidental unit-area default.
- MEDIUM — `supplied_native.rs` negatively exercises an actual packet with a
  nonzero root depth, but not one with a nonzero packet `root_demand.lai`. The
  LAI negative presently changes the separate plant declaration before
  qualification, leaving the executor's direct packet-LAI guard unexercised.

## Verified correction evidence

`native-a-latehour-plant-nextest.log` reports six selected tests passed (with
the known pending dead-code warnings). Static path review confirms the hour-23
NaN mutation is not rejected by `validate_for_binding`: forcing finiteness is
reached in the hourly candidate loop, after proposals for hours 0--22, and
failure restores the original caller frame. The partial-cursor atomic negative,
actual packet root-depth negative, PlantFree qualification negatives, cursor
end checks, and changed-forcing enthalpy response are present.

No Cargo command was run by this reviewer.

## Verdict

The bounded correction improves the core JOIN and late-candidate rollback
evidence, but it does not close the above formatting and negative-coverage
findings. No CLI/default/whole-A acceptance is claimed; actual model output is
**NOT RUN**.
