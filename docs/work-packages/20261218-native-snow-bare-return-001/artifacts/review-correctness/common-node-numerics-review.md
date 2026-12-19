# Correctness review: production common-node numerics

Reviewer: `/root/correctness`

Reviewed cut (SHA-256 at the final static read):

- `crates/openwepp-hillslope-orchestrator/src/native_ground/common_node.rs`:
  `bf3acebe068d7deb3c90b6aa8d97ee0d0561cae61be6839f971b93dcc448a711`
- `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`:
  `4781b969aa644ec2ae1796a9eebb1e59eb55fb9d8b9dc5a4e475b9f2fb7937e3`

Scope: bounded production numerical review against SC-NATIVEGROUND revision 45.
Carrier/publication work and response-asset admission are outside this review.

## Findings

### High: the coordinate does not own exact snow mass, so a positive residual can be retired as exhausted

`common_node.rs:592-615` applies the ordinary finite projector, accepts any
projected snow mass within `1e-9 kg m^-2` of the coordinate-prescribed mass,
and returns the projector's value unchanged. `localize_exhaustion`
(`common_node.rs:442-470`) then marks that returned state exhausted without an
exact-zero check. The endpoint plateau predicate likewise accepts
`snow_ice <= 1e-9` (`common_node.rs:571-575`). Thus the implementation can
publish exhaustion with a small positive snow store; its focused test only
requires `abs(S)<=1e-12`, not exact zero.

SC-NATIVEGROUND:2632-2643 says the physical coordinate owns `S`, the endpoint
has exact coordinate `S=0`, and no separately evolved residual is clipped or
used to establish exhaustion. The mass-coordinate reconstruction must produce
the exact prescribed `S` as part of the physical projector/state construction,
while separately closing the independently integrated gross snow balance; a
tolerance comparison followed by retaining the residual does not satisfy that
contract.

### High: phase, donor and capacity boundaries are not competing localized events

The adaptive controller recognizes only `StepOutcome::{Surviving,Crossing,Retry}`,
where `Crossing` is snow exhaustion (`common_node.rs:618-660`). There is no
event owner for cold `H=0`, plateau `W=0/H=0`, litter capacity, or donor
support. `project_finite` can project an RK stage across a phase boundary in
one finite update, while donor/capacity excess returns an error directly
(`common_node.rs:924-940`). `CommonNodeSurface::stage` also collapses all
native ground stage-rate failures to `Unsupported("ordinary common-node ground
rates")` (`resolved/solver.rs:53-61`), losing the boundary identity needed to
select and replay the earliest event.

This conflicts with SC-NATIVEGROUND:2648-2665: phase, capacity and donor limits
must compete throughout both halves; the earliest qualified boundary must be
replayed, `H=0` and `W=0` have explicit event charts, and no rejected half's
receipts may be reused. Refinement or a generic error is not a replacement for
the missing physical event localization.

### High: the required independent subdivision/midpoint replay is absent

`localize_exhaustion` computes one full mass-coordinate RK4 proposal and two
RK4 half proposals, then compares their state, receipts and elapsed time
(`common_node.rs:365-440`). There is no separately replayed
subdivision/midpoint endpoint reconstruction and no third time comparison.
The occurrence of the first half's endpoint as the second half's initial state
is the fine path itself, not an independent replay.

SC-NATIVEGROUND:2645-2648 requires full and two-half agreement *with* the
independent subdivision/midpoint replay. Add the distinct replay and compare
its event time/owner state/receipts without sharing rejected-path custody.

### High: a suspected tableau crossing after the step/clock is treated as failure, not discarded

Any coarse or fine `Crossing` immediately enters `localize_exhaustion` from the
immutable left state (`common_node.rs:280-300`). If the reconstructed event is
later than the suspected time step, `common_node.rs:460-464` returns a
`Conservation` error. It does not discard the suspected crossing and complete
the ordinary time-coordinate step/clock. Further, an event up to `1e-6 s`
later than the step passes that guard and `common_node.rs:465-470` can return a
negative `remainder_s`.

SC-NATIVEGROUND:2650-2653 states that a tableau crossing is only a suspected
boundary and, if the event is later than clock end, the controller returns to
the immutable accepted state and completes only the ordinary clock. The
implementation needs an explicit non-event outcome for this case and must
never construct negative remainder support.

### Medium: the mass chart applies a seconds threshold to a dimensionless coordinate

`COMMON_NODE_MIN_STEP_S` is a seconds-domain constant, but
`localize_exhaustion` compares dimensionless `dx` directly to it at
`common_node.rs:400,415,430,454`. This does not preserve the unchanged physical
minimum-progress rule after the coordinate transformation: its time meaning
depends on `dt/dx`. Apply rejection/minimum progress in physical elapsed-time
units (or define and justify a separate dimensionless coordinate threshold
derived from the physical rule).

## Confirmed correct in the reviewed cut

- The mass chart uses `dt/dx=Sa/(-vS)`, scales the three mass rates, enthalpy
  power and the complete represented receipt vector identically, reevaluates
  the surface at each classical RK4 stage, and checks fresh stage CFL plus the
  `225/256 s` cap (`common_node.rs:484-589`).
- `CommonNodeIntegrals::{add_scaled,agrees}` covers every currently represented
  directional vapor, phase, radiation, sensible, vapor-energy and soil-face
  channel. Drainage is structurally absent here; with the adapter intentionally
  calling `stage_rates(..., None)`, it must remain exact zero and later V4
  custody must still publish its required zero fields rather than infer them.
- The surface adapter reconstructs every soil layer from cumulative signed face
  receipts (`resolved/solver.rs:11-35`). Its top litter debit and top soil
  credit are equal and opposite (`resolved/solver.rs:132-134`), while the soil
  state receives the signed top face once. The bottom face remains implicitly
  insulated.
- The unresolved surface uses the carried cover fraction, the distinct 0..1
  thermal/solar response, directional vapor donors, and separate gross receipt
  channels. No V1/V2 response fallback is present at this seam.
- The localizer starts from immutable accepted state and never accepts the
  original truncated time-tableau endpoint. Snow age is not mutated in this
  numerical module; later custody must advance age only for accepted
  positive-duration occupied segments and retire it once at exhaustion.

## Ran and missing evidence

- Static: inspected the complete `common_node.rs`, the `CommonNodeSurface` and
  invocation seam in `resolved/solver.rs`, and the governing r45 controller,
  projector, exhaustion and custody paragraphs.
- Ran: `tools/agents/find-agents`, SHA-256 capture above, targeted searches, and
  `git diff --check` on both reviewed source files (pass).
- Not rerun: the author's reported 14 focused tests. Those passing tests do not
  cover the four blocking branches above; the current test set has no distinct
  replay, phase/capacity competition, clock-before-suspected-event, or exact-bit
  endpoint assertion.

## Verdict

**HOLD for production activation.** The surface composition and signed soil
custody are directionally consistent, but the exact endpoint, competing event,
independent replay and clock-priority defects are numerical-contract blockers.
Response-asset qualification, V4 carrier/publication work, final regression and
independent QA remain separately required after these fixes.
