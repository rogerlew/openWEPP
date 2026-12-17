# B authority draft — primary correctness fix verification r4

**Static review only.** Compared the frozen r4 seven-contract/index source with
`bdb97a2ff`, my r3 findings, and the full adviser response. I inspected the
supplied r4 exposure/unit/diff logs but did not run Rust, a trajectory, or an
independent optical/numerical calculation. The logs report seven exposure,
seven unit, and diff checks PASS.

## Findings

### High — the V2 ground contact scale cancels clock operands before scaling

`SC-NATIVEGROUND-001.md:1895-1903` correctly defines the hourly residual operand
as the ordered sum of the two detailed clock contacts and adds that aggregate to
the ground residual exactly once. It then defines
`S_H,V2 = S_H,V1 + |C_h|`. If the two signed clock contacts oppose, this nets
them before taking the absolute value and can reduce the scale to zero even
though both uncancelled operands are nonzero. That conflicts with the sink's
uncancelled-scale rule and with lines 1955-1958, which correctly require the
combined scale to retain each detailed clock-contact magnitude rather than only
`|C_h|`.

Required correction: keep `C_h=c_[2h]+c_[2h+1]` as the single residual operand,
but define the V2 ground scale contribution as `|c_[2h]|+|c_[2h+1]|`. Require a
reverse-sign two-clock vector proving residual application once and scale
preservation without cancellation. V1 remains untouched.

### Medium — the raw channel-four name and claimed canonical equations disagree

`SC-NATIVEPARAM-001.md:344-347` names the fourth thermal channel
`independent_a`, while lines 411-417 call it `a_integral` and state that the
exact `a,b,c,a_integral` equations appear in the raw-support definition. They do
not: that definition currently lists only names. The pinned `capture.py` hash
does supply an expression, but the canonical raw schema exposes two names
without an alias and makes an incorrect self-reference.

Required correction: choose one canonical name (the adviser response uses
`a_integral`), identify `independent_a` only as an explicit historical alias if
needed, and inline all four exact factor equations including `d=1-.04R`. Retain
the pinned capture hash and asset bytes unchanged.

## Verified r3 corrections

- V1 is explicitly frozen at its literal-zero contact schema, bytes, residual
  and scale; V2 has a separate `HourlyDiagnosticV2`, exact field grammars,
  48-clock/24-hour chronology, and named snow/litter/layer/combined balances.
- SnowCover now maps INV-006/E-006 through the branch table, typed-error list,
  invariant guard map, producer/consumer obligations, retry/restart and arrival
  vectors.
- `ColdMassGap` applies only to evolved occupied `S/f` and explicitly never to
  endpoint P or static admission.
- The generic UTC/Gregorian/site substitutions and operator sources are pinned
  by exact paths/hashes; midpoint/epsilon physics remains prohibited; revision
  23 is explicitly identified as the Planck/slab dependency.
- The previously accepted raw axes/digest, one 1800-s adaptive clock, exact cold
  domain, bilateral exchange, endpoint chronology, one inventory, canonical
  receipt identities, fractional exposed-litter exchange, and later-physics
  HOLDs remain unchanged.

## Residual risk and evidence limits

The 256-bit nearest-even Taylor-64 slab preparation is prospectively selected
but still requires independent numerical qualification. No Rust implementation,
trajectory, reverse-exchange calculation, V2 serialized output, restart,
performance, actual-May, phase/remap/refreeze/drainage/disappearance, nonzero
covered-hydraulic, full-B, or default evidence was reviewed or accepted.

## Disposition

**HOLD for the two bounded corrections above.** Apart from those exact scale and
channel-definition defects, the r3 findings are substantively resolved. This is
authority review only and grants no implementation, full-B, or default-adoption
qualification.
