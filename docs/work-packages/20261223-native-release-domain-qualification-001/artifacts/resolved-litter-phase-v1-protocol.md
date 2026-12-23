# Phase55-A: test-only resolved-litter caloric chart authority

Status: prospective, untracked, Static. This authorizes the first solver
milestone only: no production admission/guard, sink, restart, publication,
input, common-node predicate or V5/V6 behavior changes. Feasibility is HOLD.

## Proposed insertion after Revision54

For the ordinary one-volume GenericCold resolved controller, define a test
witness in existing `Lf`/`litter_inverse` coordinates. Its state is `(M,H)`;
it never reconstructs M from the inverse. At every test RK stage integrate
`dM/dt=a`, then set `H=Lf*M+g` for warm chart or `H=g` for cold chart, and
derive `(T,W,I)=litter_inverse(H,M,0,parameters)`. Independently integrate
`dH/dt=P`; require endpoint agreement with chart-derived H and
`ΔW-∫(q_l+D)-melt+freeze=0`, `ΔI-∫q_i+melt-freeze=0`, `ΔH-∫P=0`.

Use existing signed labels `q_l=-(1-f)E_l`, `q_i=-(1-f)E_i`,
`a=q_l+q_i+D`, and `P=R_l+S_l-Qcontact-G0+q_l*hvl+q_i*hvi+LfD`; introduce
no latent source. `g_c=H` has derivative P and `g_w=H-Lf*M` derivative
`P-Lf*a`. At every stage require finite nonzero derivative toward selected
surface, then use `g(x)=g_a(1-x)`, `dt/dx=-g_a/dot_g`. Incoming k1--k3 use
chart; terminal k4 is analytic incoming limit. Outgoing/zero/tangent does not
cross. Clock end limits the proposal. Rejected proposal contributes no time,
state or ledger and replays immutable prefix. This test authority selects no
production tie priority and authorizes no runtime localization/admission.

## Exact shared-RK test entry

There is no `Clock::mass_rk4`; the actual methods are `Clock::rk4` (time
tableau) and `Clock::rk4_suspension_mass` (separate suspension coordinate).
The first test shares only the former's exact tableau through a private
provider-parametric `rk4_tableau` mechanical refactor, specified in the paired
untracked patch artifact. It does not claim shared production acceptance-loop
reachability or modify `generic_cold_clock`, `integrate_outcome`,
`stage_with_endpoint`, or runfile paths.

Existing solver-module tests add `a=0`, `P=-p<0`, zero vapor/drain, `M>0`,
`H0=Lf*M+eps`: warm→plateau absolute time `eps/p`, plateau→cold absolute time
`(eps+Lf*M)/p`, plateau duration `Lf*M/p`. Assert accepted `(M,H,W,I,T)` and
independent energy reconstruction. Add reverse, tangent, earlier clock end and
exact endpoint; each proves rejected coarse/half leaves prefix and ledger
unchanged. These are method tests, not refreeze evidence/production permission.

## Non-goal

V7/restart/public serialization remains unadopted; preserved review drafts are
evidence only. The frozen refreeze input is not run under this amendment.
