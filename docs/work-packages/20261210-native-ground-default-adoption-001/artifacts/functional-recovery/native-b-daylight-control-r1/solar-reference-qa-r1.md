# Secondary QA — solar reference r5

**Scope:** evidence-only `solar_reference.py` (SHA-256 `f2f6dd7c952b63db0423cb6db9edcc92666748e8fac1266d5673bdfc462ee9e2`) and emitted `solar-reference-r5.json` (SHA-256 `7ecaf3e806403ec134442c654e82c7ddf0884e9599506dbe9bcaeceedace6268`).  This review excludes the pending Rust slab integration, production shortwave join, trajectory qualification, and default adoption.

## Static evidence inspected

- The reference binds both actual inputs before evaluation: raw asset header/length/SHA-256 and r2 control SHA-256.  It imports authenticated operands as binary64, records their hex identities in every vector, and uses `mpmath.expm`, not the production Taylor implementation.
- r5 covers 540 response matrices, 80 boundary receipts, and 15 occupied-hour cosines across both levels, five bands, three masses, fixed and control cosines, both cover cases, both albedos, and both incidence modes.  The retained 70/100-dps projection equality compares all nested `f64_hex` leaves; unequal-split closure is independently bounded at `1.04955320523601596339430692581e-68` and `4.764828687407983832112047667e-99`.
- The r4-to-r5 changes directly repair the prior cosine-fold, passivity, and non-finite gaps: one full-clock compensated fold is used; the rejected half-fold has a fixed one-ULP witness; all response/boundary operands are finite-gated; response and boundary passivity, energy closure, and a positive multiple-reflection denominator are guarded.
- Negative controls are meaningful rather than output-shape checks: negative tau/mu, invalid omega, non-finite optical/boundary incidence, singular reflection denominator, and the one-ULP cosine mutation each fail.  Transparent analytic zeros remain exact.  The two-ULP comparison is supplementary vector-comparison policy only: same-sign finite values; exact zeros stay exact.  It does not relax the physical guards.

## Ran evidence inspected

`solar-reference-r5.log` records a PASS with the stated 540/80/15 coverage and all seven negative rejections.  I did not rerun numerical work.

## Findings

No blocking finding in this evidence-only scope.

## Custody and follow-up

The first two failed-generator raw logs/source were overwritten and are not reconstructable.  This review relies only on the retained r4 source, retained unaccepted r1--r3 outputs, r4 failed-review record, and current hash-bound r5 artifacts; it makes no claim about the lost attempts.  The Rust component still needs its separate integration review, natural removal of current dead-code warnings through actual use, strict lint, and production/vector evidence.

## Bounded verdict

**PASS — bounded reference evidence.** It is suitable as an independently derived, input-bound vector source for the next Rust component review, not as a production, trajectory, full-B, or default-adoption acceptance.
