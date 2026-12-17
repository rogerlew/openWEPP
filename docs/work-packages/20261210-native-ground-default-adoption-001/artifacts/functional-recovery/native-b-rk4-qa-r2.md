# RK4 temporal-support diagnostic QA r2

Reviewer: `native_recovery_qa` (secondary QA/evidence). Scope is the repaired
diagnostic reporter and its Python corruption tests before the three-arm run.
No trajectory, numerical-method, production, or qualification assessment is
made here.

## Evidence limits

**Static:** inspected postprocessor SHA-256
`ffcd3fd1e5fb4e048b3c1c0ece492b1c4d44d1722a3ba1025dc407b58906a7a2`,
test SHA-256 `bf9581293b353459e3e63c60e82ccd9d63ec07d377b10b89741362b2510fb8eb`,
and supplied solver SHA-256
`b91c358c729cdbcf4966fd806cad00838fee582cc0514b1db2f95c6c7153b717`.
No Cargo or trajectory/diagnostic execution was run.

## Findings

- **HIGH — `native_b_rk4_temporal_postprocess_test.py:rejected` produces false
  positive corruption coverage.** It always writes a freshly JSON-serialized
  temporary reference. `postprocess()` pins the reference SHA before parsing
  the raw rows, so every raw-only mutation instead raises the same reference
  custody error. The helper accepts any `ValueError`; none of the eleven
  labeled tests proves its intended guard. Do not run the expensive batch on
  this evidence. Raw-only tests must pass the byte-identical frozen reference;
  each must assert the expected failure predicate. Add a separate genuine
  reference-hash mismatch test. Reference-schema tests may use a controlled
  test-only pin or target the schema validation function directly, again with
  exact failure assertions.

## Accepted static repair portions (pending valid test evidence)

The reporter now has a closed named-arm/cap envelope, exact arm and six-clock
inventory checks, endpoint seal distinction, finite/cap/mesh checks, baseline
custody comparison, both coarse and fine comparison outputs, per-clock and
cumulative mass checks, and explicit `NOT_ASSESSED` qualification. Its source
and frozen input/output/reference/solver hashes make the intended later report
reproducible. These are sound design corrections, but test-path proof is
blocked by the false-positive helper above.

## Disposition

**HOLD.** Re-run a focused Python test log after correcting the test harness;
then same-review only the changed tests and output predicates. A passing
diagnostic remains non-qualifying.
