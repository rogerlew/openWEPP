# Secondary QA — phase-continuation authority draft r1

**Evidence class: Static.** I inspected the draft diff and supplied authority-check artifact; no production code, runtime, or trajectory was executed.

## Findings

1. **HIGH — `SC-NATIVEGROUND-001` revision 40, drainage receiver sentence:** `D` is defined as a rate (kg m^-2 s^-1), yet the draft says drainage exports `D` and `Lf*D` “once” to the litter receiver.  A transaction/report/receiver receipt must carry clock-integrated mass `D*dt_rem` and energy `Lf*D*dt_rem` (with rate diagnostics separately named), or the exact-time event and remainder have incompatible units and invite a duplicate or missing 1800-s factor.  Require the authority to state rate-versus-integral fields, their units, the single receiver debit, and matching independent reconstruction explicitly.

2. **HIGH — `SC-NATIVEGROUND-001` revision 40 interoperability/supersession:** the new phase report introduces melt, drainage, phase heat, and liquid-facing continuation, but it does not explicitly supersede or scope the cold-only report/receiver statements in revisions 36/39.  The draft must say which legacy fields remain wire-compatible, how a truthful phase-capable report represents added operands without falsely emitting them through the old NightReport/sink grammar, and that V1/older V2 output bytes remain unchanged.  This is necessary before implementation: otherwise an author can either lose the new receiver debit or fabricate it through an incompatible legacy report.

## Non-blocking observations

The draft otherwise appropriately retains monotone `Hs` event selection, typed unsupported boundaries, cap/rollback language, exact-end handling, signed vapor, next-clock drainage, and no full-B/default claim.  SnowCover v3 correctly keeps one physical proposal and prohibits duplicate cover completion.

## Supplied evidence inspected

`authority-draft-r1-checks.log` is supplied static gate evidence only; no numerical/trajectory evidence exists or is claimed.

## Bounded verdict

**HOLD — authority adoption readiness.** Resolve the two receiver/report-unit compatibility defects above, then return the corrected draft for same-review verification.  No phase, full-B, runtime, or default acceptance is granted.

## Same-review r2 verification

**Static:** NG40 SHA-256 `a5a25d3a775eda9591d7fc1110685745b17b18378507e081ef5e4219c1660936`; SnowCover v3 `deb6abd10330cd3092b17de17e3ede83cd2348e0b1723cea19ac910a0be3ebbd`.

Both HIGH findings are resolved.  NG40 now distinguishes phase rates from integrated receipts: `DrainageReceiptV3` is explicitly `(M_D,H_D)` rather than a rate, and the V3 reconstruction requires `H_D=Lf*M_D` and rejects rate-as-integral values.  It also explicitly supersedes only the selected phase regime’s cold-only/no-liquid assumptions, retains exact old V1/V2 NightReport grammars and bytes for all-cold execution, and defines header-first `NativeDailySinkV3`/discriminated `ClockV3` with complete phase gross operands, IDs, paired receiver receipt, age/history, and atomic transaction/publish boundary.  This provides the minimal truthful scoped output authority without broadening legacy consumers or activation.

**Disposition:** PASS for r2 authority repair, still draft-only pending implementation and independent numerical acceptance.  Full-B/default remain HOLD.

## Same-review R5 verification

**Evidence class: Static.** I inspected the accumulated Revision 40/V3 cut:
SC-NATIVEGROUND-001 SHA-256
`08433f8bbe6c159b748fa0011858774387e73e3337b807df968f399107deee3f`,
SC-SNOWCOVER-001 `deb6abd10330cd3092b17de17e3ede83cd2348e0b1723cea19ac910a0be3ebbd`,
index `6561d1f1e1b60b8f71c6ce167e2a2cde1fa5efdb45cf6aa57eb9658e76eb9010`,
R5 diff `2ba3043136e037565ac634cfd3953f7364e253d1d03db431fd7ac01aab3196c9`,
and supplied `authority-draft-r5-checks.log` (A0/exposure/unit PASS). I did
not rerun the checks, inspect the separately held endpoint adapter, or execute
production code or a trajectory.

### Findings

None in this bounded authority scope. The accumulated V3 fixes are coherent:

- `PhaseSnowStateV3` gives initial, onset, and final material a closed,
  distinct exact-H0/isothermal representation without changing V1/V2 bytes.
- `litter_drainage` is absent exactly for zero remainder/zero integrated
  drainage and otherwise is the sole paired integrated `(M_D,H_D)` receipt.
- Frost/condensation history receipts have stable identity and required
  `frost`, then `condensation` ordering; rejected/coarse/localizer paths mint
  none and the candidate transaction rolls back owner and publication together.
- The daily/clock closure now preserves `+H_C-H_E`, includes post-endpoint
  `M_P` and `H_P`, and exposes each signed integrated snow SW, LW, sensible,
  and contact operand together with their ordered daily sums and absolute
  scales. This closes the prior reconstructability gap without treating signed
  exchange as a nonnegative gross magnitude.

### Non-blocking follow-up

The endpoint-adapter HOLD is separate and unchanged. This authority review does
not supply implementation tests, V3 serializer/publication evidence, a phase
reference result, trajectory qualification, full-B/disappearance/refreeze/C3,
security qualification, or default adoption.

### Bounded disposition

**PASS — static authority adoption readiness for the R5 V3 amendment.** All
QA findings from the R1/R2 authority review are closed on the inspected source;
the listed implementation and numerical limits remain HOLD.
