# Phase/wire/all-clock refactor review

Static: reviewed the frozen pre-refactor source
`artifacts/root-phase-lint/before.rs` (SHA-256
`a00f962e88aeb6df37ad3eddecb3ed7c2c1d43812c78d0c1954a824c0e3d4c68`)
against live `supplied_native_publication.rs` at SHA-256
`6af1918c49ca2745b6160adcfdd2e0a85a848c400c084f4f390541671f9899cb`.

Ran (by root; reviewer inspected retained log):
`artifacts/root-phase-lint/focused-r4.log` (SHA-256
`c427e30064631aa93b29373b5c2794ecce3389b3a960caad89c96bb78d44be9d`)
records nextest execution `ae0035e5` with 34 publication/control tests passed and
373 skipped. The reviewer did not rerun Cargo because the build target was owned.

## Findings

No blocking correctness finding in this bounded source cut.

- Wire extraction preserves exact-object validation, typed decode/contract
  validation, identity joins, and hourly checks in their prior order. Extracted
  field constants are identical to the former local lists.
- Phase extraction preserves clock grammar and chronology checks; cold/phase
  branch check order; ground, cover, radiation, endpoint, and history rejection;
  phase-daily left-associative arithmetic; exact comparisons; and the existing
  `InvalidRequest("sink V3 phase grammar")` taxonomy. The extraction script
  moved the large branch bodies without rewriting their arithmetic.
- All-clock extraction preserves endpoint signs, phase/cold term order, per-clock
  and prefix fixed limits, full-day scale construction, and combined residual
  reconstruction. The error remains
  `InvalidRequest("sink V3 all-clock closure")`.
- Fixture extraction changes only Rust numeric separator spelling and passes the
  same 48-clock value slice to the extracted fixture footer. Existing mutation
  tests remain against the same validator behavior.
- No added `#[allow]` was present in the reviewed diff.

## Residual scope

The raw-ground-daily/short-local refactor was not live at this source identity and
is not covered by this disposition. Recheck the final source hash and review that
delta after it lands. This record establishes behavior preservation only for the
phase, wire, ground-helper, all-clock, and fixture refactors in the identified
source cut; it does not replace the package's terminal regression or scientific
qualification obligations.
