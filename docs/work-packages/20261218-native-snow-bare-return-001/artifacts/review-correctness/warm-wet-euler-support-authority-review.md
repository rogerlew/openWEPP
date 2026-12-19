# Correctness review: warm-wet zero-vapor Euler support authority

Reviewer: `/root/correctness`

Scope: bounded pre-implementation review of SC-NATIVEGROUND-001 revision 45,
“Warm wet zero-vapor thermal support,” against the canonical Euler controller
and production `qsat`, `stage_rates`, `cfl_limit`, caloric inverse and event
localizer. No production or authority source was edited by this reviewer.

## Findings

No blocking scientific or controller inconsistency remains in the inserted
authority paragraph.

Two wording refinements should be made before implementation to prevent a
weaker reading:

1. At SC lines 283-284, define `Tmin=min(T_start,T_candidate)` and
   `Tmax=max(T_start,T_candidate)` for **each elementary piece**, rather than
   saying only that they “bound its endpoint litter temperatures.” The intended
   meaning is clear from fixed-mass affine H/T, but the operands should be exact.
   State analogously that every fixed-water soil start and candidate endpoint is
   within `[Tf,320 K]`; endpoint bounds then cover the affine interior.
2. At lines 298-300, write the second product bound explicitly as
   `u'*sech(u)^2*V > -0.002 K^-1`. The current text gives
   `0<u'*sech(u)^2<0.002` plus `-1<V<0`, from which the result follows, but naming
   the negative product removes a sign/dimensional ambiguity in the claimed
   lower bound for the full derivative.

For implementation, bind the endpoint comparisons to the same production
binary64 liquid `qsat`. Tests must cover equality at both deadband edges and a
one-ULP excursion outside each edge. This is validation precision, not a new
physical tolerance; no epsilon belongs in the certificate.

## Verified authority and mathematics

- The scope is now exact and appropriately narrow: snow-free, `Free`,
  `0<M_l=W_l<B_l`, `I_l=0`, no ingress/drain/capacity contact, fixed-water warm
  all-liquid soils. Dry litter and every other branch retain their existing
  controller. There is no date/job selector.
- Check ordering is coherent with SC failure precedence. All unchanged actual
  stage rates are evaluated first. Active vapor at the immutable warm-wet start
  is hard NG-E-003 Unsupported because halving cannot change that start. A
  start-zero candidate whose temperature envelope leaves the zero-vapor
  deadband is the newly named support-feasibility retry under the existing
  counter/minimum. Nonfinite/domain/closure failures remain hard, and there is
  no fallthrough to the old conductive-only limit.
- The paragraph preserves canonical event semantics: a crossed warm endpoint
  from the prior plateau/cold piece remains owned by the existing localizer; the
  new guard applies before the next immutable warm-start Euler piece. It adds no
  exact-H projection or event-time change.
- The Murphy--Koop monotonic proof is valid. Independently evaluated values are:

  - `V(Tf)=-0.1525967374`, `V(320)=-0.2771810191`;
  - `V'(Tf)=-0.002711752913`, `V'(320)=-0.002491148438`, with the sole
    minimum `-0.002728874219` at `T=281.8819658 K`;
  - conservative `A'` lower bound `0.05100129345 K^-1`;
  - maximum negative `u' sech^2(u)V` magnitude below
    `0.001784402791 K^-1`.

  Hence the stated `d ln(e_l)/dT>0.041 K^-1` is conservative. Since
  `dq_sat/de=0.622 P/(P-0.378e)^2>0` for `P>e`, liquid saturation humidity is
  strictly increasing. The inclusive endpoint inequalities therefore certify
  the exact zero-vapor branch throughout the affine litter-temperature interval.
- In this fixed-mass branch, `k_l`, warm-soil conductivity, face conductances,
  air density and neutral conductance are constant. Production `stage_rates`
  gives litter temperature slope

  `-(Ktop + rho*1004.64*g_ground + 4*epsilon*sigma*T^3)`.

  The adopted ceiling

  `h <= 0.5*Cd_l /
       (Ktop + rho*1004.64*g_ground + 4*epsilon*sigma*320^3)`

  is conservative because actual warm litter capacity is
  `Cd_l+4218*M_l`. Combined with the unchanged soil conductive CFL, it gives
  nonnegative Euler weights and dissipative row sums. It changes support only,
  not the Euler map, LTE, receipts, closure, event ordering or tolerances.
- Rechecking structural support, the ceiling, temperatures and vapor certificate
  on coarse, both sequential fine pieces and every localization replay is
  necessary and is correctly required.

## Static/Ran evidence and remaining gates

- **Static:** inspected the inserted SC paragraph at lines 267-325 and production
  `native_ground.rs` rate, CFL, inverse and outer-localizer operations.
- **Ran:** independently evaluated the analytic derivative bounds and a dense
  100001-point observational sweep. The observed minimum
  `d ln(e_l)/dT=0.05075744634 K^-1` at 320 K supports the conservative proof.
- Adviser eigenvalue/replay figures and 30 s/15 s cap diagnostics were not rerun;
  they remain diagnosis, not acceptance criteria.
- Required implementation evidence remains: start-active-vapor hard failure;
  one-ULP deadband boundaries; endpoint-envelope retry; coarse/both-fine and
  localization refresh; outgoing-warm Tf routing; soil phase/temperature bounds;
  rejection exhaustion/rollback; unchanged dry-day bytes; and both independent
  continuation arms under the unchanged comparator.

## Verdict

**Bounded authority/method: APPROVED for implementation, with the two wording
refinements above strongly recommended before code review.** The correction is
one certified support ceiling on the canonical Euler solver, not a fallback or
vapor omission. Production behavior, comparator equivalence, V4/restart and
final dual review remain pending.
