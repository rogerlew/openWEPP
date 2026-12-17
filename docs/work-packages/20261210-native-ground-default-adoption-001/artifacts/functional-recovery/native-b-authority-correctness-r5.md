# B authority draft — primary correctness fix verification r5

**Static review only.** Verified only the two accepted r4 corrections on the
frozen r5 source and reused the unchanged r4 dispositions. I inspected the
supplied NativeGround/NativeParam exposure, unit, and diff logs; I did not run
Rust, a trajectory, or an independent optical/numerical calculation. The logs
report both exposure checks, both unit checks, and diff check PASS.

## Findings

No blocking or non-blocking finding remains in this bounded authority-fix scope.

## Fix verification

- `SC-NATIVEGROUND-001` retains the ordered detailed contact aggregate `C_h` as
  the one V2 ground residual operand and now adds
  `|c_[2h]|+|c_[2h+1]|` to the V2 ground energy scale. Thus opposite directions
  cannot cancel before scaling. The required vector explicitly proves one
  residual aggregate and both absolute scale operands. V1 remains excluded and
  unchanged.
- `SC-NATIVEPARAM-001` now names channel four canonically as `a_integral`, makes
  `independent_a` an explicit historical alias rather than a fifth channel, and
  states `d=1-.04R` plus the exact `a`, `b`, `c`, and `a_integral` equations.
  The later preparation clause uses the same canonical names; source hashes and
  raw asset bytes are unchanged.

All r3 findings and the remaining r4 findings are therefore resolved in the
reviewed authority text. Previously verified one-inventory custody, endpoint
chronology, exact raw axes/provenance, state-dependent preparation, physical
domain, adaptive cadence, bilateral exchange, fractional-cover ownership,
closed V2 operands/balances, V1 isolation, SnowCover guard taxonomy, and evolved
`S/f` support remain unchanged.

## Residual risk and evidence limits

The selected 256-bit nearest-even Taylor-64 slab preparation still requires its
declared independent numerical qualification. No Rust implementation,
trajectory, serialized V2 output, restart, performance, actual-May,
phase/remap/refreeze/drainage/disappearance, nonzero covered-hydraulic, full-B,
or default evidence was reviewed here.

## Disposition

**Bounded authority PASS.** The corrected cold-control authority is sufficiently
closed to proceed to contract-derived RED and implementation under its stated
qualification gates. This does not qualify implementation, full B, or default
adoption.
