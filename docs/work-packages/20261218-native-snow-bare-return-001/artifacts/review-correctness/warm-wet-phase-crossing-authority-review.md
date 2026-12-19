# Correctness review: warm-wet certificate at a physical phase crossing

Reviewer: `/root/correctness`

Scope: bounded authority clarification after frozen R8 exhausted warm support at
clock 54. Reviewed amended SC-NATIVEGROUND-001 revision 45, frozen
`independent-audit/wet-bare-r8.source.py` SHA-256
`c5db7579df0a9c923c465da047e0d436b52526a67b183dbf860bdc1e2f088159`,
and the canonical Euler fine/event localizer. No production or reference source
was edited.

## Findings

No remaining authority blocker was found in the amended SC text at lines
267-340.

## Verified clarification

- The former contradiction is closed. An ordinary warm-complete piece must
  retain all-liquid mass and certify its exact start/endpoint temperature
  envelope. A genuine `g_start=H_start-Lf*M_l>0`, `g_end<=0` candidate instead
  certifies only its actual warm prefix `[Tf,T_start]` and is retained solely as
  provisional event evidence. It cannot be admitted as an ordinary warm piece.
- The crossed candidate remains subject to all finite, capacity, phase, donor,
  soil and conservation guards. Fine owns chronological BOTH-half first-event
  selection; a coarse crossing is scratch; a competing earlier event cannot be
  bypassed. Only the existing localized fine endpoint may commit, with full LTE
  and closure. Thus a wildly crossed proposal is evidence for localization, not
  an accepted state.
- The zero-vapor prefix inequality is correct for a cooling warm crossing:
  `a*qs_l(T_start,P)<=q_air<=qs_l(Tf,P)`. A failure of this humidity envelope is
  the named support retry. The physical H-LfM crossing itself is an equilibrium
  event, not `WarmWetSupportLimited`.
- Check order is now binding: evaluate unchanged actual rates and hard domains;
  identify the canonical warm branch; reject active vapor hard; enforce fresh
  atmospheric/conductive CFL; only then construct and classify the candidate.
  R8's candidate-before-CFL ordering is not authorized.
- Exact boundary starts are correctly scoped. At represented `H-Lf*M_l=0`, only
  positive actual outgoing H derivative selects warm support; cooling uses the
  plateau route and zero derivative is inactive. No epsilon direction test is
  introduced.
- The canonical event endpoint remains the admissible crossed endpoint at `hi`
  within the existing `1e-6 s` bracket. The amendment adds no exact-H projection,
  phase clipping, receipt change or time tolerance.

## Static/Ran evidence

- **Static:** the clarified cases agree with SC lines 235-265 and 348-375:
  fine must expose a crossing before localization, and shortened coarse/both-fine
  paths are replayed before LTE.
- **Ran by parent/reference processes; inspected, not rerun by this reviewer:**
  both R8 arms exit 0 with `FIRST_FAILURE` after accepted clocks 52 and 53,
  message `NG-E-004 bare Euler WarmWetSupportLimited exhaustion`. Arm-10 output
  SHA-256 is
  `65389fd4717c7bbfa7c3df70373be92e4bf6bed5a157f1ff86dac90ad6da554d`;
  arm-3 is `2d4e1c20dd800c4a2a72f2bda9992a5fbdd53cb2e180053a757392c09ea4503e`.
  The comparator retains incomplete FAIL6 with zero physical comparisons;
  comparison SHA-256 is
  `0182b58b4ba6527b7a17cb174b2c1c4d1516754592a2279c131cdb0f40d80663`.
- R7 demonstrated clock 54's warm-to-plateau then H=0 chronology with zero
  vapor. R8's failure is the superseded certificate/event ordering, not evidence
  for removing an event or relaxing the humidity certificate.

## Verdict

**Amended phase-crossing authority: APPROVED for implementation.** It resolves
the Zeno conflict without adding a solver, fallback, clamp or tolerance. Require
focused ordinary-warm, coarse-scratch, both-fine crossing, exact-boundary
direction, competing-event and wildly-crossed tests, then rerun both full arms
under the unchanged comparator. R8 remains incomplete failed evidence;
production acceptance remains pending.
