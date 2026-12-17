# Native B independent oracle — secondary QA/evidence review r1

**Static review with author/primary-run Python evidence inspected.** Reviewed
the full frozen oracle, protocol, corrected prospective input and retained R5/R6
evidence. I did not run Python, Rust, a producer, or a result-bearing physical
trajectory.

## Findings

No blocking finding in the premeasurement oracle scope.

- The oracle is independent of Rust and the historical response path: it uses
  raw 4,336-wavelength factors, all 33 mass nodes, 25-node material Planck
  interpolation, direct sky Planck evaluation, and independent DOP853 10 s/3 s
  carries. It explicitly retains signed bilateral LW/contact/vapor terms and
  rejects unsupported state/domain crossings rather than clipping.
- The protocol freezes exact source/diff, input/output paths and SHA-256s,
  thermal/raw identities, and quantity-specific comparison limits before any
  comparison. It fails closed on duplicate JSON keys, nonfinite/bool numeric
  values, closed-schema/type violations, receipt/provenance/witness custody,
  48-clock identity, and complete ten-layer/hydraulic joins.
- PC5 positive/zero witness validation preserves binary64 H/P semantics,
  including canonical negative-zero mass and rejection of negative-zero H.
  Synthetic sink/envelope tests distinguish present zero receipt from null and
  exercise crossed request/rain/plant and output custody failures.
- The corrected r3 prospective input changes only the two aggregate fields
  necessary for ordered left-fold hydraulic depth/water projections; its stated
  SHA-256 matches this review. Physical forcing, P/H/T/witness prescription,
  and frozen predicates are otherwise outside that correction.

## Evidence limits and follow-up

The retained r6 logs pass synthetic grammar/custody, PC5, zero/signed, sink,
prescription, and posting selfchecks. They are premeasurement controls only;
they do not constitute a physical trajectory, a V2 result comparison, runtime
cost evidence, full-B evidence, or default qualification. A later measurement
must supply the two-stage frozen input/output manifest and report every
identity/refinement/closure predicate unchanged.

**Evidence inspected (author/primary provided):** R6 primary correctness PASS;
R6 input, envelope, PC5, signed, zero, sink, prescription and selfcheck logs
PASS. Oracle SHA-256:
`16b910fbafc166a9253c9355044a31322ca41815bdaf1efc7d291d1a87110c9c`.
Corrected input SHA-256:
`a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22`.

## Verdict

**Bounded premeasurement QA PASS.** This does not accept any measurement
result, caller/sink implementation, trajectory, numerical qualification, full
B, performance target, or default adoption.
