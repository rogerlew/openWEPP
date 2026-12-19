# Cold support proposal and principal adoption for independent review

Author: `/root/cold_support_design` (science adviser); principal adopts the
revised scope below. Neither author nor principal supplies independent review.
Static: existing SC-NATIVEGROUND equations, stage rates, caloric inverses,
conductivities and controller. Ran: adviser read-only arithmetic and retained
R17 gross-vapor audit; no new trajectory executed. This artifact is a proposal,
not canonical authority or qualification. Contract amendment precedes tests/code.

## Adopted bounded scope

Use one branch-parameterized fixed-mass wet-litter support calculation in the
existing Euler/full-two-half controller, replacing the warm-only helper rather
than adding a solver or fallback chain. Extend the certified branch to frozen
litter over fixed-water warm/all-liquid soil. Preserve existing warm support,
including warm active-vapor hard rejection and its selected-envelope response.

The new frozen support requires free litter, 0 < M_l < B_l, I_l=M_l, W_l=0,
no material ingress or drainage, and H_l<0, or H_l=0 with strictly negative
outgoing dH_l/dt. Both canonical vapor rates must be exactly zero at the immutable
start. Every soil layer must have fixed water, be all-liquid and warm. These
are physical regime predicates evaluated before candidate construction.

Cold starts already carrying active vapor retain their existing canonical Euler
method, support and typed responses. Cold/icy-soil starts likewise remain outside
this new bounded support. No additional stability claim is made for either.
The atmospheric damping mechanism still exists during active vapor; this is an
explicit unresolved limitation, not proof that its old ceiling is sufficient.
Dry litter M_l=0, including H_l=0, retains its existing route. Capacity-active
and material-transfer regimes retain their separately contracted methods.

Once the cold zero-vapor branch is selected, a failed support or candidate
certificate rejects and halves/replays under the existing shared adaptive
budget. It MUST NOT deselect the branch, invoke weaker support, or choose another
solver. Subsequent elementary pieces select from their own immutable starts;
rejected-trial history never selects a physical regime. The warm active-vapor
NG-E-003 guard is unchanged; no new cold active-vapor hard guard is introduced.

## Proposed canonical equations and algorithm

Let Ktop=[d_l/k_l+d_1/k_1]^-1, As=rho*cp*g_ground, and
Rmax=4*epsilon*sigma*(320 K)^3, in W m^-2 K^-1. Let
Cd_l=d_l*rho_ld*c_ld>0, in J m^-2 K^-1. For either certified wet branch:

    h <= 0.5*Cd_l/(Ktop+As+Rmax).

Retain all-layer conductive CFL, 900 s cap, remaining-time, forcing/event/support
limits. Bound the full proposal at its immutable start and refresh predicates,
physical rates, conductances and ceiling for every coarse piece, each sequential
fine half and localization replay. Invalid/nonfinite operands keep hard guards.
Keep this ordinary Euler support outside shared stage_rates, which common-node
RK4 also uses; do not change common-node physics through this amendment.

Construct the unchanged guarded Euler candidate. Total litter mass is unchanged.
Let a=0.5*(1-cos(pi*M_l/B_l)). A complete frozen piece uses start/end temperature
minimum/maximum with 250 K <= Tmin <= Tmax <= Tf and requires

    a*qs_i(Tmax,P) <= q_air <= qs_i(Tmin,P).

The existing complete warm-piece certificate remains
Tf <= Tmin <= Tmax <=320 K and a*qs_l(Tmax,P)<=q_air<=qs_l(Tmin,P).
Every soil start and endpoint must remain warm/all-liquid with unchanged total
water and temperature in [Tf,320 K]. This affine fixed-water warm caloric path
certifies elementary interiors. Do not infer frozen-soil stability.

A genuine frozen-to-plateau candidate has H_start<0 and H_end>=0 and certifies
only its frozen prefix with Tmin=T_start,Tmax=Tf using ice saturation. Existing
warm-to-plateau crossing remains H_start-Lf*M_l>0,H_end-Lf*M_l<=0 and certifies
[Tf,T_start] with liquid saturation. Crossed candidates are provisional event
evidence, not ordinary completed pieces. Both fine halves participate in the
existing chronological first-event selection; no earlier event may be bypassed.

Localization replays coarse and both fine trajectories from the immutable start.
Complete replays require the complete certificate; event-bearing replays require
the appropriate prefix certificate. Commit only the canonical fine adjacent-phase
endpoint under unchanged time bracket, LTE and all owner closures. No H projection,
phase clipping or added time allowance. At phase boundaries outgoing direction
selects the phase; opposite sign selects plateau, zero derivative is inactive.

