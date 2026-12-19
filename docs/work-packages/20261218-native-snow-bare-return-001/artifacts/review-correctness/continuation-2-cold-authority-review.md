# Continuation-2 cold-support authority review

Reviewer: `/root/correctness`  
Scope: prospective bounded cold, zero-vapor fixed-mass Euler support and the owner-epoch clarification in `artifacts/continuation-2/cold-support-proposal.md`. This is an authority review, not production or qualification acceptance.

Static: reviewed proposal SHA-256 `49404b85580cfe844eca175ba5fa5eee5f64ef01a3858e221f3041415918d588`, `SC-NATIVEGROUND-001.md` SHA-256 `f695f0fab1d55e58cad5cee9c4eb6e84a589ed3ad864522b14a7d7d276a54c39`, `native_ground.rs` SHA-256 `675fa2585c252f855e62eea6b456c24aba4b0995ba9d75f305d79ae1ca44aac4`, and executed R17 reference SHA-256 `6c771070f27e13f7163e82cfb5e38e5e08fd71255fedb949097b4184e02bc9f6`.

Ran: read-only derivative arithmetic and retained-ledger queries. No new trajectory, Rust test, or production comparison was run.

## Findings

### High — warm-soil phase crossings are conflated with certificate failure

The proposal requires every soil endpoint to remain warm/all-liquid (`cold-support-proposal.md:62-64`) and then classifies a candidate soil endpoint leaving that envelope as support-feasibility rejection (`:80-83`). That is incomplete against the existing physical event contract: `SC-NATIVEGROUND-001.md:224-249` tracks every soil `T_i-Tf` crossing, chronologically localizes competing first events, and localizes before LTE. A selected frozen-litter/warm-soil piece whose soil endpoint crosses below `Tf` is therefore provisional physical event evidence, not an ordinary deadband failure that may be discarded and repeatedly halved.

The canonical amendment must distinguish at least:

- a genuine warm-soil `Tf` crossing, including simultaneous/competing litter and soil boundaries, which retains existing chronological event evidence and immutable replay;
- a non-event finite temperature-envelope/certificate failure, which takes the proposed shared support rejection;
- an immutable soil start at `Tf` with outward cooling, which must follow the existing outgoing-direction phase-event rule rather than be ambiguously selected as an ordinary complete warm-soil support piece.

The certificate applicable to event-bearing replay must be stated without permitting a failed certificate to fall through to conduction-only support. The required vectors at proposal line 143 currently cover only candidate soil-envelope rejection; they must also cover soil `Tf` crossing/localization, boundary-direction selection, and competition with a litter phase crossing. This is a blocking authority omission before implementation.

### Medium — one scope sentence contradicts the intended dispatch when read literally

`cold-support-proposal.md:24-26` says “Cold/icy-soil starts likewise remain outside this new bounded support.” Read literally, “cold starts” excludes the frozen-litter regime authorized at lines 14-22. The canonical text must instead identify starts with any cold/icy **soil layer** as outside the new support, while frozen litter with exact-zero vapor over warm/all-liquid soil is the new selected regime. This wording is dispatch-critical because `NotApplicable` preserves the old method whereas a selected-but-uncertified branch must reject and replay without fallback.

### Low — the owner-epoch handoff verb reverses custody

The owner-period clarification is otherwise consistent with the V4 segment schema and avoids inventing an unevidenced snow-litter contact residual. At `cold-support-proposal.md:155`, however, “retire `H_litter=H_joint`” is ambiguous: at `S=0` the **joint owner** is retired and ordinary litter is initialized/continued with `H_litter := H_joint`, with no energy receipt or repeated latent/cold transfer. Canonical wording should state that direction explicitly. The period proof should continue to telescope separate pre-contact owners, the zero-duration internal projection, the aggregate joint epoch, the exact `S=0` handoff, and the ordinary bare epoch using the already required uncancelled gross operands and exact state joins.

## Accepted bounded portions

Subject to the three corrections above, the proposed numerical bound and non-expansion scope are coherent:

- For fixed mass and phase, frozen litter capacity is `Cd_l+ci*M_l > Cd_l`; the all-liquid soil capacities similarly exceed their dry capacities. Conductivities are constant within the certified piece.
- `0.5*Cd_l/(Ktop+As+Rmax)` combined with the existing all-layer conductive CFL makes the litter diagonal weight nonnegative (indeed at least one half using the dry-capacity lower bound), preserves nonnegative conductive off-diagonals, and bounds the row sum by one. The claim is correctly limited to temperature maximum norm within one certified branch and does not claim identical adaptive meshes or global phase-crossing stability.
- Direct differentiation gives the printed ice-law log-pressure derivative `0.0823506 K^-1` at `Tf` and `0.0984116 K^-1` at 250 K, so it is positive throughout the interval. With `P>e`, the proposed endpoint humidity inequalities correctly certify the exact-zero ice-vapor deadband over a fixed-phase affine temperature path.
- The proposal correctly evaluates unchanged physical rates first, preserves invalid/nonfinite/hard guard precedence, keeps common-node RK4 outside this ordinary-Euler amendment, preserves the warm active-vapor hard guard, adds no cold-active-vapor hard guard, and explicitly forbids selected-certificate fallthrough.
- Read-only inspection of both retained R17 arms found all six directional vapor-mass ledger fields present and exactly zero in all 44 rows. Because the fields are directional gross quantities, this supports zero vapor on accepted pieces; it does not evidence rejected scratch pieces, and the proposal correctly requires new every-stage execution evidence.

## Residual risk and verdict

