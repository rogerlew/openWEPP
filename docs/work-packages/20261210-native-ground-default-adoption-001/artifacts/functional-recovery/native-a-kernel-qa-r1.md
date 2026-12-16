# Native A kernel JOIN QA review R1

**Reviewer:** independent QA reviewer (`/root/native_qa`)

**Scope:** bounded core JOIN only: `00_core_frames.rs`, `03_executor.rs`,
crate exports, `supplied_native.rs`, and the two-day supplied fixture. This is
not an ordinary CLI/default-adoption or whole-A acceptance review.

**Review timing:** start unmeasured; terminal verification
`2026-12-16T01:31:34Z`. The shared root effort ledger is unchanged; no review
duration is inferred from this record.

**Source:** HEAD `e4418297529203a1ac7443085ef63ce5b4c5830f`; the four Rust
hashes and fixture hash match `native-a-kernel-freeze.sha256`.

## Findings

- No new bounded JOIN correctness finding. Static review found that the executor
  derives the day from the committed owner cursor, restores the cloned frame on
  error, invokes the native hydrology path, and returns read-only sealed custody.
  The focused replay test checks frame atomicity.
- LOW — `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`:
  format the new method locally for readability. This `include!` fragment has
  not been demonstrated as a `cargo fmt` failure.

## Known terminal obligations, not accepted by this checkpoint

- `supplied_native.rs` emits dead-code warnings until ordinary CLI/decoder
  consumption is wired; this blocks terminal `clippy -D warnings` without a
  waiver.
- The partial-cursor negative test and callback-proof are absent.
- No ordinary CLI/output, strict DTO admission, full-A qualification, or actual
  model output was reviewed. Actual model output is **NOT RUN**.

## Ran evidence

`native-a-packet-execution-nextest.log` reports five selected tests passed and
also records the new dead-code warnings. The reviewer did not run Cargo because
the root session was running workspace correctness.

## Verdict

QA checkpoint pass for the bounded core JOIN mechanism only. Whole-A acceptance
remains open.

## Admission-preparation correction

The earlier preparation summary was imprecise. Read together,
`SC-NATIVEPARAM-001:142-175` and the Revision-15 normative grammar require:

- identifiers to be nonempty printable ASCII;
- general string fields to be nonempty NFC strings; and
- `litter_liquid_fraction_at_freezing` to be a required key on every seed. Its
  value is non-null and within `[0,1]` exactly when litter temperature is
  273.15 K; otherwise the required key carries `null`.

This does not permit an intake to impose printable-ASCII on non-identifier
prose/provenance values, nor does it permit omission of a nullable key. The
earlier blanket “all required strings are NFC” and “fraction is optional”
shorthand are withdrawn. No other admission predicate in the preparation list
is retracted by this correction.