Finite failed temperature/deadband certificate, including a candidate soil
endpoint leaving the warm envelope, is numerical support-feasibility rejection
under shared halve/replay and minimum progress. Genuine phase crossing remains
event evidence. Existing hard domain, arithmetic, conservation, capacity and
ownership failures retain precedence. Exhaustion is atomic NG-E-004. Preserve
existing warm initial-envelope behavior; do not silently replace soft/hard guards.

## Derivation and provenance

Existing canonical conduction, neutral sensible, Stefan--Boltzmann and
Murphy--Koop rates provide all physics; retain their REF-NG anchors. This is
numerical support for those rates, not a fitted process approximation.

The printed ice law has d ln(e_i)/dT =5723.265/T^2+3.53068/T-0.00728332.
It decreases over [250,Tf] and is at least0.0823506105 K^-1. With P>e,
dqs/de=0.622*P/(P-0.378e)^2>0. Thus endpoint ice certificates cover the entire
affine fixed-phase path. Retain the existing liquid-law monotonicity derivation.

Frozen litter C_l=Cd_l+2106*M_l; warm litter C_l=Cd_l+4218*M_l; warm soil
C_i=Cd_i+4218*M_i. They exceed positive dry capacities. Fixed mass and phase
make conductivity constant on each certified piece. Thermal Jacobian off-diagonal
conductive entries are nonnegative. Litter diagonal loss is
(Ktop+As+4*epsilon*sigma*T_l^3)/C_l; soil losses are incident conductances/C_i.
Adopted ceilings give Euler diagonal weights >=1/2, nonnegative off-diagonal
weights and row sums <=1. The fixed-support map is order-preserving and
nonexpansive in temperature maximum norm for either perturbation sign within
one certified branch; composition of two admitted half maps preserves this.
This does not prove enthalpy max-norm contraction, identical adaptive meshes,
global phase-crossing stability, active-vapor/frozen-soil stability or accuracy
without LTE. All existing accuracy and closure predicates remain binding.

## Read-only evidence and required tests

Adviser reconstructed clock55 from independent input/R17: Cd_l2600.1,
C_l2944.1883259881592 J m^-2 K^-1; As86.5732097841934,
Ktop2.964604580553614,Rmax7.134982232364879 W m^-2 K^-1;
new ceiling13.447940328218861 s versus litter conductive438.5239126080103 s.
Litter start/end272.67874851731233/272.6745825880214 K; capacity about3.6kg/m²
(the review's0.16338477017481454 is total water, not capacity). Ice humidity
certificate[0.000022700475027678708,0.004472630151781891] contains supplied
0.0025763040625000006kg/kg. Minimum reconstructed soil endpoints across44rows
are275.90520088838736/275.90520088838696 K (arms10/3). Endpoint plausibility
does not certify unrecorded scratch/interior stages.

All six directional vapor-mass fields are present and exactly zero in all44R17
rows in both arms, including cold/cold-crossing rows54–56 and58–76. No new
trajectory is implied; new execution must check every stage and retain failures.

Required vectors before authentic run:
- Both-sign frozen272K litter perturbation ±1e-6K, warm280K soil, positive free
  mass, prospectively selected interior humidity, zeroSW, air272K and
  LW_down=sigma*272^4+Ktop*(272-280)/epsilon with admissibility checked.
  Litter initial tendency is zero; do not call evolving soil stationary.
  Check one map/two-half composition ordering and nonexpansion at fixed support
  with a prospectively declared roundoff bound.
- Independent capacities/conductances/Jacobian weights at ceiling, thin deep-soil
  minimum, and above-ceiling near-equilibrium counterexample.
- Warming/cooling cold certificates, inclusive deadband endpoints, zero initial
  vapor but failing finite candidate, no receipts on failure, preserved active-
  cold behavior, selected-certificate no-fallback.
- H=0 and H-Lf*M=0 all three derivative signs; frozen-to-plateau and plateau-to-
  cold; both-half/localization refresh; actual adjacent-phase endpoint.
- Dry unchanged, None/exact-zero receipt parity, capacity exclusion, initial
  icy-soil outside new applicability, candidate soil-envelope rejection,
  second-half refresh and hard-error precedence.
- Independent dual arms and actual96-clock production under unchanged mass,
  energy,time comparisons; every-stage eligibility, protected dayone/dry bytes,
  CLI/restart, V4owner/custody requirements, full regression and strict lint.

## Owner-period clarification proposed for canonical authority

Energy ownership follows epochs. Close separate snow/litter/soil before contact;
record zero-duration H_joint=H_snow+H_litter and exact material projection with
unchanged soil; close joint energy during common-node time using uncancelled
radiative,sensible,vapor and top-face operands while retaining separate material
labels; at S=0 retire H_litter=H_joint with no repeated latent/cold transfer;
then close ordinary bare litter/soil. Telescope epochs and explicit handoffs for
each day/two-day period. Never infer separate continuous snow–litter contact heat
as the residual required to close two energies during the joint epoch. Diagnostic
constituent partitions are not independently evidenced transfer receipts.
