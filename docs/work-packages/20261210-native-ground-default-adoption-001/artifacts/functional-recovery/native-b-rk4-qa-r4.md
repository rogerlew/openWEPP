# RK4 temporal-support diagnostic QA r4

Reviewer: `native_recovery_qa` (secondary QA/evidence). Same bounded pre-run
reporter/test scope as r1–r3; no production numerical method, trajectory, or
qualification claim.

## Evidence

**Static:** reporter SHA-256
`ae314a9f4166c66adb30650f854de8590cb97eae2221ffabcc0f081d213343e2`,
test SHA-256 `c0cf6f42f187a89b2eae7f3504fb4255c35b9bbcf8eb7ee7e55d97e9170bcb19`,
and unchanged solver SHA-256
`f1fe08b4c115eb495bdc90af8f1c5b5ef7686fde731d110c6f26efdec7290496`.

**Ran:** `.venv/bin/python native_b_rk4_temporal_postprocess_test.py` — PASS:
valid fixture plus 13 reporter-path/custody corruptions and both cap branches.
This reviewer did not run Cargo or the ignored trajectory.

## Fix verification

The formerly false-positive raw cases retain the byte-identical reference and
assert their specific errors. The new cumulative discriminator adds six
`5e-10` frost perturbations: each per-clock residual remains within `1e-9`, the
state chain remains intact, and the ordered daily residual reaches the named
`cumulative mass reconstruction dyadic_1800_2048` guard. A readable reference
with one appended byte now reaches the exact `frozen custody mismatch:
reference` error. The stray descriptor/blanket exception path is gone.

Named arm/cap and six-clock inventory, finite support and endpoint guards,
baseline custody, both-reference comparisons, and cap/no-P reporting remain in
place. The author-run r3 log independently records the same focused 13-case
PASS and contains no trajectory execution.

## Disposition

**Bounded pre-run QA PASS.** The three-arm measurement may proceed under its
existing diagnostic-only protocol. Any result remains `NOT_ASSESSED` and cannot
qualify the numerical producer, B, or default adoption.

## Same-review r5: cumulative-report correction

**Static:** reporter SHA-256
`e98487568608bc9c1de5736659021ce250e5b9303cc29241a072c791b7ef1ba5` and
test SHA-256 `b06cd5bcf04a2c9c07ac8b428b19b17db8a02fe92b358f8ed2b4d194214cd74d`.
The new `cumulative_comparisons` helper computes each reference change from
clock 15 minus clock 9, then subtracts it from the producer final-minus-initial
change. The report names that distinct quantity
`reference_producer_change_delta_kg_m2`; the prior final-state-only field is
retained separately rather than relabeled.

The focused test calls the actual helper with producer 20→23 and reference
10→12, asserting `(producer, reference, delta) == (3, 2, 1)`. All previously
reviewed corruption guards are unchanged.

**Ran:** `.venv/bin/python native_b_rk4_temporal_postprocess_test.py` PASS on
this r5 source (13 corruption/custody paths and cap branches).

**Same-review disposition: PASS.** This corrects diagnostic reporting only;
the existing diagnostic-only, non-qualification limits remain binding.
