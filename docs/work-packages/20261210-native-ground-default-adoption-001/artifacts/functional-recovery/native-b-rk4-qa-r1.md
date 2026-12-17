# RK4 temporal-support diagnostic QA r1

Reviewer: `native_recovery_qa` (secondary QA/evidence).  Scope: pre-run,
test-only GenericCold temporal-support measurement protocol.  This review does
not assess RK4 physics, producer accuracy, trajectory qualification, or default
adoption.

## Evidence limits

**Static:** inspected `solver.rs` SHA-256
`7bc83f158fa152413ed6f13cf52b5f58a8a2703baa6600a2fb420d815a0f27cb`,
the ignored three-arm test at `solver.rs:1956`, and postprocessor SHA-256
`0f293300838e1efeeb25294080892cd213ba41c71ba1428a2bea6432a55d7e17`.
The reference input is the retained `native-b-history-carried-refinement-r2.log`.
No diagnostic arm or postprocessing command was run by this reviewer.

## Findings

- **HIGH — arm identity is absent; the proposed three-arm result is not
  interpretable.** `Rk4RawClockReport` and `raw_clock_report` carry no cap or
  arm identifier.  The test prints one raw array per cap, but `rows()` flattens
  them.  `main()` therefore cannot reliably associate a row with 60 s,
  1800/2048 s, or 1800/4096 s, nor enforce six unique clocks per arm.  Add an
  exact arm label/cap to every raw row (or preserve an explicitly validated
  array envelope) and reject other than exactly three named six-clock arms for
  clocks 10–15.

- **HIGH — postprocessor does not perform the stated comparison or independent
  reconstruction.** It computes derived differences only against `fine`;
  `coarse` is copied into output but not compared.  Its `mass_reconstruction`
  is merely emitted, never checked against `post_mass_kg_m2`.  For each arm and
  each present reference, validate finite operands and exact structural keys,
  calculate and report both reference deltas, and fail when reconstructed mass
  does not match the reported post mass under the explicitly declared
  diagnostic arithmetic rule.

- **MEDIUM — endpoint semantics are collapsed.** The raw schema encodes only
  optional endpoint mass/enthalpy.  The postprocessor turns both zero and
  null/absent endpoints into `"no endpoint inverse update"`, so it cannot
  substantiate the declared positive-P-only path or an auditable no-P/null
  reason.  Report endpoint seal kind (`positive`, `zero`, `null`) and require a
  finite strictly-positive mass before computing the positive-P diagnostic;
  retain a distinct reason for each nonpositive path.

- **MEDIUM — missing measurement guards/custody in the emitted record.** Before
  use, reject duplicate arm/clock rows, nonfinite numerical fields, missing or
  unordered accepted-support extrema, accepted support above the stated cap,
  and absent reference clocks.  The final report also needs source identities
  (frozen input/output and reference hashes plus current solver/postprocessor
  hash) so a lengthy run can be tied to this protocol rather than only its
  paths.

## Non-blocking accepted portions

The override is test-only, thread-local, non-Send, and restores prior state on
drop; the existing scoped/nested/unwind/thread test is meaningful.  Each arm
reseeds from the frozen clock-ten state, reconstructs canonical requests and
clock identity, uses normal propose/bind/finish flow, and asserts six records
with nonempty accepted support.  This is a sound isolation pattern once the
reporting defects above are fixed.

## Disposition

**HOLD before the 600-second three-arm batch.** The required changes are
diagnostic schema/validation only; they neither alter the production cap nor
introduce a new acceptance value.  Any later passing measurement remains
diagnostic-only and `qualification: NOT_ASSESSED`.
