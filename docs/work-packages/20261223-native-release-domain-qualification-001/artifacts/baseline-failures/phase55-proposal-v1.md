# Phase55 prospective canonical patch — resolved litter phase

Status: untracked proposal only; not adopted authority or production permission.

## Gap and amendment locations

At base `819d90cea291a38659eff50022deb0d0ca3eed24`, frozen ordinary-V2 refreeze
input `685663645a80f6441a2d3c3b5422ef0da32109d1d3d4eea24bb192b6814d6959`
failed `NG-E-003 resolved litter phase`. `Clock::ground` calls
`litter_inverse(H_l,M_l,0,...)` but rejects ice and wet-cold litter (resolved
`solver.rs:756–775`) before the V4 common node. It was a rejected RK trial, so
it establishes no event time or accepted phase state.

Add Revision55 after Revision49 in `SC-NATIVEGROUND-001`; amend general litter
law lines164–190/227–264/380–386, Revision40 lines2175–2269, Revision45
lines2565–2767, and V4/restart lines2768–3159. Scope is plant-free,
one-volume GenericCold V2 with ten thawed layers. V1–V4 bytes are unchanged;
no live common persistence or cold-two-volume response is included.

## Actual state, rate and ledger amendment

Every stage has actual `(M,W,I,H,T)` with `M=W+I`, derived only by
`litter_inverse(H,M,0,parameters)`. Capacity, finiteness, inverse equality and
nonnegative phases are checked before rates. With actual cover `f`, existing
outward-positive litter vapor `E_l,E_i`, snow-to-litter liquid drainage `D`,
and existing signed surface terms, define inward:

```
q_l=-(1-f)E_l; q_i=-(1-f)E_i; a=q_l+q_i+D
P=R_l+S_l-Qcontact-G0+q_l*hvl+q_i*hvi+Lf*D
```

Integrate `dM/dt=a`, `dH/dt=P`, then invert `(H,M)`; no extra latent source is
allowed. With `b=q_l+D`, diagnostic `r=dW/dt-b` is `-b` cold,
`P/Lf-b` plateau and `q_i` warm. Record `melt=max(r,0)` and
`freeze=max(-r,0)` independently with the same RK weights. Every coarse/full
and two-half ledger carries four gross liquid/ice vapor in/out masses, four
donor-energy magnitudes, gross melt/freeze, `D/LfD`, signed
SW/LW/sensible/contact/G0, soil faces and actual endpoints. Fine acceptance
independently closes:

```
ΔW-∫(q_l+D)dt-melt+freeze=0
ΔI-∫q_i dt+melt-freeze=0
ΔH-∫P dt=0
```

Rejected trials mint no time, receipt, state or phase/history total.

## Event chart and controller

The existing RK4 full-versus-two-half controller, CFL, cap, progress, shared
rejection budget, ownerwise LTE and closure remain sole authority. From an
immutable accepted prefix, compete clock, snow-phase, suspension, capacity,
`g_c=H`, and (when `M>0`) `g_w=H-Lf*M` before committing a stage. For monotone
approach, use derivative `P` for `g_c`, `P-Lf*a` for `g_w`, require finite
nonzero approach, and normalize `g(x)=g_a(1-x)`, `dt/dx=-g_a/dot_g`. `k1..k3`
use incoming chart; `k4` is analytic incoming terminal limit. Full/two-half
compare all state and gross operands, and independent time subdivision agrees
within `1e-6 s`. Outgoing/tangent surfaces create no event. A rejected proposal
provides identities only; localization replays the immutable prefix. Ties are
atomic existing-priority events; no snap, fallback or beyond-forcing time.

## Cold zero-time contact correction

For accepted resolved-to-common contact, apply exactly one zero-time joint
inverse. Given projected `(S',T')`, old resolved snow enthalpy `Hs`, joint
enthalpy `Hjoint`, and projector melt `m`:

```
Hs'=2100*S'*(T'-Tf); Q_l_to_s=Hs'-Hs+Lf*m; Hl'=Hjoint-Hs'
```

This replaces plateau-only `Lf*m-Hs`, which is wrong when the receiver is
newly cold. It is a zero-time contact record, not common-node duration.
Common-node thereafter retains existing litter-first freeze/no-snow-fabrication.

## Closed V7 and restart-v3 plan

`NativeDailySinkV7` is V4 plus required `resolved_litter_phase` and union arm
`{kind:"resolved_litter_v7",resolved_litter:...}`. V5/V6 are explicit rejected
reserved headers; header dispatch accepts V1–V4/V7 before body parsing.
`ResolvedLitterPhaseV7` has ordered `segments:[...;1..48]`; each occupied
resolved interval exactly once with identity/times/kind(cold,warming,draining),
start/end actual litter states, four gross vapor mass/energies, gross
melt/freeze, drainage mass/energy, signed SW/LW/sensible/contact/G0, soil
faces, ordered caloric-boundary records, cover and joins. It overlaps neither
common nor bare segment. Admission recomputes equations, inverse/joins,
vapor-energy totals and owner/day closure from uncancelled operands.

For schema `openwepp.supplied-native-v2-restart`, version3 derives V1 with
`committed_sink_version:7`, sink digest and V7 segment binding.
`retired_common_metadata` is nullable and required iff committed V7 has common
clock. Restore authenticates sink first, canonical-reserializes header-selected
v3 and binds segments to its digest before owner installation. This does not
collide with existing version3 vegetated checkpoint: it has another schema;
V2-restart currently has versions1/2. V1/V2 bytes stay exact.

## First milestone and sequence

1. Contract-derived constant-rate chart test: `P=-p`, zero vapor/drain,
`H0=Lf*M+eps` localizes warm→plateau in `eps/p`, plateau→cold in
`(eps+Lf*M)/p`; cover reverse, earlier clock and exact endpoint. This is the
first functional milestone, not the frozen refreeze case.
2. Add phase-aware ledger/state and immutable-prefix localizer, then contact
correction; add V7/restart-v3 and poison/restart tests.
3. Run unchanged refreeze input once only after adoption; stop first unsupported
boundary. CLI/worker/reconstruction qualification follows independent review.

Estimated solver 2–4h plus publication/qualification 2–4h; feasibility within
this release window is uncertain. No implementation before design review and
principal adoption.