The prior R17 qualification HOLD remains. Active-vapor cold litter, any cold/icy soil start, changing mass/capacity regimes, plateau dynamics, and global phase-crossing stability remain outside this bounded proof and must not acquire a silent guard, fallback, or implied stability claim.

**Verdict: authority amendment is not implementation-ready until the soil-event distinction, dispatch wording, and owner-handoff wording are corrected.** No production cold-support edit or qualification claim is accepted by this review. Same-reviewer verification should inspect only those corrections before implementation proceeds.

## Same-reviewer correction check — 2026-12-18

Static: reviewed `artifacts/continuation-2/cold-support-event-correction.md`, SHA-256 `786f895a30f812a2ca30634772af9fcf72afeab8a757da628c640e7605216cf5`. The original proposal remains unchanged, so this disposition applies to the proposal plus the principal-adopted correction together. No code or canonical contract amendment existed in this check.

Ran: no execution; correction-only static verification.

The three findings above are resolved in the adopted correction:

1. Lines 40-98 distinguish complete certificates, litter crossings, and every warm-soil `Tf` crossing. The earliest affine intersection `tau` is expressly certification-only: it truncates neither the Euler trajectory nor candidate state/receipts and cannot establish event identity or committed time. Fine trajectories still own event identities; existing localization, grouping, priority, LTE, closure, and adjacent-phase endpoint rules remain unchanged. Prefix certificates cover the actual litter temperature when soil crosses first and cover each soil only through an earlier litter boundary, retaining simultaneous constraints.
2. Lines 10-30 unambiguously exclude starts with a cold or ice-bearing **soil layer**, not frozen litter. They evaluate actual rates before selection and define `Tf` boundary direction from canonical soil enthalpy tendency. Frozen litter over a `Tf` soil with outgoing cooling is not selected for the new support. The explicitly adopted warm behavior remains its bounded `NumericalSupportLimited` response with no zero-time event, conduction-only fallthrough, or new hard guard; it does not claim warm-litter/cold-soil continuation.
3. Lines 100-108 retire the joint owner into ordinary litter with `H_litter := H_joint`, unchanged soil, zero duration, and no external or repeated latent/cold transfer. The epoch telescope is now directionally unambiguous.

The added vectors at lines 110-126 cover top/deeper soil events, soil-first and litter-first prefixes, simultaneous events, both fine halves, `Tf` derivative signs, no-fallback failure, actual adjacent endpoints/receipts, subsequent regime selection, and epoch handoff custody. They are appropriate required evidence, not evidence already run.

**Correction verdict: no remaining blocker in the bounded proposed method. It is ready to be transcribed into canonical authority, followed by same-reviewer authority verification before implementation.** This is not production implementation readiness, executed qualification, or acceptance of active-vapor cold, frozen-soil, plateau, or warm-litter/cold-soil support.

## Canonical revision-46 transcription check — 2026-12-18

Static: reviewed the actual `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md` revision 46, SHA-256 `c83b2cd0a4bc9d953e1983998fee6e0b2ba352539496a9f7891139bbf76879d9`, rather than relying on the proposal or author summary. The author-reported `e3e085cb2e026549ea64cc79c038e17e6ad07e5dd2a466a9460f803c7e138081` was identified as a contract-diff hash, not a source-file hash; that exact retained diff was not located in `artifacts/continuation-2/lint-r1`, so its attribution is an evidence-inventory gap rather than source drift. This review is bound to the actual `c83b2cd...` source.

Ran: no tests or trajectories; canonical-text verification only.

No transcription blocker was found:

- Revision 46 expressly supersedes only conflicting revision-45 candidate-certificate wording while preserving revision-45 guards, controller, receipts, closures, failures, warm active-vapor NG-E-003, and excluded-state methods.
- It retains the adopted fixed-mass equations, units, exact-zero start rates, full atmospheric/conductive ceiling, existing all-layer CFL and proposal limits, and per-coarse/per-fine/per-localization refresh. Invalid and nonfinite operands remain hard failures before finite support rejection; selected certificate failure cannot deselect or invoke weaker support.
- `tau` is the earliest genuinely directed affine intersection in `(0,h]`, with `tau=h` when none exists and intersections after `h` excluded. Start/`tau` extrema govern only the certificate. The text expressly forbids changing candidate state, receipts, event time, clipping, projection, or time allowance.
- Frozen-litter, warm-litter, and warm-soil crossings are provisional evidence. Fine trajectories alone own chronological event identity/time under the existing replay, bracket, grouping, priority, LTE, and closure authority. Soil-`Tf` positive/negative/zero directions and the distinct frozen-versus-established-warm responses are explicit.
- The text limits the proof to fixed-mass/fixed-phase affine caloric paths and constant conductivities, retains the exact ice/liquid endpoint humidity inequalities, and disclaims global adaptive-mesh stability. Active-vapor cold, icy/cold soil, dry/capacity/material-transfer, and other excluded states receive no new stability claim.
- At `S=0`, the joint owner is retired into litter by exact `H_litter:=H_joint`, with unchanged soil, no external/repeated transfer, and explicit epoch telescoping against gross external and paired-face operands.
- Required red vectors include ceiling/non-expansion, certificates/deadbands, excluded regimes, both fine halves and replays, no-fallback, all crossing orders/ties and `Tf` directions, actual adjacent endpoints/receipts, subsequent regime selection, and epoch custody.

**Canonical verdict: revision 46 at SHA `c83b2cd...` is ready for derived red tests and bounded production implementation.** This is method/authority readiness only; implementation correctness, executed trajectories, V4/restart custody, performance, full regression, and production qualification remain pending.
