---
contract_id: SC-NATIVEGROUND-001
title: Native Snow-Free Litter and Soil Receiving-Ground Contract
status: approved
maturity: active
owner: openWEPP maintainers + land-surface-energy/soil reviewer
contract_version: 58
producer_scope: [default-off native-ground caller and forcing packet]
consumer_scope: [persistent native litter and fixed-grid finite-volume soil state, bounded connected-native liquid-transfer receipt, warm-vapor support certificate]
evidence_level: static
last_reviewed: 2026-12-24
supersedes: []
superseded_by: []
---

# SC-NATIVEGROUND-001 Native Snow-Free Litter and Soil Receiving-Ground Contract

## Purpose and scope

`OPENWEPP_NATIVE_GROUND_V1` is callable default-off snow-free/rain-free
litter-to-soil coupling, not full C3/ET, whole-OFE, snow, calibration, or
activation. It persists paired litter/soil poststate; receipt/no-op is invalid.
Revision 51 is adopted static authority after complementary independent
correctness and QA review. Runtime qualification, source-specific acceptance
and default promotion remain separate and unfulfilled; earlier authority
remains normative at its recorded scope.

Revision 52 adopts bounded V6 physical-operand-view authority for the existing
ordinary-supplied-v3-vegetated one-OFE, two-day, snow-free annual-crop route.
V1--V5 public receipt grammars and bytes remain unchanged. Static authority
permits candidate execution; implementation/runtime qualification remains HOLD
until the delivery obligations below are independently satisfied.

Revision 54 adopts the bounded ordinary warm/free/all-liquid active-vapor
support below. It changes no physical rate, receipt, tolerance, event owner,
controller, forcing, or common-node RK4; qualification remains HOLD.

Revision 55-A authorizes a test-only resolved-litter caloric-chart witness.
It has no production call-path reachability and adopts no runtime solver,
admission, guard, receipt, restart, or publication behavior.

Revision 56 authorizes the bounded canonical internal resolved-litter
component below: cold one-volume snow with initially warm, free litter,
one directed warm-to-plateau litter event, and plateau continuation.

Revision 57 extends only Revision56's lower-litter exclusion for the bounded
internal component below and retains public-history HOLD. Implementation and
scientific qualification remain separate obligations.
It retains the existing RK4 algorithm, actual forcing and prepared optical
operators. It authorizes no public phase-history projection or restart
schema. Newly admitted history returns a typed publication hold before
owner or publication commit. Component qualification and release
qualification remain separate.

Revision58 narrowly supersedes Revision56/57's public-history hold and
warm/all-liquid entrance restriction under the complete history, owner accounting
and restart obligations below. Other private-component restrictions remain.
Static adoption does not establish implementation or release qualification.

## Authority anchors

| Anchor | Source | Binding use |
|---|---|---|
| `REF-NG-001` | Boone et al. (2017), retained source digest `e63ec3…464e`; Napoly et al. (2017), retained source digest `2a8c14…716d` | litter storage/conduction |
| `REF-NG-002` | Murphy & Koop (2005) | saturation humidity |
| `REF-NG-003` | `SC-VEGETATION-001` rev.6 | neutral `g_ground`, common air/vapor |
| `REF-NG-004` | Niu & Yang (2006); CLM5 6.52/6.76/6.78/6.83/6.84; `SC-SOIL-001#INV-SOIL-031` | fixed-grid soil enthalpy/conduction |
| `REF-NG-005` | mass and first-law conservation | receipts/closure |

All references to earlier SC-SOIL/SC-VEGETATION drafts are provenance only.
This contract adopts the equations printed here as its complete, bounded
normative authority; no draft companion grants runtime permission.

## Variables and Units

| Symbol | Units | Meaning |
|---|---|---|
| `native_ground_litter_mass` | `kg m^-2`, nonnegative | litter liquid/ice state |
| `native_ground_enthalpy` | `J m^-2`, finite signed | litter/soil enthalpy |
| `native_ground_temperature` | `K`, 250..320 | litter/soil temperature |
| `native_ground_soil_water` | `kg m^-2`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_pressure` | `Pa`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_energy_flux` | `W m^-2`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_humidity` | `kg kg^-1`, UnitInterval | native boundary family; exact fields in Alias Map |
| `native_ground_rain_rate` | `kg m^-2 s^-1`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_snow_mass` | `kg m^-2`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_wind` | `m s^-1`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_positive_geometry` | `m`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_displacement` | `m`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_fractions` | `dimensionless`, UnitInterval | native boundary family; exact fields in Alias Map |
| `native_ground_pai` | `dimensionless`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_soil_exponent` | `dimensionless`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_density` | `kg m^-3`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_specific_heat` | `J kg^-1 K^-1`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_volumetric_heat` | `J m^-3 K^-1`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_conductivity` | `W m^-1 K^-1`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_elapsed_time` | `s`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `native_ground_hourly_hydraulic_view` | `m s^-1`, NonNegativeFinite | hourly hydraulic view effective conductivity; typed `LinearRateMetersPerSecond` boundary |
| `native_ground_pmet_source_eto` | `mm d^-1`, SignedFinite | signed source ET_o for native PMET hour-24 demand; typed `SignedDailyDepthMillimeters` boundary |
| `native_ground_pmet_source_coefficients` | `dimensionless`, SignedFinite | signed finite Kcb-adjusted/rawp/management PLTOL source coefficients; typed `FiniteDimensionless` boundary |
| `native_ground_pmet_source_lai` | `dimensionless`, NonNegativeFinite | nonnegative source LAI for native root demand; typed finite-dimensionless boundary |
| `native_ground_root_demand_depths` | `m`, NonNegativeFinite | root depth and supplied PT daily-event depth; typed `WaterDepthMeters` boundary |
| `native_ground_hourly_hydraulic_depths` | `m`, NonNegativeFinite | matric potential, storage capacity, and depression-storage capacity; typed depth boundary |
| `native_ground_event_time` | `s`, NonNegativeFinite | checked SI accepted-event evidence; exact fields in Alias Map |
| `native_ground_contact_mass` | `kg m^-2`, NonNegativeFinite | checked SI accepted-event evidence; exact fields in Alias Map |
| `native_ground_contact_residual` | `kg m^-2`, SignedFinite | checked SI accepted-event evidence; exact fields in Alias Map |
| `native_ground_contact_rate` | `kg m^-2 s^-1`, PositiveFinite | checked SI accepted-event evidence; exact fields in Alias Map |
| `native_ground_numerical_cap` | `s`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_numerical_mass` | `kg m^-2`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_numerical_energy` | `J m^-2`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_numerical_relative` | `dimensionless`, PositiveFinite | native boundary family; exact fields in Alias Map |
| `native_ground_receipt_energy` | `J m^-2`, SignedFinite | native boundary family; exact fields in Alias Map |
| `native_ground_phase_energy` | `J m^-2`, SignedFinite | native boundary family; exact fields in Alias Map |
| `native_ground_phase_mass` | `kg m^-2`, NonNegativeFinite | native boundary family; exact fields in Alias Map |
| `SW,LW,H_sens,Q_vapor,G` | `W m^-2`, finite (`SW,LW>=0`) | energy components |
| `P,u,u*,g_ground` | `Pa,m s^-1,m s^-1,m s^-1`, positive | neutral transfer |
| `dt,dz,zref,d,z0m,z0g` | `s,m,m,m,m,m`, strict log geometry | interval/geometry |

## State, units, inputs

Litter `(W,I,H_l,T_l)` and every soil `(M,H,W,I,T)` use `kg m^-2`, `J m^-2`,
K. APIs require `AreaMass`, `AreaEnergy`, `TemperatureKelvin`; Celsius only
crosses a named conversion. Inputs are exactly-once interval ID, boundary-source
provenance, banded direct/diffuse VIS/NIR, `LW_down`, pressure, neutral positive
wind, external/bare `T,q`, litter constants, all explicitly defined soil layer
constants/state. `PAI=0` is bare; `PAI>0` needs explicit external canopy
boundary/provenance, never instantiated C3. T is 250..320 K; P/wind/k/dz finite positive.

| Symbol | Units/domain | Meaning |
|---|---|---|
| `q,q_boundary,q_s` | `kg vapor kg^-1 moist air`, finite, `0<=q<1` | specific humidity |
| `phi` | `0<phi<1` | soil porosity |
| `c_solid` | `J m^-3 K^-1`, positive | soil solid heat capacity |
| `psi_sat,dz,B,k_solid,k_dry` | `m,m,dimensionless,W m^-1 K^-1,W m^-1 K^-1`, positive | soil parameters |
| `W,I,M,H` | `kg m^-2,kg m^-2,kg m^-2,J m^-2` | liquid, ice, total mass, enthalpy |

### Forcing, geometry and state domains

All values are finite and use the same caller-declared horizontal tile area.
Every time interval has positive duration, contiguous start/end, unique ID,
area ID and provider ID; missing/duplicate/reordered lineage fails before mutation.

| Symbol | Units | Domain / interpretation |
|---|---|---|
| `SW_b,LW_down` | `W m^-2` | nonnegative; each of four VIS/NIR direct/diffuse inputs explicit |
| `alpha_b,epsilon_l` | `1` | each in `[0,1]` |
| `Q_SW,Q_LW,H_sens,G` | `W m^-2` | signed computed flux; positive G leaves litter, positive sensible leaves litter |
| `E_l,E_i` | `kg m^-2 s^-1` | signed phase vapor; positive leaves litter |
| `m_in,m_out,melt,freeze` | `kg m^-2` | nonnegative integrated receipts, phase-resolved |
| `Q_in,Q_out,H_l,H_i` | `J m^-2` | signed enthalpy receipts/storage; donor enthalpy may be negative |
| `P` | `Pa` | positive and greater than each evaluated saturation pressure |
| `u,u*,g_ground` | `m s^-1` | u positive; u* and g are computed, never supplied overrides |
| `zref,d,z0m,z0g` | `m` | zref>0, d>=0, z0m>0, z0g>0, zref-d>z0m |
| `PAI` | `m^2 m^-2` | nonnegative; PAI=0 bare, PAI>0 explicit external canopy |
| `dz_l,dz_i` | `m` | positive layer thickness |
| `rho_ld,c_ld` | `kg m^-3`, `J kg^-1 K^-1` | positive litter dry density and specific heat |
| `Cdry` | `J m^-2 K^-1` | positive computed dry thermal capacity |
| `k_l,k_i,K_ab` | `W m^-1 K^-1`, `W m^-1 K^-1`, `W m^-2 K^-1` | positive conductivities / face conductance |
| `dt,h,t` | `s` | dt/h positive; elapsed time nonnegative; no skipped remainder |
| `A` | `m^2` | strictly positive represented area; no hidden area rescaling |
| `W,I,M` | `kg m^-2` | nonnegative, W+I=M; litter M<=B_l; soil pore volume Sr<=1 |
| `T_l,T_i,T_boundary` | `K` | 250..320; each initial state must satisfy its printed caloric law |

Inputs can be seeded from `(M,T)` by the printed equilibrium laws, or from
`(M,H)` by their inverse. At litter T=Tf the seed additionally supplies W in
[0,M] (I=M-W); total mass and Tf alone do not determine latent storage.
A redundant caller state must agree with the constitutive projection within
its inversion residual/closure tolerance or fail NG-E-001; never silently repair it.

## Algorithm and numerics

Reject terminal packet, positive/resolved snow, rain, unsupported
overflow/capillary/soil evaporation/infiltration/runoff; otherwise evaluate
`snow_free_native_ground`. Soil hydrology-layer M is fixed during atmospheric advances; the separately
timestamped soil liquid material-event coupling below changes M only through
paired receipts.
Actual, never prescribed-net-heat components are `Q_SW=sum_b[(1-alpha_l,b)SW_l,b]`,
`Q_LW=epsilon_l(LW_down-sigma*T_l^4)`,
`H_sens=P/(287.05*T_boundary)*1004.64*g_ground*(T_l-T_boundary)`,
`sigma=5.6703744191844294e-8 W m^-2 K^-4`. Murphy--Koop/common-air vapor exports
`E*h_v(T_l)` for `E>=0`, imports `abs(E)*h_v(T_boundary)` otherwise, once.

`k_l=.1+.03W/(1000dz_l)`, `G=(T_l-T_1)/(dz_l/k_l+dz_1/k_1)`. Top interface
uses full litter/top-soil thickness; internals use the half-cell law defined below. Litter
debits/top soil credits `G*dt`; internal faces cancel, bottom is zero. Immutable
trial advances litter/all soil and inverts before atomic commit. All-liquid
`T>=Tf` inversion is exact affine; `M=0` dry closed form; cold uses the bracketed inversion defined below.

Set `Tf=273.15 K`, `Lf=333600 J kg^-1`, `ci=2106`, `cw=4218`,
`cpv=1846 J kg^-1 K^-1`; `hi=ci(T-Tf)`, `hl=Lf+cw(T-Tf)`,
`hv=Lf+2.501e6+cpv(T-Tf)`. Litter has `Cdry=dz_l*rho_ld*c_ld` and
`H_l=Cdry(T_l-Tf)+I*hi+W*hl`, inverted by its wet-store phase intervals.
Murphy--Koop is `q_s=.622e/(P-.378e)`, `P>e`, with
`ln(e_i)=9.550426-5723.265/T+3.53068ln(T)-.00728332T` and
`ln(e_l)=54.842763-6763.22/T-4.210ln(T)+.000367T+tanh(.0415(T-218.8))*
(53.878-1331.22/T-9.44523ln(T)+.014025T)`, Pa.
Set litter capacity `B_l=1000*.12*dz_l`, require `W+I<=B_l`,
`p=I/(I+W)` (empty: one below Tf, zero otherwise), `phi_l=1-p`, `phi_i=p`,
`theta_l=W/(B_l-I)` if `B_l>I` (zero otherwise), `theta_i=I/B_l`, and
`h_phase=.5[1-cos(pi*theta_phase)]`.
For each phase use `e(q,h)=h*q_s-q_boundary` below `h*q_s`, zero between
`h*q_s` and `q_s`, and `q_s-q_boundary` above `q_s`; `E_phase=rho*g_ground*
phi_phase*e`, where `rho=P/(287.05*T_boundary)` in `kg m^-3`
uses the same boundary-air density as sensible heat. Positive withdrawal debits its own phase only; raw withdrawal limits use
the numerical support rule below, while finite physical phase exhaustion is
localized through caloric conversion; negative phase flux equilibrates as incoming vapor enthalpy,
never fabricates an opposite-phase withdrawal. Exact update is
`W'=W+dt*(E_l,in-E_l,out)`, `I'=I+dt*(E_i,in-E_i,out)`, and
`H_l'=H_l+dt*(Q_SW+Q_LW-H_sens-G)+sum(m_in*h_donor)-sum(m_out*h_donor)`;
then invert the three litter intervals `H<0`, `0<=H<=Lf*M`, `H>Lf*M` with
results `(I,W,T)=(M,0,Tf+H/(Cdry+ci*M))`, `(M-H/Lf,H/Lf,Tf)`, and
`(0,M,Tf+(H-Lf*M)/(Cdry+cw*M))`; M=0 uses `Tf+H/Cdry`.

The caller supplies `u,zref,d,z0m,z0g`; compute, never supply,
`u*=kappa*u/ln((zref-d)/z0m)`,
`Cs_bare=(kappa/.13)(z0g*u*/1.5e-5)^(-.45)`,
`Cs=exp(-PAI)Cs_bare+(1-exp(-PAI))*.004`, `g_ground=Cs*u*`; every log
domain is strict and invalid/calm/non-neutral is unsupported.

For soil layer `Cdry=dz(1-phi)c_solid`; below Tf,
`X=Lf(Tf-T)/(9.80616*T*psi_sat)` and
`W=min(M,1000*dz*phi*X^(-1/B)),I=M-W`; otherwise `W=M,I=0`; in all cases
`H=Cdry(T-Tf)+I*ci*(T-Tf)+W*(Lf+cw*(T-Tf))`. Cold inversion brackets 250..320
K, at most 96 bisections, width `<=1e-10 K`, residual
`<=max(1e-6 J m^-2,1e-12 sumabs)`, or fails. Both conditions must hold at the same candidate; meeting width alone does not terminate bisection while residual fails and the96-iteration budget remains. An unrepresentable further bracket refinement with unmet residual remains a typed hard inversion failure. `thetaW=W/(1000dz)`,
`thetaI=I/(917dz)`, `Sr=(thetaW+thetaI)/phi` is in [0,1]; conductivity uses
`k_dry/ksat/Ke` law: for `Sr<=1e-7`, `k=k_dry`; else
`fW=thetaW/(thetaW+thetaI)`,
`ksat=k_solid^(1-phi)*.57^(phi*fW)*2.29^(phi*(1-fW))`,
`Ke=Sr` below Tf and `max(0,1+log10(Sr))` at/above Tf,
`k=k_dry+Ke*(ksat-k_dry)`. `Sr>1` fails. CFL is
`h<=.5 min(Cdry_a/sum_incident K_ab)`.
For `M=0`, soil uses `T=Tf+H/Cdry`; below freezing compare
`log(1000*dz*phi)-log(X)/B` to `log(M)` before exponentiation. For every
layer `G_i=(T_i-T_{i+1})/[dz_i/(2k_i)+dz_{i+1}/(2k_{i+1})]`, `G_N=0`, and
Euler update is `H_i'=H_i+h*(G_{i-1}-G_i)+sumHin-sumHout`.

### Conservative phase accounting

Each elementary Euler trial retains raw post-vapor masses
`W_raw=W_start+m_l,in-m_l,out`, `I_raw=I_start+m_i,in-m_i,out`.
Withdrawal reaching or exceeding a positive starting phase is a numerical
support limit: do not invert, borrow the other phase, or commit it. A zero
starting phase with zero outward flux remains valid. For admissible raw masses set
`M=W_raw+I_raw`, update H from the separate physical source operands, and invert.
Define `m_melt=max(W_post-W_raw,0)`, `m_freeze=max(W_raw-W_post,0)`.
These decompose actual phase conversion; they do not clamp state. For each soil
layer use the same decomposition with W_raw=W_start because soil mass is fixed.
Accumulate gross melt and gross freeze separately over accepted fine half-steps;
never infer gross interval totals from net phase change. Rejected/coarse trials
contribute no committed ledger. Vapor liquid/ice in/out ledgers remain separate.

### Event functions and controller

Physical litter event functions are equilibrium boundaries `H_l`,
`H_l-Lf*M_l` when M_l>0, and capacity `B_l-M_l`. Capacity crossings point from
admissible positive margin toward negative; equilibrium crossings change
adjacent caloric intervals. Raw W/I withdrawal margins limit numerical support
and do not define physical event identities.
For each soil layer additionally track `T_i-Tf` and, when M_i>0 and T_i<Tf,
`log(1000*dz_i*phi_i)-log(X_i)/B_i-log(M_i)` for its ice-onset kink.
The latter has positive warm-side sign; never evaluate log(X) at T>=Tf.
Dry soil has no ice-onset event. Soil H=0 is NOT the freezing-onset function.

An identically zero event is inactive. At zero start choose the outgoing
adjacent branch from the right-hand trial direction. Departure into an admissible
branch is not another zero-time event; rearm only after entering strict interior.
Outward withdrawal at zero or receiverless outward capacity crossing cannot
commit. Dry litter M=0 uses its dry caloric branch without coincident wet events.

Compute one Euler coarse trajectory and two sequential h/2 Euler trajectories
from the same immutable start, evaluating fluxes at each elementary start.
Detect candidate crossings chronologically on the fine trajectory, including
both fine half-steps. Only that trajectory owns physical event identities.
Localize competing first crossings by immutable replay/bisection to 1e-6 s,
at most 64 iterations; choose earliest, grouping times within 1e-6 s atomically.
Priority is equilibrium transition (including physical phase exhaustion),
capacity, then supported receipt. Priority never discards a simultaneous constraint. No material receipt
besides atmospheric vapor is supported by this first consumer.

**Localize before LTE:** shorten to the earliest event, then recompute coarse
and both half trajectories from the original immutable start. Only that pair
enters LTE/closure admission. The 1e-6 s tolerance permits time uncertainty only,
never negative mass, excess capacity, epsilon stores or clamping. If no admissible
endpoint is obtained within the localization bound, return NG-E-004. Receiverless
capacity overflow is NG-E-003 and rolls back the caller batch.

Compare every owner's W/I/H, every soil M/H and each separate external mass/energy
component with `abs(coarse-fine)/(a+rel*max(abs(coarse),abs(fine)))`.
LTE uses `1e-3 kg m^-2, 1 J m^-2`, relative 1e-2. Accept only fine when every
component <=1 AND domain/closure guards pass. A trial domain failure follows
its typed guard/event route; a closure failure immediately returns NG-E-002
with complete batch rollback. An LTE component >1, or only the explicitly
defined support-feasibility rejections below, halves and replays the same
canonical method; no other domain or conservation error becomes an adaptive retry. Cap proposals at900 s and remaining interval, forcing
boundary, and all-layer CFL. Minimum support is1e-9 s, with NG-E-004 after64
rejections of a pending step. An accepted proposal may double within those
bounds. Event commit rebuilds fluxes/branches from committed state. No alternate
solver or fallback is admitted. Reference evidence may tighten these numerical
parameters and proposal cap explicitly; default production profile remains named
OPENWEPP_NATIVE_GROUND_V1, and conservation/domain/event guards do not scale.

### Warm wet zero-vapor thermal support (revision 45)

For a snow-free Euler piece whose immutable start selects the warm all-liquid
branch, including its outgoing warm melting-point endpoint, the bounded ordinary
continuation requires free litter `0<M_l=W_l<B_l`, `I_l=0`, no rainfall or other
material ingress, no capacity/drainage contact, fixed soil water, and warm
all-liquid soil. Here M_l is litter water mass and B_l is its capacity, both
kg m^-2. This is a physical regime predicate, never a date or job selector.
Dry litter retains its existing route. This bounded admission does not authorize
an active-vapor warm wet continuation through the old conduction-only limit.

Evaluate all canonical stage rates first, including liquid and ice vapor; do not
substitute zero. Active vapor at this immutable warm-wet start is typed unsupported
NG-E-003, since halving cannot certify that start. Nonfinite or invalid saturation,
pressure, temperature or conductance retains its hard domain failure. For a
zero-vapor warm start, check the fresh atmospheric/conductive support ceiling
before constructing the unchanged Euler candidate. All candidate finite, capacity,
phase, donor and conservation guards remain binding. Distinguish these two cases:

1. An ordinary warm-complete candidate retains unchanged all-liquid litter mass.
   Let Tmin and Tmax be exactly the minimum and maximum of its immutable-start
   and candidate-endpoint litter temperatures. Require `Tf<=Tmin<=Tmax<=320 K`.
   Every fixed-water soil start and candidate endpoint must be warm/all-liquid
   and in [Tf,320 K]. With `a=0.5*(1-cos(pi*M_l/B_l))`, require
   `a*qs_l(Tmax,P)<=q_air<=qs_l(Tmin,P)`. This certifies zero vapor over the entire
   affine all-liquid Euler piece; an instantaneous zero rate alone is insufficient.
2. A physical litter phase candidate has unchanged total mass and a genuine
   crossing `g_start=H_start-Lf*M_l>0`, `g_end=H_end-Lf*M_l<=0`.
   Require `Tf<T_start<=320 K` and certify the actual warm prefix down to Tf using
   `a*qs_l(T_start,P)<=q_air<=qs_l(Tf,P)` and the same warm-soil bounds. Retain
   the crossed candidate only as provisional event evidence for existing
   chronological BOTH-half first-event selection and immutable localization.
   It cannot be admitted as an ordinary warm-complete piece or bypass a competing
   earlier event. Replayed warm-complete pieces satisfy case1; event-bearing
   replays satisfy this prefix certificate. Only the canonically localized fine
   event endpoint within the unchanged time bracket may commit across the phase
   boundary, with its actual adjacent-phase state, full LTE and owner closures.
   No exact-H projection, phase clipping or additional time allowance is added.

A failed zero-vapor temperature-envelope certificate is an explicit
support-feasibility rejection using the existing shared halve/replay budget and
minimum progress. A valid physical phase crossing is event evidence, not that
support rejection. Candidates without its actual sign crossing cannot use case2.
No certificate failure falls through to the weaker conduction-only bound.
A crossed warm endpoint obtained from a preceding cold/plateau piece retains the
canonical localizer; the new restriction applies before the next piece whose
immutable start selects the warm branch. At `H-Lf*M_l=0`, select that branch only
for the canonical positive outgoing H derivative; cooling selects the plateau
and a zero derivative is inactive, under the existing outgoing-direction rule.

The exact Murphy--Koop liquid law here is monotone on Tf..320 K under P>e(T).
Writing its log saturation pressure as `A(T)+tanh(u(T))*V(T)`, the printed law
has `A'>0.051 K^-1`, `V` between -1 and 0, `V'>-0.008 K^-1`, and
`u'*sech(u)^2*V>-0.002 K^-1` on this interval, hence log-pressure derivative
exceeds `0.041 K^-1`. These bounds follow directly by differentiation;
`V''=(9.44523*T-2662.44)/T^3` bounds V' by its endpoints and sole minimum.
Finally `dqs/de=0.622*P/(P-0.378*e)^2>0`. Thus the endpoint humidity certificate
covers the interior, without a sampled derivative or empirical fit.

Let `Ktop=[d_l/k_l+d_1/k_1]^-1`, `As=rho*cp*g_ground`, and
`Rmax=4*epsilon*sigma*(320 K)^3`, each W m^-2 K^-1. Restrict the full proposal to
`h<=0.5*Cd_l/(Ktop+As+Rmax)` (seconds), together with all existing soil conductive
CFL, 900 s cap, remaining-time and event/support limits. Recheck the corresponding
bound on every coarse and fine elementary piece and localization replay. No
receipt from a rejected piece commits. The dry capacity Cd_l (J m^-2 K^-1)
is conservative against the actual warm capacity `Cd_l+4218*M_l`.

Provenance is the existing conductive, neutral sensible and Stefan--Boltzmann
rates in Algorithm and numerics, with the existing 0.5 conductive-CFL safety
factor. In this certified fixed-mass branch, conductivities are constant. The
thermal Jacobian has nonnegative conductive off-diagonals and diagonal losses
from conduction plus atmospheric damping. The bound gives nonnegative Euler
weights and row sums at most one, including the existing soil bounds. This
argument makes no claim for active vapor, changing soil water or phase change.
The sole Euler/full-two-half method, LTE tolerances, event tolerances and owner
closure predicates remain unchanged. Required evidence includes a derived
near-equilibrium perturbation vector, zero-vapor endpoint-certificate rejection,
active-vapor-start rejection, each fine-half refresh, phase-start routing,
unchanged dry-day bytes and both independently propagated full continuation arms.
Until these and the V4/restart requirements pass, continuation remains unqualified.

### Own-phase vapor withdrawal is a numerical support limit

The selected availability-weighted outward vapor flux tends to zero at least
linearly with its own remaining phase mass under bounded admissible forcing and
positive litter capacity. Vapor alone does not establish finite-time physical
exhaustion from positive storage. Earlier raw-withdrawal event wording confused
an Euler support limit with a physical process event; this paragraph supersedes
that classification, not the vapor equations or accepted-step quadrature.

For either elementary Euler stage, outward vapor withdrawal from a positive
starting phase must leave strictly positive raw phase mass. A withdrawal reaching
or exceeding that phase is `WithdrawalSupportLimited`, before inversion. This
applies equally to coarse AND fine. Reject the proposal, halve support and replay
the same equal-half method from the immutable start, using the existing shared
64-rejection budget and1e-9 s minimum. Commit no withdrawal-limit event/receipt.
Zero starting phase with zero outward flux is valid. No other input, nonfinite,
inversion or conservation failure is turned into a retry by this rule.

Physical liquid exhaustion by freezing occurs on entering H_l<=0; physical ice
exhaustion by melting occurs on entering H_l>=Lf*M_l for positive total mass.
Localize the fine caloric transition, preserve its direction and phase identity,
recompute both trajectories, and use actual inversion/phase-conversion ledgers.
Do not replace a positive remainder with zero, debit the available store instead
of E_start*h, or clip one fine half-step at W/E. The original Euler integrals,
strict closures and no-clamping rule remain unchanged.

### Finite thermal-stage admissibility

After validating stage-start state and forcing, evaluate the unchanged physical
fluxes and raw Euler increments. Nonfinite arithmetic remains an immediate
NG-E-004; invalid input, unsupported process, withdrawal, capacity and conservation
retain their designated routes. No error-string or generic Numerical catch/retry
is permitted. Check all available candidate arithmetic, including every owner's
candidate enthalpy and the separate integrated flux terms, for finiteness before
returning a support limitation; one owner's excursion cannot conceal another
owner's arithmetic failure.

Applicable-bound ordering is explicit: validate every fixed-M soil bound before
any support return. A litter thermal envelope applies only after its raw W' and
I' are nonnegative and M'<=B. Preserve V010 withdrawal/capacity classification for
an ineligible litter candidate; do not evaluate a physical litter envelope outside
that authority domain. For an eligible litter candidate, evaluate/finite-check
its envelope before classifying any thermal excursion. This conditional ordering
does not excuse nonfinite raw flux, mass, energy or fixed-soil-bound arithmetic.

For admissible candidate litter mass M', define
`H_min(M')=(Cd+ci*M')*(250-Tf)` and
`H_max(M')=Cd*(320-Tf)+M'*(Lf+cw*(320-Tf))`.
For each soil layer, use its existing caloric law at250 K and320 K with unchanged
M to define the enthalpy bounds. Bound arithmetic must be finite. A finite raw
candidate H outside its thermal enthalpy interval is
`ThermalSupportLimited(owner,boundary)` BEFORE inversion. This is an inadmissible
explicit trial, never an admitted physical state or a physical event. Admissibility
uses candidate mass, not starting mass; no temperature clipping or energy debit
replacement is allowed. Bound evaluation may be reused while its unchanged
mass/material operands are identical; it does not approximate the caloric law.

A thermal support limitation in coarse, either fine half-stage, or localization
replay rejects the whole proposal. Discard tentative state, receipts and event
candidates; halve support and replay from the immutable start under the same
shared64-rejection budget and1e-9 s minimum. Exhaustion returns NG-E-004 with
complete caller rollback. Only complete thermally admissible trajectories enter
inversion, fine-event localization, unchanged W/I/H/component LTE and closure.
An in-bracket inversion failure remains immediately hard. This changes support
eligibility, not the canonical equal-half Euler method, tolerance or physical law.

An invalid starting temperature remains a hard input failure. At exactly an
admitted thermal boundary, an outward physical tendency is a hard regime failure,
not a support rejection: litter upper `Hdot-H_max'(M)*Mdot>0`, lower
`Hdot-H_min'(M)*Mdot<0`, with `H_max'=Lf+cw*(320-Tf)` and
`H_min'=ci*(250-Tf)`. Soil mass is fixed, so the corresponding outward sign of
Hdot suffices. The signs and operands are the unchanged raw Euler tendencies:
`Mdot=-(E_l+E_i)` for outward-positive signed phase vapor fluxes, and
`Hdot=Q_SW+Q_LW-H_sens-G-(E_l*h_v_donor_l+E_i*h_v_donor_i)` with the same
phase-specific donor temperatures and signed fluxes used in the material-energy
receipt. All these operands must be finite. From an interior state,
smaller supports may distinguish trial overshoot from a future physical exit;
they never authorize completing outside250..320 K. Boundary/support exhaustion
fails atomically, with no skipped remainder. Saturation, pressure, capacity,
nonfinite arithmetic and other physical domains are not thermal exceptions.

### Coarse estimator feasibility and physical event ownership

Physical events and committed identities come exclusively from the sequential
fine half-steps and their intermediate state. A coarse equilibrium crossing is
allowed through the same piecewise inversion for LTE; its time never shortens
physical support or enters the physical event ledger.

Evaluate coarse and fine independently from the immutable start. Coarse raw-phase
or capacity infeasibility stops that trial before invalid inversion, but does not
prevent evaluating fine. A fine physical-capacity-limited trial retains its valid prefix,
boundary identity and signed crossing bracket; it never fabricates an invalid
poststate. First inspect/localize the earliest fine event and recompute both
trajectories to that support before LTE.

If coarse alone remains infeasible through a capacity crossing,
reject and halve support from unchanged start. This is a support-feasibility
rejection, not a physical event or a waiver of unsupported physics. Discard prior
event candidates and recompute them on the new support; shortening before an
event cannot mark it committed. A fine receiverless overflow is NG-E-003;
coarse-only capacity excursion does not establish physical overflow.

LTE requires both trajectories complete/admissible, with no omitted components,
partial coarse substitute or reuse of fine as coarse. LTE, either-trajectory withdrawal support, and coarse capacity
support-feasibility rejections share the same64-rejection budget and1e-9 s minimum;
exhaustion is NG-E-004 and batch rollback. Invalid immutable input, nonfinite
arithmetic, failed inversion and closure failure retain immediate typed failure.
Internal trial outcomes distinguish Complete, WithdrawalSupportLimited,
physical BoundaryLimited (valid prefix and crossing evidence only) and GuardFailure; those are not alternate physical solvers.

### Numbered transaction

1. Apply ordered regime rejection, then validate units/domain/lineage/full state.
2. Compute physical components from each immutable Euler start state.
3. Construct coarse and two-half trajectories; detect earliest active crossings.
4. Localize first event and recompute both trajectories BEFORE scaled LTE testing.
5. On LTE success, independently reconstruct all closures and atomically commit
   only the fine result and its ledgers; otherwise halve/replay or fail typed.
6. Consume the committed litter and every soil state in the next support/interval.
   Any later batch failure rolls back all caller state, identity and receipts.

### Explicit independent closure residuals

For each accepted fine half-step of duration h, retain uncancelled operands:

```text
r_l,W = (W_post-W_start) - m_l,in + m_l,out - m_melt + m_freeze
r_l,I = (I_post-I_start) - m_i,in + m_i,out + m_melt - m_freeze
r_l,H = (H_post-H_start) - Q_SW*h - Q_LW*h + H_sens*h + G_top*h
        - H_vapor,in + H_vapor,out
r_i,M = M_i,post-M_i,start
r_i,H = H_i,post-H_i,start - G_(i-1)*h + G_i*h
r_face,H = independently_recorded_owner_debit + independently_recorded_receiver_credit
r_system,M = sum_all_owners(M_post-M_start) - sum_phase(m_in) + sum_phase(m_out)
r_system,H = sum_all_owners(H_post-H_start) - Q_SW*h - Q_LW*h + H_sens*h
             - H_vapor,in + H_vapor,out + sum_all_signed_internal_debits_and_credits
```

Closure operands are floor pre/post liquid/ice/H and individual physical source
terms, each soil pre/post M/H and two face transfers, each paired face transfer,
and whole-system pre/post stores plus separate external and internal terms.
A signed debit is positive in the owner residual and its receiver credit negative.
Retain internal debit/credit independently before summation; do not infer equality
from an already-cancelled producer total. Also reconstruct each soil phase with
its own melt/freeze displacement. Each sum_abs is the sum of absolute values of
EVERY corresponding residual operand: expand `(post-start)` into both operands,
and retain each vapor phase/direction and every face separately. Never mix mass
and energy in one sum_abs or use a net external flux as the scale.

Require separate floor liquid/ice/H, every soil M/H and phase, every interface,
and whole-system checks: mass `1e-9 kg m^-2+1e-8 sum_abs_mass`, energy
`1e-6 J m^-2+1e-8 sum_abs_energy`. LTE is distinct from these closure guards.
Failure is NG-E-002 with complete batch rollback.

## Soil liquid material-event coupling (v8)

Status: active bounded coupling authority, independently reviewed and verified
in `20261210-native-ground-default-adoption-001`; not full-model activation.
Source: conservation (`REF-NG-005`) and SC-SOIL-001 v31 / INV-SOIL-031,
with the native caloric laws above. This admits a real, timestamped instantaneous
soil-liquid transfer event in the persistent consumer. It does not authorize
representing an hour/day integrated continuous flux as an instantaneous event,
select an operator splitting for continuous hydrology, or remove atmospheric
rain/snow/terminal guards. Hydrology scheduling and full-model cutover remain
separate obligations.

At the already committed consumer time cursor, an event supplies a unique
identity, provider/area binding, timestamp and nonempty ordered list of liquid
transfers. A thermal interval must first establish the cursor/binding; an event
cannot guess the initial clock. Event IDs are opaque u64 values, including zero; event and existing thermal
identities share the replay namespace. The existing nonzero thermal interval-ID
domain is unchanged. The provider-issued event
ID immutably identifies the complete ordered transfer payload: a provider must
not reissue one physical event under a new ID. Events do not advance time. Their state, identity and receipts commit
atomically; rejected events consume no identity. Multiple events at the same
cursor require distinct identities and consume the preceding committed state.

A transfer is exactly one of external ingress to a named soil layer, internal
soil-layer transfer, or soil egress to a named external receiver. Every transfer
has positive finite mass `m [kg m^-2]`, explicit donor/receiver lineage and the
same horizontal tile area. Layer indices must exist; self-transfer and empty
external lineage are invalid. This slice does not admit inter-area rescaling,
ice transfer, vapor/ET loss, litter drainage or a snow terminal payload.

External ingress carries supplied signed `H [J m^-2]`, donor temperature
`T_donor [K]` in 250..320 and the explicit native liquid caloric identity
`NATIVEGROUND_LIQUID_V1` (`h_l=333600+4218*(T_donor-273.15) J kg^-1`).
Validate H against `m*h_l(T_donor)` with the existing energy closure tolerance,
but credit the supplied H unchanged. No air-temperature inference or alternate
caloric-reference conversion is admitted. This is a liquid packet; it need not
be equilibrium bulk liquid in its donor reservoir (cold soil liquid is allowed).

Internal and outgoing packets compute `H=m*h_l(T_pre,donor)` once from the
actual event-start donor state; callers cannot override outgoing energy. Retain
that signed H and actual donor temperature in the receipt. Internal owner debit
and receiver credit use the identical packet. Sum all outgoing masses per donor
and require they do not exceed that donor's event-start projected liquid. Incoming
mass cannot finance an outgoing withdrawal within the same event. All transfers
use this common prestate, not order-dependent intermediate inversions.

For each layer, set `M'=M+sum(m_in)-sum(m_out)` and
`H'=H+sum(H_in)-sum(H_out)`, then invert through the existing native constitutive
law. No atmospheric or conductive time is advanced. Validate pore capacity,
thermal domain and complete poststate before publishing any mutation. Litter is
unchanged. Set `W_raw=W_pre+sum(m_in)-sum(m_out)`, and report
`event_melt=max(W_post-W_raw,0)`, `event_freeze=max(W_raw-W_post,0)` separately.
These are instantaneous event projection conversions, not reconstructed gross
continuous phase history. Retain each directional transfer, pre/post state and
per-layer conversion; neither net totals nor inferred changes replace operands.

Apply INV-NATIVEGROUND-005 uncancelled mass/energy closure tolerances to every
layer, both phase inventories, internal packet pair and whole column; scale with
individual pre/post and directional receipt operands. Invalid lineage, domain,
packet reference, donor overdraw or packet caloric inconsistency is NG-E-001;
closure failure NG-E-002; inversion failure NG-E-004. The closed typed transfer
API excludes other transfer kinds; it does not fabricate an unreachable
unsupported-kind error branch. Atmospheric unsupported regimes retain NG-E-003. Every failure rolls back the entire event, cursor and replay state.
The following thermal interval must consume the material poststate.

| Binding ID | Requirement / source | Guard / required vector |
|---|---|---|
| INV-NATIVEGROUND-006 | SC-SOIL-001 v31 paired liquid transfers use actual donor enthalpy, common prestate and native inversion; no mass-only overwrite. | NG-E-001/002/004; independent warm/cold ingress, internal and external-transfer mass/energy/phase reconstruction |
| INV-NATIVEGROUND-007 | REF-NG-005 exact-one event at committed time; coupled column, replay and receipt atomicity. | NG-E-001; duplicate/stale/wrong-area event, late transfer/inversion failure rollback, subsequent thermal interval continuity |

Aliases: event `mass` is native soil water (`AreaMass`, kg m^-2); packet
`enthalpy` is native receipt energy (`AreaEnergy`, J m^-2); `donor_temperature`
is native temperature (`TemperatureKelvin`, K); event `time_s` is absolute
caller time in seconds, not a duration; layer indices and identity/lineage are
nondimensional identifiers. No default forcing, model selector or serialization
fallback is introduced.

## Invariants and typed guards

| ID | Requirement | Failure |
|---|---|---|
| `INV-NATIVEGROUND-001` | Explicit SW/LW/sensible/Murphy--Koop vapor operands, units and lineage occur once; no net heat/compatibility alias. | `NG-E-001` |
| `INV-NATIVEGROUND-002` | Litter/all-soil transaction and full-thickness receipt are equal/opposite; all layers persist/rollback together. | `NG-E-002` |
| `INV-NATIVEGROUND-003` | Snow, terminal, rain, non-neutral/calm, missing canopy provenance, receiverless overflow unsupported. | `NG-E-003` |
| `INV-NATIVEGROUND-004` | One snow-free step-doubling/CFL algorithm; typed failure on exhaustion/nonconvergence. | `NG-E-004` |
| `INV-NATIVEGROUND-005` | Independent floor/soil/interface/system reconstruction uses uncancelled operands: `1e-9 kg m^-2+1e-8 sum_abs_mass`; `1e-6 J m^-2+1e-8 sum_abs_energy`; LTE is not closure. | `NG-E-002` |
| `INV-NATIVEGROUND-012` | Adopted v13 fixes hourly anchors and uses nonmutating plant availability; ingress/`fin`/`resint` cannot be double credited. | `NG-E-013` / runtime admission HOLD |
| `INV-NATIVEGROUND-013` | Adopted v13 root overlap/PMET/SWU preserves source branches, prior-actual uptake and one actual plant mass/H receiver. | `NG-E-013` / runtime admission HOLD |
| `INV-NATIVEGROUND-014` | Adopted v13 pore cap is sequential lower-to-upper then top saturation after drainage/lateral; no WB14 rewrite or cap coexecution. | `NG-E-014` / runtime admission HOLD |
| `INV-NATIVEGROUND-015` | Adopted v13 seals gross edges before caloric admission and atomically restores state/cursors/outputs on rejection. | `NG-E-015` / runtime admission HOLD |
| `INV-NATIVEGROUND-040` | A resolved covered volume may cross from cold `Hs<0` to exactly isothermal `Hs=0` only through the monotone enthalpy-coordinate event and its bounded draining remainder/next-clock regime; phase rates and integrated receipts are distinct and V3 is the only phase-capable sink. No raw-cold optics overshoot or generic error catch is a phase transition. | typed phase-boundary/sink result; implementation qualification HOLD |
| `OBL-NATIVEGROUND-P-001` | Adopted v13 implementation requires qualified custody, independent mass/root-H reconstruction and no-duplicate-writer proof. | runtime admission HOLD |

## Test vectors and gaps

Vectors cover bare/external signs/provenance, components, full/half resistance,
all-layer CFL, acceptance/rejection, events, duplicate lineage, unsupported
input, rollback and next-poststate. Thin-snow node is HOLD pending optics,
vapor-cover history, geometry. Full C3/ET, calibration, release cost/activation HOLD.

## Algorithm state surfaces, guards, and aliases

Inputs are the named forcing, geometry, litter/soil state, interval ID and
provenance. Outputs are paired poststate, receipts, closures and accepted-step
trace. Only native litter/soil mutate; compatibility ET/hydrology/frost does
not. Branch order is terminal/snow/rain reject, then snow-free; zero PAI is
bare, positive PAI missing provenance rejects. `NG-E-001` is units/lineage,
`NG-E-002` paired transaction/closure, `NG-E-003` unsupported branch/receiver,
and `NG-E-004` inversion/CFL/adaptive failure. Aliases are
`W,I -> native_ground.litter_{liquid,ice}_kg_m2`,
`H_l,H_soil -> native_ground.{litter,soil}_enthalpy_j_m2`, and
`T_l,T_i -> native_ground.{litter,soil}_temperature_k`.

## Symbol Alias Map

| Canonical symbol | Boundary/API name | Scope | Units check | Owner |
|---|---|---|---|---|
| `native_ground_litter_mass` | `native_ground.litter_liquid_kg_m2` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.litter_ice_kg_m2` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.litter_total_water_kg_m2` | native API/checkpoint | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.checkpoint.litter_total_water_kg_m2` | checkpoint | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.checkpoint.litter_liquid_kg_m2` | checkpoint cache | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.checkpoint.litter_ice_kg_m2` | checkpoint cache | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.seed.litter_raw_liquid` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.seed.litter_raw_ice` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.mass_temperature_seed.litter_total_water` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.litter_enthalpy_j_m2` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.checkpoint.litter_enthalpy_j_m2` | checkpoint | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.checkpoint.soil_enthalpy_j_m2` | checkpoint | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.soil_enthalpy_j_m2` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.seed.litter_enthalpy` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.seed.soil_enthalpy` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.litter_temperature_k` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.checkpoint.litter_temperature_k` | checkpoint | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.checkpoint.soil_temperature_k` | checkpoint | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.soil_temperature_k` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.forcing.boundary_temperature` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.mass_temperature_seed.litter_temperature` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.mass_temperature_seed.soil_temperature` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.soil_total_water_kg_m2` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.checkpoint.soil_total_water_kg_m2` | checkpoint | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.seed.soil_total_water` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.mass_temperature_seed.soil_total_water` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.soil_phase.liquid` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.soil_phase.ice` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_pressure` | `native_ground.boundary.pressure_pa` | native API | `Pa` | SC-NATIVEGROUND-001 |
| `native_ground_energy_flux` | `native_ground.forcing.sw_direct_vis_w_m2` | native API | `W m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_energy_flux` | `native_ground.forcing.sw_diffuse_vis_w_m2` | native API | `W m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_energy_flux` | `native_ground.forcing.sw_direct_nir_w_m2` | native API | `W m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_energy_flux` | `native_ground.forcing.sw_diffuse_nir_w_m2` | native API | `W m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_energy_flux` | `native_ground.forcing.lw_down_w_m2` | native API | `W m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_humidity` | `native_ground.forcing.specific_humidity_kg_kg` | native API | `kg kg^-1` | SC-NATIVEGROUND-001 |
| `native_ground_rain_rate` | `native_ground.forcing.rain_kg_m2_s` | native API | `kg m^-2 s^-1` | SC-NATIVEGROUND-001 |
| `native_ground_snow_mass` | `native_ground.forcing.ground_snow_kg_m2` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_wind` | `native_ground.boundary.wind_m_s` | native API | `m s^-1` | SC-NATIVEGROUND-001 |
| `native_ground_positive_geometry` | `native_ground.boundary.reference_height_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_positive_geometry` | `native_ground.boundary.momentum_roughness_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_positive_geometry` | `native_ground.boundary.ground_roughness_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_positive_geometry` | `native_ground.parameters.litter_depth_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_positive_geometry` | `native_ground.parameters.soil_depth_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_positive_geometry` | `native_ground.parameters.soil_suction_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_displacement` | `native_ground.boundary.displacement_m` | native API | `m` | SC-NATIVEGROUND-001 |
| `native_ground_fractions` | `native_ground.boundary.vis_albedo` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_fractions` | `native_ground.boundary.nir_albedo` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_fractions` | `native_ground.boundary.emissivity` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_fractions` | `native_ground.parameters.soil_porosity` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_fractions` | `native_ground.mass_temperature_seed.litter_liquid_fraction_at_freezing` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_pai` | `native_ground.boundary.pai` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_soil_exponent` | `native_ground.parameters.soil_b` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_density` | `native_ground.parameters.litter_dry_density_kg_m3` | native API | `kg m^-3` | SC-NATIVEGROUND-001 |
| `native_ground_specific_heat` | `native_ground.parameters.litter_specific_heat_j_kg_k` | native API | `J kg^-1 K^-1` | SC-NATIVEGROUND-001 |
| `native_ground_volumetric_heat` | `native_ground.parameters.soil_solid_heat_capacity_j_m3_k` | native API | `J m^-3 K^-1` | SC-NATIVEGROUND-001 |
| `native_ground_conductivity` | `native_ground.parameters.soil_solid_k_w_m_k` | native API | `W m^-1 K^-1` | SC-NATIVEGROUND-001 |
| `native_ground_conductivity` | `native_ground.parameters.soil_dry_k_w_m_k` | native API | `W m^-1 K^-1` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.request.start_time_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.checkpoint.last_end_time_s` | serialized checkpoint cursor | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.request.duration_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.trace.dt_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.trace.event_time_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.receipt.capacity_contacts.bracket_lower_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.receipt.capacity_contacts.bracket_upper_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.receipt.capacity_contacts.support_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_contact_mass` | `native_ground.receipt.capacity_contacts.certificate_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_mass` | `native_ground.receipt.capacity_contacts.capacity_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_mass` | `native_ground.receipt.capacity_contacts.initial_mass_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_residual` | `native_ground.receipt.capacity_contacts.residual_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_rate` | `native_ground.receipt.capacity_contacts.rate_kg_m2_s` | native accepted trace | `kg m^-2 s^-1` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.trace.capacity_contact.time_s` | native accepted evidence | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.receipt.capacity_contacts.time_s` | native accepted evidence | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.trace.start_time_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.trace.capacity_contact.bracket_lower_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.trace.capacity_contact.bracket_upper_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_event_time` | `native_ground.trace.capacity_contact.support_s` | native accepted trace | `s` | SC-NATIVEGROUND-001 |
| `native_ground_contact_mass` | `native_ground.trace.capacity_contact.certificate_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_mass` | `native_ground.trace.capacity_contact.capacity_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_mass` | `native_ground.trace.capacity_contact.initial_mass_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_residual` | `native_ground.trace.capacity_contact.residual_kg_m2` | native accepted trace | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_contact_rate` | `native_ground.trace.capacity_contact.rate_kg_m2_s` | native accepted trace | `kg m^-2 s^-1` | SC-NATIVEGROUND-001 |
| `native_ground_numerical_cap` | `native_ground.profile.proposal_cap_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_numerical_mass` | `native_ground.profile.mass_abs` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_numerical_energy` | `native_ground.profile.energy_abs` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_numerical_relative` | `native_ground.profile.relative` | native API | `dimensionless` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.q_sw` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.q_lw` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.sensible` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.top_conduction` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.internal_conduction` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.top_litter_debit` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.top_soil_credit` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.internal_owner_debits` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_receipt_energy` | `native_ground.receipt.internal_receiver_credits` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.vapor_energy_in` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.vapor_energy_out` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.liquid_energy_in` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.liquid_energy_out` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.ice_energy_in` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.ice_energy_out` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.rain_energy_in` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_energy` | `native_ground.receipt.ledger.drain_energy_out` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.liquid_in` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.liquid_out` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.ice_in` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.ice_out` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.melt` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.freeze` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.rain_mass_in` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.drain_mass_out` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.soil_melt` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.soil_freeze` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.day_identity.start_s` | native API identity | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.day_identity.end_s` | native API identity | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.wb14.identity.start_s` | native API identity | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.wb14.identity.end_s` | native API identity | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.root_demand.identity.start_s` | native API identity | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.root_demand.identity.end_s` | native API identity | `s` | SC-NATIVEGROUND-001 |
| `native_ground_hourly_hydraulic_view` | `native_ground.hourly.hydraulic_view.effective_conductivity` | native Direct hourly packet | `m s^-1` | SC-NATIVEGROUND-001 |
| `native_ground_pmet_source_eto` | `native_ground.hourly.root_demand.eto_mm_day` | native PMET hour-24 demand | `mm d^-1` | SC-NATIVEGROUND-001 |
| `native_ground_pmet_source_coefficients` | `native_ground.hourly.root_demand.kcb_adjusted` | native PMET/SWU | dimensionless | SC-NATIVEGROUND-001 |
| `native_ground_pmet_source_coefficients` | `native_ground.hourly.root_demand.rawp` | native PMET/SWU | dimensionless | SC-NATIVEGROUND-001 |
| `native_ground_pmet_source_coefficients` | `native_ground.hourly.root_demand.management_pltol` | native PMET/SWU | dimensionless | SC-NATIVEGROUND-001 |
| `native_ground_pmet_source_lai` | `native_ground.hourly.root_demand.lai` | native PMET/SWU | dimensionless | SC-NATIVEGROUND-001 |
| `native_ground_root_demand_depths` | `native_ground.hourly.root_demand.root_depth_m` | native PMET/SWU | `m` | SC-NATIVEGROUND-001 |
| `native_ground_root_demand_depths` | `native_ground.hourly.root_demand.eu_m` | native PMET/SWU | `m` | SC-NATIVEGROUND-001 |
| `native_ground_hourly_hydraulic_depths` | `native_ground.hourly.hydraulic_view.matric_potential` | native Direct hourly packet | `m` | SC-NATIVEGROUND-001 |
| `native_ground_hourly_hydraulic_depths` | `native_ground.hourly.hydraulic_view.storage_capacity` | native Direct hourly packet | `m` | SC-NATIVEGROUND-001 |
| `native_ground_hourly_hydraulic_depths` | `native_ground.hourly.hydraulic_view.depression_storage_capacity` | native Direct hourly packet | `m` | SC-NATIVEGROUND-001 |

## Constants, unit governance, and calibration

`kappa=.4`, `rho_w=1000`, `rho_i=917`, `g=9.80616`, `k_water=.57`,
`k_ice=2.29`, `Tf=273.15`, `Lf=333600`, `ci=2106`, `cw=4218`, `cpv=1846`,
`cp_air=1004.64`, and sigma are fixed authority constants. Registry rows
`native_ground_litter_mass`, `native_ground_enthalpy`, and
`native_ground_temperature` require typed wrappers; no public legacy publication exists and
`TemperatureKelvin::from_celsius` is the only conversion. LTE is distinct from
per-floor/soil/interface/system closure: mass `1e-9 kg m^-2+1e-8 sum_abs_mass`,
energy `1e-6 J m^-2+1e-8 sum_abs_energy`.

### Constants and parameters with provenance

Primary source custody: `docs/work-packages/20261208-joint-ownership-authority-refreeze-feasibility-001/artifacts/primary-sources/sources.json`.
Source catalog identifies full hashes and retained originals; this contract's
printed equations are normative, not the package prose.

| Family | Units / value | Provenance and parameter class |
|---|---|---|
| Tf, Lf, ci, cw, cpv, Lv(Tf) | K / J kg^-1 / J kg^-1 K^-1; values above | adopted native caloric reference; fixed, distinct from snow calorics |
| rho_w,rho_i,g,k_water,k_ice | kg m^-3 / m s^-2 / W m^-1 K^-1; values above | Niu–Yang/CLM5 soil equations REF-NG-004; fixed |
| sigma,R_air,cp_air | 5.6703744191844294e-8 W m^-2 K^-4, 287.05 J kg^-1 K^-1, 1004.64 J kg^-1 K^-1 | Stefan–Boltzmann/ideal moist-boundary approximation as selected; fixed |
| kappa,.13,.004,1.5e-5 | 1,1,1,m² s^-1 | retained neutral ground conductance REF-NG-003; fixed selection |
| .12,.1,.03 | m³ m^-3, W m^-1 K^-1, W m^-1 K^-1 | Napoly2017 litter storage/conductivity REF-NG-001; fixed selection |
| MK coefficients | units implicit in T in K and output Pa | Murphy–Koop2005 liquid/ice equations REF-NG-002; fixed |
| litter/soil properties, optics, roughness, PAI | declared units/domains above | caller-supplied external configuration, with provenance; no empirical default |
| atmospheric/canopy forcing and initial state | declared units/domains above | caller-supplied boundary/initial condition; assumed fixtures are not observations |
| adaptive/event/inversion/closure tolerances | declared units above | numerical acceptance selection; not physical fitted parameters |

### Unit-governance map

| Surface | Required posture | Conversion / publication |
|---|---|---|
| litter mass, all enthalpy, all absolute temperatures | existing three native registry families; AreaMass/AreaEnergy/TemperatureKelvin | explicit Celsius-to-Kelvin helper only; no implicit legacy aliases |
| remaining external forcing, geometry and material parameters | validated named SI fields; registry additions bind exact API aliases before implementation admission | checked scalar exception only for these compound scientific quantities, with the domains/table above; no unitless reinterpretation |
| private fluxes/intermediates and integrated component receipts | checked finite SI calculations and signed components with exact names/units | raw scalar internal arithmetic; no format publication or hidden scale conversion |
| output state/receipts | same tile basis, typed state plus explicitly unit-labeled component receipts | no legacy output-field/default cutover; a future native-only sink retains signed/gross receipt operands rather than projecting legacy rows |

### Calibration and identifiability readiness

`science_implementation_status=NOT_IMPLEMENTED`,
`calibration_evidence_status=NOT_CALIBRATION_READY`,
`identifiability_status=NOT_ASSESSED`. This package implements a specified
physical model, not a calibration or parameter-identification study. Supplied
material properties/optics can influence the same surface-temperature and flux
observations; their separate identifiability is not established. The observation
operator for a later study must align measured surface/soil temperatures and
phase/mass fluxes to declared area, depth, interval and sensor support. Numerical
agreement cannot validate material values, ecosystem transferability or fit.

| Readiness item | Disposition | Evidence / reason |
|---|---|---|
| parameter meaning, units, domains, source class | specified | tables/equations in this contract; execution values remain assumed |
| observation data and operator validation | NOT RUN | no calibrated dataset claimed in this implementation package |
| objective, error model, parameter inference | NOT RUN | separate future calibration scope; no inferred parameters |
| sensitivity/identifiability and synthetic recovery | NOT ASSESSED | structurally meaningful for coupled properties, but not claimed/required to execute supplied inputs |
| calibration/physical accuracy | NOT_CALIBRATION_READY | numerical reference spread is not empirical accuracy |
| typed guards/real consumer/independent conservation | required before implementation closure | test-vector obligations below and package executed evidence |

### Required real-consumer vectors

| ID | Trigger | Required observable |
|---|---|---|
| NG-V001 | bare PAI=0, positive-PAI external canopy | correct computed flux signs and distinct provider provenance |
| NG-V002 | positive PAI with missing canopy provenance | NG-E-003, no mutation |
| NG-V003 | duplicate interval/provider/area mismatch | NG-E-001, complete batch rollback |
| NG-V004 | two consecutive intervals | second consumes first committed litter AND every soil poststate |
| NG-V005 | unsupported snow/terminal/rain/overflow | ordered typed rejection; no hidden hydrology |
| NG-V006 | evaporation/sublimation and condensation/deposition | own-phase receipts, actual donor enthalpy, independent closure |
| NG-V007 | coarse/fine rejection, zero pools, simultaneous events | canonical event ordering, finite progress, no fallback/clamp |
| NG-V008 | top and internal conduction | full top/half internal resistance, equal/opposite receipts and all-layer CFL |
| NG-V009 | coarse-only boundary crossing while fine remains admissible | estimator support rejection shares budget; no false physical event or missing LTE component |
| NG-V011 | finite candidate thermal excursion in coarse/fine/localization | candidate-mass caloric envelope, bounded halving without events; true boundary exit and all other guards remain hard |
| NG-V012 | cold inverse width succeeds before caloric residual | continue same bisection within96 until BOTH pass; no relaxed residual or fallback |
| NG-V010 | liquid/ice outward withdrawal reaches available phase in either trial | support rejection/rollback, no phase borrowing or false physical event; caloric conversion alone supplies finite physical exhaustion |

### Ordered branch/guard table

| Priority / trigger | Guard class | Failure / postcondition |
|---|---|---|
| 1 terminal payload; 2 positive/resolved snow; 3 rain/unreceived hydrology | unsupported regime | NG-E-003 before mutation |
| 4 invalid dimensions, domain, state or duplicate lineage | invalid input | NG-E-001 before mutation |
| 5 non-neutral/calm or positive PAI without external provenance | unsupported boundary | NG-E-003 before mutation |
| 6 inversion/adaptive/event failure | numerical failure | NG-E-004, entire caller batch unchanged |
| 7 closure/interface mismatch | conservation failure | NG-E-002, entire caller batch unchanged |
| 8 valid snow-free trial | admitted regime | one atomic fine-state commit; next interval consumes it |

## Revision 9: continuous hourly rain capacity and frozen transfer ledger

Status: `APPROVED`; this is canonical scientific authority, not runtime permission.
It preserves the v8 discrete material-event API and `OPENWEPP_NATIVE_GROUND_V1`
profile. V8's rain rejection continues outside the named v9 hourly transaction.
It neither selects C3/ET, snow/terminal material, solid overflow, heave or
expulsion, nor claims a source within-hour thermal chronology or default activation.

### Draft authority, source anchors, and bounded hydraulic adoption

`REF-NG-009A` is the retained Napoly2017 primary PDF, SHA-256
`2a8c14d912651457bf9205a4a963b78dd12f1aa7f243bccb025e4b81ce99716d`,
Appendix A, pp. 1640--1641, equations A2/A3/A11/A12: ground liquid is
`(1-sigma_v) Pr + Dc` (plus an actual melt receipt), litter capacity is
`B=rho_w*.12*dz_l`, and the tipping-bucket excess is an integrated mass, not a
rate to which a second `dt` may be applied. The retained shared `W+I<=B` is the
already-selected native composition, rather than Napoly's ambiguous ice adjustment.
`REF-NG-009B` is CTSM `fdfc03a0abec838ec0b66663a6a2f5e619cd2611`, retained as
`inputs/ctsm-cover/HydrologyNoDrainageMod.F90`, SHA-256
`f97c0cea7efb032b13221dcbf726b6463b884ae0da5d90bf3a6c54306edb521d`, lines
439--480 (the density expression for diagnostic liquid-plus-ice volume and
liquid-potential state).
It does not supply the native frozen-conductivity law or a drain receiver.
This contract, not the package approval or a draft companion, defines the
caloric transport operator below.

The preserved hourly hydraulic law is additionally anchored to baseline
`/workdir/wepp-forest_260430_baseline` commit
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70`:
`watbal_hourly.for:471--545` for hourly source/ingress and percolation order,
and `purk.for:152--188` for the restrictive-bottom conductivity/deep-seepage
branch. The runtime adoption is SC-WATBAL-001 `HPHYS0321` steps 1, 2, and 5,
`INV-WATBAL-106`, and `OBL-WATBAL-P-042`: it retains one mutable hourly layer
vector, current-law `I_GA,h+D_ret,h` ingress, WB18 then final-hour ET/cap/
drainage/lateral/saturation order, and the existing `ksatadj` precedence. V9
does not replace Green--Ampt, the fixed WB14 storage capacity, or the source
percolation equations.

The adopted bounded source view is the existing Direct WB14/hydrology ownership:
`run_r4k_infiltration_depression_span` computes the 24 WB14 bins, and
`run_hourly_hydrology_span/current_hourly_ingress` consumes precisely
`I_GA+D_ret` after verifying the hourly source closure. The v9 transaction must
therefore generate actual floor drainage and its WB14 producer supply before
WB14 binning; it must not first freeze a hydraulic edge plan and then retrofit
thermal drainage. Current source order is R4i liquid input, R4j runon, R4k WB14,
hourly percolation/ET/subsurface, then saturation/runoff. V9 inserts its native
hourly candidate at the R4i--R4k producer boundary and commits the native,
WB14, and later hourly-hydrology candidate together. The receiver is therefore
not a new physical partition: it appends one lineage-qualified native floor-drain
amount to the existing WB14 `hourly_additional_supply_m` source vector, which
WB14 partitions exactly once. Because the current all-day producer calculates
the Green--Ampt cumulative state and earliest excess/depression allocation over
the complete ordered segment sequence, the implementation must retain a
behavior-preserving segmented WB14 receiver state: cumulative GA infiltration,
source-segment cursor, depression-allocation state, completed hourly bins and
their lineage. It may not replace that state with an arbitrary per-hour routing
rule or add raw rain a second time. Whether the existing earliest-allocation
calculation is causal is established by the retained finite recurrence printed
below; implementation must preserve it and verify exact/floating equivalence,
rather than change WB14.

### Draft state, units, aliases, and transaction API

For immutable hourly identity `q=(provider_id,tile_id,area_id,hour_id,start_s,
end_s=start_s+3600 s)`, the candidate requires the persistent litter and soil
prestate, parameter provenance, atmospheric thermal forcing, source rain and
hydraulic receipts, and the actual WB14 producer state. All mass quantities are
`kg m^-2`, all energy quantities `J m^-2`, rates are respectively `kg m^-2 s^-1`
and `J m^-2 s^-1`, temperatures are K, clocks are exact seconds, and all fields
are finite on the same tile-area basis.

| Canonical symbol | Required field / units | Meaning and source lineage |
|---|---|---|
| `m_r,H_r,T_r` | rain mass / supplied energy / K | SC-CLIMATE phase/temperature rain receipt plus native-caloric supplied H; `H_r` is authoritative and `T_r` validates it, never substitutes for it |
| `M_l,W_l,I_l,H_l,B_l` | litter mass, liquid, ice, enthalpy, capacity | persistent native state; `B_l=rho_w*.12*dz_l` and `M_l=W_l+I_l` |
| `M_i,W_i,I_i,H_i,T_i,Cdry_i` | per-soil-layer state / `J m^-2 K^-1` dry capacity | actual caloric state and immutable parameter provenance |
| `A_i,O_i,a_i` | incoming, outgoing, net gross masses / `kg m^-2` | hour totals from the source auxiliary view, `a_i=A_i-O_i` |
| `E^ext_i,E^in_i,E^out_i` | directional energy / `J m^-2` | external supplied H and paired internal liquid-energy ledger |
| `d_rate,m_d,H_d,receiver_id` | drainage rate `kg m^-2 s^-1`, integrated mass / energy / receiver identity | actual liquid-only receipt: `m_d=d_rate*dt`, appended to WB14 source; WB14 alone derives `I_GA+D_ret` and runoff |
| `F_GA,D_ret,Q,cursor` | cumulative GA infiltration, depression retention, excess / `m`; ordered source cursor | persistent WB14 segmented-receiver state; preserves the source chronological partition |
| `M_pool,H_pool,h_pool` | hourly WB14 source-pool mass / energy / `J kg^-1` | lineage-preserving well-mixed caloric ledger alongside the WB14 mass calculation |
| `lambda,delta_lambda` | dimensionless | numerical progress, not a claim about source subhour timing |

Aliases introduced by this amendment are `native_ground.hourly.rain_receipt`,
`native_ground.hourly.hydraulic_view`, `native_ground.hourly.gross_edge`,
`native_ground.hourly.floor_drain_receipt`,
`direct.wb14.hourly_additional_supply_m`, and
`direct.wb14.segmented_receiver_state`, and
`direct.wb14.hourly_caloric_pool`. They are seven unpromoted checked-SI boundary
fields until implementation registers concrete typed aliases and units. The
unit-governance gap is explicit: the existing native registry families cover
mass/energy/time, but these seven runtime aliases do not yet exist and cannot be
silently represented as unitless `f64` API fields.

Normal Direct input construction currently has no native forcing/parameter state:
the existing `NativeGroundRunRequest` atmospheric SW4/LW/q/T, geometry/thermal
parameters, and mass/T or raw-H seeds are campaign-only schema and do not become
production inputs by implication. A later normal lane schema must explicitly
carry those existing typed fields, immutable parameter/initial-state provenance,
and the new supplied `m_r,H_r,T_r` receipt. SC-CLIMATE v24 is adopted only for
phase/temperature rain production; it does not provide native-caloric `H_r`.
Missing `H_r`, a mismatch between its declared caloric basis and the native
reference, or use of air temperature to invent it is `NG-E-001` before mutation.
The only accepted native-liquid basis is
`NATIVEGROUND_LIQUID_V1`, `h_l(T)=Lf+cw*(T-Tf)`. Require `m_r=0 => H_r=0` and,
for `m_r>0`, validate `H_r` against `m_r*h_l(T_r)` using the existing
receipt validity bound `1e-6 + 1e-8*(abs(H_r)+abs(m_r*h_l(T_r))) J m^-2`;
credit the supplied `H_r` unchanged.
An explicitly versioned, independently adopted alternative caloric basis would
need its conversion at this boundary before any native receipt exists; none is
admitted by this revision.

### External supplied-H producer allowance

The non-C3 `SC-PRECIPCALORIC-001#INV-PRECIPCALORIC-001` and
`#INV-PRECIPCALORIC-003` external producer may prepare a sealed prescribed-rain
`(phase,mass,H,donor_temperature,provenance)` receipt for a future native
boundary. This allowance is source preparation only: a receiver credits
supplied signed `H` once and preserves phase/mass; it does not invoke the
producer, infer humidity, recompute `H`, add an atmospheric debit, repartition
precipitation, or authorize Direct/default activation. Only a rain
`NATIVEGROUND_LIQUID_V1` receipt may enter existing native liquid validation.
Dry-snow `EXTERNAL_DRY_SNOW_V1` remains outside liquid validation.
Revision 20 separately admits its discrete end-of-clock material receipt.

The named `begin_native_hourly(q, forcing, state, parameters, wb14_producer)` is
an immutable proposal constructor. It validates exact cursor and all provenance,
builds the native hydraulic view, runs the coupled candidate, invokes the real
transactional segmented WB14 receiver, and yields a single candidate containing
native state, a rebuilt auxiliary view, WB14 producer/outcome, directed receipts
and both cursors. `commit_native_hourly(candidate)` is the only mutation.
Receiver success is not completion unless the final Direct hourly hydrology
transaction consumes that exact WB14 outcome; no detached packet API completes
this contract.

### Auxiliary hydraulic view and rain-capacity operator

Do not project temporary thermal ingress excess into the source hydraulic state.
For its evolving soil auxiliary view at each admitted native state, define `L=W/rho_w`, `Z_mass=I/rho_w`,
and `Z_pore=I/rho_i`; preserve source residual `R0=theta_r*dz` and thresholds
`FC0,UL0` by `R=min(L,R0)`, `s=L-R`, `FC=FC0+R0-R`, and `UL=UL0+R0-R`. Its pore
limit is `phi*dz-Z_pore`. Source frozen-water terms use `Z_mass`, never a
legacy front. Apply the native ice impedance exactly once as
`Theta_ice=10^(-6*thetaI/phi)`, `Ksat_native=Theta_ice*Ksat_unfrozen`, to the
vertical and horizontal auxiliary conductivities only after the ordinary source
conductivity selection. The source-owned day WB14 producer snapshot retains its
fixed conductivity, storage-capacity, and matric-potential inputs over all 24
hours; v9 does not rebuild WB14 conductivity from hourly native state. Before
that snapshot's one native ice application, WB14 first selects `Ke`: default
`Ke=ssc`; if `ksatadj=1`, `solwpv=9001` uses its exponential recovery,
`solwpv>=9002` uses the retained Saxton--Rawls Brooks--Corey relation, and
`solwpv=9003` then applies its positive `lkeff` floor. The rebuilt top-layer
source snapshot feeds that unmodified selection, then native ice applies once as
`Ke_native=Theta_ice*Ke`. This preserves the canonical ordering owned by
SC-RUNOFFPART's WB14 coupling and SC-INFILE-SOIL `D-SOL-005`; the abbreviated
forms here do not supersede those authorities. Evolving auxiliary vertical/
horizontal anisotropy and restrictive-bottom conductivities follow their source
selection and receive the same single native factor. There is no second
impedance, altered `ksatadj` branch, or replacement of its domain guards. Any
thermal pore excess is a no-heave typed failure, never source-state repair.

Let `a` be the complete pre-drain litter mass rate and `b` the complete
pre-drain litter enthalpy rate, including thermal terms and every signed
material contribution. On a capacity branch, drainage rate `d_rate>=0` obeys
`Mdot=a-d_rate` and `Hdot=b-d_rate*h_l(T_l)`. The finite operator is:

| State/guard | Drain and next action |
|---|---|
| `M_l<B_l` | `d_rate=0`; localize the first capacity or caloric phase boundary. |
| `M_l=B_l, a<=0` | `d_rate=0`; inward departure is valid. |
| `M_l=B_l, a>0, H_l>0` | `d_rate=a`, retain `M_l=B_l`, integrate `Hdot=b-a*h_l(T_l)`, and localize `H_l=0`. |
| `M_l=B_l, a>0, H_l<0` | `NG-E-003` solid overflow: no liquid bypass. |
| `M_l=B_l, a>0, H_l=0` | form `j=b-Lf*a`; if `j>=0`, `d_rate=a`, `Hdot=j`; if `j<0`, `NG-E-003` solid overflow. |

The `H_l=0` limit follows by taking equilibrated liquid support
`W*=b*h/Lf` against excess `a*h`: admissibility is `j>=0`. Compute `j` as
nonmaterial heat plus every signed material rate times `(h_donor-Lf)`, which
keeps Tf-rain contribution exactly zero without subtracting large totals. The
finite trial is first formed as `M*=M_l+a*h` and `H*=H_l+b*h`, then equilibrated
under the existing caloric inversion. Its finite overflow is
`D=max(M*-B_l,0)`, `D_l=min(W*,D)`, and `D_i=D-D_l`: liquid is removed first;
positive `D_i` is the unsupported solid-overflow guard. The branch table is the
continuous active-capacity limit of this exact finite operator, not a separate
rain law.
At an accepted fine stage its drain receipt is `(q, m_d, H_d, receiver_id,
producer_lineage)`, where `m_d=integral(d_rate dt)` and
`H_d=integral(d_rate*h_l(T_l(lambda)) dt)` over that same accepted stage. The
litter debits exactly that `m_d,H_d`; no endpoint temperature shorthand is
permitted. Stage sums are the hourly receipt and use the existing native
mass/energy closure tolerances. It appends once to the existing WB14 source
vector as `m_d/rho_w` metres; WB14 alone partitions infiltration, depression
retention, and runoff.

### Frozen-transfer finite operator, numerical admission, and closure

After capacity has supplied the actual WB14 producer increment, WB14 computes
the hour's ordinary outcome. The source hydraulic execution then supplies an
ordered immutable gross-edge plan for the *same* hour. It is not advanced before
the capacity/WB14 result. For edge `e`, exact progress is `m_e(lambda)=lambda m_e`.
For each native soil owner, `M_i(lambda)=M_i0+lambda(A_i-O_i)` exactly, where
`A_i` and `O_i` include all gross in/out edges. At every stage,

`dH_i/dlambda = E^ext_i + sum_internal_in m_e*h_l(T_donor(lambda)) - sum_out m_e*h_l(T_i(lambda))`.

External energy is its supplied `H`, not reconstructed from a diagnostic
temperature. An internal edge debits its donor and credits its receiver by the
same evolving-donor integral. Re-invert actual `M/H` to `W/I/T` at each stage;
use raw `W_i+delta_lambda*a_i` and raw ice before phase projection, then validate
finite calorics, liquid availability, pore capacity and no-heave. Gross melt and
freeze are only the fine-path projected-minus-raw quantities.

Use the existing coarse-full/fine-two-half Euler step-doubling controller, not a
new solver. At every Euler stage,
`delta_lambda <= min(1-lambda, 900/3600, min_{O_i>0} Cdry_i/(cw*O_i))`; the last
term preserves nonnegative diagonal Euler derivative because caloric capacity is
at least `Cdry_i`. If `O_i>A_i`, require
`delta_lambda*(O_i-A_i)<=W_i` at that stage, including both fine stages. Gross
`O_i*delta_lambda<=W_i` is prohibited because a simultaneous incoming edge may
finance throughflow. Thermal conduction retains its existing CFL separately;
transport introduces no conduction CFL. LTE retains the practical profile:
mass absolute `1e-3 kg m^-2`, energy absolute `1 J m^-2`, relative `1e-2`, now
over every soil `M/W/I/H`, litter, and cumulative directional energy receipt.

A coarse domain excursion requests the existing fine/refinement/localization
path; it is not physical infeasibility. A true outward physical boundary with no
admissible continuation is typed `NG-E-003` plan infeasible; exhaustion of the
existing numerical search is `NG-E-004`. No edge amount may be trimmed, no ice
exported, no pore space created, and no clamp/fallback introduced. Close each
directed mass and energy edge, litter, every soil store, system, WB14 source
closure, and receiver once. Any receiver, phase, closure, or later Direct-hour
failure restores all candidates and advances neither physical cursor.

For the segmented WB14 receiver, let `x_h>=0` be chronological pre-depression
excess and `C_0=B_dep` be its fixed depression capacity. Preserve
`r_h=min(x_h,C_h)`, `C_(h+1)=C_h-r_h`, and `q_h=x_h-r_h`. Induction gives
`sum_h r_h=min(sum_h x_h,B_dep)` with the same earliest-bin allocation as the
existing all-day `remove_depth_from_bins_earliest` calculation. Green--Ampt also
carries its cumulative `F_GA` and fixed `storage_capacity_m`, so identical
ordered source segments give the same GA result by induction. The native route
always uses the already-adopted hourly supply basis when a floor receipt exists:
the native-hydraulic WB14 local-rain hyetograph is empty and the captured ground
receipt is its one source, while the independent erosivity surface retains the
raw-rain hyetograph and is not augmented by native ground supply. Alongside that mass source, form the source-hour
well-mixed caloric pool `M_pool=sum receipt_m`, `H_pool=sum receipt_H`, and
`h_pool=H_pool/M_pool`; every receipt retains its source lineage. `M_pool=0`
requires `H_pool=0`. WB14's actual chronological mass partition gives
`I_GA,D_ret,Q`, and the paired energetic partition is exactly
`H_IGA=rho_w*I_GA*h_pool`, `H_Dret=rho_w*D_ret*h_pool`, and
`H_Q=rho_w*Q*h_pool`. Thus
`H_IGA+H_Dret+H_Q=H_pool`; `E^ext_top=H_IGA+H_Dret` is the actual soil ingress,
and `H_Q` is the same-hour domain export, not unaccounted heat. The litter debit,
pool credit, WB14 input, ingress credit and runoff export all close independently
with the existing native receipt/closure tolerances. Implementation must retain
an exact-arithmetic induction witness and floating regression against the all-day
producer; a mismatch is `NG-E-002`, not a new routing law.

### Ordered guards, invariants, and required vectors

| Priority | Guard / result | Postcondition |
|---|---|---|
| 1 | missing/mismatched hour, provider/tile/area, duplicate receipt, nonfinite or invalid units/provenance: `NG-E-001` | no candidate or mutation |
| 2 | snow, terminal packet, solid overflow, no-heave, unreceived drain, or unsupported source branch: `NG-E-003` | no WB14/hydrology mutation |
| 3 | capacity then thermal/phase operator, before source hydraulic plan; failed coarse refines | no frozen premature source plan |
| 4 | exhausted numerical/localization/inversion search: `NG-E-004` | atomic rollback |
| 5 | directed/store/WB14/Direct-hour closure mismatch or late receiver failure: `NG-E-002` | atomic rollback of native and Direct candidates |
| 6 | only a valid final Direct-hour consumer transaction | commit once; exact physical hour cursor advance |

| ID | Binding | Guard / required vector |
|---|---|---|
| `INV-NATIVEGROUND-008` | rain/drainage has one caloric receipt and one actual WB14 receiver | below/exact capacity, warm-rain H, sustained drain, raw-rain duplicate, no receiver and late callback rollback |
| `INV-NATIVEGROUND-009` | frozen source edges retain gross mass and evolving-donor energy | opposing edges/net-zero mass but nonzero gross H, unequal-T edge, exact debit/credit reconstruction |
| `INV-NATIVEGROUND-010` | incoming-financed transfer is valid; phase/pore/no-heave failures remain atomic | `M=100,A=O=1` warm analytic witness, varying-M warm, out-only constant-T, tiny-W throughflow, frozen withdrawal, coarse excursion versus true infeasible |
| `INV-NATIVEGROUND-011` | one source hour has one physical cursor, and numerical lambda is not a source subhour chronology | `delta_lambda<=900/3600`, replay exact gross totals, forcing/hour boundary and late Direct-hour failure rollback |

For common liquid caloric inputs only, the warm witness is
`T(1)=T_in+(T0-T_in)exp[-cw*m/(Cdry+cw*M)]`; it bounds temperature between
common-liquid inputs. A donor-temperature diagnostic never replaces actual H.
Required regression vectors additionally include: (a) `solwpv=9003`,
`ssc=1e-5`, `sat_frac=1`, `Theta_ice=.01`, and canonical
`lkeff=1.8 mm h^-1 (=5e-7 m s^-1)`, which selects the floor first and therefore
gives `Ke_native=1e-7`, not `5e-7`; (b) one drained `kg m^-2` at constant drain
rate with linearly time-evolving `T_l=273.15..283.15 K`, whose fine-stage integral is
`354690 J m^-2`, not either endpoint `333600` or `375780`; (c) a `1 kg m^-2`,
`375780 J m^-2` pool split half to ingress and half to Q, yielding `187890 J m^-2`
to each, with the `kg m^-2` to m (`/rho_w`) mass conversion and equal energy
closure; (d) two one-hour wet source segments, each with at least `.036 m`
source and total fixed storage capacity at least `.072 m`, with `psi=0`,
`K1=1e-5`, `K2=1e-7`, for which fixed-day K is distinguished from the prohibited
varying-K result `0.03636 m` against fixed-K reference values `0.072 m` and
`0.00072 m`; and (e) native
hydraulic empty-local-rain/captured-ground supply alongside unchanged raw-rain
erosivity, proving no duplicate rain ingress.

### Draft gaps and promotability

Independent QA and correctness review accepted this v9 authority and its
source/first-law/operator reconstruction. It is the contract-first prerequisite
for tests and code. Runtime and default/release acceptance remain HOLD pending concrete runner/day forcing
and parameter provenance (there are currently no native fields in
`DirectPublicationDayInput`/`DirectLaneFrame`), typed alias/unit registration,
contract-derived vectors, exact/floating segmented-WB14 equivalence, real Direct
hourly integration, and the package's runtime qualification. This introduces no
unresolved saturated-throughflow physical partition: existing WB14 retains that
partition after consuming one source supply.

## Revision 10: event-resolved hourly capacity stage

Status: `APPROVED` / `ACTIVE`, 2026-12-10. Primary correctness acceptance is
recorded at contract SHA-256
`b3a5681d6fdf7eda2b8753b0ecb013c2440e6982f32570f77972f367787b2451`; final QA
acceptance, including the counter-scope clarification, is recorded at
`e25b7d2c63a5ecced183b32b2e64417da77bbe00427696248c2ec4ba69ea4c01`. This is
a bounded numerical amendment to the
v9 real-receiver hourly capacity transaction only. It preserves v9's physical
rain/capacity law, its supplied-enthalpy ownership, its frozen-transfer method,
and `OPENWEPP_NATIVE_GROUND_V1`'s coarse-full/fine-two-half Euler controller,
proposal cap, LTE tolerances, 64-consecutive-proposal-rejection limit and 1e-9 s
controller minimum.
It does not alter the public v8 rain-free entry, which retains its existing
rain rejection and behavior. No new physical method, solver family, tolerance,
fallback, finite bucket, endpoint clamp, or Direct/default authorization is
introduced.

### Canonical capacity state and cache migration

The hourly litter owner persists canonical `(M_l,H_l,capacity_flag)` across
accepted stages, hours, day candidates, rollback and restart; `capacity_flag`
is either `Free` or `CapacityActive`. `W_l,I_l,T_l` are caloric projection
caches, never the authoritative mass source after migration. A legacy seed maps
once to `M_l=fl(W_l+I_l)` after validating the legacy caloric state. If its
represented source mass is exactly `B_l`, initialize `CapacityActive`; otherwise
initialize `Free`. No epsilon, cache repair, or later reconstruction of `M_l`
from `W_l+I_l` is allowed.

For each accepted/replayed stage, canonical `(M_l,H_l,capacity_flag)` projects
to caches by the existing caloric inverse: at `H_l=0`, `W_l=H_l/Lf=0` and
`I_l=fl(M_l-W_l)`; at `H_l=Lf*M_l`, use the explicit endpoint; cold gives
`W_l=0,I_l=M_l`; warm gives `W_l=M_l,I_l=0`; mixed equilibrated states use the
same inverse. The outward cache certificate is
`|fl(fl(W_l+I_l)-M_l)| <= E_cache`, where
`gamma_4=up_div(4u,1-4u)` (the dyadic denominator is exact) and
`E_cache=up_add(up_mul(gamma_4,abs(M_l)),up_mul(4,eta_m))`; `u=2^-53` and
`eta_m=2^-1074 kg m^-2` under binary64 nearest gradual-underflow arithmetic.
A certificate failure is NG-E-004, not phase clipping or cache mass repair.
Existing dry-heat calorics remain unchanged.

### Event-resolved Euler map

This supersedes the earlier literal-unsplit-Euler/localize-before-LTE wording
only for a received-capacity hit and the `CapacityActive,H_l=0` constrained
root. All other caloric/phase events, infeasible priorities and outer
localization retain their prior order; equilibrium remains first at a coincident
root. It is an explicit numerical-boundary amendment, not an implication of
v9's physical approval.

Arithmetic is binary64 nearest-ties-even with gradual underflow; FTZ is
unsupported. For the certificate only, `fl` means one specified binary64
operation with no reassociation, implicit contraction or FMA. `up_add`,
`up_mul`, and `up_div` are `next_up(fl(x+y))`, `next_up(fl(x*y))`, and
`next_up(fl(x/y))`; lower bounds use `next_down` and `max(0,.)` only for a
known-nonnegative interval lower bound. Fixed associations are binding:
`S=up_add(up_add(abs(B_l),abs(M_l)),abs(p))` and
`gamma_8=up_div(8u,1-8u)`; each E term is accumulated left-to-right with the
corresponding upward operation, and the dyadic gamma denominators are evaluated
exactly. Centered rain H is multiply-then-subtract, never FMA.

At a `Free` stage, attempt this map only when finite `B_l` and `a` are strictly
positive and `g0=fl(B_l-M_l)` is strictly positive; a chosen tau must likewise
be finite, strictly positive and representably advancing. Other inputs retain
their existing finite/nonnegative/signed domain requirements. Let
`gL=max(0,next_down(g0))`, `gU=next_up(g0)`,
`tL=max(0,next_down(fl(gL/a)))`, and `tU=next_up(fl(gU/a))`.
For proposed support `s`: `tU<s` is an interior physical hit and chooses
`tau=fl(g0/a)`; `tL>s` is outside; otherwise the endpoint is ambiguous and
chooses `tau=s`. At a chosen root form `p=fl(tau*a)` and
`r=fl(fl(B_l-M_l)-p)`, with the outward bound

```text
E = up_add(up_add(up_mul(gamma_8,S),up_mul(8,eta_m)),
           up_mul(up_mul(8,abs(a)),eta_t))
eta_t = 2^-1074 s
require |r| <= E
```

Its comparison is outward.

The certificate covers the real residual through rounded canonical mass, gap,
product and time; it never authorizes a balancing receipt or cache correction.
Overflow/nonrepresentable progress/certificate failure is a numerical support
rejection. For an interior hit, integrate every physical operand through tau,
construct canonical `M_l=B_l`, retain integrated `H_l`, refresh all rates and
caches, then apply the v9 `CapacityActive` remainder. An internal piece may be
below 1e-9 s only if it representably advances; the controller proposal minimum
is unchanged.

When `tL>s`, compute ordinary `Mnew=fl(M_l+fl(s*a))`. If `Mnew<B_l`, remain
`Free`; if `Mnew==B_l`, preserve computed M unchanged, set `CapacityActive`,
and retain numerical-boundary-contact evidence `(time, root bracket, r, E,
operands)` without a physical LitterCapacity identity. If `Mnew>B_l` or the
endpoint certificate fails, reject numerical support. This is distinct from an
interior physical entry even if the frozen real root lies far beyond 1e-6 s.
Only accepted fine paths retain contact evidence; receipts are otherwise the
ordinary unsplit result and the next piece refreshes from canonical `M_l=B_l`.

Construct canonical `M_l=B_l` at the certified event, retain its integrated
`H_l`, refresh every flux/cache from that state, then apply the v9
`CapacityActive` remainder. In `CapacityActive`, mass remains directly `B_l`;
an inward `a<0` leaves it as `Free` from `B_l`. The existing v9 `H_l>0`,
`H_l=0` and `H_l<0` drain/solid-overflow branches apply unchanged, including
the authoritative centered rain energy
`(H_r-fl(Lf*m_r))/3600` at the freezing limit. Earlier caloric/phase constraints
retain priority over capacity. No event is committed merely by a coarse result.

For `CapacityActive,H_l>0`, finite negative active enthalpy tendency `c` uses
`q=-c`, `h0=fl(H_l)`, `hL=max(0,next_down(h0))`, `hU=next_up(h0)`,
`tL=max(0,next_down(fl(hL/q)))`, and `tU=next_up(fl(hU/q))`; the same
below/equal/above support membership selects its strictly positive representable
root. At a chosen root pin `H_l=0` only after
`|fl(fl(H_l)+fl(t*c))| <= E_H`, where
`S_H=up_add(abs(H_l),abs(fl(t*c)))` and
`E_H=up_add(up_add(up_mul(gamma_8,S_H),up_mul(8,eta_energy)),
up_mul(up_mul(8,abs(c)),eta_t))`; `eta_energy=2^-1074 J m^-2` and the same
fixed outward associations apply.
Refresh `j` and then the remainder. Ordinary uncancelled energy closure remains
mandatory. This H=0 certificate is a numerical extension reviewed with v10,
not an unreviewed v9 physical-law inference.

Coarse uses this identical event-resolved map over `h`; fine uses it separately
over two chronological `h/2` supports from the same immutable prestate. There
is no coarse borrowing, fine replacement, or cross-trajectory event reuse.
Only complete fine pieces own event identities, receipts, drain ledgers and
closures; their sums enter existing LTE (including drain mass/energy) and only
the accepted fine trajectory can commit. Each call
`Eevent(start, requested_duration)` owns a private `piece_count=0`: coarse h is
one call, fine first h/2 one call, and fine second h/2 a separate call. Every
positive-duration Euler piece increments its call's count exactly once,
including capacity/H0 pieces and active-to-free-to-reentry pieces; a
zero-duration domain classification neither consumes a piece nor permits a
nonprogress loop. The 64th piece that completes its requested interval succeeds;
a required 65th piece is a support rejection. Each retry/localization probe is a
fresh call with count zero; the outer localizer's existing iteration bound is
unchanged. There is no global cumulative counter and no coarse/fine sharing.
Re-evaluate CFL at each internal piece; a chosen piece above fresh CFL, a
piece-limit/certificate failure, or support failure rejects the whole proposal
and increments the unchanged 64-consecutive-proposal rejection counter once,
regardless of the failing map or piece. An accepted fine proposal resets that
counter; no hidden CFL substep exists. Fine owns physical classification; coarse-only
infeasibility is scratch rejection, and an earlier phase event cannot be
suppressed by a later failure. Rejected/localized trials commit no state,
receipt, identity, cursor, drain, or contact evidence.

Required vectors include: `B=1.2`, `M0=.973`, `a=.00037 kg m^-2 s^-1`,
duration 3600 s, hit `613.5135135 s`, rain `1.332 kg m^-2`, drain `1.105 kg
m^-2`, `H_final=Lf*1.2`, and `H_drain=Lf*1.105` under *all-liquid*
`H0=Lf*.973`, rain `H=Lf*1.332`, all-liquid soil at Tf and zero Q/vapor; one
calendar entry; roots below/equal/above endpoint; hits in either fine half;
fresh CFL in coarse/either fine half; active-H0 j-positive/j-negative;
piece-limit and proposal-rejection limit; legal varying proposals/vapor/T; and
coarse-only scratch versus true fine boundary. Migration/cache-certificate,
restart and rollback vectors include phase-cache sum unequal to canonical M and
must distinguish numerical contact from physical capacity entry. Counter vectors
must prove owner/reset isolation, 64th-piece completion and 65th-piece rejection.
These augment, not replace, v9's active-capacity, caloric receipt, closure and
rollback vectors.

This derived numerical amendment is independently accepted by the named v9 QA
and correctness reviewers. The acceptance promotes v10 authority only;
dependent event code and default activation remain unauthorized here.

## Revision 11: variable-mass transport boundary classification

Status: APPROVED / ACTIVE. Independent primary correctness accepted the numerical
policy at SHA-256 `7acf20790ebd2b2221b4f7aae8f6e3daf1a797af778db90cf2427bc5d0f618d5`;
independent QA accepted the fully specified witness correction at SHA-256
`848f0a57737fefeb857520d29772bcf2bfd5d58fbb67fe0eae272e82141d11c6`.
These are authority reviews, not implementation or default activation acceptance.
This clarifies the already owner-authorized v9
hourly transport method. All v9/v10 physical laws, fixed gross edges, practical
profile, fine-only ownership and atomic rollback remain unchanged. It introduces
no solver, fallback, normalization, tolerance, or physical-hour subdivision.

### Typed stage outcomes and physical boundary evidence

Transport uses distinct `Complete`, `Support`, `BoundaryLimited`, and `Guard`
outcomes. A finite candidate raw-liquid/thermal/pore excursion is support or
boundary evidence, not proof that the whole plan is infeasible. Boundary evidence
retains the valid chronological prefix, layer, boundary identity and signed
crossing bracket. Evaluate all available owner arithmetic before returning soft
support so it cannot hide another owner's nonfinite or invalid arithmetic.
Inputs/provenance remain NG-E-001; nonfinite arithmetic and failure of an inverse
inside its admitted bracket remain NG-E-004, and closure failures remain NG-E-002.
None is erased into generic support. A coarse-only finite excursion is scratch;
it cannot publish events or establish physical infeasibility.

Fine boundary crossings retain the existing immutable replay/localization
pattern, with bracket width `1e-6/3600` in lambda (the existing 1e-6 physical-second
localization width). This width is a time uncertainty, never a state projection.
Only admitted endpoints can continue; a later failure cannot suppress an earlier
fine event. A true outward boundary with no admitted continuation is NG-E-003;
unresolved refinement/localization exhaustion is NG-E-004. Neither minimum
support nor a failed finite trial proves a physical boundary.

### Changing-mass outward derivatives

Write `a=dM/dlambda`, `b=dH/dlambda`, `h_i=ci*(T-Tf)`,
`h_l=Lf+cw*(T-Tf)` and `Delta_h=h_l-h_i`. Derivatives below are from the printed
caloric law, evaluated with the same current state and frozen gross edges:

- All liquid: `H_M=h_l`, `H_T=Cdry+cw*M`, `T'=(b-h_l*a)/H_T`, `W'=a`.
- Ice-bearing branch: `W_T=W*Tf/[B*T*(Tf-T)]`,
  `H_M=h_i`, `H_T=Cdry+ci*M+(cw-ci)*W+Delta_h*W_T`,
  `T'=(b-h_i*a)/H_T`, `W'=W_T*T'`.
- Pore volume: `V=W/1000+(M-W)/917`,
  `V'=a/917+(1/1000-1/917)*W'`.

At a caloric kink use the outgoing one-sided branch determined by the same
physical tendency; no finite-difference slope or epsilon-selected branch is
admitted. A zero derivative supplies no independent continuation or rejection
proof. At an admitted lower/upper temperature boundary the outward tests are
`b-H_min'(M)*a<0` / `b-H_max'(M)*a>0`; `H_M` is taken at that boundary on its
outgoing branch. At full pore volume `V'>0` is outward; at zero liquid,
`O>A` is outward. These replace the earlier fixed-soil-mass Hdot-only rule only
inside the v9 variable-mass transport operator. Every derivative operand must be
finite, with `H_T>0`; otherwise preserve a hard numerical guard.

Out-only frozen withdrawal can cool soil while melting ice. In particular,
`T'=-O*Delta_h/H_T<0` and
`I'=-O*[Cdry+ci*M+(cw-ci)*W]/H_T<0`. Consequently `O_remaining>W_current` is NOT
a whole-plan infeasibility predicate. The v9 per-Euler-stage net-liquid support
constraint still applies, including the second fine stage.

### Optional sufficient rejection against the canonical computed domain

For a layer with no incoming edges and no nonmaterial heat during this transport
operator, any supported remaining withdrawal obeys
`H_end <= H_current-O_remaining*h_l(250)` and must also obey
`H_end >= H_min(M_end)`. Here `M_end` is the existing canonical affine final mass
from the immutable hour origin and gross plan. Negative affine final mass is an
immediate plan-domain failure. A strict disjoint energy bound is a sufficient
NG-E-003 canonical-domain rejection. Overlap or equality is inconclusive and
continues through the unchanged controller; incoming-financed layers bypass it.

This comparison explicitly uses the SAME canonical computed
`soil_enthalpy_bounds(M_end).lower` as ordinary stage admission. It does not claim
an enclosure of the exact real-valued transcendental freezing curve. Its directed
rounding conservatism applies to the withdrawal expression against that computed
domain. Use binary64 nearest-ties-even, gradual underflow, and no contraction:
`down(x op y)=next_down(fl(x op y))`, `up(x op y)=next_up(fl(x op y))`.
The outgoing bound must start from the individual immutable gross edge masses,
not an ordinarily rounded aggregate. In frozen plan order initialize `OL=0` and
for each outgoing edge mass `m_e>=0` set `OL=max(0,down(OL+m_e))`. This directed
sum is a lower bound on the exact sum of the represented source masses. For
nonnegative remaining progress, let
`rL=max(0,down(1-lambda))`, `oL=max(0,down(rL*OL))`,
`dtL=down(250-Tf)`, `hlL=down(Lf+down(cw*dtL))`,
`withdrawalL=down(oL*hlL)`, and `Hupper=up(H_current-withdrawalL)`.
Require every input operand, every nearest-rounded `fl` result BEFORE applying
`next_up`/`next_down`, and every directed intermediate to be finite, including
each `OL` addition, product and H subtraction; require `hlL>0`. A nonfinite
nearest-rounded result is a hard NG-E-004 guard even if next_down of positive
infinity would produce finite MAX. Reject only
`Hupper < canonical_computed_H_min(M_end)`. There is no epsilon, minimum-step
inference, or inverse-residual tolerance in this comparison. This is a sufficient
optional admission predicate, not a replacement trajectory or solver fallback.

### Required discriminating evidence

Retain the v9 vectors and add the following fully specified out-only witness:
`M0=20 kg m^-2`, `T0=260 K`, `dz=0.2 m`, `phi=0.45`,
`c_solid=2e6 J m^-3 K^-1`, `psi_sat=0.2 m`, `B=4`, no incoming edges and one
outgoing edge of `15 kg m^-2`. Initialize `(W0,I0,H0)` by the canonical
`soil_phase(T0,M0,parameters)` caloric projection (not an independently rounded
H fixture), with the retained Tf/Lf/ci/cw constants. At `lambda=0`, evaluate the
printed directed withdrawal expression and canonical affine `M_end=5 kg m^-2`:
require `Hupper < soil_enthalpy_bounds(M_end).lower`, a gap approximately
`214983 J m^-2`, and NG-E-003 without state/cursor mutation. Use otherwise
identical `out=10 kg m^-2` as a feasible ice-bearing control whose outflow exceeds
initial liquid; the out-only bound must not reject it. Also require equality and
adjacent representable withdrawal-expression bounds, overflowing finite inputs
that remain hard NG-E-004 before directed rounding, and multiple outgoing
edges with adverse ordinary-sum rounding; incoming-financed bypass;
full-pore outward versus inward departure; caloric-kink outgoing selection in
both directions and zero/tangent inconclusive behavior; upper-temperature
variable-mass outward/inward classification; coarse-only excursion versus actual
fine boundary; nonfinite arithmetic or admitted-bracket inverse failure surviving
another owner's support rejection; and nonzero fine melt/freeze with separate
layer, phase and system closure. Directional-energy LTE compares previously
accepted cumulative receipts plus each candidate's increment, never increments
alone. Source caloric admission must reject nonfinite expected H and tolerance
operands before candidate construction.

## Revision 12: transport crossing evidence and sufficient pore-domain rejection

Status: APPROVED / ACTIVE. Independent primary correctness and QA accepted
the final policy/vector source at SHA-256
`97762e13117015ef955d292dc63153fd9a9b97c13f3af79e05c63aef7bd94896`.
This is authority acceptance, not implementation or default activation.
Static [INFERENCE]: this clarifies the v11
boundary-evidence obligations and derives a necessary consequence of the v9
no-heave pore law. It changes no physical transfer, phase law, solver, profile,
acceptance tolerance, or state. The owner's approved transport development and
independent-review scope applies; dependent v12 implementation is now admitted
subject to its separate code, workflow and independent acceptance obligations.

### Interior evidence is not boundary membership

Retain finite candidate excursions with owner/layer, boundary identity, admitted
stage start, offset within the fine proposal, completed prefix state/integrals,
and signed endpoint operands. Positive-inside margins are:

- raw liquid: `W_start + delta_lambda*(A-O)` (numerical support only, not an
  equilibrium-zero event);
- lower thermal: `H-H_min(M)`;
- upper thermal: `H_max(M)-H`;
- full pore: `Vcap-(W/1000+I/917)` after admissible caloric inversion.

A finite violating candidate is evidence, never an admitted state. Complete all
available owner arithmetic before soft disposition; nonfinite arithmetic and
admitted-bracket inverse failure retain their hard guards. A failed first fine
half cannot seed the second. A failed second half retains the completed first
half and its chronological offset. Keep earlier observed crossing evidence with
later hard failure without publishing either. Coarse evidence remains scratch.
Use one checked immutable view of the fixed per-layer incoming/outgoing/net mass
rates for affine mass, support, derivatives and plan-domain checks; the optional
energy proof still sums individual outgoing edges in its specified directed order.

For each observed physical key, replay both equal fine halves afresh from the
same immutable accepted proposal start. Retain the valid left prefix and finite
violating right residual for that SAME layer/boundary; arbitrary soft failure
cannot replace a signed right endpoint. Competing earlier crossings must be
retained and selected chronologically, not by layer iteration order. A complete
admissible replay can advance the left endpoint. Revalidate keys/signs when the
support changes because the second-half donor trajectory also changes. Raw-liquid
support returns to ordinary refinement. At most 64 localization iterations and
width `1e-6/3600` in lambda retain the existing controller bounds.

That width proves only time uncertainty. An interior-left/violating-right bracket
alone does not prove an actually admitted boundary or an infeasible physical
plan. Without sufficient domain evidence, unresolved refinement/localization
remains NG-E-004. Minimum support, iteration exhaustion or an outward derivative
evaluated at a substituted boundary state cannot become NG-E-003. No state is
snapped to a surface. Existing sufficient NG-E-003 cases remain: negative affine
final mass, v11 strict disjoint energy proof, or an actually admitted boundary
with the prescribed strictly outward tendency. The final-pore consequence below
adds a sufficient domain proof, not a continuation or alternative trajectory.

### Thermal membership uses conserved-variable domain endpoints

Exact equality of the stored conserved `H` to the canonical computed
`soil_enthalpy_bounds(M).lower` or `.upper` establishes membership in that
computed thermal domain. An approximate inverse-temperature cache need not have
identical bits to 250 or 320 K. Only after this equality is established, evaluate
the boundary phase/derivative at the corresponding canonical temperature with
the same M and frozen plan. Use the outgoing one-sided branch from v11, including
all-liquid states below Tf. This diagnostic does not overwrite the state's T,
M, H or phase caches. For a strictly interior H, the same diagnostic establishes
no boundary membership. Zero/tangent remains inconclusive.

### Necessary final-mass pore-domain proof

From v9's nonnegative phase partition and no-heave law,
`V = M/1000 + I*(1/917-1/1000) >= M/1000`. Therefore a final mass provably greater
than the maximum all-liquid pore mass cannot complete the fixed plan in ANY
phase partition. This uses the canonical computed affine `M_end` already owned
by the transport method; it makes no exact-real-sum claim about gross edges.

Define `Vcap=fl(phi*dz)` using the same represented geometry as ordinary stage
admission. With the v11 binary64 nearest/no-contraction and directed conventions,
compute `M_low=max(0,down(M_end))`, `V_up=up(Vcap)`,
`C_up=up(fl(1000*V_up))`. Negative final mass is handled by its existing guard
before this calculation. Require every input, nearest-rounded product BEFORE
next_up/down, and directed result to be finite; otherwise NG-E-004. The extra
outward rounding intentionally leaves a conservative overlap region. Reject
only `M_low>C_up`, with NG-E-003. Equality or overlapping bounds is inconclusive
and proceeds through the unchanged controller. No state or edge amount is
trimmed and no failed candidate is committed. This is a sufficient consequence
of the canonical pore law, not a calibrated tolerance or a general feasibility
solver.

### Discriminating evidence

Use warm all-liquid M0=89 kg/m2, dz=0.2 m, phi=0.45, T0=280 K, and supplied
same-temperature ingress1.3 kg/m2: M_end=90.3 exceeds the approximately90 kg/m2
all-liquid capacity and must reject atomically with NG-E-003. The corresponding
ingress1.0 final-capacity control must not be rejected by this conservative
precheck. Exercise adjacent representable bounds, zero/tangent inconclusiveness,
and nonfinite NEAREST arithmetic before directed rounding. Keep calorically
valid public-controller cases distinct from direct arithmetic-unit probes.

At production support <=0.25, retain first-half and second-half physical crossing
prefixes and signed same-key brackets, including competing owners and later hard
arithmetic. Coarse-only finite excursions cannot publish physical events. A
strictly interior state with an outward substituted-boundary diagnostic must not
become NG-E-003. Exact computed thermal endpoint membership must work despite an
approximate inverse-temperature cache. An unresolved interior bracket returns
NG-E-004; it is not a waiver of the signed evidence/chronology requirements.

### Reproducible v12 vector definitions

These are synthetic contract controls, not calibration data. Unless overridden,
every soil layer has dz=0.2 m, phi=0.45, c_solid=2e6 J/m3/K, psi_sat=0.2 m,
B=4, k_solid=2.5 W/m/K and k_dry=0.2 W/m/K. Litter is dry at Tf with M=H=0,
depth0.02 m, dry density100 kg/m3 and specific heat1500 J/kg/K. Construct soil
H and W/I with canonical `soil_phase(T,M)`; retain caloric consistency. External
liquid mass m at Tin supplies exactly `m*(Lf+cw*(Tin-Tf))`. Use distinct nonempty
lineage strings and the listed edge order, lambda0, proposal0.25 and equal0.125
fine halves. Unlisted edges are absent. Masses/rates are kg/m2 per full lambda.

- **Pore proof/equality:** one layer M89,T280, ingress1.3 at280; control changes
  ingress to1.0. Rejecting bounds are approximately90.29999999999998 versus
  90.00000000000004; equality control M_low is89.99999999999999. Assert actual
  directed expressions and strict classification, not printed approximations
  as a tolerance. Input state remains unchanged on rejection.
- **Successful thermal-localization family:** M20, constant mass, ordered
  ingress200 at320 then egress200. Supplied ingress H is
  `200*(Lf+cw*(320-Tf))+0.2 J/m2`; this small explicit excess is inside the
  existing caloric receipt allowance (approximately2.12 J/m2) and must be
  retained. Initialize canonical H at `T=320-delta`, then use its canonical
  inverse T cache. The hydraulic net rate is0, pore capacity remains satisfied,
  and `Cdry/(cw*O)` is approximately0.2608, above the0.25 proposal cap.
  At exact computed H_max membership the outward b is approximately+0.2 J/m2
  per lambda; there is no state snapping or altered input caloric tolerance.
- **First-half crossing:** in that family set delta=1e-8 K. Initial upper-thermal
  margin is positive; the first0.125 Euler candidate has negative margin
  (approximately -0.0230109021 J/m2). Retain layer0/ThermalUpper and actual
  positive/negative operands, with no completed first half. Do not seed a second
  half from the invalid endpoint. Immutable two-half replay localizes contact
  near lambda0.0147529089; the represented admitted left can attain exact
  computed H_max, where strict outward membership permits NG-E-003.
- **Second-half crossing:** set delta=1.5e-7 K. The first0.125 half is admitted
  with upper margin approximately+0.00483649597 J/m2; the evolved-donor second
  half has margin approximately -0.0218391754 J/m2. Retain first-half state and
  directional integrals, second-stage offset0.125, layer0/ThermalUpper and signed
  operands. Two-half replay localizes contact near lambda0.1568611885.
- **Competing owners:** two M20 layers in that family, delta0=4e-8 K and
  delta1=1e-8 K. List all layer0 edges before layer1 edges. Both crossings are
  observable in the first0.125 half. Layer1 contact near0.0147529089 precedes
  layer0 contact near0.0541133782 despite later owner index. Retain both keys
  and select chronological earliest. With the specified binary64 edge-rate
  association,30 bisections from[0,0.25] suffice to reach the prescribed time
  width and an admitted-left zero upper margin for these controls. Assert
  actual bracket width/signs and computed-H membership, not the approximate
  contact times as a new tolerance.
- **Nonlinear pore evidence and hard inverse control:** M89.998,T=Tf, ordered
  ingress1.3 at250 then egress1.3. Its first0.125 Euler candidate has negative
  pore margin approximately -2.04345e-6 m, with positive initial margin and no
  final-mass proof. Retain FullPore evidence without treating its candidate as
  admitted. Canonical replay can encounter hard inverse failure and must retain
  NG-E-004. In particular, M89.995 with the same plan has first-candidate
  H=30006464.41125 J/m2: after96 inverse iterations residual~8.18782e-5 exceeds
  the bound~6.00136e-5 J/m2. This is a hard-inverse regression, not a successful
  first half or a second-half seed. Neither fixture permits relaxing the
  inverse guard or claiming successful localization when it cannot execute.
- **Later hard arithmetic with valid inputs:** three layers. Layer0 is the
  first-half-crossing fixture; layers1/2 have M20,T280. After layer0's two edges,
  list internal1->2 mass1e308 and internal2->1 mass1e308. Inputs, initial calorics,
  A/O sums and affine final masses are finite, with net mass0 in all layers.
  The later donor-energy products overflow in a direct0.125 Euler arithmetic
  probe. The isolated layer0 probe yields finite upper-thermal rejection; the combined
  probe must preserve hard NG-E-004 rather than hide available hard arithmetic
  behind soft evidence. The public controller may catch this scale earlier in
  its finite-CFL arithmetic and must likewise fail NG-E-004 atomically. The
  direct arithmetic probe does not claim an admissible0.125 support for the
  huge-transfer plan.
- **Nearest-operation overflow:** for the pore proof use one layer dz1e308,
  phi0.5,c_solid1e-300, other positive parameters above, M20,T280, ingress1 at280
  followed by egress1. Vcap/V_up are finite but nearest1000*V_up overflows; return
  NG-E-004 before next_up. Direct proof arithmetic is distinguished from full
  state admission, which retains any earlier hard guard. For v11's outgoing
  directed sum use individual finite edge masses1e308 and1e308: the nearest
  sum overflows before next_down and remains NG-E-004. This is an arithmetic
  guard control, not a valid aggregate transfer plan.
- **Conserved thermal membership:** M20, H=canonical H_min(M), T cache from the
  canonical cold inverse of that H. Verify state admission and that membership
  uses H equality even when inverse T is not bit-identical to250. With egress1
  and no ingress, classify ThermalLower with strict outward tendency. Inspect
  this membership directly so a sufficient energy precheck cannot mask it.
  For the nonmember control use M20,T260 and canonical H with the same outflow:
  a diagnostic at250 is outward, but actual H is interior and cannot establish
  ThermalLower or NG-E-003 on that basis.
- **Zero/tangent:** M20,T280, ingress1 at280 then egress1. Represented A-O=0 and
  equal supplied/donor h give b=0; production derivatives T',W',V' are0 and no
  strict outward rejection follows. Keep v11's exact freezing-curve kink tests
  for both outgoing directions separately; this zero control cannot replace
  them.

The approximate crossing margins are independent arithmetic reconstructions of
the printed caloric law. Assert canonical signs, identities, prefixes and guards
with retained operands, and run the public cases as well as explicitly named
arithmetic probes. No test-only inconsistent caloric state or NaN parameter may
substitute for the valid-input controls above.

### Plant-free scope (revision 17)

INV-NATIVEGROUND-019 permits the prescribed June unit plot only when
SC-NATIVEPARAM-001 binds the complete dated record and all source
messages. No absent management or canopy value can select the exception.
Preserve the no-crop withdrawal rule and reject any legacy publication.

INV-NATIVEGROUND-020 governs only the separate post-exhaustion receiver in revision 18.

INV-NATIVEGROUND-021 governs the instantaneous dry contact operation in revision 19.

INV-NATIVEGROUND-022 governs the discrete dry arrival in revision 20.

INV-NATIVEGROUND-023 governs only the separate draining melt branch below.
INV-NATIVEGROUND-024 governs the sealed one-volume continuation below.
INV-NATIVEGROUND-025 governs its next-clock collapse and exhaustive contact.
INV-NATIVEGROUND-026 governs the isothermal two-volume remap below.

INV-NATIVEGROUND-017 excludes native inventory from legacy callbacks.
INV-NATIVEGROUND-027 governs the separate authenticated June daily result
and its manifest commit boundary in revision 26.

### `INV-NATIVEGROUND-028` Native Direct midnight custody

The authenticated RME plant-free job may export versioned opaque Direct midnight
custody only after native lane commit. It carries the native consumer checkpoint,
exact binding, sealed `Ws`, cursor and exact static hydraulic references; no
forcing, receipt, solver replay, legacy row or public output. The caller supplies
a separately retained SHA-256 expectation and the runner rejects a digest mismatch
before Direct receives the bytes. Direct rejects malformed or uncommitted custody,
crossed binding, progressed owners without custody, changed static references, and
failed cursor/profile/owner validation before mutation. No date expansion, routing,
legacy output or physics is admitted.

### INV-NATIVEGROUND-029. RME two-day custody

Revision 28 below is the only two-day exception to the singleton limits
of INV-019, INV-027 and INV-028. Preserve the original case unchanged.

### INV-NATIVEGROUND-030. RME first solid receipt

Revision 29 below governs the five-hour candidate only. It retains the
existing daily guard and does not authorize a snow-covered solve.

### INV-NATIVEGROUND-031. Cold occupied May half hour

Revision 30 extends the sealed first arrival only through 05:30 UTC.

### INV-NATIVEGROUND-032. May hour six

Revision 31 governs the occupied endpoint and one Direct hydraulic transaction.

### INV-NATIVEGROUND-033. May dark continuation

Revision 32 governs the sealed hour-seven through twelve transactions.

### INV-NATIVEGROUND-034. May sunrise

Revision 33 governs the sealed thirteenth hour.

### INV-NATIVEGROUND-035. May daylight continuation

Revision 34 governs the three hours after sunrise.

### INV-NATIVEGROUND-036. Ordinary supplied-native single-lane admission (ADOPTED AUTHORITY)

[INFERENCE][Static] Under `SC-NATIVEPARAM-001#INV-NATIVEPARAM-013,014`, a
ordinary native entry may admit exactly one externally declared plant-free
lane and one or more contiguous daily packets. It attaches the supplied initial column
once using the established canonical seed/inversion path, consumes only its
matching packet, validates binding/area/grid/parameter identity before each
proposal, and retains the prior committed owner/cursor as sole successor
authority. Missing, replayed, reordered, stale, crossed, foreign, or
unit/provenance-incomplete input rejects atomically. No date, hash, fixture,
diagnostic selector, or caller digest may select, repair, or replace a packet.

The path uses the existing `NativeGroundConsumer`, canonical thermal proposal,
and native WB14/transport receiver. It adds no solver, tolerance, caloric law,
phase partition, or fallback. Supplied caloric receipts are admitted only under
their existing mass, signed enthalpy, phase/profile identity, duration, lineage
and receiver-binding guards; the path never recomputes a missing receipt.

The ordinary stream must not invoke a legacy row/ET/erosion/PASS callback for a
native day. Before general native output, it needs a distinct receipt-derived
typed native sink retaining initial/final state, each hourly request/receipt,
and the existing inventory's gross water transfers and signed energy components
with units, area basis, time support, source/receiver identity and independent
closure residuals. Negative signed energy is valid where an established receipt
permits it; the sink must not reject it merely to mimic the closed RME result.
It cannot fabricate legacy WAT/PASS fields or discard a gross operand.
WAT/PASS/routing remain later scope.

#### `NativeDailySinkV1` (ADOPTED AUTHORITY, required ordinary-native output)

The only general native publication is one `NativeDailySinkV1` JSON object per
committed day (`schema:"openwepp.native-daily-sink",version:1`, UTF-8,
`additionalProperties:false`). Its `sink_id` is
`{run_id,lane_id,day_ordinal,day_interval_id}` and is unique. It carries the
immutable binding, UTC date, epoch `[start,end)`, area_m2, ordered request and
non-lossy `SuppliedCaloricRainReceiptV1` identities, native initial/final
column state, and `plant_free` result. It is created only after the daily
owner/cursor candidate and independent reconstruction pass; duplicate identical
retry returns the prior sealed sink, while a duplicate with unequal bytes,
failed write, or failed reconstruction rolls back sink, cursor, owner, and
publication as one transaction. One native sink owner exists for a result; a
legacy callback is prohibited.

All quantities are daily integrals on the declared horizontal area: mass is
`kg m^-2`, energy `J m^-2`, flux/radiation forcing records retain `W m^-2`,
temperature `K`, time `s`, and layer/edge indices are zero-based. The
**authoritative external balance operands** are initial/final total, liquid,
ice and enthalpy state; vapor liquid/ice in/out; liquid, ice and rain
energy in/out; rain mass/energy in; floor-drain mass/energy out; external
transport ingress/egress mass and enthalpy; plant export debit/credit; and
signed `q_sw`, `q_lw`, and `sensible`.
Positive `*_in` is into the native column, positive `*_out` is out; `q_sw` and
`q_lw` are incoming, while `sensible` retains the native signed convention and
is subtracted in the energy equation. None is rounded, clamped nonnegative, or
netted.

`vapor_energy_in/out` are **derived non-additive diagnostics** satisfying
`vapor_energy = liquid_energy + ice_energy`; they are retained for custody but
never appear in the daily energy residual or its scale. The phase liquid/ice
energy fields are the sole authoritative vapor exchange in `R_H`.

The **diagnostic, non-additive custody operands** are each hourly thermal
receipt (including `snow_contact_out`, top litter debit/soil credit,
per-face internal owner debits/receiver credits, and per-layer soil melt/freeze),
every gross hydraulic edge with
donor/receiver/sink identity and debit/credit M/H, WB14 infiltration and
WB14 ingress/retention/runoff M/H (partitions of floor drain, not additional
global inputs/outputs), and gross melt/freeze. Internal edges and paired top
conductive energy debits/credits are published separately for reconstruction
but are not an additional external export. Capacity-contact certificates and
accepted-step telemetry remain solely in the in-process receipts and validation;
they are not public sink fields. Every vector
retains its layer/face/hour identity; omitted, duplicated, topology-invalid or
sign-filtered operands fail rather than being aggregated away.

The sink publishes uncancelled `mass_residual`, `liquid_residual`,
`ice_residual`, `energy_residual` and their exact scales. With `ΔX=post-pre`,
`Ein/Eout` external transport totals, and `Din/Dout` internal debit/credit
totals, the required reconstruction is:

```text
R_M = ΔM - Vliq_in - Rain - Vice_in + Vliq_out + Vice_out + Drain
      - Ein_M + Eout_M + Din_M - Dout_M
R_W = ΔW - Vliq_in - Rain + Vliq_out + Drain
      - Ein_M + Eout_M + Din_M - Dout_M - Melt + Freeze
R_I = ΔI - Vice_in + Vice_out + Melt - Freeze
R_H = ΔH - qsw - qlw + sensible - L_in - Rain_H + L_out
      - Ice_H_in + Ice_H_out + Drain_H + TopDebit + TopCredit
      + InternalDebits + InternalCredits - Ein_H + Eout_H + Din_H - Dout_H
```

The scales reproduce `DirectNativeDailyInventory::reconstruct_daily_closure`
exactly. Per hour `S_M` adds `|liquid_in|+|liquid_out|+|ice_in|+|ice_out|+
|rain_mass_in|+|drain_mass_out|`, then each external ingress/egress mass and
both debit/credit mass of each internal edge; `S_W` adds the liquid/rain/drain
terms plus the same ingress/egress/internal edge masses; `S_I` adds only
`|ice_in|+|ice_out|`. Per hour `S_H` adds `|q_sw|+|q_lw|+|sensible|+
|liquid_energy_in|+|liquid_energy_out|+|ice_energy_in|+|ice_energy_out|+
|rain_energy_in|+|drain_energy_out|+|top_litter_debit|+|top_soil_credit|+
sum(|internal_owner_debits|)+sum(|internal_receiver_credits|)`, then each
external ingress/egress enthalpy and both debit/credit enthalpies of every
internal edge. After all hours, `S_M += |M0|+|M1|`; `S_W += |W0|+|W1|+
|Melt|+|Freeze|`; `S_I += |I0|+|I1|+|Melt|+|Freeze|`; and `S_H +=` the
existing ownerwise endpoint enthalpy scale. WB14 ingress/retention/runoff and
floor-drain partition checks have their own exact hourly scales only: ingress
`|ingress|+|infiltration|+|retention|`; floor partition
`|drain|+|ingress|+|runoff|` (mass or energy respectively). Those partitions,
aggregate vapor energy, gross melt/freeze (except W/I endpoint scales), and
diagnostic duplicate conductive-face totals never enter a main scale twice. Required bounds are
`|R_M|,|R_W|,|R_I| <= 1e-9 + 1e-8*S_(M,W,I)` and
`|R_H| <= 1e-6 + 1e-8*S_H`, exactly matching the native daily receipt
reconstruction; hourly WB14/floor partitions use respectively
`1e-9 + 1e-8*S_M` and `1e-6 + 1e-8*S_H`. The sink must independently rebuild
these values from receipts, not trust a producer-supplied residual.

The sink grammar is exhaustive and version-bound: `NativeDailySinkV1={schema:
"openwepp.native-daily-sink",version:1,sink_id:SinkId,binding:Binding,
identity:DayIdentity,requests:[Request;24],rain_receipts:[Receipt;24],
initial_state:ColumnState,final_state:ColumnState,authoritative:Authoritative,
diagnostics:Diagnostics,residuals:Residuals,plant_free:PlantFreeDay}` with
`additionalProperties:false` recursively. `SinkId={run_id:u64,lane_id:0,
day_ordinal:u64,day_interval_id:u64}`; its latter two equal `DayIdentity` and
thus are deterministic `d` and `d+1`. `Binding`, `DayIdentity`, `Request`,
`Receipt`, and `PlantFreeDay` are exactly the Revision-15 schemas in
SC-NATIVEPARAM/SC-PLANT. `ColumnState` is a balance snapshot, not a restart codec:
`ColumnState={litter:{total_water_kg_m2:number,capacity_state:"Free"|"CapacityActive",
liquid_kg_m2:number,ice_kg_m2:number,enthalpy_j_m2:number,temperature_k:number},
soil:[{total_water_kg_m2:number,liquid_kg_m2:number,ice_kg_m2:number,
enthalpy_j_m2:number,temperature_k:number};n]}`. `Authoritative` has exactly
the named `R_M/R_W/R_I/R_H` operands above, each scalar number in its stated
unit: `vapor_liquid_mass_in_kg_m2`, `vapor_liquid_mass_out_kg_m2`,
`vapor_ice_mass_in_kg_m2`, `vapor_ice_mass_out_kg_m2`, `rain_mass_in_kg_m2`,
`floor_drain_mass_out_kg_m2`, `external_ingress_mass_kg_m2`,
`external_egress_mass_kg_m2`, `internal_debit_mass_kg_m2`,
`internal_credit_mass_kg_m2`, `liquid_energy_in_j_m2`,
`liquid_energy_out_j_m2`, `ice_energy_in_j_m2`, `ice_energy_out_j_m2`,
`rain_energy_in_j_m2`, `floor_drain_energy_out_j_m2`,
`external_ingress_energy_j_m2`, `external_egress_energy_j_m2`,
`internal_debit_energy_j_m2`, `internal_credit_energy_j_m2`, `q_sw_j_m2`,
`q_lw_j_m2`, `sensible_j_m2`, `plant_export_mass_debit_kg_m2`,
`plant_export_mass_credit_kg_m2`, `plant_export_energy_debit_j_m2`, and
`plant_export_energy_credit_j_m2`, each finite number. `Diagnostics={hourly:[HourlyDiagnostic;24],vapor_energy_in_j_m2:number,
vapor_energy_out_j_m2:number,wb14_partitions:[Wb14Partition;24],gross_melt_kg_m2:number,
gross_freeze_kg_m2:number}`; `HourlyDiagnostic={hour_ordinal:u8,interval_id:u64,
receipt_id:string,pre_state:ColumnState,post_state:ColumnState,ledger:HourlyLedger,
top_litter_debit_j_m2:number,top_soil_credit_j_m2:number,
internal_owner_debits_j_m2:[number;n-1],internal_receiver_credits_j_m2:[number;n-1],
soil_melt_kg_m2:[number;n],soil_freeze_kg_m2:[number;n],transport_soil_melt_kg_m2:[number;n],
transport_soil_freeze_kg_m2:[number;n],snow_contact_out_j_m2:0,edges:[Edge]}`;
`HourlyLedger={liquid_in_kg_m2:number,liquid_out_kg_m2:number,ice_in_kg_m2:number,
ice_out_kg_m2:number,rain_mass_in_kg_m2:number,drain_mass_out_kg_m2:number,
liquid_energy_in_j_m2:number,liquid_energy_out_j_m2:number,ice_energy_in_j_m2:number,
ice_energy_out_j_m2:number,rain_energy_in_j_m2:number,drain_energy_out_j_m2:number,
vapor_energy_in_j_m2:number,vapor_energy_out_j_m2:number,litter_melt_kg_m2:number,
litter_freeze_kg_m2:number,q_sw_j_m2:number,q_lw_j_m2:number,sensible_j_m2:number}`;
`Wb14Partition={hour_ordinal:u8,ingress_kg_m2:number,infiltration_kg_m2:number,
retention_kg_m2:number,runoff_kg_m2:number,ingress_j_m2:number,infiltration_j_m2:number,
retention_j_m2:number,runoff_j_m2:number}`; `Edge` is exactly one of
`{kind:"external_ingress",receiver_layer:usize,donor_lineage:string,
mass_kg_m2:number,enthalpy_j_m2:number,donor_debit_mass_kg_m2:null,
donor_debit_enthalpy_j_m2:null,receiver_credit_mass_kg_m2:number,
receiver_credit_enthalpy_j_m2:number}`, `{kind:"external_egress",donor_layer:usize,
donor_lineage:string,receiver_lineage:string,sink:"BottomPercolation"|"TileDrain"|"Lateral"|"TopSaturation"|"Plant",
mass_kg_m2:number,enthalpy_j_m2:number,donor_debit_mass_kg_m2:number,
donor_debit_enthalpy_j_m2:number,receiver_credit_mass_kg_m2:null,receiver_credit_enthalpy_j_m2:null}`, or
`{kind:"internal",donor_layer:usize,receiver_layer:usize,donor_lineage:string,
receiver_lineage:string,source:"Percolation"|"NativePoreCap",mass_kg_m2:number,
enthalpy_j_m2:number,donor_debit_mass_kg_m2:number,receiver_credit_mass_kg_m2:number,
donor_debit_enthalpy_j_m2:number,receiver_credit_enthalpy_j_m2:number}`;
`Residuals={mass_kg_m2:number,liquid_kg_m2:number,ice_kg_m2:number,energy_j_m2:number,
mass_scale_kg_m2:number,liquid_scale_kg_m2:number,ice_scale_kg_m2:number,
energy_scale_j_m2:number}`. All identity/cardinality/domain checks are those
already stated; all scalar quantities are finite.

`pre_state`/`post_state`, every `HourlyLedger`, and every retained edge are
mandatory original accepted receipt values, so cancellation cannot hide an
hourly scale operand. Each `HourlyDiagnostic.interval_id` equals its same-index
`Request.interval_id`, `Receipt.interval_id`, and deterministic `24*d+h+1`.
Plant egress is an identified subset of external egress:
its debit/credit is published for custody only and is not added again to a
global residual or scale. The three gross phase sources remain distinct:
`litter_*`, thermal `soil_*`, and `transport_soil_*`; their daily totals are
diagnostic sums, never substitutes for the retained hourly vectors.

Required vectors are: a positive two-consecutive-date sink with changed
forcing; calendar relabel, day reorder/duplicate/gap, interval overflow,
cross-day/reused/changed-lineage receipt, raw-rain/receipt mismatch, hydraulic
grid/FC/UL/K/coca mismatch, and initial M/W/I/H mismatch; zero/positive rain;
negative sensible or vapor/drain energy; nonzero runoff/drainage; gross
melt/freeze; omitted/duplicated internal edge; duplicate conflicting sink;
failed sink rollback; and proof no ET, crop, erosion, WAT, PASS, routing, or
legacy callback was called.

| Adopted invariant | Enforcement path | Failure / gate |
|---|---|---|
| `INV-NATIVEGROUND-036` | supplied-envelope validator, Direct native join, cursor transaction | named admission/identity error before mutation; ordinary-native contract gate |
| `INV-NATIVEGROUND-037` | receipt-derived inventory reconstruction and atomic native sink owner | `SinkCommit`/closure error rolls back all candidate state; no WAT/PASS gate bypass |

| ID | Requirement | Authority | Failure posture |
|---|---|---|---|
| INV-NATIVEGROUND-036 | Single-lane plant-free supplied initial seed and packet sequence retain immutable binding/grid/area/parameter identity, complete hydraulic/static equality, UTC calendar/day/clock/interval succession, non-lossy identity-bound 24-hour receipts, native owner/cursor continuity, and atomic rollback. | SC-NATIVEPARAM-001#INV-NATIVEPARAM-013,014; INV-NATIVEGROUND-005,012--016 | named supplied admission/identity/closure error; no owner, cursor, output, or callback mutation |
| INV-NATIVEGROUND-037 | `NativeDailySinkV1` is a receipt-derived typed atomic sink with the enumerated authoritative operands, diagnostic gross custody, uncancelled scales/residuals, and independent reconstruction; it cannot call or synthesize legacy WAT/PASS/ET/erosion callbacks. | INV-NATIVEGROUND-016,017; REF-NG-005 | typed sink/closure failure; no partial sink; WAT/PASS HOLD |

### Revision 36. Ordinary prescribed cold-snow control (adopted static authority)

[DIRECT][Static] This revision is a bounded prescribed cold-control increment,
not full B or a historical-May selector. The sole physical snow inventory is
`material` (mass/enthalpy/state); `dry_snow` is immutable producer receipt
evidence and is never a second store or balance operand. Owners are material,
cover/history, snow/litter reciprocal exchange, and the native transaction.
Bare/shared-litter exchange continues for the uncovered fraction; partial cover
does not suppress it. Calendar and source digest establish custody only.

For every exact 1800-s clock: (1) take carried material/cover and the sealed
future endpoint point `P` (zero when receipt null); (2) call `begin_cover_clock`
once with that same P; (3) run one canonical 1800-s adaptive RK4 source clock
with initial proposal 1800/64, the ordinary maximum specified by revision 38
and soil CFL, minimum 1e-9 s and
64 consecutive-rejection limit, using the carried old
`event.cover.fraction()`, not `proposal.f_pre_flux`, and record gross operands;
(4) form end material including the one material credit P at the right endpoint;
(5) call `complete_cover_clock` once with the identical sealed P identity/amount
and end observation; (6) atomically commit material, cover, history, cursor,
receipts, hydraulic proposal and output. `proposal.f_pre_flux` is the source
cover/history candidate for post-arrival material geometry (and is used after a
bare clock by `install_snow_deposition_at_completed_clock`), not a retroactive
positive-duration forcing fraction. Thus arrival affects only the following
positive interval; no hourly rate is a point receipt.

The canonical cold segment is the existing RK4 step-doubling `Clock::stage` /
`segment_rates` solve, with its current tolerances and closure limits. It uses
bilateral signed physical reciprocal snow--litter contact and net LW exchange;
no historical nonnegative-exchange trajectory guard applies. It retains separate snow/litter SW, LW,
sensible, vapor and contact receipts; gross frost and sublimation are not netted.
For a covered clock the response must be prepared from its actual forcing,
material, cover and mass support before integration; a date, source hash,
singleton May row, or prepared-power blob cannot select a response.

The first increment is permitted to return the existing typed unsupported
physical-stage failure at a phase crossing.  It must not clamp/cross/erase the
event.  This does not amend the later B requirements for canonical phase remap,
melt, refreeze, drainage, disappearance/bare return, or nonzero covered
hydraulics; those remain HOLD and are not exercised as success paths here.

Occupied success requires one resolved dry volume, density 100 kg m^-3, grain
radius 100 um, `0<f<=.04`, `4<=S/f<=11`, `Hs<0`, `Ts=Tf+Hs/(2100*S)` and
`265<=Ts<Tf`; dry litter has liquid=ice=0 and `265<=Tl<=320` with no Tl/Ts
ordering restriction. Soil is thawed with zero ice; rain, snow liquid, drainage,
refreeze and covered hydraulic transfers are zero. Tile thickness is S/100 and
covered thickness S/(100f), with no zero-store division. This first increment
is exactly ten layers: `Ledger.faces:[f64;10]` and `try_into` reject every other
count; generic-layer cold support requires later implementation authority. The first cold increment is exactly `[4,11] kg m^-2` on the covered basis:
`thermal.npz` directly supports that resolved thermal regime. The retained
depletion basis may later establish 1--3, but it is not cold-qualified here;
all values below 4 (including 3--4) reject before preparation, with no
interpolation/extrapolation or fallback. Nonfinite, missing,
foreign, replayed, reordered, late, non-1800-s, or mismatched clock/receipt/
response custody rejects atomically.  Cold/dry domain, positive material,
finite state, phase, hydraulic and existing closure guards remain unchanged.

`INV-NATIVEGROUND-038`: the physical occupied cold-snow owner, exact clock
chronology, sealed endpoint receipts, forcing-bound response, reciprocal
exchange and all daily state/output commit atomically; failure mutates neither
owner, cursor, sink nor prior day. `INV-NATIVEGROUND-039`: the support gap,
phase crossing and later-B physics fail closed and cannot be converted into an
ordinary success.

`NativeDailySinkV2` is new. `NativeDailySinkV1` remains exactly its adopted
13-key grammar, including literal `HourlyDiagnostic.snow_contact_out_j_m2:0`,
its bytes, V1 consumers, V1 residual arithmetic and V1 scales. V1 rejects a
nonzero contact and never carries a V2 body. V2 is those same explicitly named
V1 top-level fields with `version:2` plus required `cold_snow`; header-first
dispatch selects V1 or V2 before parsing the body. V2 reuses the exact V1
`ColumnState`, `HourlyLedger`, `Residuals`, hydraulic snapshots and 24 hourly
edge/partition records; it does not alter their grammar or mint Hydraulic/WB
objects. All V2 objects deny unknown fields.

All mass fields are tile-horizontal `kg m^-2`, energy is `J m^-2`, and every
published clock flux is integrated over the full physical clock. V2 adds
`HourlyDiagnosticV2={hour_ordinal:u8,interval_id:u64,receipt_id:string,
pre_state:ColumnState,post_state:ColumnState,ledger:HourlyLedger,
top_litter_debit_j_m2:number,top_soil_credit_j_m2:number,
internal_owner_debits_j_m2:[number;n-1],internal_receiver_credits_j_m2:[number;n-1],
soil_melt_kg_m2:[number;n],soil_freeze_kg_m2:[number;n],
transport_soil_melt_kg_m2:[number;n],transport_soil_freeze_kg_m2:[number;n],
snow_contact_out_j_m2:number,edges:[Edge]}`; this V2-only contact is finite
signed. The ordered aggregate of its chronologically corresponding detailed
clock contacts is the only V2 hourly contact:
`HourlyDiagnosticV2[h].snow_contact_out_j_m2 =
cold_snow.clocks[2*h].ground.snow_contact_out_j_m2 +
cold_snow.clocks[2*h+1].ground.snow_contact_out_j_m2`;
V2 `Diagnostics.hourly` is `[HourlyDiagnosticV2;24]` (all other V1 diagnostic
members/types are reused exactly). For hour h, with this aggregate `C_h`,
`R_H,V2=R_H,V1+C_h` and
`S_H,V2=S_H,V1+|c_[2h]|+|c_[2h+1]|`: the ordered aggregate enters the residual
once as the signed outward ground debit, while the scale retains both uncancelled
clock operands; neither enters V1.

`cold_snow={control:"ASSUMED_FOR_EXECUTION",raw_basis_sha256:string,
initial_snow:SnowState|null,final_snow:SnowState|null,initial_cover:Cover,
final_cover:Cover,clocks:[Clock;48],snow_residuals:Residuals,
combined_residuals:Residuals}`. `SnowState={mass_kg_m2:number,enthalpy_j_m2:number,
temperature_k:number,thickness_m:number,density_kg_m3:number,age_days:number}`;
all fields are finite and a present state has positive mass and the stated cold
domain. `Cover={fraction:number,history_kg_m2:number,prior_drainage_kg_m2:number,
shape_exponent:number,sigma_topo_m:number,next_clock:ClockIdentity}` and
`ClockIdentity={tile:u64,provider:u64,ordinal:u64,exact_start_seconds:u64,
exact_end_seconds:u64}` map exactly to SnowCover state/site/clock identity.
`Clock={identity:ClockIdentity,request_interval_id:u64,thermal_interval_id:u64,
cover_proposal_id:u64,pre_snow:SnowState|null,post_snow:SnowState|null,
pre_cover:Cover,post_cover:Cover,endpoint_receipt:DrySnowReceipt|null,
ground:GroundClock,snow:SnowFlux,radiation:RadiationCustody|null}`.
`DrySnowReceipt` is the exact SC-NATIVEPARAM-001 `DrySnowReceipt`, including
its existing complete caloric provenance (humidity convention, conversion
method/reference, source identity, support and literal Pa units), not an
undefined provenance object.

`GroundClock={pre_state:ColumnState,post_state:ColumnState,ledger:HourlyLedger,
top_litter_debit_j_m2:number,top_soil_credit_j_m2:number,
internal_owner_debits_j_m2:[number;n-1],internal_receiver_credits_j_m2:[number;n-1],
soil_melt_kg_m2:[number;n],soil_freeze_kg_m2:[number;n],snow_contact_out_j_m2:number}`.
`SnowFlux={frost_kg_m2:number,sublimation_kg_m2:number,vapor_in_j_m2:number,
vapor_out_j_m2:number,sw_j_m2:number,lw_j_m2:number,sensible_in_j_m2:number,
contact_in_j_m2:number}`: frost/sublimation/directional vapor are nonnegative
in this domain; SW/LW/sensible/contact retain signed receiver convention;
absent clocks contain zero. `RadiationCustody={raw_basis_sha256:string,
latitude_deg:number,longitude_deg:number,utc_year:u32,utc_day_of_year:u16,
hour_start_epoch_s:u64,daylight_clock_mask:[bool;2],effective_cosine:number|null,
hourly_sw_w_m2:[number;4],clock_sw_w_m2:[number;4],lw_down_w_m2:number,
carried_fraction:number}`. It is null iff pre-clock snow is absent and its
inputs equal the containing request/site/calendar/clock/pre-cover; no opaque
response ID/digest replaces them. Clock 2 thermal poststate precedes the one
existing hourly hydraulic transaction; the 24 hourly edge/partition records
remain once per hour, never split or duplicated across 48 clocks.

For each clock, `snow.contact_in_j_m2==ground.snow_contact_out_j_m2`, both in
the litter-to-snow orientation; the litter credit is its negative. Independent
reconstruction uses `RsM=S1-S0-P-F+L` and
`RsH=H1-H0-Hp-Vin+Vout-Qsw-Qlw-Qsens-C`. For occupied dry litter,
`RlH=ΔHl-qSWl-qLWl+sensible_ground+C+top_litter_debit`; for soil layer i,
`RiH=ΔHi+outgoing_owner_debit+incoming_receiver_credit`, with layer 0 incoming
`top_soil_credit` and zero bottom outward conduction. Each debit/credit pair
sums to zero; ground mass/phase closure retains the V1 ledger equations.
Snow scales are `SsM=|S0|+|S1|+|P|+|F|+|L|` and
`SsH=|H0|+|H1|+|Hp|+|Vin|+|Vout|+|Qsw|+|Qlw|+|Qsens|+|C|`; every other receiver
scale contains endpoint magnitudes and every independently published operand
before cancellation. Per-clock and prefix absolute limits are `1e-9 kg m^-2`
and `1e-6 J m^-2`. Daily snow liquid residual/scale are zero; snow ice equals
snow mass residual/scale. Daily combined residuals independently reconstruct
ground plus snow; their scales add uncancelled scales and retain each detailed
clock contact absolute value before cancellation (not merely `|C_h|` when the
two directions oppose), retaining both sides of internal contact. Existing V1
daily relative checks remain additional.

Required tests include V1 byte/schema regression, V1 nonzero-contact rejection,
V1/V2 crossover, bad count/ID/units, unmatched receiver, false arrival/
disappearance, bare-to-endpoint arrival, 48-clock/24-hour join, and per-clock,
prefix and daily receiver reconstruction, including two opposite-sign detailed
clock contacts proving one residual aggregate and both absolute scale operands.
These are `NativeDailySinkSchema`,
`NativeDailySinkClock`, `NativeDailySinkClosure`.
Full B still requires remap/melt/refreeze/drain/disappearance/nonzero covered
hydraulics/rollback and actual-May source trajectory; phase crossing is typed
failure, not a control success.

Required qualification vectors independently reconstruct raw spectral/thermal
terms for `Tl<Ts`, `Tl=Ts`, and `Tl>Ts`, each with supported colder/warmer sky,
and prove equal/opposite reciprocal LW/contact, angular/refinement/face/omission
checks and the printed closure limits. These are prospective qualification, not
proof from the frozen May control.

### Revision 37. Ordinary V2 identity and daily-scale clarification

[INFERENCE][Static] The ordinary V2 consumer adopts SC-NATIVEPARAM-001 revision17
cover input and run-local identity rules. Its numeric SnowCover slots are
`tile=0,provider=0`, scoped by the full immutable run binding, never coercions
of external string IDs. Clock ordinals are48*d+k and all clock supports are
elapsed from the run UTC epoch. Initial absent material and zero f/A/D_prev use
the explicitly supplied sigma_topo and derived N; later days carry the committed
cover/history/cursor. An identical numeric clock from a foreign external binding
must fail before state mutation. Required admission/publication/restart tests
exercise nonnumeric external IDs, cross-run slots, second-day ordinal48,
relative UTC conversion and the supplied cover provenance. Existing typed
identity/domain failure and atomic rollback under INV-NATIVEGROUND-038 apply.

For the existing daily snow fold, use the global day initial/final snow endpoint
magnitudes once, plus every detailed clock's uncancelled P/F/L/Hp/Vin/Vout/
SW/LW/sensible/contact operands. Do not sum all intermediate clock endpoint
magnitudes into the daily scale. Per-clock and prefix folds retain their own
initial/current endpoints and the existing absolute limits; daily relative
checks are additional. Combined residuals and scales are exactly the independently reconstructed
ground residuals/scales plus the independently reconstructed snow residuals/scales.
Signed contact cancels between those two receiver residuals; the absolute contact
operands on BOTH receiver sides remain in the summed scale. Only a third synthetic
contact residual or scale term is prohibited. This makes explicit the revision36 V2/V1 fold;
no tolerance, receiver or physical operand changes.

### Revision 38. Ordinary GenericCold support cap (adopted static authority)

[DIRECT][Ran] The retained [three-arm six-clock report](../../../work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-rk4-three-arm-r1-report.json)
(SHA256 `ebfeff7286e1eedb7548a1e6115856165f1e3a7e8c17fb01a6b1f8e392eb45d3`)
records worst history differences of `7.165363e-8 kg m^-2` for the 60-s
control and at most `5.238689e-10 kg m^-2` for both uniform `225/256 s`
and `225/512 s` ceilings. The [execution record](../../../work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-rk4-three-arm-r1-execution.json)
binds the original input and recoverable source. Further halving supplied no
material improvement in these six clocks; this is not whole-day, general-domain,
calibration, performance or default qualification.

[INFERENCE][Static] This revision supersedes only revision 36's ordinary
GenericCold 60-s maximum. The accepted coarse RK4 proposal duration
`h = dx * 1800 s` must not exceed `min(soil_CFL, 225/256 s)`; its committed
fine solution consists of two RK4 half steps of duration `h/2`. The existing
`1800/64 s` initial trial, cap-driven rejection, step doubling, growth/halving,
`1e-9 s` support floor, 64 consecutive-rejection limit, binary64 arithmetic,
ledger tolerances and typed failures remain unchanged. The frozen `1e-9 kg m^-2`
cover-history criterion and all other acceptance limits remain unchanged.

The ceiling applies uniformly throughout the admitted ordinary GenericCold
regime and does not expand revision 36's physical domain. No date, fixture,
forcing selector, TLS override, diagnostic arm or fallback may select a different
production ceiling. Historical isolated diagnostic regimes retain their 60-s
maximum and cannot serve as ordinary failure fallbacks. `INV-NATIVEGROUND-038`
maps the shared production/default ceiling, soil-CFL precedence and corresponding
contract-derived tests; `INV-NATIVEGROUND-039` retains the fail-closed physical
boundaries and prohibits a production diagnostic/fallback bypass.

### Revision 39. Ordinary positive-shortwave handoff (adopted static authority)

[INFERENCE][Static] Positive shortwave is admissible only for the ordinary
GenericCold domain already bounded by revisions 36--38 and
SC-NATIVEPARAM-001 revision 19. Before either bare ground rates or occupied
optical preparation, install the immutable per-clock allocation into a cloned
1800-s request; no dark half-clock may inherit hourly shortwave. The existing
bare-ground absorbed SW is added exactly once.

Prepared radiation carries exactly
`[snow_sw_w_m2, snow_lw_w_m2, litter_sw_change_from_bare_w_m2,
total_litter_lw_w_m2]`, in that order. Every operand is finite, tile-horizontal
`W m^-2`, receiver-oriented, and integrated over the full physical 1800-s
clock to its `J m^-2` ledger term. `snow_sw_w_m2` is nonnegative passive
absorbed snow shortwave. `snow_lw_w_m2` is signed net snow longwave.
`litter_sw_change_from_bare_w_m2` is signed occupied-minus-bare litter
shortwave; the actual bare SW plus this change must be nonnegative.
`total_litter_lw_w_m2` is signed total occupied-litter longwave. The litter
receiver uses its already-installed bare SW plus
`litter_sw_change_from_bare_w_m2`, never a second bare term, and uses
`total_litter_lw_w_m2` once. Snow uses `snow_sw_w_m2` and `snow_lw_w_m2` once.
No clipping, normalization, fallback, or substitution may turn an invalid
operand/domain result into an admitted value. The independent reconstruction
retains all four terms separately and proves the receiver, contact, face,
prefix, and daily closure with their uncancelled absolute operands.

Positive-SW preparation is the canonical 256-bit round-to-nearest-even,
norm-scaled Taylor slab transfer through degree 64 prescribed by SC-NATIVEPARAM-001
revision 16; it has no binary64 substitute, fallback, precision retry, or
date/fixture selector. Existing phase/domain/cap/closure guards and atomic
rollback remain unchanged. A phase crossing is a typed failure; it cannot
publish a partial day, activate the legacy default, or establish full-B/default
qualification. `INV-NATIVEGROUND-038` now requires this explicit four-operand
custody for any positive-SW ordinary clock; `INV-NATIVEGROUND-039` retains all
fail-closed physical boundaries.

Required red-before-implementation tests require the ordinary positive-SW
fixture to pass admission and reach the missing optical handoff rather than the
old generic rejection; allocation tests retain dark/sunrise/full-day masks and
per-band energy. Qualification later requires independent slab/geometry and
four-operand reconstructions plus the frozen CLI control; this revision alone
is not numerical qualification.

## Revision 40. Ordinary resolved warming-to-drain continuation (adopted static authority)

[INFERENCE][Static] This is a physical-regime continuation for the ordinary
supplied V2 path, not a date/hour selector and not an interpretation of the
frontier probe as a qualified trajectory. The retained first rejection at
`62044.8486328125 s`, reconstructed cold temperature
`273.150032742467090 K`, identifies only an attempted cold representation
crossing in a rejected RK trial before raw-cold optics. A rejected trial proves
neither a crossing nor an entry state. From immutable accepted state, attempted
`Hs>0` routes only to the dedicated prospective phase-crossing outcome;
immutable next-clock `Hs==0` enters isothermal continuation; immutable
`Hs>0` rejects. It must not catch or translate arbitrary errors. Existing optical-support, forcing, receiver,
identity, CFL, 225/256 s cap, and rollback guards remain in force.

Let `I>0` be tile ice (kg m^-2), `Hs<0` its cold enthalpy (J m^-2),
`Tf=273.15 K`, `Lf=333600 J kg^-1`, and
`hv(T)=Lf+2501000+1846*(T-Tf) J kg^-1`. On the cold prefix,
`Ts=Tf+Hs/(2100*I) K`. With the unmodified constitutive signed vapor rate `v`
(kg m^-2 s^-1), split `F=max(v,0)` and `S=max(-v,0)`. The cold one-sided
endpoint law is `dI/dt=F-S` and
`dHs/dt=SW+LW+sensible+contact+F*hv(Tair)-S*hv(Ts)=Qcold` (W m^-2).
Require finite, positive warming power throughout the localized prefix and
integrate every carried ledger in the monotone enthalpy coordinate
`d/dHs=(1/Qcold)*d/dt` to exact `Hs=0`, using the cold one-sided endpoint rate.
The normalized coordinate is `x=(Hs-Hs0)/(0-Hs0)` from immutable accepted
prefix `Hs0<0`, with existing `Segment::Warming` classical RK4 coarse/full and
two-half fine proposals. Preserve its initial `dx=1/32`, accepted fine/coarse
agreement, accepted growth, halving, finite-progress minimum, 64 consecutive
rejections, CFL and 225/256 s cap; discarded proposals retain no state, ledger,
receipt, clock or history identity. This is the canonical existing Warming
method, not a fallback time-root solver.
The independently reconstructed event time agrees within `1e-6 s`; `Ts>Tf`
rejects, while `Ts==Tf` is permitted only as this exact endpoint or the
isothermal response below.

[INFERENCE][Static] For same-clock remaining time
`dt_rem=end-event_time`, an exact-end event has `dt_rem=0` and commits no
draining substep. Otherwise enter one liquid-facing isothermal regime with no
retained liquid. Retain the liquid saturation law and split `C=max(v,0)`,
`E=max(-v,0)`. With `Ts=Tf`, set
`Q=SW+LW+sensible+contact+C*hv(Tair)-E*hv(Tf)`,
`D=Q/Lf`, and `m=D-C+E`, all tile-horizontal rates (kg m^-2 s^-1 except Q).
Require `Q>0`, `D>0`, `m>0`, surviving ice, valid optical support, and a warm,
capable litter receiver. Advance `dI/dt=-m`; the identities
`m+C-E-D=0` and `Q-Lf*D=0` are mandatory. Condensation/evaporation are gross
directional operands, not clipping: outward vapor is liquid evaporation funded
by simultaneous melt, and its enthalpy is charged once at `hv(Tf)`.

[DIRECT][Static] `D` and `m` are rates, never transaction receipts. For the
draining remainder define integrated masses `M_C=integral(C dt)`,
`M_E=integral(E dt)`, `M_m=integral(m dt)`, and
`M_D=integral(D dt)` (all kg m^-2); the warming prefix has zero values for the
liquid-facing integrals. The sole litter drainage receipt is the paired
`(M_D,H_D)` with `H_D=Lf*M_D` (J m^-2), credited/debited exactly once.
`H_phase=Lf*M_m` is a diagnostic only, never another external debit. The
warming prefix separately retains integrated frost/sublimation and their
directional vapor energies. Let `M_F=integral(F dt)` and `M_S=integral(S dt)`
be disjoint warming-prefix integrals; C/E/D/m are disjoint remainder
integrals. The carried report preserves gross signed vapor,
melt, drainage, phase heat, receiver/contact/soil-face operands, elapsed time
and all cursor/identity lineage. Independent reconstruction uses integrals:
`Iend-Istart=M_F-M_S-M_m`, `M_m+M_C-M_E-M_D=0`, and the paired receiver
mass/energy closure including `H_D`, at receiver, layer, clock and carried
prefix supports. Directional vapor energies are likewise disjoint prefix
`integral(F*hv(Tair)dt)`, `integral(S*hv(Ts)dt)` and remainder
`integral(C*hv(Tair)dt)`, `integral(E*hv(Tf)dt)` values; no net-vapor energy
substitute is admissible. Required limits remain `1e-9 kg m^-2` and `1e-6 J m^-2`.

Age and cover are not inferred from net vapor. During warming,
`da/dt=1/86400-F*a/I`; well-mixed melting exports current ice age and then
`da/dt=1/86400`. Immediate liquid condensation/drainage does not dilute ice
age. Actual frost and liquid condensation credit cover history once at
process-time; sublimation/evaporation do not, and actual drainage is supplied
only as next-clock drainage. The next clock may enter the full isothermal
draining regime only from a carried `Hs=0` immutable state; a later endpoint
dry receipt may recool through its existing endpoint chronology.

Cold recipient/refreeze, zero or reverse Q/D/m, exhausted/disappeared ice,
uncapable/cold litter, optical exit, a second in-clock phase crossing, or late
second-clock failure are typed unsupported/rollback boundaries. They are not
normalized, clipped, deferred to future precipitation, or solved by a fallback.
Required preimplementation vectors: independent time-domain onset within
`1e-6 s`; coarse/fine carried prefix/remainder; inward-only, outward-only and
zero-vapor remainders; exact-end event; already-isothermal next-clock entry;
endpoint recooling; signed vapor/age/history reconstruction; wrong power,
cold recipient, capacity, optical-exit and late-second-clock rollback. This
static authority grants neither an ordinary full-May success claim nor full-B,
disappearance, C3, default activation, or general qualification authority.

For the phase-capable selected regime only, this revision supersedes the
cold-only `Hs<0`, zero-drainage and no-liquid report assumptions in revisions
36 and 39. It does not supersede `NightReport`, the exact V1/V2 cold/dark/
daylight grammars, their bytes, their consumers, or their cold-only behavior:
an all-cold execution continues to emit exactly its prior version. A phase
execution must not fabricate melt/drainage through those grammars.

`NativeDailySinkV3={schema:"openwepp.native-daily-sink",version:3,` followed
by every required V2 top-level key with its identical type/order except that
`cold_snow:ColdSnowV2` is replaced by required `cold_snow:PhaseColdSnowV3`;
it also has required `phase_continuation:PhaseContinuationV3}`. V3 objects deny
unknown fields and header-first dispatch selects version before body parsing.
`PhaseColdSnowV3` retains every V2 `cold_snow` field/type except that
`initial_snow` and `final_snow` use `PhaseSnowStateV3|null` rather than V2
`SnowState|null`, and `clocks:[Clock;48]` becomes `clocks:[ClockV3;48]`, where
`ClockV3={kind:"cold_v2",cold:Clock}|{kind:"phase_v3",phase:PhaseClockV3}`.
ColdV2 is the exact existing V2 `Clock`; `PhaseClockV3` replaces rather than
embeds V2 `SnowFlux`/`NightReport`, which are cold-only. Version selection is
the actual accepted phase-capable physical outcome/capability, never a date,
source hash, fixture, or selector. `PhaseContinuationV3={phase_clocks:
[ClockIdentity;1..48],daily:PhaseDailyV3}`. Every phase identity joins exactly
one `cold_snow.clocks` member by identical `ClockIdentity`, request,
thermal-interval and cover-proposal IDs, in strict physical-clock order.

`PhaseClockV3={identity:ClockIdentity,request_interval_id:u64,
thermal_interval_id:u64,cover_proposal_id:u64,phase_onset_elapsed_s:number,
prefix_elapsed_s:number,remainder_elapsed_s:number,pre_snow:PhaseSnowStateV3,
onset_snow:PhaseSnowStateV3,post_snow:PhaseSnowStateV3,
integrals:PhaseIntegralsV3,litter_drainage:null|DrainageReceiptV3,
age_history:AgeHistoryV3,ground:GroundClock,
radiation:RadiationCustody|null,endpoint_receipt:DrySnowReceipt|null,
pre_cover:Cover,post_cover:Cover}`. Times are s,
states use the exact V2 units, onset has `enthalpy_j_m2=0`, and
`prefix_elapsed_s+remainder_elapsed_s=1800 s`; exact-end has zero remainder
and zero liquid-facing integrals. `PhaseSnowStateV3={mass_kg_m2:number,
enthalpy_j_m2:number,temperature_k:number,thickness_m:number,
density_kg_m3:number,age_days:number}` is a closed V3-only state in V2
units: present mass is positive; cold has `enthalpy_j_m2<0` and
`temperature_k<Tf`; isothermal has exactly `enthalpy_j_m2=0` and
`temperature_k=Tf`; every other state rejects. `PhaseIntegralsV3={frost_kg_m2:number,
sublimation_kg_m2:number,condensation_kg_m2:number,evaporation_kg_m2:number,
melt_kg_m2:number,drainage_kg_m2:number,frost_vapor_in_j_m2:number,
sublimation_vapor_out_j_m2:number,condensation_vapor_in_j_m2:number,
evaporation_vapor_out_j_m2:number,drainage_enthalpy_j_m2:number,
phase_heat_j_m2:number,snow_sw_j_m2:number,snow_lw_j_m2:number,
snow_sensible_j_m2:number,litter_to_snow_j_m2:number}`; all gross mass
magnitudes and vapor/drain/phase-heat energy magnitudes are nonnegative in
their stated units. The four `snow_*`/`litter_to_snow` fields are signed
integrated J m^-2 operands: they bind respectively to `Q_SW`, `Q_LW`,
`Q_sens`, and `C`, with `litter_to_snow_j_m2=ground.snow_contact_out`.
`DrainageReceiptV3=
{receiver_id:string,mass_kg_m2:number,enthalpy_j_m2:number}` is exactly
`(M_D,H_D)`, not a rate; `litter_drainage=null` exactly when the remainder,
`M_D`, and `H_D` are all zero, otherwise it is present exactly once with
`mass_kg_m2=M_D` and `enthalpy_j_m2=Lf*M_D`. `AgeHistoryV3={pre_age_days:number,
onset_age_days:number,post_age_days:number,history_receipts:
[HistoryReceiptV3;0..2],prior_drainage_next_clock_kg_m2:number}` and
`HistoryReceiptV3={kind:"frost"|"condensation",run_id:u64,tile:u64,
provider:u64,clock_ordinal:u64,receipt_id:string,mass_kg_m2:number}`. The
sealed complete set has at most one receipt of each kind; its deterministic
ID is `phase-history:{run_id}:{tile}:{provider}:{clock_ordinal}:{kind}`.
It is in canonical `frost`, then `condensation` order, omitting an absent
kind. It is formed only from accepted fine pieces and is supplied to the one cover
completion. Coarse, rejected, stage and event-localizer paths mint none;
duplicate, crossed-kind, foreign, reordered, restart, exact-end and
late-rollback replay reject. Days and tile-horizontal kg m^-2 are explicit;
there is no evaporation history receipt.
`PhaseDailyV3={phase_clock_ids:[ClockIdentity;1..48],frost_kg_m2:number,
sublimation_kg_m2:number,condensation_kg_m2:number,evaporation_kg_m2:number,
melt_kg_m2:number,drainage_kg_m2:number,drainage_enthalpy_j_m2:number,
phase_heat_j_m2:number,mass_residual_kg_m2:number,mass_scale_kg_m2:number,
frost_vapor_in_j_m2:number,sublimation_vapor_out_j_m2:number,
condensation_vapor_in_j_m2:number,evaporation_vapor_out_j_m2:number,
snow_sw_j_m2:number,snow_lw_j_m2:number,snow_sensible_j_m2:number,
litter_to_snow_j_m2:number,
snow_energy_residual_j_m2:number,snow_energy_scale_j_m2:number}`. Its gross
fields, four directional vapor-energy fields, and four signed snow/contact
energy operands are ordered sums of the exact ordered phase subset; it may not
reconstruct them from net vapor. For each
clock, `post_snow` is the material after the sealed right-endpoint receipt:
`M_P,H_P` are that receipt's mass and enthalpy (both zero when null), and
`pre_snow` through the positive-duration phase interval precede that endpoint.
Again for each clock, and for their ordered daily sum, `mass_residual_kg_m2` is exactly
`(I_end-I_start)-(M_P+M_F-M_S-M_m)` and `snow_energy_residual_j_m2` is exactly
`(H_end-H_start)-[H_P+H_F-H_S+H_C-H_E+Q_SW+Q_LW+Q_sens+C-H_D]`, with the
symbols the disjoint prefix/remainder integrated operands already defined by
this revision. Its mass scale is the sum of the absolute uncancelled
`I_end,I_start,M_P,M_F,M_S,M_m`; its snow-energy scale is the sum of the absolute
uncancelled `H_end,H_start,H_P,H_F,H_S,H_C,H_E,Q_SW,Q_LW,Q_sens,C,H_D`.
`phase_heat_j_m2` is the separately summed diagnostic `Lf*M_m`, never a
substitute for or an extra term in the energy residual.

V3 sink construction independently reconstructs each PhaseClock and daily
prefix from pre/onset/post state, gross integrals, `H_D=Lf*M_D`, paired litter
receipt, age/history and next-clock drainage; it rejects missing, netted,
duplicate, foreign, reordered or rate-as-integral fields before publication.
V3 is one candidate state/sink/publication transaction: it reconstructs and
validates before commit, stages the existing native create-only publication
without visibility, then atomically commits material, cover/history, ground,
hydraulic candidate, cursor, sink and publication. Any validation, write,
link/manifest or late failure restores the prior owner and publishes neither
V3 bytes nor an orphan. It grants no default activation, WAT/PASS/general publication
qualification, watershed routing, or legacy V1/V2 consumer expansion.

## Revision 41. Continuous ordinary cold material support (prospective authority)

[DIRECT][Ran] The frozen supplied-May control reaches clock 36 with accepted
pre-state `S=0.08032922713858286 kg m^-2`, `f=0.027676284124843353`, and
therefore producer-localized covered mass `m=S/f=2.902457092008103 kg m^-2`.
The prior `[4,11]` response guard exposes a material-response support gap at
that producer endpoint. Independent review must still establish the complete
denominator, endpoint chronology, and receiver lineage before any trajectory
or localization claim beyond that observed rejection. The existing V1 raw basis remains immutable at SHA-256
`183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`.

[INFERENCE][Static] Ordinary resolved dry cold support is `1<m<=11 kg m^-2`
on the covered-mass basis, subject to every other revision 36--40 admission,
forcing, phase, solver-cap, closure, and atomicity requirement. It is one
canonical RK4 step-doubling solve and not a new low-mass solver. Before
integration, prepare both immutable qualified material responses. At every
stage select V2 for `1<m<4` and V1 for `4<=m<=11`; values at 4 always use V1.
This material partition is not a phase/event boundary: a stage may pass it
continuously inside the same canonical solve, with no restart, retry, or
failure-driven basis change. The two bases share the exact physical node
`m=4`; no interpolation, extrapolation, blended table, date/fixture selector,
precision retry, fallback, or alteration of V1 may bridge their supports.
`m<=1`, `m>11`, nonfinite material, basis/custody
mismatch, and all other unsupported phase or optical states retain typed,
atomic rejection.

V2 is a separately authenticated full-spectrum raw capture on the Chebyshev
nodes `[1,4]`, with its own header/digest and the same retained wavelength,
angular, and material primitive layout as V1. It must retain primitive arrays
for independent reconstruction. Its actual-forcing thermal and shortwave
preparation applies the existing angular, face, spectral refinement,
interpolation/omitted-series, reciprocal/passivity, and four-operand rules;
the V1 authenticated solar material triples may be copied byte-for-byte as
material primitives, but their low-mass boundary response is independently
qualified. A thermal-only asset never admits positive shortwave.

`INV-NATIVEGROUND-041`: both support responses bind their own authenticated
primitive basis before integration, and each stage selects only its current
mass support. Contract-derived tests retain V1 digest and all `4..=11`
results, prove exact node-4 joining and two-sided within-clock crossing,
exercise low thermal and actual positive-SW paths, reject each exterior and
basis mismatch atomically, and demonstrate that neither support basis reaches
the other by extrapolation. This prospective authority grants no whole-May
trajectory, full-B, release, default, or independent-acceptance claim.

## Revision 42. Bounded ordinary cover numerical support (prospective authority)

SC-SNOWCOVER physical cover remains `[0,1]`. Ordinary two-basis optical
preparation is numerically supported only for finite `0<f<=0.1`; exterior f
is typed atomic rejection, never a cover clamp, source adjustment, selector,
solver restart, or fallback. At fixed `m=S/f`, prepare both bases from the
same forcing and retain exact `f*covered+(1-f)*bare` snow, floor and reflected
top balance. Revision-41 current-stage V2/V1 mass selection and canonical RK4
step-doubling are unchanged.

Endpoint and actual-May f=.1 qualification retain every existing absolute
angular, face, spectral, interpolation, omitted-series, reciprocal, passive
and closure criterion. V2 additionally requires independent dense prepared
thermal snow/litter reconstruction and reciprocal receiver postings. V1
former-support outputs remain frozen; no representation-by-failure or bound
weakening is authorized. Published `raw_basis_sha256` remains caller V1
identity only; V2 digest/version is the separate authenticated internal engine
asset of SC-NATIVEPARAM-001 Revision 22, without public selector or grammar
change.

[INFERENCE][Static] Before measuring a new order-32 V2 reference capture,
freeze a separate spectral-accuracy allocation for the unchanged May forcing
cohort: the maximum absolute order-16 versus order-32 receiver power difference
must be <= `(1e-6 J m^-2)/(1800 s) = 5.555555555555556e-10 W m^-2`, separately
for snow and litter, at f=0.1 over the actual May downward-longwave values,
covered mass 1--4 kg m^-2 (one-sided at 1), snow temperature 265--273.15 K and
litter temperature 265--320 K. Retain the exact grid and coefficient-bound
protocol before execution. This allocates at most 1e-6 J m^-2 over one clock
under the checked power bound; it is an additional numerical-accuracy criterion,
not a claim that algebraic closure proves spectral accuracy. Existing angular,
face, interpolation and omission thresholds remain unchanged. The earlier
order-8/order-16 observations are diagnostic, not retroactive PASS/FAIL against
this new criterion. The order-32 capture is independent evidence, never a new
runtime asset or fallback. Cohort qualification does not establish a broader
forcing-domain accuracy claim.

`INV-NATIVEGROUND-042`: bounded f preparation authenticates both bases,
preserves affine tile accounting and SC-SNOWCOVER state semantics, rejects
exterior f atomically, and distinguishes V1 publication identity from V2
engine binding.

## Revision 43. Dry-arrival SWE geometry cache round-off (prospective authority)

[DIRECT][Ran] The retained unchanged-May r7 diagnostic rejects the ordinal-47
dry receipt before mutation with `m=4.80000000000000012e-4 kg m^-2`,
`swe=m/1000=4.80000000000000063e-7 m`, and derived readback
`1000*swe=4.80000000000000066e-4 kg m^-2`.  This is one adjacent binary64
representable value, not a changed receipt.  The diagnostic source, binary and
log are retained under the active package's `artifacts/may-diagnostic-r7/`.

[INFERENCE][Static] For a sealed dry arrival, the caloric receipt's
`m_receipt` (`kg m^-2`) and `H_receipt` (`J m^-2`) are the authoritative
material/energy stores.  `NativeGroundDrySnow.upper_mass`,
`upper_enthalpy`, and any partition stores retain those receipt-coordinate
values; no SWE conversion may replace, snap, re-round, or alter them.
`DirectSnowLayerState.mass_swe_m` is the derived water-equivalent geometry
cache `m_receipt / rho_water`, in metres, with `rho_water=1000 kg m^-3`.
It supplies thickness/thermal geometry only.  For this path the actual carry
is the clone of `DirectLaneFrame.native_ground_owner`, whose
`NativeGroundConsumer` retains its occupied-snow event through day-candidate
seed, commit and rejected retry.  That clone retains the sealed receipt,
upper/lower material and enthalpy stores, and the derived layer together; it
does not reconstruct a receipt, ledger term, cover observation, or published
V1/V2/V3 field from SWE. Existing V1/V2/V3 grammars and their readers remain
unchanged.

For an admitted finite positive dry receipt (`m_receipt > 1e-9 kg m^-2`),
both the derived SWE and its `kg m^-2` readback must be finite and positive.
IEEE-754 binary64 round-to-nearest-even of `fl(1000 * fl(m_receipt / 1000))`
is admitted only when its positive-bit-pattern distance from `m_receipt` is
at most one adjacent representable `kg m^-2` value.  This is a dimensional
cache-readback predicate, not a ledger, cover, solver, material-conservation,
or energy tolerance.  It deliberately excludes subnormal/zero/nonfinite
inputs through the existing donor guard and excludes every cache value more
than one ULP away.  The implementation must check this predicate before a
candidate is committed; it must never canonicalize the receipt or use the
readback as the material owner.

`INV-NATIVEGROUND-043`: contract-derived tests cover the actual
`0.00048 kg m^-2` receipt, both one-ULP rounding directions, power-of-two
neighbours across the admitted normal range, and a deliberately more-than-one
ULP corrupt SWE cache.  They prove receipt mass/enthalpy bit identity and
partition conservation after cache construction, retain atomic rollback for a
rejected cache, and prove that the native-owner day-candidate/commit/retry
path retains receipt, partitions and cache together. No numerical/ledger
tolerance, input value, cover rule, solver,
or public grammar changes under this revision.  Qualification, trajectory,
full-B, and default activation remain HOLD.

## Revision 44. Supplied V2 committed-day restart (prospective authority)

[INFERENCE][Static] A `supplied_native_ground_v2` job with exactly one
plant-free lane may stop only after a complete native-day sink and its
create-only day manifest have committed.  Its restart record is a closed,
canonical UTF-8 JSON object, separately SHA-256 authenticated by the caller,
and contains: schema/version; the complete runfile and supplied-input digests;
the run/lane/binding and V2 cold-support identities (including the engine-owned
optical asset identities); committed day ordinal/interval and next 48-clock
ordinal; every consumed endpoint/receipt identity; the committed native
consumer checkpoint; exact snow material (mass, enthalpy, phase, age), cover
`(f,A,D_prev,next_clock)`, soil/litter state, hydraulic static references and
carry, plant stress, and the committed native-day manifest/sink digests.  It
contains no mutable solver trial, partial proposal, inferred forcing, or
pointer identity.

Restart publication uses one create-only commit marker written last. Its
authenticated record names immutable staged checkpoint and committed-day sink
and manifest objects; neither staged object is a visible restart point alone.
Before the marker, recovery removes only the unreferenced staged objects or
retains them as non-authoritative debris, never replays or overwrites a visible
day. After the marker, recovery verifies every named prefix object before
restore. A process loss at each checkpoint-stage, sink-stage, day-manifest-stage
or marker-stage boundary therefore leaves either the prior committed prefix or
one fully verifiable next restart point; no order admits a visible day without
its recoverable custody.

Before creating the envelope or any derived restart/publication file, the CLI
emits and flushes one structured `supplied-native-checkpoint-ready` receipt to
stderr containing the independently retained checkpoint SHA-256 and proposed
prefix identity. The caller retains that stderr record outside the publication
directory and supplies the digest explicitly on resume. Receipt write/flush
failure is typed and leaves no envelope or visible day; a later envelope never
qualifies its own digest expectation.

Restore first independently hashes the record, runfile and complete supplied
document, then requalifies every day and cold clock from the supplied document.
It verifies the committed-prefix files and their manifests, strict cursor and
receipt prefix, exact static/profile/area/binding identities, and that the
first unconsumed clock is the required successor.  Only after all checks pass
may it construct a fresh private qualification seal and restore the owner.  A
missing, stale, foreign, corrupt, skipped, duplicate, mismatched, or
already-complete record fails before owner/output mutation; it never falls back
to initialization or replays a committed day.  Checkpoint creation, sink/day
manifest visibility, restored day commit, and final manifest remain separate
atomic boundaries: failure preserves the prior committed prefix and permits one
identical retry from that checkpoint.  No legacy callback, routing, default
activation, physics, tolerance, or C3 expansion is authorized.

`INV-NATIVEGROUND-044`: contract-derived tests require byte-identical committed
daily publication (including resumed day-two sink and day manifest) and
semantically identical final manifests except predeclared invocation/path
metadata, plus authoritative terminal custody, across uninterrupted and fresh
process 96-clock V2 runs; zero replayed day-one solver calls; exact first
resumed clock and single endpoint consumption; the same typed failure and
unchanged committed prefix for the frozen d8 clock-52 support failure;
rejection-before-mutation of
record/schema/digest/cursor/history/profile/area/future-input/seal/inventory
mutations; interrupted checkpoint/day/final-manifest recovery; late-day-two
rollback and one retry; and completed-run replay rejection.

The persisted cover owner is exact `(f,A,D_prev,N,site(tile,provider,sigma_topo),regime,next_clock)` custody. The persisted occupied owner is exact stage, endpoint source/event identity, validated caloric receipt including original vapor/witness operands, complete snow layer, and upper/lower mass/enthalpy; restore uses the same constructors and rejects altered custody before mutation.

## Revision 45. Ordinary cold suspension localizer (prospective authority)

[DIRECT][Static] SC-SNOWENERGY-001 `INV-SNOWENERGY-026` suspends the
resolved thermal/exchange representation when its total ice is at or below
`1 kg m^-2`; revision 19 supplies the conservative instantaneous common-node
projection. This revision selects and localizes that boundary for the ordinary
GenericCold V2 path only. It does not widen V1/V2, substitute bare radiation,
or authorize publication before the separately qualified finite-slab asset and
the complete continuation below are implemented and reviewed.

From immutable accepted GenericCold state with `0<f<=0.1`, `Hs<0` and
`m=S/f>1 kg m^-2`, the existing one canonical RK4 step-doubling controller
must distinguish: no crossing; an exact right-endpoint `S=f`; and a strictly
interior first crossing. A rejected stage/trial is never an event. For an
interior crossing, localize the first `S=f` on accepted elapsed geometry with
the existing coarse/fine, CFL, `225/256 s` cap, minimum-progress and rejection
rules; independent time refinement must agree within `1e-6 s`. While `Hs<0`
and the one-sided ice rate `v=dS/dt<0`, the localizer's canonical coordinate
is `x=(S0-S)/(S0-f)`, `S(x)=S0-(S0-f)x`, and
`dt/dx=(S0-f)/(-v)`, from accepted prefix `(S0,H0,t0)` to `x=1`.
It advances every ledger and `Hs` by the same chain rule
`d/dS=(1/v)d/dt`, comparing a coarse RK4 proposal to two half proposals.  For
a proposal ending at `x=1`, `k1..k3` use only `x<1`.  Its `k4` is the analytic
left limit `L_+=lim(m downarrow 1) RHS_V2(m,state)` obtained by evaluating the
admitted V2 response polynomial at its mathematical lower endpoint, with no
call to `raw_optics`, no `m<=1` argument and no elapsed time attached to that
stage.  The same `L_+` construction is used by each half proposal ending at
the endpoint.  Accept only if full and two-half event time and every owner
state/ledger meet the normal coarse/fine limits, and a separately replayed
full-versus-half/midpoint endpoint reconstruction agrees in time within
`1e-6 s`.  Thus the event state is the accepted one-sided limit, not an
epsilon sample.  Bracket clock, `Hs=0`, `S=f`, capacity, drainage and receipt
boundaries from the immutable accepted left state; localize the earliest
strictly-positive root, with contract priority `(clock, phase, suspension,
capacity, drainage, receipt)` only for equal certified times.  A certified
`Hs=0,S=f` tie is one atomic common-node event.  A rejected trial mints no
event.  A zero/reverse `v`, nonmonotone bracket or unsupported re-entry stops
at the accepted prefix and returns its typed physical result; it never falls
back.  A clock boundary limits a proposal without discarding its accepted
prefix.  Pre-event V2 applies only for `1<m<4` and V1 only for `4<=m<=11`.
At and below `m=1`, no positive-duration resolved optical, radiative, vapor,
sensible, or snow--litter exchange is evaluated.

At the one-sided event retain actual `S=f`, signed `Hs`, litter total water
`B`, litter liquid `W`, and litter enthalpy `Hl`; then apply revision 19's
common node with `H=Hl+Hs`. Compare `H` to `Lf*(W+S)` before division and
retain its distinct cold capacity, plateau latent interval, and warm capacity:
`Cd+2100*S+2106*B`, `Lf*(S+B)`, and `Cd+4218*(S+B)`. The resulting state is a
new physical regime selected before any continuation iteration:
`OrdinaryUnresolvedCommonNode`. It requires a separately authenticated,
source-qualified common-node response for actual forcing and carried cover;
the response must name its radiation, vapor, contact, phase, soil-face and
receiver operands and close all owner ledgers. Until that response is
qualified, return `Unsupported("ordinary unresolved common-node response")`
atomically. Do not delete ice, reset temperature, use bare radiation, extend
V1/V2 support, or convert the failure into a successful bare interval.

The qualified response is a distinct finite-slab basis on `0<=m<=1`, generated
from retained SNICAR/Mie/Warren transport primitives and authenticated
independently of V1/V2; it is not interpolation, extrapolation, or a widened
resolved response. It retains the exact bare endpoint at `m=0`, the one-sided
finite-slab endpoint at `m=1`, actual carried `f`, four shortwave groups and
actual longwave. It preserves CTSM's affine snow/bare composition
(`SurfaceAlbedoMod.F90:659--660`) and thin-snow receiver rather than
substituting bare radiation. Dry-ice vapor acts on covered `f`; native litter
availability acts on `1-f`. Immediate snow melt drains; snow-first melting
and litter-first freezing use revision 19's signed enthalpy projection. The
common-enthalpy controller labels cooling/refreezing as litter ice, fabricates
no snow history, and retains directional vapor, phase, radiation, soil-face
and receiver operands. Its basis identity is restart custody and a versioned
event-representation field.

For this zero-mass response only, define the dimensionless covered mass
`mu=m/(1 kg m^-2)` and interpolate in `eta=2*sqrt(mu)-1`. The canonical raw
capture nodes are `m_j=((1+cos(j*pi/64))/2)^2 kg m^-2`, `j=0..64`; each
thermal receiver/component retains the full degree-64 mass series and full
degree-16 material-temperature series (65x17 coefficients, with no omitted
coefficient tail). Capture stores ascending mass (`j=64..0`), with material
nodes `T_k=292.5+27.5*cos(k*pi/16) K`, `k=0..16`, and the nested temperature
check uses even `k`. Runtime evaluates `eta` directly, reads back every node,
and returns typed unsupported outside `0<=mu<=1` or `265<=T<=320 K` before
fit/evaluation. It evaluates exact bare at
`mu=0` and the finite slab at `mu=1`; neither endpoint is an extrapolation.
Qualification keeps the independent dense 77-mass holdout unchanged and
requires axis-isolated receiver/component checks at `f=0.1`: 65x17 versus
nested 33x17, and 65x17 versus 65x9, each at most `1e-4 W m^-2`. Shortwave
checks retain each band and direction separately so receiver or spectral
errors cannot cancel. These are response qualification checks, not a V1/V2
change or an authorization to use an unqualified asset.
The failed spectral order16-versus32 candidate remains failed evidence.
The successor uses fresh order64 Gauss-Legendre nodes on the unchanged
Warren-knot panel map and qualifies against order32 over the complete declared
mass/temperature/forcing domain at the unchanged `1e-6/1800 W m^-2` limit.
Both angular levels remain mandatory. The independent77-mass order32 holdout
remains excluded from fitting and retains its `1e-4 W m^-2` interpolation
criterion; this does not replace the separate order32-versus64 spectral test.
No failure narrows the temperature domain or relaxes a receiver tolerance.
The rejected 33-node linear-mass candidate
`c2e2973f35e71bc941f93db5d75f4d0d54eb83651fae0e4edbe6c6acbff3ad8a`
is denied and retained only as failed evidence; it is not a fallback or an
alternate response. The single replacement remains unissued until its complete
binary digest/manifest and qualification are admitted.

The common-node owner is `(S,B,W,I,H)` in tile `kg m^-2` and `J m^-2`, with
`B=W+I`, dry capacity `Cd`, and `Tf=273.15 K`.  The inverse is revision 19:
for `H<0`, `(T,W,I)=(Tf+H/(Cd+2100*S+2106*B),0,B)`; on the plateau, total
liquid is `H/Lf`, allocated first to a snow-to-litter melt transfer and then
to litter ice; above the all-liquid threshold,
`T=Tf+(H-Lf*(S+B))/(Cd+4218*(S+B))`.  This is a latent-energy threshold, not a
capacity.  Every inverse rejects nonfinite values, negative stores, capacity
overflow, or a reverse solid transfer.  Its finite projection, rather than a
heat-only rate formula, is binding: form
`Sraw=S+dt*q_si`, `Braw=B+dt*(q_lw+q_li)`, `Wraw=W+dt*q_lw`, and
`Htrial=H+dt*P`; then apply the revision-19 inverse to `(Sraw,Braw,Wraw,Htrial)`.
Here `q_si` is covered ice-vapor mass, `q_lw` is net native litter-liquid vapor
mass, and `q_li` is net native litter-ice vapor mass, each signed inward.
On a plateau with surviving snow its differential consequence is
`M=P/Lf-q_lw`, `dS/dt=q_si-M`, `dB/dt=q_lw+q_li+M`, and `dH/dt=P`; `M>0` is
snow melt.  On cooling `M=0`; the projector freezes litter liquid first,
with `F=-(P/Lf-q_lw)>0`, `dW/dt=q_lw-F`, `dI/dt=q_li+F` only while its donor
and capacity predicates hold.  In a cold state `M=F=0` and the same finite
projection assigns any admissible incoming material to ice.  These formulae
are consequences/checks of the finite projector, not permission to clip a
rate: a branch crossing (`H=0`, `W=0`, `S=0`, capacity or support boundary)
is localized before accepting a step.  Thus all regimes retain conservative
`dH/dt=P`, while labels retain `dS/dt=q_si-M` and
`dB/dt=q_lw+q_li+M`.  Refreeze never creates snow.  Full melt is tested before
division by `Htrial>=Lf*(Wraw+Sraw)`; if snow survives no bare interval is
available.  Melt transfers immediately to the litter receiver and is paired
once; no retained snow liquid or unlabelled residual is permitted.

At each common-node stage, the authenticated slab provides covered snow SW/LW
and covered-floor corrections; add bare-floor SW/LW on `1-f`.  Let `R_s,R_l`
be those signed receiver powers, `Q_g` the signed paired top-soil loss,
`Q_sens` the signed covered/bare sensible sum, and `E_si,E_lw,E_li` the
directional donor-enthalpy powers for the three vapor rates above.  Then
`P=R_s+R_l-Q_g+Q_sens+E_si+E_lw+E_li` (W m^-2).  Covered vapor uses existing
dry-ice saturation and donor enthalpy `hv(T)`; the complement uses the native
liquid/ice availability and donor rules.  Each directional term remains gross
in custody, never netted.  Soil faces use existing native stage-state
divergence; every top debit/soil credit pair is equal and opposite and the
bottom remains insulated.

The one controller owns cold localization and common-node time. At an accepted
resolved left state it brackets competing physical boundaries `(clock end,
Hs=0,S=f)` by their first positive one-sided support. It advances only to the
earliest; a tie is one common-node event with both endpoint constraints, not an
ambiguous fallback. For an `S=f` root, classical RK4 uses ordinary stages only
for `x<1`; its final tableau stage is the analytic left limit of the resolved
RHS at `S=f+`, evaluated from the admitted V2 primitive limit and never as an
`m<=1` optical call. The event state is that accepted one-sided limit; no
positive duration is charged to this stage. The common-node segment then uses
ordinary time-coordinate RK4 step doubling with the same controller limits,
ownerwise coarse/fine comparisons, `1e-9 kg m^-2`, `1e-6 J m^-2`, and `1e-6 s`
fractional budgets. A zero/reverse event derivative, nonmonotone bracket,
phase/domain failure, or exhausted support is typed failure, not a retry into
another solver.

Within this same canonical RK4 controller, monotone physical event
localization uses an event coordinate rather than admitting a truncated
time tableau. On the melting plateau select the chart before iteration only
when `M=P/Lf-q_lw>0` and `vS=q_si-M<0`. From immutable accepted snow `Sa`,
let `x=(Sa-S)/Sa`, `S=Sa*(1-x)`, and `dt/dx=Sa/(-vS)`. Integrate elapsed
time, H, all gross mass/energy/phase and soil-face receipts with identical RK4
weights after multiplying each physical derivative by `dt/dx`; reevaluate
physical rates at every stage. The coordinate owns S. Construct plateau
`W=H/Lf`, `I=Ia+integral(q_li dt)`, `B=W+I`, and check them against the finite
projector's raw-label/melt identities and independent total-water balance.
Do not clip a separately evolved mass residual. All stages `x<1` retain
positive snow; terminal k4 at exact `x=1` uses the common-node one-sided
`S=0+` law, pre-event cover and limiting radiation/vapor/sensible rates. This
zero-duration stage cannot withdraw finite material or evaluate bare-remainder
laws. The endpoint has exact coordinate S=0; integrated gross snow balance
must close under the unchanged owner tolerances before retirement.

Full and two-half paths reach the same coordinate endpoint. Admit only the
fine complete path after checking elapsed time, inventories, every soil store
and separate receipts against the existing fractional budgets, with the
independent subdivision/midpoint replay. The physical step at every stage
still satisfies CFL and the225/256 s cap; minimum progress/rejection limits
are unchanged. A tableau crossing reports only a suspected boundary, never
an accepted endpoint, time or receipt. The clock end competes with the event:
if the event is later, return to the immutable accepted state and complete
only the clock in ordinary time coordinates. Phase, capacity and donor limits
are checked throughout both halves; replay to the earliest qualified boundary,
without reusing a rejected half's receipts.

For a monotone phase gap g, the same controller uses `x=1-g/ga` and
`dt/dx=-ga/gdot`. Cold warming uses `g=H`, `gdot=P`. On the freezing plateau,
`W=H/Lf`, so W=0 and H=0 are one event; raw donor withdrawal margins remain
support limits. A zero/reversed derivative, inadmissible chart, competing
unresolved boundary or failed refinement remains typed failure, not another
solver. Required vectors include truly variable mass rate
`dS/dt=-(a+bS)` with exact event time `ln(1+bSa/a)/b`, variable power and soil
faces, clock-before-event, phase competition, exact endpoint and complete
gross receipt closure. This coordinate chart changes localization only, not
the constitutive process or the common-node physical projector.

`SC-SNOWENERGY-001 INV-SNOWENERGY-026` remains the Stage-3 owner and suspends
its exchange at this boundary. `OrdinaryUnresolvedCommonNode` is exclusively
the native-ground V4 owner after the atomic event; neither owner may evaluate,
admit, or publish the other's positive-time exchange for the same ice.

`NativeDailySinkV4={schema:"openwepp.native-daily-sink",version:4,
sink_id:SinkId,binding:Binding,identity:DayIdentity,requests:[Request;24],
rain_receipts:[Receipt;24],initial_state:ColumnState,final_state:ColumnState,
authoritative:Authoritative,diagnostics:DiagnosticsV4,residuals:Residuals,
plant_free:PlantFreeDay,cold_snow:CommonNodeColdSnowV4,
common_node_continuation:CommonNodeContinuationV4}`; every field is required
and objects deny unknown fields.  All named non-V4 types retain their exact V2
definitions. `DiagnosticsV4={hourly:[HourlyDiagnosticV2;24],
vapor_energy_in_j_m2:number,vapor_energy_out_j_m2:number,
wb14_partitions:[Wb14Partition;24],gross_melt_kg_m2:number,
gross_freeze_kg_m2:number}`.
`CommonNodeColdSnowV4={control:"ASSUMED_FOR_EXECUTION",raw_basis_sha256:string,
initial_snow:PhaseSnowStateV3|null,final_snow:PhaseSnowStateV3|null,
initial_cover:Cover,final_cover:Cover,clocks:[ClockV4;48],
snow_residuals:Residuals,combined_residuals:Residuals}`.
`ClockV4={kind:"cold_v2",cold:Clock}|{kind:"phase_v3",phase:PhaseClockV3}|
{kind:"common_node_v4",common_node:CommonNodeClockV4}`;
`CommonNodeClockV4={identity:ClockIdentity,request_interval_id:u64,
thermal_interval_id:u64,cover_proposal_id:u64,prefix_elapsed_s:number,
common_elapsed_s:number,remainder_elapsed_s:number,pre:ResolvedContactPreStateV4,
event:CommonNodeStateV4,post:CommonNodeStateV4,basis:BasisV4,
integrals:CommonNodeIntegralsV4,litter_drainage:null|DrainageReceiptV3,
ground:GroundClock,prefix_ground:GroundClock,prefix_snow:SnowFlux,
contact_snow:PhaseSnowStateV3,event_ground:ColumnState,
contact_projection:ContactProjectionV4,common_ground:GroundClock,
bare_remainder:BareRemainderV4|null,radiation:RadiationCustody|null,
endpoint_receipt:DrySnowReceipt|null,pre_cover:Cover,post_cover:Cover}`.
`ResolvedContactPreStateV4={snow:PhaseSnowStateV3,
litter_total_kg_m2:number,litter_liquid_kg_m2:number,
litter_ice_kg_m2:number,litter_enthalpy_j_m2:number,
litter_temperature_k:number}` is the nonprojected resolved left state:
`snow.enthalpy_j_m2` is its signed resolved cold enthalpy and its litter fields
must equal `ground.pre_state.litter` before the prefix. It is never passed to
the revision-19 inverse. `event` is the zero-duration, revision-19 projected
contact state; `post` is the accepted common-node state before the sealed
right-endpoint receipt. `prefix_elapsed_s` advances from `pre` to `event`,
`common_elapsed_s` advances from `event` to `post`, and an admitted later bare
`remainder_elapsed_s` starts only after the qualified snow-exhaustion transition below; the
three sum to 1800 s. `ground.pre_state`/`ground.post_state` bind matching
litter states at clock endpoints, so the projection is recorded once rather
than skipped or duplicated.
`ContactProjectionV4={snow_to_litter_melt_kg_m2:number,
litter_freeze_kg_m2:number,litter_to_snow_heat_j_m2:number,
meltwater_enthalpy_to_litter_j_m2:number}` retains gross zero-duration
projection operands separately from positive-duration common-node integrals.
It reconstructs the revision-19 inverse from `prefix_ground.post_state`
and resolved snow at contact; signed cold content is included in the heat
pair rather than silently netted against meltwater latent enthalpy.
`BareRemainderV4={elapsed_s:number,ground:GroundClock}` is present iff
snow is exhausted and remaining elapsed time is positive; otherwise null.
`prefix_ground.pre_state` equals whole-clock `ground.pre_state` and its
poststate is the resolved one-sided state before projection. `prefix_snow`
contains the separate integrated resolved snow operands over `prefix_elapsed_s`,
and `contact_snow` is the actual one-sided snow state before projection,
including signed cold enthalpy and age. Reconstruct its mass and enthalpy from
`pre.snow` and every uncancelled prefix operand using the existing V2 cold
closure equations; its mass equals the localized carried-cover threshold.
The contact projector consumes `contact_snow` and `prefix_ground.post_state`,
not the clock's initial snow state or already projected event state. `event_ground`
is the full postprojection column, including every unchanged soil store.
`common_ground.pre_state==event_ground`; its poststate is the full column
at the end of the common-node segment, including every soil store at `S=0`
when exhausted. The bare segment starts at exactly that full poststate and
ends at whole-clock `ground.post_state` before the sealed endpoint material
transaction. Its elapsed time equals `remainder_elapsed_s`; absent bare
continuation leaves the common segment poststate as the elapsed endpoint.
Every segment retains its own gross HourlyLedger, top/internal face pairs,
soil phase totals and contact operands. The whole-clock ledger is their
componentwise sum plus the separately recorded zero-duration projection,
with endpoint material and the later hydraulic transaction each counted once
at their existing location. Independent reconstruction checks each segment,
exact state joins, duration sum and complete aggregate; a daily sum alone
cannot substitute for these checks. Public readers reject missing segment
states, mismatched soil stores, duplicated contact/melt, and reordered or
nonclosing segment ledgers before accepting V4.
`CommonNodeStateV4={snow_ice_kg_m2:number,litter_total_kg_m2:number,
litter_liquid_kg_m2:number,litter_ice_kg_m2:number,enthalpy_j_m2:number,
temperature_k:number}` and must be exactly its revision-19 inverse.
`BasisV4={id:string,sha256:string,primitive_sha256:string,
factor_sha256:string,source_sha256:string}`.
`CommonNodeIntegralsV4={snow_ice_vapor_in_kg_m2:number,
snow_ice_vapor_out_kg_m2:number,litter_liquid_vapor_in_kg_m2:number,
litter_liquid_vapor_out_kg_m2:number,litter_ice_vapor_in_kg_m2:number,
litter_ice_vapor_out_kg_m2:number,melt_kg_m2:number,freeze_kg_m2:number,
drainage_kg_m2:number,drainage_enthalpy_j_m2:number,snow_sw_j_m2:number,
snow_lw_j_m2:number,litter_sw_j_m2:number,litter_lw_j_m2:number,
sensible_j_m2:number,snow_sensible_j_m2:number,litter_sensible_j_m2:number,
soil_top_debit_j_m2:number,soil_top_credit_j_m2:number,
ice_vapor_in_j_m2:number,ice_vapor_out_j_m2:number,
liquid_vapor_in_j_m2:number,liquid_vapor_out_j_m2:number,
litter_ice_vapor_in_j_m2:number,litter_ice_vapor_out_j_m2:number}`; all are
finite integrated quantities. Directional masses and energies are nonnegative;
receiver/face powers are signed integrated J m^-2.
Every event clock joins exactly one clock identity in chronological order, and an endpoint receipt follows all
positive-duration segments exactly once.
`CommonNodeContinuationV4={clock_ids:[ClockIdentity;1..48],basis:BasisV4,
mass_residual_kg_m2:number,mass_scale_kg_m2:number,
energy_residual_j_m2:number,energy_scale_j_m2:number}`.  It reconstructs each
raw/projected update, every gross vapor and phase operand, paired drainage and
soil receipt, and all daily residuals from uncancelled operands. Header-first
readers preserve V1/V2/V3 bytes. V4 rejects missing/foreign/reordered IDs,
invalid digest, netted operands, rate-as-total, duplicate pair, bad inverse or
nonclosing owner/day. Revision49 committed-V4 checkpoint wrappers add
`{v4_basis:BasisV4,common_node:CommonNodeStateV4,event_clock_ids:[ClockIdentity;1..48],clock_cursor:u64}`;
restore validates this complete object before mutation and resumed/uninterrupted
V4 bytes must match.

Revision47 replaces V4's energy-bearing residual objects with
`MaterialResidualsV4={mass_kg_m2:number,liquid_kg_m2:number,ice_kg_m2:number,
mass_scale_kg_m2:number,liquid_scale_kg_m2:number,ice_scale_kg_m2:number}`.
All numbers are finite binary64 and every scale is nonnegative. V4 root gains
required `energy_accounting:EnergyAccountingV4`; V4 `residuals`,
`cold_snow.snow_residuals`, and `cold_snow.combined_residuals` are exactly
`MaterialResidualsV4`. V1--V3 definitions, bytes, numerical order and
semantics are unchanged.

`EnergyBalanceV4={residual_j_m2:number,scale_j_m2:number}`;
`OwnerEnergyBalancesV4={snow:EnergyBalanceV4|null,litter:EnergyBalanceV4|null,
joint_surface:EnergyBalanceV4|null,soil:[EnergyBalanceV4;10],
system:EnergyBalanceV4}`; `ClockEnergyBalancesV4={identity:ClockIdentity,
balances:OwnerEnergyBalancesV4}`;
`EnergyOwnershipTransferV4={identity:ClockIdentity,
kind:"merge_surface"|"retire_joint",elapsed_s:number,balance:EnergyBalanceV4}`;
and `EnergyAccountingV4={scope:"snow_litter_soil_owner_epochs",
clocks:[ClockEnergyBalancesV4;48],ownership_transfers:[EnergyOwnershipTransferV4;2..96],
daily:OwnerEnergyBalancesV4}`. Objects deny unknown fields. Each clock entry
has exactly its `cold_snow.clocks[k]` identity. A null owner has no in-scope
interval or instantaneous transaction; it never means unchecked or zero. An
active zero-energy owner retains a finite balance. An existing snow store at
zero H is active; positive right-endpoint snowfall creates an instantaneous
snow owner, while a structural zero/null receipt does not create a store.
Every common-node clock has
exactly two transfers, in clock order, `merge_surface` before `retire_joint`;
the bounded V4 path admits no joint owner surviving a clock or day.

Only `common_node.common_ground` gains `energy_owner:"joint_surface"` and
`common_node.ground` gains `energy_owner:"composite_surface_epochs"`.
Prefix and bare grounds remain ordinary. V4 hourly diagnostics gain required
`energy_scope:"separate_litter"|"composite_surface_epochs"`, composite iff
either associated half clock is common-node. Literal authoritative totals keep
their existing meanings and do not relabel snow operands as litter operands.

Positive-duration common-node `snow_contact_out_j_m2` is exactly zero.
The separately evidenced zero-duration contact projection remains separate;
whole-clock contact sums only resolved contact plus that instantaneous
projection. `Lf*melt` in the joint epoch is internal joint energy, not an
external receipt. Missing, duplicate, foreign, reordered, or mismatched owner,
scope, transfer, soil, identity, or raw operand is typed atomic failure.

For this ordinary common-node regime, localize the first actual `S=0` boundary
from immutable accepted state with the existing controller, retaining the
`1e-6 s` event/refinement predicate and all ownerwise mass/energy bounds. The
complete snow balance includes gross frost, sublimation and snow-to-litter
melt; endpoint deposition is unavailable before its timestamp. No negative
trial, small positive residual or netted cancellation establishes exhaustion.
At the admitted event require zero snow ice and zero remaining snow-owned
enthalpy, preserving actual signed combined `H`, litter `B/W/I`, all soil
stores, cumulative gross transfers and pre-event age/history evidence.
Continuous melt already credited its receiving litter and latent enthalpy:
at retirement assign `H_l=H` and retain `B/W/I` without a second meltwater,
latent-heat or cold-content transfer. Negative litter enthalpy or litter ice
is governed by the native inverse and is not remaining snow.

On the joint candidate only, retire matching occupied snow custody and advance
the sole canonical snow-free native ground solver from the event time to the
original clock end, with unchanged actual forcing and live wet litter/soil.
The equations and phase/capacity/donor guards are Algorithm and numerics and
Event functions and controller above; dry forcing means no rainfall, not zero
litter water. Whole-tile bare radiation, sensible and phase-dependent vapor
replace occupied area weighting after the event. No snow optical/vapor/contact
exchange or snow age advance acts on this remainder. Distinct prefix, common
node and bare ledgers reconstruct the original clock once; terminal bare state
belongs to `ground.post_state`, while `CommonNodeStateV4.post` denotes the last
common-node state before the bare remainder. Zero remainder performs no bare
integration. Apply the sealed right-endpoint receipt exactly once after elapsed
completion and complete the existing cover/history transaction once, retaining
canonical next-clock drainage. Commit snow retirement, ground, cover, cursor,
receipt/replay state and publication together only after every segment and
closure succeeds; any later failure rolls back the whole candidate. This
extends only the ordinary exhaustion join: revision18 initial-receiver
restrictions and revision24 June-specific eligibility remain unchanged for
their historical entries. Surviving snow prohibits this bare continuation.
Endpoint snowfall, cover history/drainage, cursor, sink and publication remain
unchanged until the complete response and V4 representation are qualified.

Required red-before-production vectors cover above/equal/below, no crossing,
interior and exact-end crossing, phase-onset competition, rejected trial
non-event, sufficient/insufficient common-node heat, surviving ice, zero
remainder, and late rollback. Exhaustion vectors additionally cover wet
plateau/warm/cold litter, no duplicate historical melt/cold debit, gross
sublimation/frost/melt balance, endpoint snowfall after bare, native vapor
phase/donor signs, capacity rollback and uninterrupted/restart equality. They prove no positive-duration resolved optical
evaluation at/below suspension and retain the revision-44 clock-52 support
failure as the historical baseline until this boundary has a qualified
ordinary unresolved response.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-045` | Suspension is first localized from accepted GenericCold support; contact preserves signed snow/litter heat and an unqualified unresolved continuation fails before mutation. | INV-NATIVEGROUND-021, INV-NATIVEGROUND-038--042, INV-SNOWENERGY-026 | Typed unsupported failure and whole-candidate rollback. |

## Revision 46. Fixed-mass wet-litter thermal support and soil-event custody (prospective authority)

[DIRECT][Static] This is a bounded numerical-support amendment to the existing ordinary Euler/full-two-half controller. It replaces the warm-only fixed-mass wet-litter support calculation with one branch-parameterized calculation; it does not introduce a solver, fallback chain, changed forcing, tolerance, or common-node RK4 physics. It supersedes only conflicting revision-45 candidate-certificate wording; every revision-45 guard, controller, receipt, closure and failure posture remains binding. Existing warm active-vapor NG-E-003 behavior remains unchanged. Cold starts carrying active vapor, capacity-active/material-transfer starts, dry litter, icy/cold soil starts, and every other excluded state retain their existing canonical method and typed response; this amendment makes no stability claim for them.

For either selected wet branch, evaluate canonical physical rates before candidate construction and use the immutable elementary start. Require free litter with `0<M_l<B_l`; no material ingress or drainage; exactly zero canonical vapor rates at start; and every soil layer fixed-water, all-liquid, and warm. Frozen litter additionally requires `I_l=M_l`, `W_l=0`, and either `H_l<0` or `H_l=0` with strictly negative outgoing `dH_l/dt`. Warm litter retains its established liquid/free predicates. A soil temperature strictly above `Tf` is warm. At exactly `Tf`, canonical right-hand outgoing direction and physical face divergence select warm for positive tendency, cold for negative tendency, and leave zero tendency inactive for that piece. Selection is refreshed at each elementary start. A frozen-litter soil-Tf start departing cold is outside this support and follows the existing cold-soil response; a warm-litter departure outside its envelope retains its existing `NumericalSupportLimited` halve/replay response, without a zero-time loop, weaker support, or a new hard guard.

Let `Ktop=[d_l/k_l+d_1/k_1]^-1`, `As=rho*cp*g_ground`, `Rmax=4*epsilon*sigma*(320 K)^3`, and `Cd_l=d_l*rho_ld*c_ld>0`, with conductances in `W m^-2 K^-1` and `Cd_l` in `J m^-2 K^-1`. Each selected proposal must satisfy `h <= 0.5*Cd_l/(Ktop+As+Rmax)`, as well as the unchanged all-layer conductive CFL, 900-s, remaining-time, forcing/event and support limits. Refresh all rates, conductances, predicates, and this ceiling for every coarse piece, each sequential fine half, and every localization replay. Invalid/nonfinite operands retain their existing hard failures. This support remains outside `stage_rates`; common-node behavior is unchanged.

The unchanged guarded Euler candidate has fixed total litter mass. Define `a=0.5*(1-cos(pi*M_l/B_l))`. Let `Tmin`/`Tmax` be the minimum/maximum of the selected litter caloric map evaluated at the immutable start and certified endpoint `tau`. A complete frozen piece requires `250 K<=Tmin<=Tmax<=Tf` and `a*qs_i(Tmax,P)<=q_air<=qs_i(Tmin,P)`; a complete warm piece requires `Tf<=Tmin<=Tmax<=320 K` and `a*qs_l(Tmax,P)<=q_air<=qs_l(Tmin,P)`. Every soil layer must remain warm/all-liquid, fixed-water, and in `[Tf,320 K]` over the certified domain. These endpoint checks are valid because fixed-mass fixed-phase caloric maps and conductivities are affine/constant; the ice saturation derivative is positive on `[250 K,Tf]`. They certify support only, not a changed physical trajectory or global adaptive-mesh stability.

For certification only, write each canonical elementary-start enthalpy path as `H_a(t)=H_a,start+t*F_a`. Frozen litter, warm litter, and warm soil meet their phase boundaries at `H_l=0`, `H_l=Lf*M_l`, and `H_i=Lf*M_i`, respectively. Let `tau` be the earliest genuinely directed intersection in `(0,h]`; if none exists, `tau=h`. An intersection after `h` is not a certificate endpoint. Evaluate the selected litter map and every soil envelope only through `tau`; this truncates the certificate, never the candidate, receipts, event time, or committed state. A frozen-litter `H_l,start<0,H_l,end>=0`, warm-litter `H_l,start-Lf*M_l>0,H_l,end-Lf*M_l<=0`, or warm-soil `T_i,start>Tf,T_i,end<=Tf` crossing is provisional physical event evidence, not ordinary completion or automatic support rejection. Preserve competing crossings; fine trajectories alone own their chronological identities/times, and existing localization/bracket/grouping/priority rules select the earliest. No temperature/enthalpy projection, phase clipping, receipt omission, or time allowance is permitted. A finite failed non-event humidity/envelope certificate uses shared halve/replay/minimum-progress rules; it cannot deselect a selected branch or invoke weaker support. Hard arithmetic, inversion, conservation, capacity and ownership failures retain precedence.

At `S=0`, retire the joint common-node owner into ordinary litter by assigning `H_litter:=H_joint`, retaining canonical material labels and unchanged soil. This exact zero-duration ownership transformation is neither external energy nor a repeated latent/cold transfer. Owner reconstruction must telescope exact pre-contact, joint, and ordinary-litter epochs with uncancelled external and paired-face operands; it must not invent continuous snow--litter contact heat as a closure residual.

Required red-before-production vectors cover both-sign frozen-litter perturbations; ceiling/Jacobian and above-ceiling cases; frozen/warm humidity certificates and deadbands; active-vapor, dry, capacity and icy-soil exclusions; both fine halves/replays and selected-no-fallback; frozen/warm/soil crossings, including top/deeper, soil-first, litter-first and simultaneous cases; soil-Tf negative/positive/zero directions; actual adjacent endpoint/receipts and subsequent existing-regime selection; and joint-to-litter exact ownership handoff with independent epoch telescoping. Production qualification retains unchanged day-one/dry bytes, independent dual-arm mass/energy/time evidence, V4 custody/restart, full regression and strict lint.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-046` | A selected fixed-mass wet branch refreshes its full support and complete/prefix certificate at every canonical proposal; physical crossings remain chronological event evidence, while non-event certificate failure cannot fallback. | Existing Euler/event authority; REF-NG thermal, saturation, conductance and caloric primitives; static derivation in package continuation-2 artifacts. | Existing typed hard failures retain precedence; finite non-event certificate failure halves/replays; no branch deselection or state mutation on rejection. |

## Revision 47. V4 owner-epoch energy accounting (prospective authority)

[DIRECT][Static] This unreleased-V4 accounting amendment supersedes the
revision45--46 interpretation that a positive-duration common-node
`snow_contact_out_j_m2` may be inferred from a constituent closure. It changes
neither solver states, forcing, tolerances, physical rates nor V1/V2/V3.
Energy admission is `EnergyAccountingV4` above: raw records are the sole
source; serialized residuals are assertions independently recomputed from
those records and never source inputs.

For cold_v2 use separate snow/litter, ten soil owners, endpoint material and
system; for phase_v3 use its resolved/phase segments and joins; for
common_node_v4 use, in order, resolved prefix, zero-duration projection,
merge, joint segment, retirement, optional bare remainder and endpoint
material. Snow and litter balances cover only their separately owned epochs;
joint H is not diagnostically partitioned. Each constituent must pass before
an aggregate; opposite errors may not cancel. Soil i is
`dH_i-incoming_downward_face+outgoing_face`; system uses actual
snow+litter+soil endpoints and external physical operands, counting joint H
once. Scales sum absolute endpoint and original operand/face magnitudes before
netting. Day and two-day folds use original boundary stores and gross operands,
never prior residuals; ownership birth/death is not external flux.

The zero-duration projector independently checks
`dHs-Q_litter_to_snow+H_meltwater_to_litter=0` and
`dHl+Q_litter_to_snow-H_meltwater_to_litter=0`, with material/phase checks and
unchanged soil. It may not invent an absent operand. The merge record has
`elapsed_s=prefix_elapsed_s`, the same clock identity, and follows projection
without adding elapsed time. At that exact timestamp,
`Hs_projected=contact_snow.H+projection.heat-projection.meltwater_H` and
`Hl_projected=prefix_ground.post_state.litter.H-projection.heat+projection.meltwater_H`;
merge residual/scale are `event.H_joint-Hs_projected-Hl_projected` and the sum
of their absolute magnitudes with `abs(event.H_joint)`.

For the positive-duration joint epoch,
`r_joint=dH_joint-snow_SW-snow_LW-litter_SW-litter_LW-sensible_in+
soil_top_debit-ice_vapor_in_H+ice_vapor_out_H-liquid_vapor_in_H+
liquid_vapor_out_H-litter_ice_vapor_in_H+litter_ice_vapor_out_H`.
There is no common contact, melt, drainage, latent, cold-content or correction
term. At `S=0`, retirement requires exact material labels and soil and
`r_retire=common_ground.post_state.litter.H-post.H_joint`, with scale the sum
of both absolute terms; `elapsed_s=prefix_elapsed_s+common_elapsed_s`.
Bare starts at that exact state and uses ordinary equations. No transfer may
repeat heat, meltwater, latent or cold content.

Producer typed receipts retain ordered epoch custody. Direct validates every
segment, projector, transform, soil and owner before hourly/day commit; the
writer emits the closed V4 schema; readers reconstruct the raw equations and
reject nonzero common contact. Restart binds immutable identities, scopes and
transfer order before mutation. Required red vectors include nonzero common
contact, altered projection/joint H, dropped vapor, joint melt treated external,
missing/duplicate/reordered transforms, bad null/cardinality/identity/scope,
and cancelling owner/segment errors. Implementation, trajectory, restart,
publication and qualification remain HOLD pending same-reviewer verification.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-047` | V4 retains separate, joint and retired energy-owner custody and reconstructs every segment, ownership transformation, soil owner and system balance from raw operands before admission; no inferred common contact or ordinary litter closure spans a joint epoch. | Revision 47 `[DIRECT][Static]`; existing canonical projection, joint integrals and owner conservation. | Typed atomic failure before clock/hour/day commit, publication or restart mutation for missing, mismatched or nonclosing custody. |

## Revision 48. Complete common-receipt operand aliases (prospective authority)

[DIRECT][Static] The unreleased V4 common integrals additionally expose the
already integrated `snow_sensible_j_m2` and `litter_sensible_j_m2` as required
finite signed external receiver energies in J m^-2. Their provenance is the
existing common-node snow/litter sensible powers and their accepted quadrature;
neither is a partition inferred from state change or closure. Validate
`sensible_j_m2 = snow_sensible_j_m2 + litter_sensible_j_m2` with the unchanged
energy bound `1e-6 J m^-2 + 1e-8*sum_abs_energy`, whose scale for this identity
is the sum of the absolute total and both original components. The joint
residual uses the total exactly once. Joint, system and period scales use
`abs(snow_sensible_j_m2)+abs(litter_sensible_j_m2)` in place of the absolute
net total, never both. Other original operands and boundary scales remain as
in revision47; no residual, forcing, solver or tolerance changes are authorized.

The common ground receipt is a literal typed projection of the same immutable
integrals. In particular `ledger.sensible_j_m2=-litter_sensible_j_m2` exactly;
snow sensible has no litter-ledger alias. Every other serialized common receipt
alias, aggregate identity and required-zero field must also match its canonical
integral mapping before Direct admission, publication and reader acceptance.
Independent internal soil faces remain primary operands with paired signs and
owner closure. Coordinated changes to common, whole-clock, hourly and daily
literal totals may not evade this check. Missing components, conflicting
aliases, nonfinite values, aggregate inconsistencies or changed required zeros
fail atomically with typed errors. Required vectors include such coordinated
mutations and opposing sensible components to check uncancelled scales.
V1/V2/V3 bytes and equations remain unchanged. Implementation qualification
remains HOLD until independent review, executed checks and physical comparison.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-048` | V4 common receipts bind every literal alias to retained canonical integrals, including both signed sensible receiver operands and their total; gross sensible components survive in owner/system scales. | Revision 48 `[DIRECT][Static]`; existing common-node quadrature and revision47 owner conservation. | Typed atomic rejection before admission, publication or restart mutation for absent or inconsistent operand custody. |

## Revision 49. Retired-event V4 checkpoint custody

[DIRECT][Static] Clarifies revision45 checkpoint metadata under revision47
owner retirement. Existing physics, forcing, tolerance and inner consumer-state
representation remain unchanged.

For a committed V4 day, schema `openwepp.supplied-native-v2-restart`, wrapper
version2 retains every existing version1 custody field and appends exactly:
`v4_basis:BasisV4`, `common_node:CommonNodeStateV4`,
`event_clock_ids:[ClockIdentity;1..48]`, `clock_cursor:u64`.
Use explicit closed version-specific DTOs; dispatch by schema/version before
full deserialization, reject unknown versions/fields and require canonical
reserialization equality. Version1 remains byte-for-byte unchanged for a
committed non-V4 day. The inner consumer-checkpoint version does not change.

`common_node` is immutable historical evidence: the terminal state of the
last chronological common-node epoch in the committed day, at canonical S=0
retirement and before its bare remainder. It is neither a live joint owner
nor the midnight initialization state. Current simulation state remains
exclusively the canonical consumer checkpoint. Do not compare historical H
with midnight litter H or replay/install this event as present state.

`v4_basis` equals the committed day's common-node basis and every common-clock
basis. `event_clock_ids` are exactly that day's chronological common-clock
identities and equal its continuation IDs. `clock_cursor` is the next unconsumed
clock at the day boundary and equals both existing next_clock_ordinal and the
consumer cursor; it is not last-common-clock ordinal plus one. Metadata is
committed-day scoped, not new cumulative mutable event history.

Serialization derives these fields from immutable validated typed records.
Restore independently authenticates and fully validates the committed sink,
using newly requalified input parameters for both staged recovery and committed
prefix paths, before extracting expected metadata and terminal custody. The
transient expected witness binds the authenticated sink digest, all four fields
and its actual terminal ground/snow/cover custody. Direct validates the complete
witness, wrapper/sink version agreement, canonical restored current state and
all existing receipt, endpoint, asset, static-reference, profile and cursor
predicates before installing any owner or stress state. The sink's existing
energy scopes and ordered merge/retirement records are validated and bound by
its immutable bytes, not copied into a mutable second trajectory. Version1
paired with a V4 sink rejects for missing required custody.

Missing/foreign basis, changed historical or terminal state, nonzero historical
snow, absent retirement, missing/duplicated/reordered event IDs, changed cursor,
missing fresh parameters, wrapper downgrade, unknown fields or unsupported
version fail atomically. Existing immutable envelope/marker/transaction formats
may carry the checkpoint bytes/digest without a format change.

The existing `--supplied-native-resume` and
`--supplied-native-stop-after-commit` flags may be combined: authenticate and
restore first, execute/checkpoint the next previously unconsumed NONFINAL day,
then stop. Never stop at or reexecute the restored day. Existing digest,
replay, completed-run and final-day-checkpoint restrictions remain binding.
If only the final day remains, reject this stop request before executing or
mutating the resumed state; do not publish a completed-run checkpoint.

Required derived vectors: unchanged legacy checkpoint bytes; actual fresh-process
V4 resume and uninterrupted byte equivalence; both staged and committed recovery;
late failure/process-loss/orphan/retry/replay; each metadata and terminal-custody
poison above; combined flags on a valid nonfinal next day and final-day rejection.

INV-NATIVEGROUND-049: V4 restart binds immutable retired-event metadata
and validated present-state custody independently, with complete versioned
admission before mutation; historical joint state is never installed as current.
Production/restart qualification remains HOLD until execution and dual review.

The chained restart vector must also start from an actual V4 checkpoint A:
fresh resume+stop executes the next nonfinal day B and emits its own checkpoint;
another fresh process independently authenticates B and resumes final day C.
Compare exact B/C outputs with uninterrupted execution and prove A/B are not
reexecuted on the valid chain. Retain successor-B checkpoint/marker corruption
and completed-replay rejection with full file/state preservation. If B is
non-V4 its wrapper is version1 under the same symmetric version mapping.
This requires a separately named four-day mechanical fixture for the current
cohort (day2 is V4); it does not extend the frozen96-clock scientific claim.


| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-049` | V4 restart binds immutable retired-event metadata and validated current-state custody independently; historical joint state is never installed as current. | Revision49 `[DIRECT][Static]`; revision47 owner retirement and revision44 authenticated restart. | Typed atomic rejection before owner/stress installation or resumed execution for inconsistent version, metadata, source or terminal custody. |

## Revision 50. Native vegetated material receiver (adopted static authority)

This is the sole native-specific authority for the bounded one-OFE annual V3
route in `SC-NATIVEPARAM-001` revision 24.  It adopts that bounded interface with this material authority, but does not
authorize a default, alter V1/V2 bytes or grammar, or authorize broad forest,
rangeland, tillage, management-transfer, multi-OFE, or biochemical-energy
behavior.  `SC-RESIDUE-001` remains sole owner of dry-material source state and
its unchanged TOTAL recurrence/consumers; its v27 dry-versus-wet custody remains
in review.  This section prints all authority needed by the native receiver;
neither draft RESIDUE prose nor a package note grants permission by reference.

### Source anchors, state and domains

Pinned source authority is `/workdir/wepp-forest_260430_baseline` commit
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70`, `decomp.for:538-605,609-636,645-707`,
initialization, and `watbal_hourly.for:1021`, together with SC-RESIDUE-001
`INV-RESIDUE-024`. For each source regional pool `j` (standing `S`, ridge
`Ridge`, rill `Rill`), retain a finite nonnegative source TOTAL `T_j` and its distinct
finite nonnegative physical and numerical-origin components `P_j,N_j`.
`T_j` remains the source-consumer value; `P_j+N_j` is not substituted for it.
All terms below are `kg dry m^-2` on their declared regional basis except
`x=E*oratea` (dimensionless), `w` (dimensionless), `rho` (`kg m^-3`), `c`
(`J kg^-1 K^-1`), `dz` (m), `Md` (`kg m^-2`), `Cd` (`J m^-2 K^-1`), `H,Q`
(`J m^-2`), and `Tdonor,Tf` (K). `M_flat` is dry areal mass and is never the
conductive heat flux `G`.

The authenticated prestate includes active cohort count, initialized source pool
identities, `FI=FERIND`, `PS=PSZIND`, source `TFC`, `ENV`, rates and every
operator bit. `ENV` includes the source temperature factor and applicable
standing/flat water factor; `x=ENV*FI*PS*oratea`. `x>=0`, `0<=FACT<=1`, `0<=w<=1`,
`w=(rspace-width)/rspace` with `rspace>0` and `0<=width<=rspace`; `rho,c>0`.
Physical standing is exactly zero for this route and any physical standing
input or unsupported incoming material/action (harvest, cut, burn, removal,
grazing, tillage, litter transfer) fails.  A positive gross physical loss is
admissible only through the matched receiver specified below; it is never
rejected merely because a rounded persisted source value is unchanged.

Where the selected active crop has post-growth root depth below `0.10 m`, an
aligned four-cell `0.05 m` refinement may be required to represent the actual
root overlap. It preserves, rather than aliases, the physical upper `0.20 m`
WCF support: `W=sum_i(st_i+residual_i*(dz_i-frozen_i))`,
`sumwat=W/.20`, `avpor=sum_i(porosity_i*dz_i)/.20`, and `optwat=.60*avpor`,
then the pinned reciprocal lower/upper source branch. The four cells are aligned
and exactly cover `.20 m`; source aggregates remain retained. Two thin cells,
available-water-above-residual, or an unaligned/fabricated partial cell is not
an authorized substitute. This authority introduces no uptake or forcing law.

### Revision 51: native phase-based WCF projection

For the selected native phase-based WCF projection, derive each cell afresh from
actual pre-material native liquid W and immutable qualified source references:
`L0=W/1000`, `Ra=min(L0,R0)`, `st=L0-Ra`,
`residual_theta=Ra/dz`, `frozen_depth_m=0`, then evaluate the existing source
expression `contribution=st+residual_theta*(dz-frozen_depth_m)` in displayed
binary64 operation order. The zero frozen depth is a representation convention,
not a claim of zero ice or a copied initial condition. Actual native ice remains
retained in `pre_native` and the existing independent `I/1000` empirical and
`I/917` pore-volume projections; neither is a frost-front depth or WCF liquid.
Retain immutable source `R0` separately from the instantaneous availability anchor
`Ra`. Never substitute packet water or stale hydraulic scratch for native W.

The initial V3 factory binds the qualified `dz,phi,R0,FC0,UL0` source references
before material mutation; subsequent days and restart retain/verify those same
references. Reject changes to them. Reuse the canonical pure native availability
projection, without manufacturing an hourly transaction to obtain a pre-day
view. Keep the exact aligned four-cell .05 m support and existing WCF branch.

The closed `WcfCellV5` grammar retains `residual_reference_m:nn` and
`liquid_projection_residual_m:number`. `residual_reference_m` is R0, separately qualified
from `residual_theta=Ra/dz`. Retain
`liquid_projection_residual_m=contribution-L0`; this signed binary64 diagnostic
is not a water flux or a correction to native state. Require exact replay of
the displayed primitives, finite results, and the existing physical mass bound
`abs(1000*residual)<=1e-9+1e-8*(abs(1000*contribution)+abs(W))`.
Do not require impossible bitwise division/multiplication round-trip equality
to L0 and never modify water to force it. Independent evidence reconstructs W
from `pre_native`, R0 from the qualified input, all cell operations and WCF.
Reject a retained diagnostic whose IEEE bits differ from displayed replay,
including signed-zero substitution. A legitimately recomputed signed zero
remains valid; never force positive zero.

### Revision 52: bounded V6 thermal physical operand view

`accepted_steps`, `capacity_contacts`, `top_conduction`, and
`internal_conduction` remain private and excluded from every public grammar,
including V6. V1--V5 bytes remain exact. V6 may capture only the fixed
bare-regime physical operand view from the same accepted
`DirectNativeHourlyReceipt.completed.thermal` that supplies inherited prestate,
request, rain, source identity and interval:
`{energy_ownership:"SeparateLitter",inward_snow_drain_mass_kg_m2:0,
inward_snow_drain_energy_j_m2:0}`. These are non-additive diagnostics, not a
full receipt wrapper or proof of original operational/thermal history.

At producer capture, the existing full receipt wrapper borrows its real fixed
physical fields into this view and bit-joins that view to the same accepted
completed thermal report. After process loss, the public reader has no private
completed report: it validates source, phase, fixed-regime fields and closure,
then checks hydraulic reconstruction and caloric endpoint custody as specified
below. The complete borrowed closure-operand view
combines inherited V5 hourly ledger, radiation/sensible, paired face,
melt/freeze and `snow_contact_out_j_m2` operands with `ThermalReceiptExtraV6`.
Snow contact is validated zero for the admitted bare route; pre/post states and qualified
parameters remain explicit closure inputs. Runtime projects this complete view
from the real receipt, while the public reader assembles it from those public
fields. Both call one canonical closure helper with its existing arithmetic
and errors, never a fabricated full receipt or duplicated closure. New diagnostic fields are rejected as unknown
before any publication/recovery mutation.

The two new fixed zero fields have positive-zero binary64 bits at capture and
readback; negative-zero substitution is not an equivalent encoding. No existing
V1--V5 zero domain is changed by this V6-only requirement.

The post-transport endpoint has the following field-level obligations. Original
hydraulic stages, tile carry, ordered gross edges and the complete uptake/stress
audit are reconstructed exactly by the canonical hydraulic functions. Litter is
copied unchanged by soil transport: all litter fields, including capacity state,
must bit-join the thermal endpoint. A genuinely empty checked gross transport
plan requires exact identity of the complete thermal and transport endpoints
and canonical zero transport phase transfers; opposing nonzero transfers are
not an empty plan. Soil liquid/ice caches must bit-join the canonical phase
projection from the retained endpoint total water and temperature, using the
qualified post-material parameters. Hourly and daily predecessor state copies
retain their exact chronology joins.

For a nonempty transport plan, total-water/enthalpy/temperature endpoint
admission uses the existing canonical state predicates and a separate
transport-only closure, in addition to thermal and combined-hour closures.
Its prestate is the retained thermal endpoint, not the start of the whole hour.
Reuse `native_ground/hourly_transport.rs::transport_closure` and its acceptance
predicate through one shared physical-operand helper. Preserve the exact
arithmetic, operand associations, per-layer and system residuals and scales:
mass bounds remain `1e-9 + 1e-8*sumabs` in kg m^-2; energy bounds remain
`1e-6 + 1e-8*sumabs` in J m^-2, with the existing canonical operand sets.
Thermal and transport residuals must each pass independently; cancellation
between those stages cannot establish acceptance.

The transport closure view contains ordered donor/receiver layer identities,
the checked gross mass and retained receipt mass separately (both kg m^-2),
retained edge enthalpy and optional paired donor-debit/receiver-credit enthalpies
(J m^-2), plus the actual transport-only melt/freeze arrays (kg m^-2).
Pre/post states and parameters are explicit inputs. Runtime projects actual
checked edges/receipts; readback projects already source-matched public physical
operands. Qualify shapes, indices, finite domains and paired postings before
arithmetic. Do not fabricate an operational report or invoke stepping, LTE,
localization or caloric inversion in readback.

Retained aggregate edge energies have different floating-point associations
from adaptive transport state updates. They do not establish bit-identical
integrated soil H/T provenance, or exact affine final-M reconstruction. This
revision makes neither claim and introduces no new tolerance, endpoint
normalization, solver, duplicate endpoint witness or historical authentication.

`INV-NATIVEGROUND-052`: V6 capture/readback tests must reject changed exact
operands and forbidden diagnostic fields while retaining private receipt fields;
exercise copied/cache/empty-plan identity, signed-zero substitution, nonempty
opposing gross transfers, nonzero producer/view residual-and-scale equivalence,
compensated layer and opposite-stage residual mutations, and unchanged canonical
boundaries. No claim that every coherent sub-tolerance H/T mutation is rejected
may replace these field-level predicates. Final-only recovery must show zero
calls at both thermal and caloric transport solver entrypoints.
V1--V5 must reject all V6 additions as unknown grammar.

Lifecycle, 2026-12-20: complementary independent authority review adopts these
predicates for V6 capture/emission/readback, CheckpointV4 custody and ordinary
final-only recovery in the existing ordinary-supplied-v3-vegetated one-OFE,
two-day, snow-free annual-crop route only. This permits candidate measurement,
not an implementation acceptance claim. Implementation/runtime qualification
remains HOLD until all four closure findings, both independent fix reviews,
the unchanged wheat cases and science oracle, independent hydraulic calculation,
protected dry/snow controls, persistent-frame bound and full regression pass.
The maintained package records that later qualification verdict. This authority
does not extend V2, RME, snow, multi-OFE, watershed, C3 or default scope.


### Exact source recurrence and finite-precision custody

This bounded cold-start route tracks one source residue cohort (cohort one),
five pools `S,Ridge,Rill,Buried,Root`, and no physical standing residue.
Reject a source requiring another active cohort or a nonzero physical standing
pool before mutation; no unsupported cohort is discarded. Initial source TOTAL
is physical (`T=P`, `N=0`); subsequent numerical floor additions have separate
custody. All three components are retained independently, never inferred by
subtraction or silently substituted for one another.

The environmental operands follow pinned `decomp.for:381-551`. Set `FI=PS=1`.
For daily mean `tave` in degC, `TFC=0` unless `-6.1<tave<49.2`; inside that
interval evaluate `t1=(tave+6.1)^2`, `t2=1528.81`, and
`TFC=t1*(2*t2-t1)/(t2*t2)` in the displayed binary64 operation order.
For precipitation `prcp>=0` in m, `SWATFC=0` when `tave<=0`; otherwise
`SWATFC=prcp/.004` when `prcp<.004`, and `SWATFC=1` otherwise.
Use the above physical upper-.20-m water support to compute `sumwat` and
`optwat=.60*avpor`; `WCF=sumwat/optwat` if `sumwat<=optwat`, otherwise
`WCF=optwat/sumwat`. Require positive `optwat`; no replacement denominator.
Then `E_S=min(TFC,SWATFC)` and
`E_Ridge=E_Rill=E_Buried=E_Root=min(TFC,WCF)`.

`fl` denotes rounding each displayed primitive operation to binary64;
parenthesized products are not fused. Compute
`rateA=fl(fl(oratea*FI)*PS)`, `rateR=fl(fl(orater*FI)*PS)`;
`x_j=fl(E_j*rateA)` for S/Ridge/Rill/Buried and
`x_Root=fl(E_Root*rateR)`. Retain canonical `f_j=exp(-x_j)` and
`g_j=-expm1(-x_j)` bits and the math implementation identity.
For each pool independently, in source order S, Rill, Ridge, Buried, Root:

```text
Tdec_j = fl(Tbefore_j*f_j)
Pdec_j = fl(Pbefore_j*f_j)
Ndec_j = fl(Nbefore_j*f_j)
Tfloor_j = max(Tdec_j,1e-5)
F_j = fl(Tfloor_j-Tdec_j)
Pfloor_j = Pdec_j
Nfloor_j = fl(Ndec_j+F_j)
L_j = fl(Pbefore_j*g_j)
Rdecay_j = fl(fl(Pdec_j-Pbefore_j)+L_j)
```

The actual source TOTAL floor addition `F_j` enters N only. P has no floor.
Reject positive `Pbefore_j,x_j,g_j` whose product `L_j` rounds to zero;
do not reject a positive `L_j` merely because `f_j` rounds to one.
No FACT transfer precedes these decay/floor operations. After all five pools
have completed them, apply the pinned standing-only FACT transfer:

```text
Tpost_S = fl(Tfloor_S*FACT)
Ppost_S = fl(Pfloor_S*FACT)
Npost_S = fl(Nfloor_S*FACT)
D_T = fl(Tfloor_S-Tpost_S)
D_P = fl(Pfloor_S-Ppost_S)
D_N = fl(Nfloor_S-Npost_S)
for j in [Rill,Ridge]:
    Tpost_j = fl(Tfloor_j+D_T)
    Ppost_j = fl(Pfloor_j+D_P)
    Npost_j = fl(Nfloor_j+D_N)
for j in [Buried,Root]:
    Tpost_j = Tfloor_j
    Ppost_j = Pfloor_j
    Npost_j = Nfloor_j
for each j:
    Rsplit_j = fl(Tpost_j-fl(Ppost_j+Npost_j))
```

Both regional credits are required on their own local-area bases. Their
weighted sum is one standing debit, not two ground-area debits. For this
bounded route P_S and D_P remain zero, while numerical standing and D_N need
not be zero. Source consumers continue to receive T. Neither Rsplit nor
Rdecay enters N, tissue, heat, water, or geometry. Root and buried retain their
own source totals, physical/numerical components, floor additions and MASS-only
exports `L_Root,L_Buried`; they are excluded from the native mineral-solid
caloric inventory. This is not a claim that real biological material has zero
heat. Missing source custody is an error, not a zero export.

### Native projection, receiver and thermal boundary

Let `v=fl(1-w)` and `weighted(a,b)=fl(fl(w*a)+fl(v*b))`, with Ridge first
and Rill second. Before and after the transition, the RESIDUE owner projects
physical flat pools only. Retain the existing sealed pre-transition native dry
mass identity rather than replacing it with a new evaluation.

```text
M_flat_next = weighted(Ppost_Ridge,Ppost_Rill)
dz_next = fl(M_flat_next/rho)
Md_next = fl(dz_next*rho)
Cd_next = fl(Md_next*c)
L_flat = weighted(L_Ridge,L_Rill)
Rprojection_next = fl(Md_next-M_flat_next)
Rmass = fl(fl(Md_next-Md_before)+L_flat)
Q_flat = fl(fl(L_flat*c)*fl(Tdonor-Tf))
H_next = fl(H_before-Q_flat)
Renergy = fl(fl(H_next-H_before)+Q_flat)
```

Only `L_flat` funds the native flat-dry export and Q_flat; root/buried exports
are not added to native dry-mass or energy closure. The matched external flat
product receiver retains nonnegative mass L_flat and signed sensible enthalpy
Q_flat, with source/cohort/pool, date/calendar, support, area and transaction
identities. Its constituent regional losses and weights remain visible. Q_flat
uses actual pre-transition donor temperature and the native reference Tf,
never post-inversion temperature. This is an open-system sensible-enthalpy
boundary, not a chemical-reaction energy model. Root and buried have separate
mass-only receivers with their own identities; no invented zero-heat field.

RESIDUE remains sole owner of dry material, geometry and optical support.
Native keeps a sealed read-only `dz,Md,Cd,optics` cache and solely owns wet
water W, ice I, enthalpy H and phase/temperature inversion. Preserve W and I
bits and total-water identity across this dry transition. Re-invert temperature
from the unchanged wet state, new dry capacity and H_next. Reject capacity
shrink that cannot retain existing water/ice, zero/exhausted dry support,
nonfinite state, unsupported incoming physical tissue, snow, missing donor,
or mismatched cached identity atomically. A successor owner compares the
sealed Md, not M_flat or `fl(Md_before-L_flat)`.

Every displayed intermediate, factor, residual, debit and credit must be
independently replayed from the authenticated prestate and compared by exact
binary64 bits. Stored residuals cannot validate themselves. Re-evaluated
transcendentals must reproduce the retained bits under the pinned math identity;
independent high-precision vectors test their accuracy separately. Keep ordered
dated history of all local residuals. Cumulative Rmass and Renergy are sums in
date order with retained summation roundoff and must reconstruct the whole-run
endpoint changes plus exports. Rsplit and Rprojection are instantaneous
diagnostics, not additive physical fluxes: retain their history and replay the
source recurrence, rather than resetting them or summing them as tissue.
Apply unchanged uncancelled physical closure limits
`1e-9+1e-8*sum_abs` kg m^-2 and `1e-6+1e-8*sum_abs` J m^-2 after the exact
operation proof. No generic residual/error-bound mechanism or relaxed tolerance
may replace it. Full residual/source/receiver custody survives restart.

### Chronology, restart and failure posture

The only admissible ordering is: qualify every source day -> sealed prior
biological state/Ws -> source-derived shared biology exactly once -> material
from the actual pre-hourly native WCF exactly once -> immutable PMET/root/LAI
witness -> hourly receipts -> independent closure -> one atomic commit.
Receiver, calendar, source, area, support and operation identities are
exact-once; caller loss events or arbitrary replacement events are inadmissible.
Restart carries full split T/P/N custody, prior residuals, sealed `Md`,
geometry/cache, receiver history and consumed identities. Restore reparses and
requalifies them before installation; replay, duplicate, foreign, altered or
missing identity fails before mutation. The daily report retains true pre-day
and material poststate, so closure reconstructs both transitions.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-050` | Source TOTAL, physical P, numerical N, floors, FACT, residuals, weighted projection, external product receipt and native wet/thermal custody remain distinct and reconstructable. | pinned baseline source; SC-RESIDUE-001 INV-024; [DIRECT][Static] + [INFERENCE][Static] | Typed atomic material/identity/domain/receiver/closure failure; no default or broad-regime promotion. |

Required vectors are: C3 source/heat reconciliation; C4 RESIDUE/native sealed
geometry and restart custody; C5 fixed-order T/P/N/floor/FACT replay and
positive rounded-one loss; C6 exactly-once mass/Q receiver plus root/buried
exports; C7 standing-only FACT and weighted Ridge/Rill projection; and C8
warm/cold Q, W/I shrink rejection, residual telescoping, duplicate/omitted
receiver, WCF support, restart and late rollback. They independently
reconstruct all equations above; fixtures are not frozen by this authority.
A0 admission applies to the canonical revision and exposure mapping; A1 exact
hard-invariant tests and applicable A3 external-authority suites must be bound
and pass before implementation admission. Current test bindings/evidence are
required, not asserted by this draft. Existing mass/energy tolerances apply in
addition to operation-level replay.

| Canonical symbol | V3 boundary / report alias | Units check | Owner |
|---|---|---|---|
| `T,P,N,Rsplit,Rdecay` | `material_source_total,material_physical,material_numerical,material_split_residual,material_decay_residual` | `kg dry m^-2` on declared source basis | RESIDUE |
| `M_flat,Md,dz,Cd,W,I,H` | `material_flat_mass,native_dry_mass,native_dry_depth,native_dry_capacity,litter_water,litter_ice,litter_enthalpy` | SI units printed above; `Md` distinct from conductive flux | RESIDUE owns dry geometry/cache values; native solely owns W/I/H and phase inversion |
| `L,Q,Rprojection,Rmass,Renergy` | `material_product_mass,material_product_sensible_enthalpy,material_projection_residual,material_mass_residual,material_energy_residual` | `kg dry m^-2` or `J m^-2` as printed | matched external receiver/native closure |

Before any implementation admission, the A1 exact hard-invariant target must
exercise `INV-NATIVEGROUND-050` and its C3--C8 vectors; dual independent review
and source-level exposure/units lint remain blocking. This is an obligation, not
evidence that a target or fixture is presently accepted.

### Revision 53: connected-native liquid transfer receipt

This revision applies only to `SC-NATIVEPARAM-001` Revision 27's V4
two-OFE, snow-free route. It adds no thermal solver, phase rule, tolerance,
or inferred temperature. A `NativeInterOfeLiquidTransferV1` hour is a real
liquid ingress receipt at the receiving native/WB14 transaction, not rain and
not a diagnostic aggregate. Its mass and enthalpy are the matched upstream
accepted liquid debit and therefore retain the actual donor caloric state.

Before a receiving hour begins, validate its run/binding/day/hour/interval
identity, edge direction, finite component depths/mass/enthalpy and exact
donor mass identity. Scale donor-area mass and enthalpy only once by
`A_from/A_to`; this receiver-basis pair is its sole native heat/mass ingress.
The receiving transaction consumes it once alongside the explicit WB14 carry
components. A missing donor receipt, synthetic enthalpy, duplicate consumption,
cross-bound receipt, or a residual between donor debit and receiver credit is
a typed failure before candidate mutation. A zero local-rain hour is not a
reason to drop a valid transfer or its heat.

The public V4 native daily readback retains a non-additive transfer custody
view with donor/recipient identities, both area bases, and all 24 separately
reconstructed WB14-runoff, TopSaturation, and Lateral component mass/enthalpy
values. It must not publish only a combined surface or liquid energy total:
component-specific fields are required to detect source swapping and numerical
compensation. Its native-column external balance treats it as receipt ingress;
the hillslope balance removes only the matching pair. The value may not be
relabeled as precipitation, local runoff, or outlet export.
Checkpoint/restart retains unconsumed or committed transfer identity with the
two owners and rejects replay before state replacement. `INV-NATIVEGROUND-053`
requires exact hourly donor/recipient custody, separate water/energy
reconstruction, no-local-rain consumption, and atomic failure/retry proof.

## Revision 54. Warm free all-liquid vapor support

[DIRECT][Static] This amendment supersedes **only** the revision-45/46
warm-litter fixed-mass/active-vapor support wording. It does not supersede the
frozen support, physical equations, `stage_rates`, Euler/full-two-half method,
receipts, LTE, event tolerance, controller, or rejection budget. It admits the
ordinary snow-free, FREE, all-liquid litter regime with `0<M<B`, fixed-water
warm/all-liquid soil, no rain/material ingress/drainage, and `Tf<=T<=320 K`.
It includes zero-vapor starts. Cold/icy, dry, capacity-active, receiverless and
all other states retain their existing typed route.

For the immutable Euler start, `Mdot=-El`, `Hdot=hdot`, `g=H-Lf*M`; at `g=0`
the outgoing warm test is `gdot=Hdot-Lf*Mdot` (not `Hdot`). On an elementary
piece, `M(t)=M0+t*Mdot`, `H(t)=H0+t*Hdot`, and
`T(t)=Tf+(H(t)-Lf*M(t))/(Cd+cw*M(t))`. Its derivative numerator is constant,
so positive-denominator start and prefix-end temperatures bound the complete
fractional-linear prefix. The earliest directed litter `g=0` or warm-soil
intersection, calculated using variable `M(t)`, bounds certificate arithmetic
only: it never truncates receipts, projects state, or owns event chronology.
Positive mass, free capacity and warm/all-liquid litter and soil are required
through that prefix.

Use scales `B` for `M` and `B*hv_ref` for every enthalpy coordinate, where
`hv_ref=Lf+2.501e6+cpv*(320-Tf)=2921085.1 J kg^-1`. First bound the singleton
start, then the complete start/prefix box; refresh both at each coarse start,
both sequential fine starts, and localization replay. For `Mlo..Mhi` and
`Tlo..Thi`, with `0<Mlo<=Mhi<=B`, define `Cmin=Cd+cw*Mlo`,
`hlmax=Lf+cw*(Thi-Tf)`, `r=rho*g_ground`, and `As=r*1004.64`; the caloric
phase coordinate remains distinctly `g_phase=H-Lf*M`. Here `h` is the full
elementary requested support, even when an earlier intersection bounds only
the certificate. `Mhi=B` is certificate-boundary evidence only under the
stated positive/free-capacity guards.

Let `es_lo=es(Tlo)`, `es_hi=es(Thi)`, in Pa, and `u(T)=.0415(T-218.8)`,
`V(T)=53.878-1331.22/T-9.44523*ln(T)+.014025*T`,
`V'(T)=1331.22/T^2-9.44523/T+.014025`, and
`A'(T)=6763.22/T^2-4.210/T+.000367`. With canonical Murphy--Koop `es`,
`ell_max=A'(Tlo)+tanh(u(Tlo))*max(V'(Tlo),V'(Thi))+
.0415*V(Tlo)/cosh(u(Thi))^2`; require finite positive `ell_max` and
`P>es_hi`. Set `qlo=.622*es_lo/(P-.378*es_lo)`,
`qhi=.622*es_hi/(P-.378*es_hi)`, and
`qprime_max=.622*P*es_hi*ell_max/(P-.378*es_hi)^2`.

Set `alo=.5*(1-cos(pi*Mlo/B))`, `ahi=.5*(1-cos(pi*Mhi/B))`, and
`sin_max=1` when the box contains `B/2`, otherwise the endpoint maximum;
`aprime_max=pi*sin_max/(2B)`. With both one-sided derivatives retained at
each deadband, `evap_possible=(qair<=ahi*qhi)`,
`cond_possible=(qair>=qlo)`,
`ET=r*qprime_max*max(if evap_possible {ahi} else {0}, if cond_possible {1} else {0})`,
`EM=if evap_possible {r*aprime_max*qhi} else {0}`, and
`Eout=r*max(ahi*qhi-qair,0)`. Let
`hv_out=Lf+2.501e6+cpv*(Thi-Tf)`, `hv_in=Lf+2.501e6+cpv*(Tair-Tf)`, and
`hvmax=max(hv_out,hv_in)`.

For the existing fixed-water `k_soil`,
`kl_lo=.1+.03*Mlo/(1000*dl)`, `kl_hi=.1+.03*Mhi/(1000*dl)`,
`Klo=1/(dl/kl_lo+d1/k1)`, `Khi=1/(dl/kl_hi+d1/k1)`, and
`KM=.03/[1000*(dl+d1*kl_lo/k1)^2]`. Set
`R=4*epsilon*sigma*Thi^3` and
`D=As+R+Khi+hvmax*ET+cpv*Eout`. The signed rows are
`JMM=-E_M+E_T*hl/C`, `JMH=-E_T/C`, `JHH=-D_actual/C`,
`JHM=D_actual*hl/C-K_M*(T-T1)-hv*E_M`, and
`J1M=K_M*(T-T1)-K*hl/C`.
At each point, with `C=Cd+cw*M`, `hl=Lf+cw*(T-Tf)`, actual branch values
`E_T,E_M,K_M,K,hv,hv_T`, the derivative rows above use
`D_actual=As+4*epsilon*sigma*T^3+K+hv*E_T+E*hv_T`; evaporation has
`hv_T=cpv`, while condensation/deadband has zero. `ET,EM,KM,D` below are
conservative box bounds, not substitutions into physical rates. `ET` is
`kg m^-2 s^-1 K^-1`, `EM` is `s^-1`, `KM` is
`W m^-2 K^-1 (kg m^-2)^-1`, `D` is `W m^-2 K^-1`, `L` is `s^-1`, and
the elementary `h` is `s`. Their absolute box row bounds are
`BMM=max(EM,ET*hlmax/Cmin)`,
`BHM=max(D*hlmax/Cmin+KM*delta_negative,KM*delta_positive+hvmax*EM)`,
`B1M=max(KM*delta_positive,KM*delta_negative+Khi*hlmax/Cmin)`, where
`delta_lo=Tlo-T1_hi`, `delta_hi=Thi-T1_lo`,
`delta_positive=max(delta_hi,0)`, `delta_negative=max(-delta_lo,0)`.
Thus `L_mass=BMM+hv_ref*ET/Cmin`,
`L_litter=D/Cmin+Khi/C1+BHM/hv_ref`,
`L_soil1=Khi/Cmin+(Khi+K12)/C1+K12/C2+B1M/hv_ref`, and each internal row is
`L_soili=Kprev/Cprev+(Kprev+Knext)/Ci+Knext/Cnext`; omit every `K12` term for
one layer and omitted bottom-neighbor terms. Require finite positive denominators,
finite nonnegative rows and finite positive `L=max(rows)`, then require
`h*L<=.5`. This proves bounded Jacobian resolution (`||I+hJ||<=1.5`), not
contraction; no sampled derivative, fitted coefficient, clipping, epsilon or
normalization is permitted.

The regression references at `P=97964.67119656302 Pa` are respectively
`[273.15,273.15]:(611.2126978267946,.07267562980908104,.0002833694048568529)`,
`[280,282]:(1136.7552720718224,.06875421372467128,.0005006167641193181)`, and
`[319,320]:(10545.481658386181,.051131131569344145,.0037201021872803304)` for
`(es_hi,ell_max,qprime_max)`. `A'` decreases on the interval, `V<0` decreases,
and `V'` has its sole interior minimum at `2662.44/9.44523 K`; together with
monotone `es` and its rational humidity prefactor this proves the analytic
Murphy--Koop bound. Finite eligible certificate/ceiling failure is
the shared `NumericalSupportLimited` halve/replay response; pressure/saturation,
nonfinite, domain, capacity, conservation and ownership faults stay hard typed
errors.

Required red-before-production evidence covers evaporation, condensation,
both humidity deadbands and adjacent values, middle availability derivative,
`.49/L`/`.51/L`, opposite-sign `hdot`/`gdot` at Tf, near-dry/capacity/icy and
pressure exclusions, coarse/fine/localization refresh, one-layer/bottom rows,
phase-event ownership, unchanged closure, and frozen wet upper/connected arms.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-054` | Active-vapor warm support uses variable-M prefix and analytic full-box Jacobian resolution only in the stated ordinary regime. | REF-NG-002; archived warm-vapor advice; independent static review | Finite support failure halves/replays; hard physical/domain failures unchanged. |

## Revision 55-A. Test-only resolved litter caloric chart

[DIRECT][Static] This revision authorizes only a `cfg(test)` witness using the
existing resolved RK4 tableau. It changes no production admission, phase
guard, sink, restart, forcing, common-node, V5/V6, or input behavior.

The witness integrates its own total litter mass `M` and independent physical
energy `H`. At each stage it reconstructs `H=Lf*M+g` on the warm chart and
`H=g` on the plateau/cold chart, then calls the canonical `litter_inverse`.
It retains `q_l=-(1-f)E_l`, `q_i=-(1-f)E_i`, `a=q_l+q_i+D`, and
`P=R_l+S_l-Qcontact-G0+q_l*hvl+q_i*hvi+LfD`, with no added latent source.
The chart coordinates are `g_c=H, dot_g=P` and
`g_w=H-Lf*M, dot_g=P-Lf*a`; every RK stage requires a finite positive
`dt/dx=-g0/dot_g` for `g(x)=g0(1-x)`. The witness separately records gross
`max(r,0)` melt and `max(-r,0)` freeze for `r=-b` cold,
`r=P/Lf-b` plateau, `r=q_i` warm, where `b=q_l+D`.

Rejected tangent, outgoing, cap, or boundary proposals leave the immutable
prefix and result ledger unchanged. This test authority selects no production
event priority, localization, admission, or publication behavior.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-055` | A test-only witness shares the resolved classical RK4 tableau, calls the canonical litter inverse at each stage, retains independent physical energy, and closes total/litter-liquid/litter-ice phase inventories. | Revision 55-A `[DIRECT][Static]` | Reject nonfinite, tangent, outgoing, cap, boundary, or custody-invalid proposal without witness mutation. |

## Revision 56. Internal resolved-litter warm-to-plateau component

[INFERENCE][Static] This amendment supersedes only the blanket resolved-litter phase exclusion for the internal component defined here. It composes the existing canonical litter inverse, actual `stage_rates`, resolved snow/ground operators and classical RK4 step-doubling algorithm. It introduces no alternative numerical solver, optical response, fitted physical rate, fixture-dependent admission or failure fallback.

### Scope and physical ownership

The admitted physical regime is ordinary `GenericCold`, one-volume snow, with its existing density, forcing, cover, material, optical, thermal and custody guards. Snow remains strictly cold and resolved throughout this component: `Hs<0` and `S/f>1`. Soil retains its existing ten fixed-water, thawed layers. Litter initially satisfies `0<M<B`, `I=0`, and `Hl>Lf*M`, where `B` is its existing capacity. Rain, new material ingress, capacity activity and snow drainage are absent. All other existing admission guards remain binding.

The component advances through at most one litter warm-to-plateau event and then through positive-duration plateau time when clock support remains. An event exactly at the clock endpoint has zero continuation. It does not admit the litter `Hl=0` event, return to the warm branch, a snow isothermal event, suspension, common-node continuation, two-volume transport, drainage, capacity activation or frozen soil. An unsupported competing boundary yields the typed hold defined below.

The physical snow regime and numerical coordinate are distinct state. `Segment::Cold` must remain cold when the numerical coordinate changes. In particular, `Segment::Warming` and its prescribed snow-enthalpy trajectory must not be used to localize a litter event.

The only coordinates admitted here are:

1. Physical time before the litter event.
2. The directed warm-litter caloric coordinate for that event.
3. Physical time after the event, with explicit plateau branch ownership.

The `g=Hl` chart remains test-only revision-55-A authority; this revision does not admit it into production.

All stages use the existing actual-forcing prepared thermal and solar responses on their existing supported material domains. A source, temperature or material outside those domains is a typed failure. This amendment does not widen optical support.

### Entry from the existing cold-time controller

Revision 56 does not replace the existing GenericCold physical-time entrance
or its snow-first continuations. Before any litter-chart entry, retain the
existing RK4 evaluation, accepted-prefix arithmetic, snow-boundary dispatch
and revision-40/45 continuation behavior.

For an initially admitted warm/free/all-liquid GenericCold litter receiver,
detect a named LitterWarm boundary suspicion before evaluating an invalid
litter state, and at each applicable weighted candidate. Preserve the existing
snow-boundary checks and their dispatch order. A suspicion is neither an
accepted event nor permission to retain any trial operand. This preserves
existing dispatch; it does not certify event chronology from source-code order.

Only a LitterWarm suspicion selects this revision's directed litter chart,
inside the same controller loop and from the immutable accepted prefix.
Retain its actual owner state, cumulative ledger, elapsed time, counters
and rejection streak. Do not restart the cold solve, select a solver by success
or failure, or replay the prefix. Anchor the chart to the actual accepted
litter state using the existing reconstruction arithmetic. Retain its independent
physical-energy ledger and any caloric discrepancy for closure.

The existing physical-time prefix uses the original 1800-second normalized
coordinate. Its accepted support remains charged to that original clock;
chart entry creates no new allowance. Subsequent litter-chart and plateau
proposals use this revision's prescribed original-clock allocation. Confirm
that retained coarse/fine elapsed increments establish the equivalence of the
inherited physical-time allocation and elapsed support; no discrepancy may be
hidden by introducing a tolerance floor. This clarification does not change
existing snow localizers or their scientific authority.

After litter-chart entry, the existing revision-56 competing-boundary and
publication holds apply without exception. No chart-entered or newly admitted
phase history may reach an existing public outcome.

Preservation qualification requires existing snow-first warming and suspension
controls, the frozen litter-first v6 witness, named stage and weighted-candidate
litter suspicions with unchanged accepted prefixes, retained rejection streak,
and original-clock allocation equivalence. A numerical/domain error is never
a named boundary suspicion and cannot select this chart.

### State, rates and directional ledgers

At every stage reconstruct the actual litter state using the canonical `litter_inverse` and set all of `total_water`, `liquid`, `ice`, `enthalpy` and `temperature`. Do not retain `liquid=total_water` after entering the plateau.

For signed inward vapor rates on the tile-horizontal basis, define

\[
q_l=-(1-f)E_l,\qquad q_i=-(1-f)E_i,\qquad
a=q_l+q_i+D,\qquad b=q_l+D,
\]

and

\[
P=R_l+S_l-Q_{\rm contact}-G_0+
q_lh_{v,l}+q_ih_{v,i}+L_fD.
\]

Here `R_l` is the sum of actual resolved litter shortwave and longwave receivers, `S_l` is signed inward sensible heat, `Q_contact` is positive from litter to snow, and `G0` is positive from litter to the first soil layer. The existing donor-specific `hv_l` and `hv_i` from `stage_rates` apply independently to the two phases. `D=0` throughout this revision’s admitted component.

The state equations are `dM/dt=a` and `dHl/dt=P`. Neither the snow radiation term nor a mass share of total absorption may replace the litter receiver.

The signed conversion from litter ice to liquid is

\[
r=\begin{cases}
q_i,&\text{incoming warm branch},\\
P/L_f-b,&\text{plateau branch}.
\end{cases}
\]

Integrate `max(r,0)` as gross litter melt and `max(-r,0)` as gross litter freeze. These are phase-inventory operands; `Lf*melt` and `Lf*freeze` are not additional energy sources.

The existing private `Ledger` fields retain their meanings:

| Existing field | Meaning retained |
|---|---|
| `water[0]` | Signed cold-snow ice vapor |
| `water[1]`, `water[2]` | Snow condensation and drainage; zero in this component |
| `water[3]`, `water[4]` | Gross litter liquid-vapor input and output |
| `litter_condensation_energy`, `litter_evaporation_energy` | Corresponding liquid-vapor energies |
| `snow[0..4]`, `litter[0..4]` | Separate shortwave, longwave, sensible and net vapor energies |
| `contact`, `faces[0..10]` | Signed contact and ten downward soil-face integrals |
| `frost`, `sublimation`, `vapor_in`, `vapor_out` | Existing gross snow-vapor operands |
| `age_days` | Increment of mean snow age, in **days** |

Extend the private integrated state with gross litter ice-vapor input/output mass, their separate energy integrals, and gross litter melt/freeze. These fields participate in every RK addition, coarse/fine comparison, endpoint reconstruction and closure check. They cannot be reconstructed by subtracting final stores.

For each phase `p`, input mass is `max(q_p,0)` and output mass is `max(-q_p,0)`. Attach `h_v,p` to the selected mass direction. Energy direction follows mass direction; it must not be classified by taking the positive or negative part of the energy alone. `litter[3]` contains the net sum of both phase energies, while all four directional energy integrals remain separately available.

Snow mean age retains

\[
da_s/dt=1/86400-Fa_s/S,
\]

where `F` is gross frost input. It is not an age moment and has no mass factor in its units. Rebasing uses actual accepted age and must not add the prior increment twice.


### Canonical tableau and immutable acceptance

All three coordinates use the shared associated generic `Clock::rk4_tableau` primitive used by `Clock::rk4`, with its classical weights. The common physical reconstruction and rate evaluation remain shared; coordinate selection only supplies the chain rule and branch ownership.

Every coarse proposal and both sequential half proposals start from their appropriate immutable accepted state. A successful first half of an ultimately rejected pair is not an accepted prefix. All owner states, ledgers, elapsed time, event history, counters describing accepted events and publication custody remain unchanged on rejection.

Validate every RK stage before evaluating physical rates outside its admitted branch. Also validate the full weighted candidate and both half-step weighted candidates before accepting them. Stage validity alone does not establish weighted-candidate validity.

These checks include finite state and rates, positive mass and free capacity, caloric branch, all soil and donor guards, snow phase and suspension boundaries, optical support, original clock support and applicable physical step caps. No invalid full tableau may be evaluated and subsequently repaired.

A stage or weighted candidate that touches or crosses a boundary is a **boundary suspicion**, not an accepted event. It may select this algorithm’s bounded localization or refinement response; it cannot mint an event time, transfer, phase-history receipt or owner mutation.

The existing physical CFL and `225/256 s` ordinary cap apply to every stage through `dt/dcoordinate`. Existing minimum progress, representability, rejection limit and growth rules remain binding. Cap or finite error-estimate failure halves the same proposal. Nonfinite physical operands and invalid ownership/domain remain hard typed failures. A coordinate switch does not reset the rejection streak; only an accepted physical advance resets it under the existing controller rule. Counts accumulate across the complete clock.


### Directed litter event and competing boundaries

On the incoming warm branch define

\[
g=H_l-L_fM,\qquad \dot g=P-L_fa.
\]

The event is eligible for this localizer only from an accepted state with finite `g>0`, finite `dot_g<0`, and all other admitted physical predicates satisfied. A tangent, reverse or nonfinite derivative does not authorize division, an absolute-value replacement, an epsilon derivative or another solver.

A time-coordinate proposal encountering the litter boundary is discarded in full. Localization starts from its immutable accepted left prefix `(g_a,t_a,state_a,ledger_a)`. On the event chart,

\[
g(x)=g_a(1-x),\quad 0\le x\le1,\qquad
dt/dx=-g_a/\dot g.
\]

Reconstruct `Hl=Lf*M+g(x)` and call the canonical litter inverse. Advance time, snow mass/enthalpy/age, soil enthalpies, every directional receipt and an independent physical litter-power integral with the same chain rule.

Require finite positive `dt/dx` and strictly negative incoming `dot_g` at every evaluated chart stage and checked candidate. Loss of direction or monotonic support returns a typed unsupported-component result at the last accepted prefix; it cannot dispatch a fallback.

For a proposal ending at `x=1`, its final stage uses the incoming warm one-sided limit at `Tl=Tf`, `W=M`, `I=0`, with warm conversion `r=q_i`. The same rule applies to either half proposal ending there. It does not use plateau conversion at the incoming endpoint.

The accepted event is the successful fine endpoint satisfying the complete error, state and closure predicates. Its litter enthalpy is the caloric chart value `Lf*M`; its independently integrated physical energy remains retained and checked. Do not overwrite that integral, add an unreported heat correction, clamp a residual, or reconstruct the receipt from the projected state.

The event history explicitly selects the outgoing plateau branch. Floating-point residual sign must not select that branch. Before positive-duration continuation, evaluate the plateau one-sided rates and require `P-Lf*a<0`, so the trajectory enters `Hl<Lf*M`; otherwise return a typed unsupported-component result. Plateau continuation uses physical time, the canonical inverse, and `r=P/Lf-b`. Require `0<Hl<Lf*M` at every positive-time stage and weighted candidate. The shared initial point is the explicitly owned boundary `Hl=Lf*M`.

The existing boundary order remains `(clock, phase, suspension, capacity, drainage, receipt)` **only for equal certified event times**. The litter phase event joins the phase class. This revision does not authorize resolving a simultaneous litter phase event with snow phase or suspension; such a tie is a typed unsupported competing boundary.

Evaluate boundary predicates before selecting a boundary response; source-code test order does not establish chronology. Any suspected competing boundary in a proposal invalidates that proposal. Refinement may establish an admitted prefix, but it does not convert the rejected trial into an actual competing event. If the first event cannot be certified within this component’s supported path, return a typed hold without publishing an event claim.

A litter event is accepted as first only when the accepted numerical prefix and chart remain inside all competing physical supports and the event is within the original clock. Stagewise directional checks establish the required numerical chart support; the independent refinement and reference obligations below remain necessary and are not replaced by a claim of continuous analytical monotonicity.

No stage evaluates beyond the original clock or an imposed test observation horizon. A chart proposal exceeding that support is discarded. It may be refined within the same canonical controller; if the litter endpoint cannot be certified before the limiting clock, return the bounded component hold instead of extrapolating through the clock.

A certified event at the clock endpoint retains the incoming event state and zero continuation. An unresolved near-tie is not rounded into equality using `1e-6 s`; it remains a typed hold. An event/clock tie cannot manufacture positive-duration post-event history.


### Nonrenewable adaptive allocation and physical closure

For each coarse-versus-two-half comparison, let `dx` be that proposal’s positive width in its current normalized coordinate. Let `h_coarse` and `h_fine` be its independently integrated positive elapsed increments, with `h_fine` the sum of both half increments. Use

\[
w=\min(dx,\ h_{\rm coarse}/1800,\ h_{\rm fine}/1800).
\]

Use the original enclosing 1800-second clock throughout. Do not substitute the remaining clock, a new segment duration or the event-localizer duration in this denominator.

Require finite positive `w`. Compare proposal **increments**, not differences of large cumulative owner energies. Every integrated mass coordinate uses `w*1e-9 kg m^-2`; every integrated energy coordinate uses `w*1e-6 J m^-2`; mean-age increment uses `w*1e-9 day`; elapsed increment uses `w*1e-6 s`. All newly added directional and phase coordinates participate. There is no absolute, relative, roundoff or minimum-allocation floor.

Accepted physical supports are disjoint. Their allocations remain charged to the original clock; event localization, accepted-prefix rebasing, the plateau transition and observation boundaries do not renew them. Rejected probes and independent verification replays contribute no accepted state or ledger. The existing stronger agreement test for step growth uses the same allocation divided by 32.

The independent event/subdivision/production-reference timestamp criterion remains the separate absolute `1e-6 s` predicate, measured from the original clock start. It is not an additional per-leg allowance. No assertion that adaptive estimates rigorously bound total true error, or that these two criteria sum to at most `1e-6 s`, follows from this amendment.

Retain independent physical litter energy alongside the chart-owned state throughout localization and continuation. After the event, physical time advances from the accepted caloric endpoint, while the complete original-clock physical-energy ledger remains unchanged and independently reconstructible. Preserve any chart-versus-integral discrepancy for closure; do not erase it by rebasing.

For the incoming prefix, post-event interval and their complete sum, reconstruct:

\[
\Delta M = L_{\rm in}-L_{\rm out}+I_{\rm in}-I_{\rm out}+D,
\]

\[
\Delta W = L_{\rm in}-L_{\rm out}+D+M_{\rm melt}-M_{\rm freeze},
\]

\[
\Delta I = I_{\rm in}-I_{\rm out}-M_{\rm melt}+M_{\rm freeze},
\]

\[
\Delta H_l =
Q_{SW,l}+Q_{LW,l}+Q_{sens,l}
+H_{v,l,\rm in}-H_{v,l,\rm out}
+H_{v,i,\rm in}-H_{v,i,\rm out}
+L_fD-Q_{\rm contact}-G_0.
\]

Reconstruct snow mass and enthalpy from its separate vapor, radiation, sensible and contact operands; reconstruct all ten soil energies from adjacent faces with zero bottom flux. Check each owner and the whole column at the existing absolute `1e-9 kg m^-2` and `1e-6 J m^-2` limits. These checks supplement, rather than replace or loosen, adaptive agreement.


### Private history and typed publication hold

Retain a private accepted-component result containing:

- Original clock/run/owner/forcing and prepared-response identity.
- Original prestate and initial mean age.
- Actual accepted elapsed time and cumulative physical ledger.
- Physical snow segment, numerical coordinate and explicit litter branch.
- Whether the new phase boundary has been accepted.
- The accepted event’s elapsed time, pre/event/post owner states, and disjoint prefix/post-event ledgers.
- All directional liquid/ice vapor mass and energy, gross litter melt/freeze, snow history, contact and ten soil-face operands.
- Independent physical-energy reconstruction and caloric-projection residuals.

This is private component evidence, not a new public receipt or restart schema. History remains present even if a later implementation returns to an all-liquid endpoint; endpoint phase alone cannot establish that an old public outcome can represent the trajectory.

The existing `GenericColdOutcome::Cold`, `Phase` and `CommonNode` variants, `generic_occupied_receipt`, and `generic_phase_receipt` do not establish public custody for this new resolved-litter history. Before constructing an existing public outcome or receipt, or mutating ground, snow, cover/history, cursor, sink or publication state, a path carrying newly admitted phase history must return

`NativeGroundError::Unsupported("resolved litter phase publication custody")`.

The hold also applies to an exact-end litter phase event and any nonzero newly admitted litter ice-vapor or gross phase operand. It cannot be bypassed by dropping fields, netting directions, using a warm final state, assigning existing V2/V3/V4 meanings to absent operands, selecting an older solver, or publishing a partial clock.

A private internal evaluator may return the complete component result for qualified inspection and testing. That success is not ordinary-run completion, public schema qualification, restart support or release acceptance.


### Qualification obligations

Freeze the complete test input, actual parameter column, initial snow age, raw and production optical identities, comparison coordinate schema and predicates before the production comparison. Fixture constants select no production branch.

The retained v6 reference is a derived component witness, separate from the unchanged ordinary refreeze input. Its two predeclared physical-time reference arms and endpoint refinement remain immutable. The test observation is the event followed by 900 seconds, provided that endpoint lies within the original clock. The value 900 seconds is a test observation only; production continuation uses the actual requested clock support.

Compare production against both retained reference arms at the event and observation endpoint, with all 43 owner/operand coordinates:

| Indices | Quantity |
|---|---|
| 0, 1 | Snow tile mass and enthalpy |
| 2, 3 | Litter total mass and enthalpy |
| 4–13 | Ten soil enthalpies |
| 14, 15 | Gross snow vapor mass in/out |
| 16, 17 | Gross litter liquid-vapor mass in/out |
| 18, 19 | Gross litter ice-vapor mass in/out |
| 20, 21 | Snow vapor energy in/out |
| 22, 23 | Litter liquid-vapor energy in/out |
| 24, 25 | Litter ice-vapor energy in/out |
| 26, 27 | Snow and litter longwave energy |
| 28, 29 | Snow and litter sensible energy |
| 30 | Litter-to-snow contact energy |
| 31–40 | Ten downward soil-face energy integrals |
| 41, 42 | Gross litter melt and freeze |

Mass coordinates use absolute `1e-9 kg m^-2`; energy coordinates use absolute `1e-6 J m^-2`; event and observation timestamps use absolute `1e-6 s`. The zero shortwave operands in this witness must also be checked explicitly. Require prefix, post-event and whole-interval independent owner closure, positive accepted post-event litter freeze, surviving supported cold snow, and zero incoming warm-branch gross freeze.

The reference’s zero gross frost input permits the independent age check `age0+t/86400`. Freeze `age0` before the production measurement, verify zero frost in the compared production history, and compare mean age at both the event and observation endpoints using absolute `1e-9 day`. Nonzero frost invalidates this analytical shortcut; it must not be silently ignored.

Required contract-derived tests include stage and weighted-candidate crossings; tangent/reverse/nonfinite derivatives; immutable rejected coarse and half proposals; all added ledger coordinates; allocation across an accepted event rebase; one-sided incoming and outgoing phase ownership; exact-end and unsupported competing boundaries; independent physical-energy closure; and atomic publication rejection including exact-end history. Negative controls must demonstrate rejection of omitted ice vapor, phase operands, a soil face, a renewed budget and attempted old-outcome publication.

Preserve all predeclared optical qualifications, physical closures and comparison limits. A comparison failure does not authorize changing the reference input, comparison schema, optical model or tolerances after observing the result.

This component does not satisfy the ordinary refreeze acceptance, positive accepted in-clock common-node freezing requirement, common-node persistence, cold two-volume remapping, full ordinary completion, default activation or release qualification. Those obligations remain open.

### Nonzero actual-stage qualification vectors

The retained v6 trajectory has zero litter ice-vapor input/output mass and energy and zero gross litter melt. Its 43-coordinate comparison alone cannot qualify these nonzero operands. Freeze the following two additional interior-plateau stage vectors before execution. They are internal stage/ledger witnesses, not initial-plateau production admission or ordinary propagated states; the original v6 reference remains unchanged.

Both vectors retain v6's authenticated parameter column, original soil water, boundary geometry, pressure and wind, and qualified raw/prepared optical assets. Use cover `0.04`, tile snow mass `0.24 kg m^-2`, snow temperature `270 K`, density `100 kg m^-3`, initial age `0 day`; litter total mass `1.8`, liquid and ice each `0.9 kg m^-2`, temperature `273.15 K`, enthalpy `333600*0.9 J m^-2`, and depth `0.03 m`. All ten soil temperatures are `273.25 K` with their actual wet capacities and conductivities. No rain or material ingress is present. Both use downward longwave `200 W m^-2` and all four shortwave groups zero.

- Vector D: air `269 K`, specific humidity `0 kg kg^-1`.
- Vector C: air `290 K`, specific humidity `0.01 kg kg^-1`.

Independently reconstruct phase availability: `phi_l=phi_i=0.5`, `theta_l=1/3`, `theta_i=1/4`, `A_l=0.25`, and `A_i=(1-cos(pi/4))/2`. With canonical saturation humidity and actual neutral conductance, D has `E_l=rho*g*0.5*A_l*qs_l>0` and `E_i=rho*g*0.5*A_i*qs_i>0`. C has `E_l=rho*g*0.5*(qs_l-0.01)<0` and `E_i=rho*g*0.5*(qs_i-0.01)<0`. Verify the saturation inequalities independently, including that humidity `0.01` is below air saturation at `290 K`.

Use `q_l=-0.96*E_l`, `q_i=-0.96*E_i`. D must retain positive ice-vapor output with donor enthalpy `hv(Tf)`; C must retain positive ice-vapor input with donor enthalpy `hv(290 K)`. Preserve each liquid direction separately. Energy direction follows the corresponding mass direction.

Reconstruct actual raw-basis snow/litter longwave, contact and all soil faces. With `k_l=0.1+0.03*W/(1000*d_l)`, use `Q_contact=2*f*(T_l-T_s)/[(6/100)/k_s+d_l/k_l]` and `G0=(T_l-T_soil0)/(d_l/k_l+dz0/k0)`. Initial internal soil faces and bottom flux are zero. Reconstruct `P=litter_LW+litter_sensible-Q_contact-G0+q_l*hv_l+q_i*hv_i`, then `r=P/Lf-q_l`. C must independently satisfy `r>0`, positive gross melt and zero gross freeze. Actual prepared production rates must agree with these independent raw-operator operands.

Compare complete production stage operands against independent reconstruction using dimensional support `h=0.001 s`: mass-rate differences times `h` must be at most `1e-9 kg m^-2`, and energy-rate differences times `h` at most `1e-6 J m^-2`. Require the strict prescribed signs separately. These scaled rates are stage probes, not an Euler trajectory or accepted interval.

Exercise nonzero comparison indices `18/19/24/25/41` through ledger addition/agreement and omission/swapping negative controls. Reconstruct `dW/dt=q_l+r`, `dI/dt=q_i-r`, and physical energy without an additional latent source. Existing RK and independent owner-closure tests remain required. Failed preparation, signs or comparisons remain failures; no input retuning is authorized. These stage vectors do not substitute for ordinary propagation or phase-event acceptance.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-056` | One canonical resolved RK4 component carries complete own-phase litter history through one directed warm-to-plateau event under strictly cold one-volume snow, with immutable acceptance, original-clock adaptive allocation, independent owner closure and explicit publication custody. | Canonical litter inverse and own-phase rates; revisions 40/45/55-A; retained independent v6 component reference with scope-limited execution evidence | Typed physical/numerical failure or unsupported-component hold; newly admitted phase history cannot enter existing public outcomes or commit owners/publication. |

## Revision 57. Bounded plateau-to-cold lower-litter component

[INFERENCE][Static] This amendment supersedes **only** Revision 56's
exclusion of the lower litter `Hl=0` event, and only for the component below.
All Revision 56 entry, one-volume cold-snow, ten thawed fixed-water soils,
no-rain/no-ingress/no-drainage/no-capacity conditions remain binding.  It adds
no optical, forcing, surrogate, fallback, common-node, two-volume, public,
restart, or ordinary-run authority.

### Entry, frame, and branch ownership

Enter only after Revision 56 has accepted its upper warm-to-plateau event and
then an immutable accepted **plateau** prefix has finite
`0 < Hl_a < Lf*M_a`, `W_a=Hl_a/Lf`, `I_a=M_a-W_a`, `Tl_a=Tf`, all retained
owner/ledger closure predicates, and a named lower-boundary suspicion.  The
prefix is not an endpoint projection: retain its actual elapsed clock time,
all snow/soil/litter state, accepted history, physical-energy integral, and
complete cumulative receipt ledger.  Let `P_a` be the physical litter power
at that accepted prefix.  The lower chart is eligible only if `P_a` is finite
and strictly negative.

The sole new coordinate is `g=Hl`, owned by the lower chart from that
immutable plateau prefix.  With `anchor=Hl_a`, use

```
g(x) = anchor*(1-x), 0 <= x <= 1
dt/dx = -anchor/P
```

At every RK stage and the weighted candidate, reconstruct `Hl=g(x)`, retain
the simultaneously integrated `M` and independent physical-energy integral,
then call the canonical `litter_inverse(Hl,M,...)` to install `T,W,I`.  Require
finite `P<0` and finite positive `dt/dx` at every such evaluation.  Neither an
absolute value, epsilon, clamp, nor a new clock allowance is permitted.  The
chart owns `Hl`; it must not linearly add an energy integral to a chart state.
The energy integral is retained separately and compared by the existing
physical-energy discrepancy/closure rules.

At the incoming endpoint use the plateau one-sided state
`Hl=0,T=Tf,W=0,I=M` and plateau conversion `r=P/Lf-q_l` (`D=0`).  The accepted
lower event is only the successful fine endpoint under the existing complete
coarse/fine, state, closure and timestamp checks.  It has no inferred event
time from a rejected trial.  The outgoing branch is explicitly `cold`; before
positive cold continuation require its cold one-sided `P<0`.  Cold continuation
uses the existing physical-time RK4 and canonical inverse, with `r=-q_l`; when
the liquid availability is zero, `q_l=0`, hence it creates no fictitious gross
freezing.  A later cold interior need not retain `P<0`; existing inverse and
return guards govern it.  Any `Hl=0` cold return, warm return, nonfinite or
outgoing/tangent lower chart rate is a typed hold, not a re-entry or projection.

At the accepted lower event retain both caloric enthalpy `Hcal_lower=0` and
independent cumulative physical enthalpy `Hphys_lower`. Define the fixed lower
continuation offset `delta_lower = -Hphys_lower`. Cold physical-time states use
`Hcal(t)=Hphys(t)+delta_lower`, equivalently
`Hcal(t)=0+[Hphys(t)-Hphys_lower]`. Do not seed cold inversion from unadjusted
`Hphys_lower`, add the previous upper offset a second time, reset the physical
integral, or edit any receipt. Retain the upper and lower projection residuals
separately for each disjoint interval and whole-clock closure. This is explicit
caloric-coordinate custody, not permission to erase a discrepancy or relax a
closure predicate.

The existing original-1800-second allocation, weighted `w`, `225/256 s` cap,
step-doubling/refinement, original physical-clock limit, rejection streak and
shared rejection budget apply unchanged to every chart stage/candidate and
cold continuation.  The lower chart creates neither a new 1800-second budget
nor a tolerance floor. Normal completion at the original clock or an imposed
observation horizon before the lower event retains the already admitted
Revision-56 result and its upper-event history; it does not invent a lower
event. A proposal overreaching either horizon is discarded and may be refined
under the existing shared controller. An unresolved event/clock competition
remains a typed hold, never rounded to equality using the timestamp tolerance.
A certified lower event exactly at the limiting clock is accepted privately
with zero cold continuation, both event records, and the publication hold.
Snow phase, suspension, capacity, drainage, soil boundary, common-node, warm
return, lower cold return, and unsupported simultaneous/uncertified competing
boundaries retain typed holds from the immutable accepted prefix; no rejected
proposal mints accepted history.

### Ledger, history, and publication

The component permits at most the already accepted upper event and this one
accepted lower event.  Retain three pairwise-disjoint accepted interval ledgers:
pre-upper, upper-to-lower plateau, and post-lower cold (zero width is a ledger,
not an omission).  Retain each interval's directional liquid/ice vapor
mass/energy, gross melt/freeze, snow radiation/vapor/age, contact, ten soil
faces, `M/Hl`, and independent physical energy.  Apply Revision 56's mass,
liquid, ice, litter-energy, snow, every-soil-owner and whole-column independent
closures to each interval and to their uncancelled complete sum at the existing
`1e-9 kg m^-2` and `1e-6 J m^-2` limits.  Gross directions and phase operands
cannot be netted, dropped, or reconstructed from endpoints.

The private result records both accepted event times, branches, endpoint owner
states, all three ledgers, zero-width continuation where applicable, and the
chart-versus-physical-energy discrepancy.  It remains private even if the
lower event is exactly at clock end, where its endpoint is all ice (`W=0,I=M`).
Any path
with either accepted event, including exact-end zero continuation, returns
`NativeGroundError::Unsupported("resolved litter phase publication custody")`
before every existing outcome/receipt, owner, cover/history, cursor, sink,
restart, or publication mutation.  A qualified private evaluator is not a
public API, ordinary completion, or admission to a pre-existing schema.

### Required tests and frozen preparation

Bind the following tests to this revision:

* `phase57_actual_two_event_component_matches_reference`: use the frozen
  unchanged supplied input, exact extracted initial snow/cover/age, all ten
  soil `M/H` and full parameters from
  `caloric-diagnostic-01/extracted_initial.json`; compare `.5` and `.25`
  physical-time reference arms through both events and then fixed `1.0 s` cold
  support. This component comparison does not establish ordinary refreeze or
  public phase-history qualification.
* `phase57_lower_endpoint_direction_and_cold_receipts`: prove incoming plateau
  versus outgoing cold one-sided ownership, `r` laws, canonical inverse state,
  gross direction/phase receipts, disjoint ledgers, independent energy and all
  closures; include nonzero lower-chart anchor and no fictitious pure-ice
  liquid freeze.
* `phase57_lower_history_publication_and_competing_guards`: prove immutable
  rejected/cap/boundary proposals; all named return/snow/suspension/common/
  capacity/soil/clock holds; and publication hold with retained dual-event
  history for exact clock-end zero continuation.

The original exact-1800-second ordinary refreeze witness remains OPEN and is
not waived by those component tests.  No test may retune forcing, alter
parameters, relax caps/tolerances, or claim ordinary/common-node/cold-
two-volume qualification.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-057` | A qualified private evaluator may carry the Revision-56 plateau prefix through one directed lower `Hl=0` event and bounded cold continuation using the same canonical controller/RK4, three disjoint ledgers and independent owner closure. | Canonical litter inverse/general phase laws; Revision 56; actual rejected lower trial is diagnostic-only `[INFERENCE][Static]` | Typed hold for every unsupported/tie/return/boundary/publication condition; no commit, public history, restart, or qualification claim. |


## Revision 58. Accepted litter-phase history and physical continuation

[DIRECT][Static] Adopted after independent correctness and QA review on
2026-12-24. This is unpromoted authority; implementation, reference execution,
public/restart qualification and original release acceptance remain separate
obligations in the release-domain package.

### Scope and authority

Supersede only Revision56/57's public-history hold and warm/all-liquid entrance
restriction for their existing separate-litter physical regime. Preserve their
forcing, prepared optics, one-volume cold snow, ten thawed fixed-water soils,
free litter with 0<M<B, zero rain/drainage/ingress, 1800-second clock support,
225/256-second cap, shared canonical RK4/tableau, refinement and rejection budget.
No equation, tolerance, controller or fallback is added. Canonical litter inverse,
general phase-rate laws, REF-NG-005 and Revision47 owner accounting remain authority;
legacy migration provenance remains baseline dac3c950d8b16cc73774bf5ce2e7e11f80baac70.
Upper Hl=Lf*M and lower Hl=0 are litter caloric events, not snow events.

The new litter-phase clock still rejects return/thaw, snow-phase, suspension,
common-node, capacity, soil-phase, drainage and competing/tie boundaries outside
its qualified regime. This restriction does NOT remove previously supported
cold_v2, phase_v3 or common_node_v4 clocks elsewhere in the same day. Their
existing acceptance, typed guards and exact record meanings remain unchanged.
Original release A–F, common-node surviving-snow refreeze, exact-1800 physical
witness and broader-domain obligations remain open until separately evidenced.
Legacy Direct default and C3 exclusions remain unchanged.

### Physical admission and invariant

After ordinary state/cache/forcing/identity/snow admission and before iteration,
select one physical state using existing canonical inverse and valid Free capacity:

* warm: I=0,W=M,T>Tf,H>Lf*M;
* plateau: T=Tf,0<H<Lf*M,W=H/Lf,I=M-W;
* upper boundary: T=Tf,H=Lf*M,W=M,I=0; finite one-sided Dg=P-Lf*Mdot<0 enters plateau;
* lower boundary: T=Tf,H=0,W=0,I=M; finite one-sided P<0 enters cold;
* cold: T<Tf,H<0,W=0,I=M.

Canonical owned boundaries are exact identities, never tolerance snaps. Continuous
cache/inverse validation retains existing dimensional tolerances; no new bitwise
inverse fixed-point requirement. Nonfinite/invalid input uses existing Numerical
or Invalid precedence; nonclosure uses Conservation. Valid unsupported direction,
tangency, competing surface or return uses Unsupported. Initial selection creates
no event. Every admitted row uses the same canonical controller, not a retry,
history selector or error fallback. Warm/no-event clocks retain old outcomes.

INV-NATIVEGROUND-058: accepted new litter-phase clocks preserve full directional
history, disjoint owner ledgers, raw-to-receipt equality and atomic public/restart
custody; each subsequent clock selects from committed physical state through the
same canonical controller, without fabricated history or carried chart offsets.

### Closed history grammar

Require a history whenever a clock enters a new upper/lower litter event OR
starts on plateau/upper/lower/cold, including zero-event clocks. All objects below
are closed, all fields required, finite numbers only; unknown/missing/duplicate
keys fail before publication. Define ClockIdentity by the existing canonical
{tile,provider,ordinal,exact_start_seconds,exact_end_seconds} type.

LitterPhaseHistoryV1 = {initial_regime,final_regime,events,intervals,whole}.
Initial regime is one of warm,plateau,upper_boundary,lower_boundary,cold. Final
regime is warm,plateau,cold. Event = {kind,elapsed_s,state}; kind is upper or lower.
Interval = {phase,start_elapsed_s,end_elapsed_s,start_state,end_state,raw,assertions};
phase is warm,plateau,cold. Whole = {start_state,end_state,raw,assertions}.
No duplicate event_s, absolute timestamp, ordinary_receipt or continuation object.

Elapsed time is measured from ClockIdentity.exact_start_seconds; the clock's exact
end-start is 1800 seconds. Events are finite and strictly ordered inside (0,1800],
never fabricated at elapsed0. Allowed sequences: warm []/[upper]/[upper,lower];
plateau or upper_boundary []/[lower]; lower_boundary or cold []. Interval phases
follow that sequence, with exactly events.len()+1 intervals, starting at0 and ending
at1800. Adjacent times and owned snapshots join exactly as copied custody. Each
event state equals both adjoining snapshots. At an event at1800 the final interval
has zero width and exactly zero raw integrals; it is retained, not advanced or
omitted. Other intervals have positive support. Whole endpoints equal first/last
interval endpoints. An initial boundary selects its outgoing phase without an event.

OwnerSnapshot = {
 litter:{total_kg_m2,liquid_kg_m2,ice_kg_m2,caloric_enthalpy_j_m2,
         physical_enthalpy_j_m2,temperature_k,capacity_state},
 snow:{mass_kg_m2,enthalpy_j_m2,temperature_k,age_days},
 soil:[{total_water_kg_m2,enthalpy_j_m2,temperature_k,liquid_kg_m2,ice_kg_m2};10]
}.
Capacity_state uses the existing Free encoding, not a new material state. Soil
phase values are inverse witnesses validated by existing soil authority. State
stores are endpoints, never inferred exchange operands. At lower, Hcal=0 and
retain delta_lower=-Hphys; subsequent in-clock Hcal=Hphys+delta_lower. Each NEW
atomic clock starts Hphys=committed Hcal and offset0. Prior discrepancies remain
immutable audit history; no offset is persisted, reapplied or silently discarded
from its original history. Existing per-owner projection-residual checks apply.

Raw = {
 snow_frost_in_kg_m2,snow_sublimation_out_kg_m2,
 snow_vapor_energy_in_j_m2,snow_vapor_energy_out_j_m2,
 litter_liquid_vapor_in_kg_m2,litter_liquid_vapor_out_kg_m2,
 litter_liquid_vapor_energy_in_j_m2,litter_liquid_vapor_energy_out_j_m2,
 litter_ice_vapor_in_kg_m2,litter_ice_vapor_out_kg_m2,
 litter_ice_vapor_energy_in_j_m2,litter_ice_vapor_energy_out_j_m2,
 litter_gross_melt_kg_m2,litter_gross_freeze_kg_m2,
 snow_sw_j_m2,snow_lw_j_m2,snow_sensible_in_j_m2,
 litter_sw_j_m2,litter_lw_j_m2,litter_sensible_in_j_m2,
 litter_to_snow_j_m2,soil_faces_down_j_m2:[number;10],snow_age_increment_days
}.
Mass/energy terms are tile-area integrals, kg/m2 or J/m2; the signed
snow_age_increment_days is the canonical stagewise integral in days of
1/86400 - frost_rate*age/snow_mass. It is never inferred from total frost or
endpoint age. All existing finite/positive snow-domain guards remain. For energy, SW/LW/sensible are signed
inward owner energy, contact is signed litter-to-snow, faces signed downward.
Directional mass and gross phase are nonnegative. Directional vapor energies retain the canonical vapor-specific-enthalpy law
and its existing domain/positivity checks; no sign, normalization or guard is
changed. SW/LW/sensible/contact/face integrals remain signed as defined above. Preserve both directions and gross melt/freeze,
including explicit zeros. Whole raw is the componentwise interval fold in order.
No endpoint deltas, residuals or scales are physical raw operands.

Assertions = {snow_mass_kg_m2,litter_mass_kg_m2,litter_liquid_kg_m2,
 litter_ice_kg_m2,soil_water_kg_m2:[number;10],column_water_kg_m2,
 snow_energy_j_m2,litter_physical_energy_j_m2,soil_energy_j_m2:[number;10],
 column_energy_j_m2,litter_caloric_projection_j_m2,snow_age_days}.
Independently recompute every assertion for EACH interval and for whole endpoints
plus whole raw. Never sum residual assertions to establish whole closure. Snow
mass is deltaM-frost+sublimation; litter total is deltaM-liquid_in+liquid_out-
ice_in+ice_out; liquid is deltaW-liquid_in+liquid_out-melt+freeze; ice is
deltaI-ice_in+ice_out+melt-freeze. Each fixed soil water delta is zero; column is
the full independent owner sum against external directional mass. Snow energy is
deltaH-SW-LW-sensible-vapor_in+vapor_out-contact. Litter physical energy is
deltaHphys-SW-LW-sensible-liquid_energy_in+liquid_energy_out-ice_energy_in+
ice_energy_out+contact+face0. Soil i energy is deltaHi-face_i+face_(i+1), with
bottom face10=0. Column energy uses all physical endpoint energies and external
raw energies, never cancellations of admitted residuals. Caloric projection is
Hcal-Hphys at the interval end; its lineage includes the retained lower offset.
Snow-age assertion is endpoint age difference minus raw snow_age_increment_days;
require it independently per interval and whole, with existing 1e-9 day limit.
Existing 1e-9 kg/m2 and 1e-6 J/m2 component limits remain; existing independent
scale-aware hourly/daily rules remain rather than being replaced by these limits.

### One receipt and one energy reducer

The existing ground record is the public ordinary receipt carrier. Map raw once
through NativeGroundLedger/NativeGroundReceipt; no second ordinary_receipt field.
Liquid/ice vapor in/out masses map to ledger liquid_in/out and ice_in/out;
corresponding energies map to liquid_energy_in/out and ice_energy_in/out.
vapor_energy_in = liquid_energy_in+ice_energy_in and likewise out. Gross melt
and freeze map to ledger melt/freeze. Rain, drain and inward snow-drain aliases
are exactly zero for this new clock; soil melt/freeze arrays have exactly ten
zeros, capacity_contacts empty. q_sw=litter_sw; q_lw=litter_lw;
sensible=-litter_sensible_in; snow_contact_out=litter_to_snow.
For F=soil_faces_down[10]: top_conduction=top_litter_debit=F[0],
top_soil_credit=-F[0]; internal_conduction=internal_owner_debits=F[1..10]
(length9), internal_receiver_credits=-F[1..10] (length9). Preserve these aliases
even zero. Accepted-step diagnostics retain controller counts, not invented
physical operands. Energy ownership is SeparateLitter; warm_zero_ice_witness is
false for a phase history. Snow report fields fold the corresponding snow raw
terms; its age delta equals whole.raw.snow_age_increment_days and its final age
equals history.start snow age plus that increment within the existing age
tolerance. Endpoint-receipt aging remains subsequent custody under the old rule.

Extend the existing shared native_energy_v4 and native_energy_v4_typed reducer
for this tag. All separate snow/litter/ten-soil balances, existing hourly hydraulic
bridges, and daily balances remain mandatory. For a new clock the reducer consumes
raw history, checks each interval and whole, and checks equality to every ground
receipt alias. Do not implement a parallel V7 conservation algorithm. Existing
common-node clocks retain existing owner epochs and transfers. V7 allows an empty
ownership_transfers array if no common clock exists; otherwise its exact ordered
transfers are those required by unchanged common-node records. Accounting scope
and record shapes remain EnergyAccountingV4. Existing V4 minimum-transfer rule
remains unchanged for V4 output.

### Exact daily V7 wire extension

Versions5/6 are occupied vegetated grammars. New version7 has schema
openwepp.native-daily-sink and the actual V4 root keys:
{schema,version,sink_id,binding,identity,requests,rain_receipts,initial_state,
 final_state,authoritative,diagnostics,residuals,plant_free,cold_snow,
 common_node_continuation,energy_accounting,litter_phase_continuation}.
All inherited field schemas are exactly the canonical V4 definitions, including
MaterialResidualsV4 and the required SC47 energy_accounting, except these explicit
V7 changes: version=7; common_node_continuation is null iff no common_node_v4
clock exists, otherwise the unchanged validated V4 summary; cold_snow.clocks uses
the union below; litter_phase_continuation={clock_ids:[ClockIdentity;1..48]}.
The latter IDs are exactly the new litter-phase clock identities, in day order,
without duplicates. No terminal state is duplicated in that summary. The V3-only
phase_continuation root is not added: as in V4, phase_v3 custody is contained in
its unchanged clock records. No inherited root fields are dropped.

cold_snow retains exactly {control,raw_basis_sha256,initial_snow,final_snow,
initial_cover,final_cover,clocks,snow_residuals,combined_residuals}. There are
exactly48 ordered clocks for24 requests/rain_receipts and24 hourly diagnostics.
Clock k ordinal=48*day_ordinal+k, same tile/provider, contiguous 1800-second
supports; records2h and2h+1 precede the existing hourly bridge h. Retain existing
source-bound start/end, request, thermal, cover proposal and solar custody checks.

ClockRecordV7 is one of the exact unchanged V4 union bodies cold_v2/cold,
phase_v3/phase, common_node_v4/common_node, OR
{kind:"litter_phase_v7",litter_phase: LitterPhaseClockV7}.
LitterPhaseClockV7 has exactly all fields of the current canonical ColdClockV2
payload plus phase_history:LitterPhaseHistoryV1:
{identity,request_interval_id,thermal_interval_id,cover_proposal_id,pre_snow,
 post_snow,pre_cover,post_cover,endpoint_receipt,ground,snow,radiation,phase_history}.
Inherited ground, snow, radiation, cover and endpoint receipt have the existing
closed V2/V4 render grammars and units. The snow report represents the whole
thermal interval; raw history independently authenticates its fields. No new
physical result is inferred from poststate alone.

The history's pre owner equals clock thermal prestate. Its post ground equals
clock thermal poststate. Its post snow is the thermal survivor BEFORE the existing
sealed right-endpoint snow receipt. Validate and apply that receipt in its existing
order, then cover completion, to obtain post_snow/post_cover. Do not equate a
pre-endpoint thermal survivor to a post-receipt snow owner. Between each pair of
clocks and its successor, retain the existing hourly hydraulic/material bridge;
daily final_state is the post-bridge owner, not blindly the final thermal state.
Initial/final cold_snow owners and cover retain the existing first/last joins.

Select V7 iff at least one new history clock exists. Otherwise existing V1--V6
renderers/output bytes remain unchanged. All old versions reject the new tag;
V7 rejects missing history, mismatched tags, hidden common/phase clocks, unsupported
new-clock domains, cross-version bodies and altered alias/owner joins. Mixed old
and new tags are explicitly admitted with all existing old-tag validation.

### Atomic commit and exact restart wire authority

propose_generic_cold_hour remains atomic across both clocks. History, reports,
receipts, endpoint snow, cover, ground and next cursor validate before handoff;
any failure in either clock leaves live owner and publication bytes unchanged.
Public day publication retains existing atomic sink/manifest/transaction ordering.
No partially accepted phase history is persisted.

The existing generic publication transaction and day-manifest formats remain
byte-identical: their authenticated hashes bind the new sink bytes. The native
consumer physical checkpoint encoding remains unchanged; it already stores litter
M/W/I/H/T, snow, cover and cursor. No numerical coordinate, partial integral or
chart offset enters a checkpoint.

Allocate version3 of schema openwepp.supplied-native-v2-restart (distinct from
vegetated checkpoint schemas). Its closed fields are exactly current
DirectSuppliedNativeV2CheckpointV1Dto fields plus sink_version and the retained
Revision49 common-node custody fields:
{schema,version:3,run_id,hillslope_id,lane_id,binding,runfile_sha256,supplied_sha256,
 committed_day_ordinal,committed_day_interval_id,next_clock_ordinal,
 committed_sink_sha256,committed_day_manifest_sha256,supplied_receipt_ids,
 consumer_checkpoint,plant_water_stress_bits,static_references,optical_assets,
 sink_version:7,v4_basis,common_node,event_clock_ids,clock_cursor}.
clock_cursor is u64 and equals next_clock_ordinal. If the committed V7 day has
common_node_v4 clocks, v4_basis:BasisV4, common_node:CommonNodeStateV4 and
event_clock_ids:[ClockIdentity;1..48] retain exactly Revision49/current wrapper
version2 meanings, including fresh comparison against the authenticated V7 sink.
If no common clock exists, v4_basis and common_node are explicitly null and
event_clock_ids is an empty array; mixed null/nonempty metadata fails closed.
These fields are history custody, not present physical state. Revision49 custody
is preserved for mixed days; the new history does not supersede it. Old wrapper versions1/2
and meanings remain unchanged and cannot assert V7. Version3 is required iff the
committed sink is V7. Current old readers reject this version, not silently
interpret it as an old wrapper. Whole transaction checkpoint hash authenticates
these exact bytes before parsing/installing them.

The runner constructs a transient DirectSuppliedNativeV2ExpectedV7 only AFTER
raw sink/manifest/transaction hash authentication and parameter/source-bound V7
validation. Witness fields: sink_sha256, committed_day_ordinal,
committed_day_interval_id, next_clock_ordinal, terminal_ground (V7 final_state),
terminal_snow (cold_snow.final_snow), terminal_cover (cold_snow.final_cover),
litter_clock_ids (validated litter_phase_continuation.clock_ids), and v4_basis,
common_node, event_clock_ids, clock_cursor under the same conditional rules as
the wrapper. Compare all four Revision49 fields to the wrapper exactly before
installation, using existing canonical custody equality. These are fresh
trusted projections, never checkpoint-selected values or new persisted state.

Before any solver call or owner installation: requalify fresh source and existing
optical/hydraulic inputs; authenticate checkpoint/sink/manifest against transaction;
validate V7's complete history, old tags, 48 chronology joins, receipt aliases,
SC47 owner accounting and hourly bridges; require witness digest/day/cursor/IDs to
match source/context; validate candidate consumer checkpoint; compare its actual
terminal ground/snow/cover and next identity against the trusted witness; compare
all existing bindings/receipt IDs/static references/stress and expected next source
clock; only then install atomically. Copied persisted scalar witnesses compare
exactly using existing bit-preserving custody checks after domain validation;
recomputed inverse/closure quantities retain canonical dimensional tolerances.
No event is replayed or recreated to authorize installation. Completed/final-only
recovery validates the same lineage without authorizing an extra solve.

### Delivery obligations and lifecycle

Before production, add contract-derived behavioral RED through existing APIs for
first-clock publication hold and valid initial plateau/cold refusal. Missing-type
compile errors are not RED. Retained actual refreeze failures on production7c3
are genuine pre-implementation R58 evidence; prior R57 retrospective RED stays
labeled. Freeze independent full-clock producer/schema/pins before measurement.

Required positives: complete two-event, lower-only, zero-event plateau/cold,
one-sided initial upper/lower, legitimate clock-end event with zero-width suffix,
all raw fields including zero SW and age, per-interval/whole independent closure,
next-clock state, mixed old/new clock tags and zero/nonzero owner transfers.
Required negatives: invalid inverse/cache, tangency/return/competing boundaries,
new-tag in old grammar, missing/reordered/duplicate/foreign/history and non48 day,
every sign/face/vapor/age alias, altered age increment or endpoint age,
residual-as-operand, missing accounting, wrong terminal
or bridge, hash/source/cursor/replay mismatch, failed second-half atomic rollback.
Use actual fresh-process restart/uninterrupted equality and both runners for new
positive cases; independently reconstruct public owner operands. Full workspace
critical regression, strict lint/fmt, applicable A0/A1/A3 and anti-evasion checks,
consumer checks, protected workflows and both independent reviews remain required.


| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-058` | Accepted separate-litter phase clocks retain complete directional history, snow-age integrals, disjoint owner closure, lossless receipt aliases and atomic V7/restart custody; subsequent clocks select committed physical state through the same canonical controller. | Revisions 56/57, canonical litter inverse/general phase laws, REF-NG-005 and Revision47/49 custody; dual-reviewed `[DIRECT][Static]` authority. | Existing typed Invalid/Numerical/Conservation/Unsupported guards before owner, cursor, public or restart mutation; runtime qualification remains HOLD. |

## Change log

| Date | Version | Change |
|---|---:|---|
| 2026-12-21 | 54 | Narrowly superseded revision-45/46 warm fixed-mass/active-vapor support with variable-mass prefix and analytic scaled-Jacobian certificate; all other regimes and controller authority retained. |
| 2026-12-23 | 55-A | Added test-only resolved-litter caloric-chart witness authority and mechanical shared-tableau exposure; no production reachability or runtime behavior adopted. |
| 2026-12-24 | 56 | Added bounded internal Cold/time resolved-litter warm-to-plateau composition with the existing RK4, complete private directional/phase history, original-clock adaptive allocation and typed publication hold; broader qualification remains open. |
| 2026-12-24 | 56-A | Clarified entry only on a named litter-boundary suspicion within the existing cold-time controller; preserved existing snow-first dispatch, prefix arithmetic and original-clock custody. |
| 2026-12-24 | 58 | Adopts complete public litter-phase history, physical next-clock admission, V7 mixed-tag owner accounting and authenticated version3 supplied-V2 restart custody; implementation/runtime qualification remains HOLD. |
| 2026-12-24 | 57 | Defines bounded lower litter plateau-to-cold continuation with retained dual-event private history and unchanged public hold; implementation and qualification remain open. |

## Binding Exposure Index

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate | Notes |
|---|---|---|---|---|---|---|
| `NATIVEGROUND-RESOLVED-LITTER-PUBLIC-PHASE-HISTORY-V7` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/native_energy_v4.rs`; `crates/openwepp-hillslope-orchestrator/src/native_energy_v4_typed.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/01_publication.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-output/src/native_daily_sink.rs`; `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs`; `crates/openwepp-runner/src/hillslope/supplied_native_publication.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-058` | `dual-independent-review-required` | Dual-reviewed static Revision58 authority; implementation, public/restart and release qualification remain HOLD. |
| `NATIVEGROUND-RESOLVED-LITTER-PHASE-COMPONENT` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-056` | `dual-independent-review-required` | Internal one-event cold-snow/litter component and atomic publication hold only; no new public receipt/restart schema or ordinary/release qualification. |
| `NATIVEGROUND-RESOLVED-LITTER-LOWER-COMPONENT` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-057` | `dual-independent-review-required` | Private lower event/cold continuation only; existing public outcomes, restart and ordinary/release qualification remain HOLD. |
| `NATIVEGROUND-RESOLVED-LITTER-CHART-TEST` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-055` | `dual-independent-review-complete` | Active contract binding for private provider-parametric tableau exposure and cfg(test) chart witness only; no production call path, solver activation, or runtime qualification. |
| `NATIVEGROUND-WARM-VAPOR-SUPPORT` | `crates/openwepp-hillslope-orchestrator/src/native_ground.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-054` | `dual-independent-review-required` | Narrow snow-free FREE all-liquid variable-mass warm-vapor support and formula regressions only; runtime qualification remains pending. |
| `NATIVEGROUND-V3-MATERIAL-RECEIVER` | `crates/openwepp-hillslope-orchestrator/src/direct_runtime/decomposition.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-050` | `dual-independent-review-complete` | Native-only T/P/N split, matched external mass/enthalpy receiver, wet/geometry custody and V3 restart namespace; Dual-reviewed static authority; runtime qualification and default activation remain HOLD. |
| `NATIVEGROUND-ARRIVAL` | `crates/openwepp-hillslope-orchestrator/src/native_ground.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-022` | `hard-invariant-native-ground-runtime-v1` | Timed dry deposition and occupied-clock exclusion. |
| `NATIVEGROUND-ARRIVAL-SWE-CACHE` | `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-043` | `prospective-review-required` | Receipt-coordinate material/enthalpy remain authoritative; bounded SWE cache remains attached to the native-owner candidate/commit/retry lineage without grammar change. |
| `NATIVEGROUND-MELT` | `crates/openwepp-hillslope-orchestrator/src/native_ground/melt.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-023` | `hard-invariant-native-ground-runtime-v1` | Draining isothermal unresolved ice. |
| `NATIVEGROUND-RESOLVED` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-024, INV-NATIVEGROUND-025, INV-NATIVEGROUND-026` | `hard-invariant-native-ground-runtime-v1` | Dry one-volume continuation of the live June arrival. |
| `NATIVEGROUND-CONTACT` | `crates/openwepp-hillslope-orchestrator/src/native_ground.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-021` | `hard-invariant-native-ground-runtime-v1` | Dry clock-start projection and exhaustive contact only. |
| `NATIVEGROUND-EXHAUSTION` | `crates/openwepp-hillslope-orchestrator/src/native_ground.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-020` | `hard-invariant-native-ground-runtime-v1` | Localized snow-free receiver only. |
| `NATIVEGROUND-RME-EMPTY` | `crates/openwepp-runner/src/hillslope/rme_plant_free.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-019` | `hard-invariant-native-ground-runtime-v1` | Guarded June plant-free job only. |
| `NATIVEGROUND-RME-RESULT` | `crates/openwepp-hillslope-orchestrator/src/direct_runtime/01_publication.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-runner/src/api.rs`; `crates/openwepp-runner/src/bin/openwepp-cli-watershed.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-017, INV-NATIVEGROUND-027` | `hard-invariant-native-ground-runtime-v1` | Closed receipt-derived RME daily result only. Legacy publication remains guarded. |
| `NATIVEGROUND-V6-RECEIPT-SUPPLEMENT` | Revision 52 accepted-receipt supplement | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-052` | `dual-independent-review-complete` | Bounded V6 authority adopted for the existing vegetated V3 route only; V1--V5 unchanged; implementation/runtime qualification HOLD pending the delivery gate. |
| `NATIVEGROUND-CONNECTED-V4-TRANSFER` | Revision 53 connected liquid receipt | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-053` | `dual-independent-review-required` | Default-off two-OFE V4 transfer custody only; source-energy inference and legacy/routed-surface coupling remain prohibited. |
| `NATIVEGROUND-PAIR` | `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/hillslope/mod.rs`; `crates/openwepp-runner/src/lib.rs`; `crates/openwepp-runner/src/watershed_supervisor.rs`; `crates/openwepp-hillslope-orchestrator/src/native_parameters.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-029` | `hard-invariant-native-ground-runtime-v1` | Closed June 2022 pair only. |
| `NATIVEGROUND-MAY-DAYLIGHT` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/coefficients.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-orchestrator/src/lib.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-runner/src/hillslope/mod.rs`; `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-035` | `hard-invariant-native-ground-runtime-v1` | Three daylight hours through 16 UTC. |
| `NATIVEGROUND-MAY-SUNRISE` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/coefficients.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-orchestrator/src/lib.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-runner/src/hillslope/mod.rs`; `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-034` | `hard-invariant-native-ground-runtime-v1` | First solar forcing and third dry receipt. |
| `NATIVEGROUND-MAY-NOON` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/coefficients.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-orchestrator/src/lib.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-runner/src/hillslope/mod.rs`; `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-033` | `hard-invariant-native-ground-runtime-v1` | Dark thermal sequence and gross frost. |
| `NATIVEGROUND-MAY-SIX` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/coefficients.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-orchestrator/src/lib.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs`; `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/lib.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-032` | `hard-invariant-native-ground-runtime-v1` | May occupied hour six. |
| `NATIVEGROUND-MAY-NIGHT` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/coefficients.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-orchestrator/src/lib.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-031` | `hard-invariant-native-ground-runtime-v1` | Cold resolved continuation. |
| `NATIVEGROUND-MAY` | `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt`; `crates/openwepp-hillslope-orchestrator/src/lib.rs`; `crates/openwepp-runner/src/lib.rs`; `crates/openwepp-runner/src/rme.rs`; `crates/openwepp-runner/src/api.rs`; `crates/openwepp-runner/src/hillslope/mod.rs`; `crates/openwepp-runner/src/hillslope/rme_runfile.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-030` | `hard-invariant-native-ground-runtime-v1` | May prefix and distinct output. |
| `NATIVEGROUND-MIDNIGHT-CUSTODY` | `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs`; `crates/openwepp-runner/src/hillslope/rme_plant_free.rs` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-028` | `hard-invariant-native-ground-runtime-v1` | Opaque authenticated Direct custody only; no date expansion or public daily-result minting. |
| `NATIVE-GROUND-HOURLY-V12` | `docs/work-packages/20261210-native-ground-default-adoption-001/package.md#v12-clarification-under-the-existing-transport-authorization` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-009, INV-NATIVEGROUND-010, INV-NATIVEGROUND-011` | `dual-review-complete` | Approved crossing evidence and necessary final-pore consequence; implementation/default acceptance remains open. |
| `NATIVE-GROUND-HOURLY-V11` | `transport_boundary_advice`; `20261210-native-ground-default-adoption-001` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-009, INV-NATIVEGROUND-010, INV-NATIVEGROUND-011` | `dual-review-complete` | Approved variable-mass boundary clarification; implementation/default acceptance remain open. |
| `NATIVE-GROUND-HOURLY-V10` | `capacity_event_advice`; `20261210-native-ground-default-adoption-001` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-008, INV-NATIVEGROUND-011` | same v9 QA + correctness reviewers accepted | Approved event-resolved capacity representation; no dependent code/default authorization. |
| `NATIVE-GROUND-HOURLY-V9` | `20261210-native-ground-default-adoption-001`; `REF-NG-009A/B` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-008, INV-NATIVEGROUND-009, INV-NATIVEGROUND-010, INV-NATIVEGROUND-011` | `dual-review-complete` | Approved canonical authority; implementation/default activation remain HOLD. |
| `NATIVE-GROUND-PMET-V13` | `docs/work-packages/20261210-native-ground-default-adoption-001/package.md#owner-authorized-native-pmet-wetting--frozen-cap-development` | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-012, INV-NATIVEGROUND-013, INV-NATIVEGROUND-014, INV-NATIVEGROUND-015, OBL-NATIVEGROUND-P-001` | `dual-review-complete` | Static authority adopted after dual review and disposition. Runtime/default admission separately requires contract-derived tests, A0/A1/A3 applicability, implementation evidence and qualification. |
| `NATIVEGROUND-EXTERNAL-H-V15` | `SC-PRECIPCALORIC-001#INV-PRECIPCALORIC-001, #INV-PRECIPCALORIC-003` | `active` | `maps-to-existing-INV` | `INV-PRECIPCALORIC-001, INV-PRECIPCALORIC-003` | `none` | Future supplied-H rain receipt only; dry snow remains producer-only; no receiver/runtime/default activation. |
| `NATIVEGROUND-ORDINARY-SUPPLIED-V1` | Revision 35 supplied-native admission and native sink | `active` | `maps-to-existing-INV` | `INV-NATIVEGROUND-036, INV-NATIVEGROUND-037` | `flagged-binding-addition` | Static authority adopted after dual independent review; native-only sink, no legacy callback, PASS or default activation. |
| `NATIVEGROUND-ORDINARY-DAYLIGHT-HANDOFF` | `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/radiation.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/raw_optics.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/fixed256.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solar_slab.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs` | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-038, INV-NATIVEGROUND-039` | `dual-review-complete` | Revision 39 requires positive-SW per-clock custody and four explicit radiation operands; optical preparation and qualification remain HOLD. |
| `NATIVEGROUND-COLD-CONTROL-V2` | Revisions 36–37 prescribed cold-control and custody authority | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-038, INV-NATIVEGROUND-039` | `dual-review-complete` | Exact endpoint/P chronology and independently reconstructable V2 only; static authority adopted; numerical/implementation qualification, full B and default remain open. |
| `NATIVEGROUND-ORDINARY-PHASE-CONTINUATION` | Revision 40 warming-to-isothermal-drain/V3-sink authority | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-040` | `dual-review-complete` | Static authority adopted after dual review; production and numerical qualification remain required. |
| `NATIVEGROUND-ORDINARY-UNRESOLVED-COMMON-NODE` | `crates/openwepp-hillslope-orchestrator/src/native_ground/common_node.rs`; `crates/openwepp-hillslope-orchestrator/src/native_energy_v4.rs`; `crates/openwepp-hillslope-orchestrator/src/native_energy_v4_typed.rs`; `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs`; `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs`; `crates/openwepp-hillslope-output/src/native_daily_sink.rs`; `crates/openwepp-runner/src/hillslope/supplied_native_publication.rs`; revisions45--49 | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-045, INV-NATIVEGROUND-046, INV-NATIVEGROUND-047, INV-NATIVEGROUND-048, INV-NATIVEGROUND-049, INV-SNOWENERGY-026` | `dual-review-complete` | Bounded common-node physics and revision47 owner-epoch V4 accounting were implemented and qualified for the published 96-clock modeled bare-return cohort; see the evidence reconciliation below. General refreeze, wider-domain release and default promotion remain unqualified. |
| `NATIVEGROUND-ORDINARY-SUPPLIED-RESTART` | `direct_runtime/00_core_frames.rs`; `03_executor.rs`; supplied-native runner/publication | `active` | `unpromoted-binding` | `INV-NATIVEGROUND-044, INV-NATIVEGROUND-049` | `dual-review-complete` | Published bounded committed-day restart qualification includes version2 retired V4 event metadata, current state and next-nonfinal-day resume+stop chaining. See evidence reconciliation below; no legacy/default promotion. |

## Gap register and promotability labels

Thin-snow optics/vapor-history/geometry outside the bounded revision-45
ordinary `0<m<=1` common-node regime is `AUTHORITY_MISSING, NON_PROMOTABLE`.
[DIRECT][Static evidence reconciliation, 2026-12-23] Revisions 45--49 are
implemented and have bounded trajectory, V4 publication and restart
qualification for the modeled 96-clock snow/bare-return cohort, recorded in
[the snow delivery](../../../work-packages/20261218-native-snow-bare-return-001/package.md)
on source `2814d1370`. This updates the former implementation-missing status;
it does not extend physical support or qualify general refreeze, cold
spatial two-volume remapping, wider forcing/cover, or default activation.
Those unresolved release obligations remain `QUALIFICATION_MISSING,
NON_PROMOTABLE` until separately satisfied.

Revision58 public-history authority is adopted but implementation and
qualification remain HOLD. Revision57 retains private-component authority outside
that explicit supersession. The frozen actual-initial-clock
two-event `.5`/`.25` independent reference has executed. Private implementation
and its validation disposition are recorded in the
[release-domain package](../../../work-packages/20261223-native-release-domain-qualification-001/package.md).
The original rejected lower-litter trial remains diagnostic evidence, not
ordinary completion. Public custody, the original exact 1800-second refreeze
witness, common-node freezing, cold two-volume remapping, wider forcing/cover
and default activation remain `QUALIFICATION_MISSING, NON_PROMOTABLE`.

Revision 35 ordinary supplied-model admission and native sinks are implemented.
Bounded annual-crop V3 and connected-liquid V4 delivery are recorded in the
[vegetated](../../../work-packages/20261218-native-vegetated-hillslope-001/package.md)
and [connected](../../../work-packages/20261220-native-connected-hillslope-001/package.md)
packages. Bounded warm/zero-ice native PASS and watershed output are governed by
SC-NATIVEPARAM-001 revision 28 and the
[watershed delivery](../../../work-packages/20261221-native-watershed-handoff-001/package.md),
not a general native WAT/PASS/routing admission. Unsupported snow/frozen
watershed transport, C3 woody physiology, empirical calibration and default
activation remain outside those qualified deliveries. Runtime is non-blocking
for the owner-directed cutover; measured cost is not scalable deployment proof.
This lifecycle reconciliation changes no equation, guard, numerical tolerance,
receipt grammar, admitted physical domain or default selection.

## Historical binding exposure and change log

| Date UTC | Version | Author | Change |
|---|---|---|---|
| `2026-12-20` | `52` | `Codex` | Adopted dual-reviewed bounded V6 physical-view, checkpoint and final-only authority for the existing vegetated V3 route; predicates, tolerances and V1–V5 unchanged; implementation/runtime qualification HOLD pending the delivery gate. |
| `2026-12-21` | `53` | `Codex` | Added default-off connected-native liquid-transfer custody: actual donor liquid enthalpy, one receiver-area conversion, public reconstruction and two-owner restart/fault binding. |
| `2026-12-13` | `17` | `Codex` | Added the guarded plant-free RME June diagnostic without public activation. |
| `2026-12-14` | `26` | `Codex` | Added the sealed, receipt-derived RME result with an untrusted audit boundary and no legacy publication. |
| `2026-12-14` | `28` | `Codex` | Two contiguous dry RME days with first-midnight restart. |
| `2026-12-14` | `27` | `Codex` | Added bounded opaque Direct midnight custody for the closed RME job. |
| `2026-12-11` | `16` | `Codex` | Adopted the actual selected growth and no-transfer carry requirements. General integration remains open. |
| `2026-12-11` | `15` | `Codex` | Added external supplied-H preparation allowance; receiver and default activation remain excluded. |
| `2026-12-16` | `35` | `Codex` | Adopted static authority for default-off ordinary single-lane supplied-native admission and a receipt-derived native-only sink; no legacy callback, PASS, solver, or activation change. |
| `2026-12-17` | `40` | `Codex` | Drafted bounded ordinary resolved warming-to-H0/isothermal-draining continuation with typed unsupported phase boundaries; independent review and implementation remain required. |
| `2026-12-18` | `43` | `Codex` | Added bounded receipt-to-SWE geometry-cache round-off authority; receipt material/enthalpy, carry/restart and V1/V2/V3 grammar remain unchanged. |
| `2026-12-19` | `51` | `Codex` | Clarified actual native phase-based WCF L0/Ra/s projection, immutable R0 and diagnostic roundoff; retained ice separately, unchanged closure bounds, static authority only. |
| `2026-12-19` | `50` | `Codex` | Adopted dual-reviewed static supplied-V3 five-pool material/receiver/energy/geometry and replay authority; runtime qualification remains HOLD; no default or general litter model. |
| `2026-12-18` | `44` | `Codex` | Added prospective verified fresh-process supplied-V2 committed-day restart authority; physics/default activation remain unchanged. |
| `2026-12-18` | `45` | `Codex` | Added ordinary cold-suspension/common-node authority, monotone RK4 event coordinates, qualified wet-bare exhaustion join, certified warm-wet atmospheric thermal support and segmented V4 custody. The sqrt65 spectral64 successor retains unchanged scientific predicates; implementation, asset, trajectory and publication activation remain unqualified. |
| `2026-12-18` | `46` | `Codex` | Added bounded fixed-mass frozen/warm wet-litter support, shared prefix certification for litter/soil crossings, exact soil-Tf direction and joint-to-litter owner handoff; active-cold and common-node physics remain unchanged pending derived tests and review. |
| `2026-12-18` | `47` | `Codex` | Adopted closed unreleased-V4 owner-epoch energy schema and raw reconstruction; positive-duration inferred common contact is prohibited, while V1--V3 and physics/forcing/tolerances remain unchanged. |
| `2026-12-19` | `48` | `Codex` | Exposed existing snow/litter sensible integrals and required complete common-receipt alias binding, with uncancelled sensible scale operands; no physics, forcing, tolerance or V1--V3 change. |
| `2026-12-19` | `49` | `Codex` | Defined V4 wrapper2 historical retired-event metadata, independently validated terminal-state witness and resume+stop chaining; non-V4 wrapper1 bytes and inner state remain unchanged. |
| `2026-12-24` | `57` | `Codex` | Defined only the Revision-56 lower-litter exclusion's bounded private continuation; no implementation, public history, restart, ordinary refreeze or release claim. |

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate |
|---|---|---|---|---|---|
| `NATIVE-GROUND-V2` | `20261208-native-coupled-consumer-admission-001` | `active` | `flagged-binding-addition` | `INV-NATIVEGROUND-001, INV-NATIVEGROUND-002, INV-NATIVEGROUND-003, INV-NATIVEGROUND-004, INV-NATIVEGROUND-005` | dual review |
| `NG-JM-EXP-001` | `20261209-native-ground-joint-method-feasibility-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-EXP-001, INV-NATIVEGROUND-EXP-002, INV-NATIVEGROUND-EXP-003, INV-NATIVEGROUND-EXP-004` | dual review; no production promotion |
| `NG-RADAU-EXP-002` | `20261209-native-ground-radau-proof-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-001, INV-NATIVEGROUND-RADAU-002, INV-NATIVEGROUND-RADAU-003, INV-NATIVEGROUND-RADAU-004` | dual review; no production promotion |
| `NG-RADAU-SUPPORT-EXP-003` | `20261209-native-ground-radau-support-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-SUPPORT-001, INV-NATIVEGROUND-RADAU-SUPPORT-002, INV-NATIVEGROUND-RADAU-SUPPORT-003` | dual review; no production promotion |
| `NG-RADAU-OPT-EXP-004` | `20261209-native-ground-radau-optimization-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-OPT-001, INV-NATIVEGROUND-RADAU-OPT-002` | dual review; no production promotion |

| `NG-RADAU-ADAPT-EXP-005` | `20261210-native-ground-final-optimization-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-ADAPT-001, INV-NATIVEGROUND-RADAU-ADAPT-002, INV-NATIVEGROUND-RADAU-ADAPT-003` | dual review before implementation; no default activation |

| `NATIVE-GROUND-MATERIAL-V8` | `20261210-native-ground-default-adoption-001` | `active` | `flagged-binding-addition` | `INV-NATIVEGROUND-006, INV-NATIVEGROUND-007` | dual review before acceptance; no default activation |

| Date | Version | Change |
|---|---:|---|
| 2026-12-08 | 1 | Dual-reviewed bounded native snow-free receiving-ground authority; no default activation. |
| 2026-12-08 | 2 | Thermal trial admissibility with explicit outward-boundary tendencies; conjunctive cold inverse termination; no tolerance or physical-law change. |
| 2026-12-09 | 3 | Isolated BS3(2)/safeguarded-Newton feasibility authority; active approved production algorithm remains v2. |
| 2026-12-09 | 4 | Isolated two-stage Radau forward/residual/block-solve and augmented double-filter proof authority; no runtime or trajectory admission. |
| 2026-12-09 | 5 | Bounded disconnected Radau support experiment with fixed Newton globalization, dense-path physical admission, gross conversion diagnostics, and fixed reference matrix; no controller or production authorization. |
| 2026-12-09 | 6 | Isolated integrated implementation optimization of EXP-003 with unchanged physical and numerical acceptance; historical sources immutable, no default/controller activation. |

| 2026-12-10 | 8 | Reviewed persistent-consumer soil liquid material events with paired energy, exact cursor/replay ownership and rollback; atmospheric domain/default unchanged. |
| 2026-12-10 | 7 | Final isolated adaptive Radau optimization: same-method step doubling, predictor and bounded matrix reuse, piecewise caloric admission, EXP-005-only derivative-hull range certification and transactional chronology; adoption handoff, no default activation. |
| 2026-12-10 | 9 | Approved continuous native hourly rain-capacity and frozen gross-transfer ledger: pinned Napoly/CTSM/legacy/WB14 anchors, supplied caloric rain, exact capacity branches, evolving donor enthalpy, causal segmented WB14 state, and unchanged practical profile; runtime/default activation remains separate. |
| 2026-12-10 | 10 | Approved event-resolved Euler representation for a v9 real-receiver below-capacity hit, canonical capacity state/cache certificate and same-map coarse/fine closure; dependent event code and default activation remain separate. |
| 2026-12-10 | 11 | Approved variable-mass transport support/guard separation, outward caloric/pore derivatives and computed-domain out-only energy rejection; unchanged practical solver/profile; code and default acceptance separate. |

| 2026-12-11 | 12 | Approved signed transport crossing evidence, conserved-H thermal membership and a conservative necessary final-pore proof with reproducible vectors; implementation/default acceptance remains separate. |
| 2026-12-11 | 13 | Adopted native PMET availability, pore-volume cap, explicit source SWU/native conservation composition and scoped legacy applicability after independent correctness/QA review; runtime/default qualification remains open. |
| 2026-12-11 | 14 | Added bounded native Direct daily receipt inventory, exact phase/directional/gross-credit and accepted-step-energy custody, atomic lane commit/next-day seed with unchanged qualified anchors, sealed `Ws` handoff, and private typed publication dispatch; no new physics or public-output authority. |
| 2026-12-11 | 15 | External supplied-H preparation only. |
| 2026-12-11 | 16 | Adopted the actual selected growth and no-transfer carry requirements. General integration remains open. |
| 2026-12-13 | 17 | Added the guarded plant-free RME June diagnostic without public activation. |

## Amendment record

- v1: retained historical authority for the frozen baseline measurement artifacts.
  Its physical run is incomplete/negative; it does not grant default ownership.
- v2 (same-reviewer authority admission PASS): finite thermal-stage eligibility and
  explicit boundary-tendency signs; existing cold inverse requires simultaneous
  width/residual acceptance. V1 is not an independently active alternate solver.
  Dependent implementation is now admitted by approved/active v2; execution and cost acceptance remain separate. The named
  practical numerical profile remains OPENWEPP_NATIVE_GROUND_V1 with unchanged
  tolerances, physical laws and supported processes.
- v4: isolates a two-stage Radau forward/residual/block-solve and augmented
  double-filter proof. It is not a support, trajectory, or production-solver
  authorization; `NATIVE-GROUND-V2` remains the only approved production method.
- v5: adds only the disconnected fixed-support consumer defined in
  `NG-RADAU-SUPPORT-EXP-003`. It does not amend v2 physical laws, endpoint
  ownership, default activation, or authorize support adaptation, event
  localization, daily integration, or a fallback solver.

## Isolated experimental method: NG-JM-EXP-001

Status: experimental feasibility authority only, 2026-12-09. This section
authorizes one package-local diagnostic candidate in
`20261209-native-ground-joint-method-feasibility-001`. It is unreachable from
production APIs, consumers, manifests, and admission/publication paths. It does
not amend the active `NATIVE-GROUND-V2` equations, guards, profile, or
production solver. A future production replacement needs a separately reviewed
contract amendment, deletion of the v2 implementation, and the full solver
architecture evidence; this experiment must never become a runtime fallback.

The isolated invariants below apply only to this experiment. Production
`INV-NATIVEGROUND-004` remains exclusively the approved v2 Euler step-doubling
obligation and is not a binding requirement or permission for this prototype.

| Experimental invariant | Obligation / guard | Required vectors |
|---|---|---|
| `INV-NATIVEGROUND-EXP-001` | Every stage projects its conserved state; BS3(2) state/component quadrature and dense coefficients follow this section; LTE/support failures cannot commit. | `NG-JM-V001` tableau/order/component closure; `NG-JM-V005` stage/support/nonfinite |
| `INV-NATIVEGROUND-EXP-002` | Dense caloric events and gross conversion include all interior extrema; final replay is freshly admitted and atomic. | `NG-JM-V002` interior return/simultaneous events; `NG-JM-V003` gross reversal; `NG-JM-V006` rollback |
| `INV-NATIVEGROUND-EXP-003` | One bounded Newton algorithm uses verified signed brackets, same-candidate residual/width and total96evaluations; no historical inverse fallback. | `NG-JM-V004` dry/warm/cold/kink and inverse admission |
| `INV-NATIVEGROUND-EXP-004` | The candidate is disconnected from production; no cache may supply stale/rejected physics or publish tentative receipts. | `NG-JM-V007` isolation, FSAL identity and rejection invalidation |

Method provenance: P. Bogacki and L. F. Shampine, *A 3(2) Pair of Runge-Kutta
Formulas*, Applied Mathematics Letters2(4),321–325(1989). The printed tableau
and cubic Hermite coefficients are the normative numerical definition here;
SciPy's RK23 coefficient table is a secondary implementation cross-check, not
a dependency or physical-law authority.

The candidate conserves the state vector
`y=(M_l,H_l,H_1,...,H_N)` where litter `M_l=W_l+I_l`, each soil `M_i` is fixed,
and every other physical flux, caloric projection, units, component receipt,
closure, and guard is the v2 printed authority. Every separate physical receipt
is carried by direction and face; no net receipt may replace a directional
component. Candidate arithmetic evaluates all owner finite operands before any
support result. Hard invalid input, nonfinite arithmetic, in-bracket inversion
failure, and closure failure remain immediate typed failures and never become an
adaptive rejection.

For each of k1,k2,k3,k4 and the low-order endpoint, first project that
stage's litter(M,H) and each fixed-M soilH through the printed equilibrium
calorics (using the candidate inverse specified below). Evaluate every flux
from that projected stage alone, never from carried temperature/phase state.
Augmented receipts start at zero for a proposal and are passive integrals; they
never enter the physical RHS. For phase p, directional derivatives are
m_in'=max(-E_p,0), m_out'=max(E_p,0), energy_in'=m_in'*hv(T_boundary), and
energy_out'=m_out'*hv(T_litter). SW/LW/sensible derivatives are their signed
physical fluxes. For every face with signed G, the owner's debit derivative is
G and receiver's credit derivative is -G; retain both before summation. Bottom
face derivative is zero. These signs use the existing owner/receiver convention.

The signed augmented right-hand side is explicit: `dM_l=-(E_l+E_i)`,
`dH_l=Q_SW+Q_LW-H_sens-G_0-E_l*h_v,donor,l-E_i*h_v,donor,i`, and
`dH_i=G_(i-1)-G_i` for every soil layer. Every physical directional mass or
energy receipt and every owner/receiver face derivative is an augmented
component and is integrated with the same BS weights as its state derivative.
The independent closure therefore replaces no component with an Euler `Q*h`:
it reconstructs the full uncancelled, direction/face-resolved integrated
operands and applies the v2 mass and energy scales unchanged.

### BS3(2) proposal and admission

For a proposed support `h`, use the single Bogacki--Shampine 3(2) pair:

```text
k1 = f(y)
k2 = f(y + h*k1/2)
k3 = f(y + 3*h*k2/4)
y3 = y + h*(2*k1/9 + k2/3 + 4*k3/9)
k4 = f(y3)
y2 = y + h*(7*k1/24 + k2/4 + k3/3 + k4/8)
```

`f` is exactly the v2 physical tendency augmented by every separate mass and
energy receipt component. LTE compares `y3` and `y2` componentwise, including
projected litter `W/I` and every augmented directional/face receipt component, with v2 scales
`1e-3 kg m^-2`, `1 J m^-2`, and relative `1e-2`. All components must be at
most one. On accepted support,
`h_next=h*clip(.9*err^(-1/3),.2,2)` (`err=0` gives factor two); a rejection
cannot immediately grow the next proposal. Supports are bounded by 900 s,
remaining interval, forcing boundary, and the existing all-layer CFL, checked
at stages. Support halving, minimum `1e-9 s`, and one shared 64-rejection bound
apply to LTE, explicit-RK own-phase support, stage-only capacity excursion, and
the specifically enumerated RK support outcomes below. Exhaustion is `NG-E-004` with atomic
rollback. This is one candidate, never a fallback chain.

After valid caloric projection, define `err` as the maximum scaled discrepancy
over litter `M/H/W/I`, every soil `M/H/W/I`, and every directional/face receipt
component. Neither a projected value nor an omitted component may be replaced
by a net value. A proposal support is fixed from its start through its final
admission: no branch changes `h` mid-proposal.

Gross melt/freeze is derived only from the accepted high-order dense trajectory;
no low-order dense trajectory or low-order gross phase ledger is defined.
These derived gross conversions are excluded from LTE, but remain required for
high-trajectory phase closure and protected-output reference acceptance.

FSAL reuse is permitted only when the complete RHS identity (parameters,
forcing, committed state, and all branches) exactly matches and the controller
explicitly elects reuse. It is invalidated by an event, forcing/parameter/state
or branch change, and by every rejection; rejected `k4` or receipts are never
reused. Stage and both endpoint states must be finite, project
to caloric temperatures in 250..320 K, and satisfy saturation/capacity checks.
The dense accepted path must also pass mass, thermal, and capacity extrema
checks. A directional cumulative vapor cubic has nonnegative derivative on its
entire support (bounded quadratic check); a negative derivative is a typed
numerical support retry, never clipped.

For each donor evaluated at a stage with positive phase mass `m`, require
`h*E_out < m`; at zero phase mass, outward flux must be zero. This explicit-RK
support rule is per evaluated stage and must not subtract all stage withdrawals
from an initial phase pool. Stage-only capacity excursion is a support retry;
only the continuous accepted path owns a physical capacity event.

For each proposal, stage, endpoint, and dense probe, classify exhaustively in
this order: invalid input/nonfinite arithmetic, in-bracket inverse failure,
closure failure, and an admitted-boundary outward tendency are hard typed
failures; own-phase support, stage-only capacity, thermal support, and dense
vapor-monotonicity support outcomes halve the whole proposal; a completed
admissible dense path may own a physical caloric/capacity event. CFL, temperature,
mass, saturation, and capacity checks apply at stages and endpoints; dense
mass/thermal/capacity extrema apply to the accepted path. Receiverless outward
capacity is unsupported. No support result can mask an earlier hard outcome.

Finite negative mass, out-of-envelope thermal enthalpy, stage capacity
excursion, stage conductive CFL violation, or dense mass/thermal extrema
outside the admitted domain are named RK support failures: discard the whole
proposal and halve under the shared rejection bound. Check all conserved-state
arithmetic and envelope operands for finiteness before returning support.
A projected admissible stage's physical RHS must be entirely finite before its
own-phase/CFL support result is returned. An in-bracket inverse failure or other
generic projection/domain error is never converted into a retry. The exact
admitted-boundary outward thermal tendencies remain immediate NG-E-004.
Fixed-M soil pore-volume violation remains its original hard domain error.
For dense litter capacity crossing, route to earliest physical boundary replay;
if no admissible crossed endpoint exists because capacity is receiverless,
return NG-E-003. Do not suppress that event as a generic dense-capacity retry.
A proposal with no finite admissible dense representation for root screening
returns its named stage support outcome; it never publishes a physical event.

### Dense trajectory, phase accounting, and events

The cubic continuous augmented trajectory is

```text
Y(theta) = y + h*sum_j b_j(theta)*k_j,  0 <= theta <= 1
b1 = theta - 4*theta^2/3 + 5*theta^3/9
b2 = theta^2 - 2*theta^3/3
b3 = 4*theta^2/3 - 8*theta^3/9
b4 = -theta^2 + theta^3
```

For litter, form gross conversion from
`C(theta)=W_eq(M(theta),H(theta))-W0-[liquid_in(theta)-liquid_out(theta)]`.
`W_eq` is the v2 litter caloric equilibrium. Partition all caloric roots and
all roots of the quadratic `C'`; sum positive increments as melt and negative
increments as freeze. Do not net, clamp, or apply a corrective remainder. For
each soil layer, `W_eq(H,M_fixed)` is monotone: partition every quadratic
`H'` extremum, evaluate/invert the endpoints, and sum both directional changes.

Screen every dense interior physical crossing, including a return crossing.
An isolated positive-time caloric root is also an observed boundary contact
without a sign change; litter caloric roots require positive mass at that root,
even when both proposal endpoints are dry. Contact alone implies no nonzero
phase conversion. Zero-start disarming and identically-zero inactivity remain
binding. Capacity events retain outward-boundary semantics, not caloric-contact
semantics. Soil ice-onset thresholds outside 250..320 K are excluded by a
log-domain range check before evaluating their exponential representation.
Root screening must not promote a small nonzero critical value to an exact
contact or merge distinct roots using a fixed normalized-time epsilon. At an
interior derivative root, a nonzero Horner value with magnitude at most
`64*eps_f64*sum_j(abs(c_j*theta^j))` is conservatively unresolved: return typed
`NG-E-004` rather than inventing a contact or a multiplicity. This is a
floating-point uncertainty guard, not state normalization or a rigorous interval
certificate; a zero critical value retains the contact. Nonfinite bound/value
arithmetic is also a hard numerical failure. Only identical computed roots may
be deduplicated.
For a soil freeze or ice-onset event, map the event to its same-caloric
constant `H`, not the starting `H0`. Isolate the earliest crossing then replay
the same integrator on the shortened support, refining to `1e-6 s` before LTE.
Existing v2 grouping, priority, zero-start outgoing-branch selection, rearm,
receiverless capacity treatment, 64 bound, and atomic rollback remain binding.

The bounded event algorithm starts at the original immutable state. A dense
probe reports `Complete`, `BoundaryLimited`, a named support outcome, or a hard
failure. Sort its eligible occurrences by time and form the provisional earliest
group using `t-t_first<=1e-6 s`, without transitive chaining. Occurrence identity
is physical key plus its chronological ordinal for that key in this immutable-
start trajectory; a crossing and return remain distinct even for the same key.
Set `lo=0` for the empty prefix and `hi` to the full proposal containing the group.
At every midpoint reintegrate the same BS proposal from the original state and
recompute its dense path; never truncate the original polynomial. A complete
replay containing every required group occurrence advances `hi`; a complete
replay containing only part or none advances `lo`. A receiverless-capacity
boundary advances `hi`; named support outcomes return through outer halving;
hard failures return immediately. Thus localization finds completion of the
group, not just its first member.

Spend one maximum64 localization-iteration allowance for the whole group. Final
admission requires `hi-lo<=1e-6 s`, `hi>=1e-9 s`, and a fresh BS replay at `hi`.
Every required occurrence must be re-observed, and its earliest group must have
the same occurrence membership and physical-priority order. Also require
`hi-t_first_final<=1e-6 s`, so the common published endpoint is no more than the
localization tolerance past any grouped member. Continue refinement within the
same allowance when possible. Commit only that admissible group-complete `hi`,
never pre-event `lo`; retain repeated keys for distinct grouped occurrences.
Receiverless outward capacity is `NG-E-003` with atomic rollback. Unresolved
membership/order, missing occurrences, exhaustion or no admissible endpoint is
`NG-E-004`. Fresh LTE, closure and gross phase ledgers remain mandatory. Original
dense roots are hints, never observations from the final replay. A named support
or LTE failure on final replay commits nothing and charges the shared outer
proposal rejection/halving budget.

### Cold inverse candidate

The cold inverse retains v2 dry and warm formulas. For cold soil,

```text
H = (Cd + ci*M)*dT + W*(Lf + (cw-ci)*dT)
W' = W*Tf/(B*T*(Tf-T))
H' = Cd + ci*M + (cw-ci)*W + (Lf + (cw-ci)*dT)*W'
```

and requires `H' >= Cd+ci*M`; the capped branch derivative is `Cd+cw*M`.
Use one safeguarded Newton algorithm over bracket `[250,Tf]`, seeded from a
previous temperature strictly inside the signed bracket, otherwise its midpoint.
Each combined H/H' calculation consumes one caloric evaluation; every endpoint
and enclosure probe consumes one, and reuse of an identical cached value consumes
none. Maintain the signed bracket
`F_lo<=0<=F_hi` for `F(T)=H(T)-target`, counting all initial endpoint
evaluations in the budget; use the capped-branch derivative at the exact
log-cap kink. If the computed Newton proposal is nonfinite or is not strictly
inside the current signed bracket, do not evaluate or adopt that proposal:
evaluate the current bracket midpoint instead, charge one caloric evaluation,
and update the bracket by its sign. A finite interior Newton proposal is
evaluated and updates the bracket. `F_old` is the residual at the current iterate before that Newton
proposal. It is progress only if `abs(F_new)<=.5*abs(F_old)` or the updated
width is at most `.75*old_width`; otherwise force a midpoint evaluation of the
updated bracket before the next Newton proposal. This bounded component cycle
guarantees residual or bracket contraction without an alternate solver. The full inverse
has 96 total caloric evaluations, including endpoints and probes. At a
residual-satisfied candidate, use radius
`max(2*abs(residual)/(Cd+ci*M), 2.5e-11 K)`, outward-round and intersect with
the current bracket, then evaluate signed endpoints before adopting that tight
bracket. Accept only when one candidate simultaneously has width `<=1e-10 K`
and the existing residual threshold `max(1e-6 J m^-2,1e-12 sumabs)`. On a
residual-satisfied candidate, form probes
`lo_probe=max(lo,next_down(T-r))`, `hi_probe=min(hi,next_up(T+r))`, with
`r=max(2*abs(F)/(Cd+ci*M),2.5e-11 K)`; count both caloric evaluations and adopt
only their verified signed enclosure. Otherwise retain valid signed probe
information and continue the same algorithm; residual alone never promotes a
candidate. Final acceptance requires that same candidate's residual and an
inside verified width `<=1e-10 K`. Exhaustion or unrepresentable refinement is
`NG-E-004`. The signed floating
bracket is not a rigorous interval certificate; independent near-kink vectors
remain required. Exact caches of forcing, geometry, bounds, all-liquid
conductivity, and projections are allowed only while their identities remain
unchanged.

### Experimental obligations

Before result-bearing execution, the isolated candidate must have expected-red
tests for tableau/order, component quadrature, both cold-inverse conditions,
dense interior and simultaneous events, gross reversal accounting, own-phase
stage support, nonfinite precedence, and atomic rollback. Those tests name the
future diagnostic API only and establish no scientific trajectory result. The
prototype retains stage-budget hypotheses and all accuracy/cost evidence in its
package record. Positive `PAI`, error precedence, rollback, and real-consumer
interfaces preserve their v2 obligations.

## Isolated experimental method: NG-RADAU-EXP-002

Status: experimental proof authority only, 2026-12-09. This section authorizes
only the source-local forward primitive, residual/block-solve, and algebraic
estimator proof in `20261209-native-ground-radau-proof-001`. It is not a
trajectory integrator: it has no support controller, event localization, commit,
runtime manifest, consumer, or publication path. It is unreachable from all
production APIs. `NATIVE-GROUND-V2` remains the sole approved production
algorithm. This experiment is neither a replacement nor a fallback for v2.

The physical laws, units, branch guards, and individual flux definitions are
exactly those printed above. In particular the primitive evaluates the same
`M,H` litter caloric law, soil `H(T;M)`/`W(T;M)`/`I(T;M)` law, Murphy--Koop,
direct caloric litter inversion, full-thickness litter/top-soil conduction,
half-cell interior conduction, and all directional vapor/face receipts. It
must not use a temperature-only litter state, a finite-difference physical
Jacobian, approximate phase physics, or a net receipt in place of a directional
component.

| Experimental invariant | Obligation / typed guard | Required proof vectors |
|---|---|---|
| `INV-NATIVEGROUND-RADAU-001` | A forward stage uses the printed physical branches and returns every physical tendency, directional/passive receipt tendency, and analytic derivative at one same `(M_l,H_l,T_1,T_2,T_3)` coordinate. | warm, frozen, mixed, dry, and each caloric/conductivity kink |
| `INV-NATIVEGROUND-RADAU-002` | The only candidate nonlinear solve is the named two-stage Radau residual with the named block-banded partial-pivot factor/solve; a nonfinite, singular, or pivot-threshold failure is typed and is not a dense or alternate-solver retry. | residual zero, block coupling, pivot failure, and dense-reference comparison |
| `INV-NATIVEGROUND-RADAU-003` | Embedded defect and augmented double-filter operands are finite, passive receipts are coupled, and a singular filter is typed; filtering never changes the accepted state or receipts. | scalar rational identity, passive-coupled matrix, singular filter, nonnormal matrix |
| `INV-NATIVEGROUND-RADAU-004` | All prepared geometry/fixed material/forcing cache entries have exact identity and are immutable; no rejected or other-branch value supplies a stage. The proof remains disconnected from production. | cache identity, branch transition, and isolation |

### Coordinates, prepared inputs, and physical forward stage

For the fixed proof shape `N=3`, the nonlinear coordinate is
`z=(M_l,H_l,T_1,T_2,T_3)` and its conserved projection is
`y(z)=(M_l,H_l,H_1(T_1),H_2(T_2),H_3(T_3))`. `M_l` and `H_l` are retained
explicitly so the litter latent plateau is determinate. Soil masses are fixed
prepared inputs. A `PreparedGeometry` owns only exact immutable `dz`, `phi`,
litter capacity `B_l`, dry capacities, fixed soil masses `M_i`, layer material constants, and all
top/interior resistance layout. A `PreparedForcing` owns only exact immutable
forcing identity plus atmospheric density, neutral conductance, absorbed band
shortwave, donor-air enthalpies, and other values proven unchanged by that
forcing identity. A cache hit requires equality of every listed source operand
and physical branch selector; it is an exact reuse, not a tolerance match.

At a stage, project litter from `(M_l,H_l)` using the printed direct caloric
intervals, and evaluate every soil forward caloric branch from its stage
temperature. Then compute all `Q_SW,Q_LW,H_sens,E_l,E_i,G_0,G_1,G_2` and the
same signed directional vapor and paired-face derivative ledgers required by
v2. Define the physical tendency

```text
f_y = (-(E_l+E_i),
       Q_SW+Q_LW-H_sens-G_0-E_l*h_v,donor,l-E_i*h_v,donor,i,
       G_0-G_1, G_1-G_2, G_2).
```

`f_a` is the appended vector of every separate vapor phase/direction energy and
mass tendency, SW/LW/sensible contribution, and owner debit/receiver credit;
it is passive (`a` never enters `f_y`). The forward result contains
`f=(f_y,f_a)`, all projected physical values, and `J_z=df/dz`. Its derivatives
are analytic branch derivatives. A fixed five-tangent forward-mode dual
implementation is permitted as the transparent calculation of those analytic
derivatives: it may use no numerical perturbation and no new dependency. Its
cost must be counted separately from a hand-derived derivative implementation;
a slow dual implementation cannot establish that the physical architecture is
infeasible.

At a kink, the primitive selects its declared physical branch from the exact
stage coordinate and returns that branch's one-sided derivative plus a branch
tag. It must not report a fabricated two-sided derivative. The expected-red
tests compare central finite differences only strictly inside a smooth branch.
At `H_l=0` and `H_l=Lf*M_l` use the mixed caloric branch; at soil `T=Tf` and
the capped-soil-water onset use the capped branch; at both vapor dead-band
boundaries use derivative zero; and at dry `M=0` use the dry branch's one-sided
derivative. Each same-side finite-difference test must name this selection.
For `M_l=0,H_l!=0`, the dry one-sided derivative is the adjacent
`M_l->0+` caloric interval at fixed `H_l`, not a zero derivative inferred from
the mass-independent dry-only formula.
When a phase fraction is zero but its unmultiplied availability exchange
`e_phase` is nonzero, the admissible positive-phase derivative selects direction
and donor from `sign(e_phase)`: negative uses incoming and boundary vapor
enthalpy; positive uses outgoing and litter vapor enthalpy. This preserves the
zero flux value without discarding its one-sided derivative. At `e_phase=0`,
the declared deadband zero-side derivative takes precedence.
Additional selected derivatives are: `Sr=1e-7` selects `k_dry`; warm
`max(0,1+log10(Sr))` selects its zero branch at `Sr=.1`; `M=0` takes the dry
law without a mass division; and `T=Tf` selects warm conductivity.
The exact litter intersection `M_l=0,H_l=0` is not Jacobian-bearing: dry-phase
selection and the fixed-enthalpy positive-mass caloric limit disagree, so it
fails `NondifferentiableStage { stage: 0, branch:
"dry_freezing_intersection" }` before dual arithmetic. No epsilon
canonicalization is permitted; value-only dry stages away from that intersection
retain the printed calorics.

Before forward arithmetic, validate every source geometry/material/forcing
operand listed in the parent v2 equations, fixed soil mass, stage coordinate,
cache identity member, and all derived projection/flux/derivative quantities
for finiteness and their stated domains. The exact cache key is the complete
prepared geometry list (`dz,phi,litter_capacity,Cdry,M,psi_sat,soil_exponent,k_solid,k_dry` and face
layout) plus complete forcing list (interval/provider identity, `SW` bands,
`LW,P,u,zref,d,z0m,z0g,PAI,T_boundary,q_boundary` and donor enthalpies).
Invalid source/domain uses `InvalidInput`; a nonfinite projection, flux, or
gradient uses `NonFiniteResidual {stage,operand}`. Neither is a catch-all
support/other-values route.

### Two-stage Radau residual and canonical block solve

For support `h>0`, stage coordinates `z_1,z_2`, and immutable start `y_0`,
the standard two-stage Radau IIA stage residual is

```text
R_1 = y(z_1)-y_0-h*(5*f_y(z_1)/12 - f_y(z_2)/12)
R_2 = y(z_2)-y_0-h*(3*f_y(z_1)/4  + f_y(z_2)/4).
```

The residual has ten entries. Its Jacobian is obtained by chain rule from the
same forward stage derivatives, including `dy/dz=diag(1,1,dH_1/dT_1,
dH_2/dT_2,dH_3/dT_3)`; it is not re-evaluated by finite differences. The
final high state and every passive receipt use the positive final weights
`a_21=3/4,a_22=1/4` only after a future, separately-authorized admission.

For this fixed `N=3` proof, order unknowns as the two litter coordinates at
both stages followed by the two stage temperatures for soil layer 1, then 2,
then 3. The canonical candidate factorization is a fixed block-banded
elimination: a four-coordinate litter block followed by three two-coordinate
nearest-neighbor soil blocks. Within each named diagonal block it uses scaled
partial pivoting. A row scale is `s_i=max_j(abs(A_i,j))` in the current diagonal/Schur block,
computed once after its Schur block is formed and before its first local pivot;
it travels with row swaps and is never recomputed during local elimination.
choose the row maximizing `abs(A_i,k)/s_i`, carrying its row swap through the
block/elimination. A selected pivot is admissible only when finite and
`abs(pivot)>64*eps_f64*s_selected`; zero/nonfinite scales fail. Every Schur
update and back-solve value is finite. A pivot below this frozen criterion,
nonfinite entry, or failed back solve
returns `RadauProofError::{NonFiniteResidual,BlockPivotFailure,BlockSolveFailure}`.
It does not select dense factorization, reordering, regularization, or another
nonlinear method. A bounded dense 10x10 partial-pivot solver is allowed only in
tests as an independent reference comparison and is never callable by the
candidate solve or a failure route. The source must contain no production
`unwrap`/`expect`; diagnostic errors retain stage, block, pivot index, and
finite/pivot reason.

Newton/globalization limits, residual-to-closure allocation, support retry,
and any acceptance rule are deliberately not defined here. A residual/block
solve success is proof-local algebra, not a physical support admission.

### Embedded defect and augmented double-filter estimator

For the algebraic endpoint only, compute the raw embedded vector

```text
u_3 = y_0 + h*(3*f_y(z_1)/4 + f_y(z_2)/4)
u_2 = y_0 + h*(f_y(z_0)/4 + 3*f_y(z_1)/8 + 3*f_y(z_2)/8)
d_raw = u_3-u_2.
```

`z_0` is the same immutable physical start projected into forward-stage
coordinates. The augmented vector uses this formula componentwise for every
passive receipt as well as conserved state. Let `J_aug` be the endpoint
physical-and-passive Jacobian in block lower-triangular form
`[[J_y,0],[K,0]]`, evaluated at endpoint `z_2`, where
`J_y=J_z*(dy/dz)^-1`; soil columns divide by finite positive `H'` and litter
columns are identity. The proof estimator uses no explicit matrix inverse and
is exactly the following two applications of the same *parameterized block-banded elimination*
as the physical solve, applied to `F=I-h*J_aug`. The physical filter has a
five-coordinate `2+1+1+1` block layout; the two-stage residual has the distinct
ten-coordinate `4+2+2+2` layout. They share pivot policy and parameterized
algorithm, not a fictitious common 10x10 factorization:

```text
x = (I-h*J_y)^-1 d_y
u_a = d_a + h*K*x
v_y = (I-h*J_y)^-1 x
e_y = 8*v_y
e_a = 8*(u_a + h*K*v_y).
```

The factorization includes the passive lower block (or its mathematically
equivalent forward substitution using the already factored physical block); it
may not filter state alone. Any nonfinite raw/filtered operand or singular/pivot
failure is `RadauProofError::{NonFiniteEstimator,FilterPivotFailure}`. The
filter is an estimator object only: it cannot project, repair, commit, or
otherwise alter `u_3`, physical state, or receipts. It is not an error bound,
does not establish tolerance reliability, and cannot license adaptive steps.

For scalar `y'=lambda*y`, `z=h*lambda`, the expected-red algebra checks
`D=1-2z/3+z^2/6`, `d_raw/y0=-z^3/(24D)`, and
`e_filtered/y0=-z^3/(3D(1-z)^2)`. Factor eight is justified prospectively only
by its negative-real scalar stiff asymptotic comparison; it is not a universal
bound or coupled-system safety claim. Tests must include false-admission/gain
counterexamples on frozen scalar, coupled, nonnormal, and passive-receipt
matrices. The raw stiff growth and filtered stiff decay establish no estimator
reliability without those later reference comparisons.

### Proof-only test and cost obligations

Before any result-bearing run, contract tests must be expected-red against a
compilable detached prototype whose numerical operations return typed
`Unimplemented`; missing imports/types are not an expected-red result. They
must name concrete APIs for:
`PreparedGeometry::new`, `PreparedForcing::new`,
`ForwardStage::evaluate`, `RadauResidual::evaluate`,
`BlockBandedRadau10::factor_solve`, and
`AugmentedDoubleFilter::apply`. They must use numerical assertions for physical
stage values, analytic derivative checks, residual/block identities, pivot
failure, scalar estimator identities, passive coupling, and filter singularity;
text-presence, identity, opaque self-certifying helper, or always-pass stub is
not a test. The tests own explicit arrays, numeric expected values, independent
finite differences, and a small independent dense reference solve. Required physical
inputs are warm, frozen, mixed, dry, and each relevant litter/soil caloric or
conductivity kink. This expected-red state proves only that the interface and
predicates are frozen before implementation; it proves no physics, solve,
performance, or trajectory result.

The same isolated candidate factor/filter routines must later be exercised by
the diagnostic linear path `linear-eval`, never by an external oracle alone.
Its JSON input is `{case_id,h,a[5][5],b[5],k_receipts[P][5],c_receipts[P],y0[5],a0[P]}`
for `y'=A*y+b, L'=K*y+c`. `a` embeds frozen scalar or 2x2 physical families in
coordinates zero/one with coordinates two through four zero; `k_receipts` is
the passive lower coupling. Its one-object JSONL output retains `high_y[5]`,
`passive_receipts[P]`, `raw_defect_y[5]`, `raw_defect_passive[P]`,
`estimated_error_y[5]`, `estimated_error_passive[P]`, and a typed error when
applicable. This diagnostic validates only the solver/estimator algebra; it
does not model a physical forward stage or constitute a trajectory path.
`a0` is the initial passive vector: high passive output is `a0+integral`; raw
and estimated defects cancel it. Constant `b,c` affect only right-hand sides,
not the factored matrices.

The frozen witness acceptance predicate is not a universal estimator bound.
With parent-frozen component scales `1e-6+1e-3*max(abs(start),abs(reference))`,
`eta=max_all_physical_and_passive(abs(estimate)/scale)`, and
`E=max_all_physical_and_passive(abs(high-reference)/scale)`, with reference
uncertainty at most `1e-8` norm, false admission is `eta<=1 && E>1+1e-8`;
true admission is `eta<=1 && E<=1-1e-8`. Nonfinite or unresolved values cannot
PASS; `eta>=E` is not required. A finite witness PASS requires zero false
admissions across every resolved frozen witness; gain is reported separately.
Every frozen finite family is exercised at amplitudes
`{1e-9,1e-6,1e-3,1}`.

The later cost witness must time the complete physical forward/derivative
primitive and the intended block-banded factor/solve, including all flux,
Jacobian, prepared-cache identity, and estimator filter work. Dense reference
timing is forbidden as candidate cost evidence. It must report whether the
fixed-five-tangent implementation inflates cost relative to a manually derived
derivative baseline, or explicitly report `NOT_MEASURED` when no manual
baseline exists in this package. No conclusion about architectural feasibility
follows from an unqualified fixed-five-tangent implementation.

## Isolated experimental method: NG-RADAU-SUPPORT-EXP-003

Status: experimental fixed-support authority only, 2026-12-09. This addition
authorizes one detached consumer in `20261209-native-ground-radau-support-001`
which path-depends on, but does not modify, the frozen EXP-002 proof crate. It
is unreachable from production and has no adaptive controller, step halving,
event localization, commit, daily engine, default activation, or fallback.
Every attempted support has preselected `start_s,target_s`; a forcing jump is
two supports, with the left forcing (including its endpoint stage) on the first
and fresh right-forcing caches on the second. Forcing does not change stores.

### Bounded nonlinear support

`h=target_s-start_s` must be finite and positive. Project the immutable start
`z0` to `y0`, initialize both Radau stages at `z0`, and use the EXP-002
residual, analytic Jacobian, and only its block-banded solve. Freeze scales on
entry: `tau_M=(1e-9+1e-8*abs(M_l,0))/64` and
`tau_Hi=(1e-6+1e-8*abs(H_i,0))/64`, shared by both stages. Convergence means
every scaled residual is at most one. At most eight Newton corrections are
permitted. Solve `J*delta=-R` and form the trial `z+lambda*delta` in the
EXP-002 interleaved coordinate ordering. For each correction, examine precisely
`lambda={1,1/2,...,1/128}` in order and take the first physically-coordinate
valid candidate that either converges or satisfies
`Phi_trial <= (1-1e-4*lambda)*Phi`, where `Phi=sum((R/tau)^2)`.

Trial coordinates outside mass/capacity/thermal domain are line-search
rejections only. Invalid immutable inputs, nonfinite quantities, failed
constitutive inversions and pivot failures preserve their typed EXP-002
failure. A selected-side branch-tag change invalidates state-dependent reuse;
it does not select another solver. Exhausted candidates or corrections return
`NonlinearSupportFailure`; no retry is authorized. Charge all attempted work,
up to 130 stage evaluations, 65 residual assemblies, eight nonlinear
factor/solves, one filter factorization/two solves, and exceptional inversions.

### Endpoint, receipts, diagnostics, and estimator

The accepted algebraic endpoint is `y2=y(z2)`. Receipts retain positive Radau
quadrature `A(theta)=h*((3theta/2-3theta^2/4)a1+
(-theta/2+3theta^2/4)a2)` and are never changed to force closure. The dense
conserved path is instead the quadratic through actual `y0,y1,y2`, with
`L0=1-4theta+3theta^2`, `L1=9theta(1-theta)/2`, and
`L2=3theta^2/2-theta/2`. Retain the discrepancy
`D(theta)=L1*R1+L2*R2`, bounded by `9*abs(R1)/8+abs(R2)`, as residual
evidence. Independent endpoint closure uses unchanged uncancelled operands.

Retain the EXP-002 factor-eight augmented filter, including passive coupling,
but report endpoint conserved indication as `abs(e_y)+abs(R2)` and passive
indication as `abs(e_a)`. Do not filter/project an artificial endpoint. Soil
conversion bounds use `eps_T<=eps_H/(Cd+ci*M)` and
`eps_W=eps_I<=eps_H/Lstar`, with
`Lstar=Lf+(cw-ci)*(250-Tf)>0`; litter uses
`eps_W,eps_I<=eps_M+eps_H/Lf` and
`eps_T<=(eps_H+hstar*eps_M)/Cd` over 250--320 K. These are conversions, not
error bounds. The filter does not estimate interior gross conversion.

### Dense physical admission and gross conversion

Algebraic convergence is reported separately from physical admission; a
nonadmitted converged support retains stages, endpoint, defect, residual,
receipts, estimates, and work ledger. Admit only when a rigorous outward
rounded interval/sign certificate proves the complete quadratic dense path
stays in one litter caloric branch and one soil caloric/conductivity branch per
layer. The sole certificate algorithm is fixed outward-rounded interval
arithmetic: a represented scalar begins `[x,x]`; addition/subtraction round
lower down and upper up; multiplication takes all four corner products then
rounds every corner outward before its min/max; division requires a denominator interval strictly excluding zero,
outward-rounds its reciprocal, then multiplies. Nonfinite operands, overflow,
or a denominator containing zero are unresolved. Exact algebraic
zero/identity shortcuts are permitted only for point zero, equal-point
subtraction, and zero products.

Construct coefficient intervals directly from represented nodes by those
operations, never by treating already rounded point coefficients as exact.
Diagnostic point coefficients never supply a certificate. Interval zero/identity
is only a literal zero or tracked represented-source identity, never merely an
interval containing zero. All cap, saturation-ratio, and inverse threshold
decisions call this one canonical helper rather than separate arithmetic.
Evaluate endpoints by interval Horner. If `c2` is strictly positive or
strictly negative and `v=-c1/(2*c2)` is wholly in `(0,1)`, include Horner at
`v`; if wholly outside skip it. An uncertain `c2` sign or vertex boundary is
unresolved unless `c2` is exact zero, in which case use the linear range. The
range min lower and max upper enclose the interpolant. For nonnegativity,
`range.lo>=0` passes; a tested endpoint/vertex with `hi<0` rejects; all other
cases are unresolved. Point-polynomial public test inputs are diagnostic only;
actual interpolation includes this rounding enclosure. The ideal `D` bound is
reported separately from its rounding enclosure. Linear receipt-rate conditions
use the same endpoint interval comparisons. Unresolved floating comparisons,
including equality departure direction, are `DenseAdmissionUnresolved`; epsilon
canonicalization is forbidden.

The certificate covers litter `0<=M_l<=B_l`, litter thermal branch bounds,
all projected liquid/ice nonnegative, soil thermal and pore-volume bounds, and
nonnegative outward/inward mass receipt rates. Signed energy receipts need only
be finite. Own-phase donor proof requires nonnegative donor phase everywhere,
zero outward rate wherever it is zero, no netting of directions, and no other-
phase borrowing. An identically zero phase requires an identically zero outward
rate; otherwise donor phase must be certified positive. Any ambiguous or
interior phase-zero case is unresolved.
Vapor uses no continuous nonlinear branch claim: select the
unmultiplied-exchange mode `Incoming`, `Outgoing`, or `Deadband` at each of
`z0,z1,z2` using the canonical equality rule (including when phase fraction is
zero). All three modes must match, otherwise return typed rejection. Record
both phase modes. Its sole dense vapor path is the receipt derivative
`q(theta)=3(1-theta)a1/2+(3theta-1)a2/2`: certify active direction
nonnegative with `q0=(3a1-a2)/2` and `q1=a2`, and certify the opposite
direction exactly zero at both stages. Own-phase mass remains all-path
nonnegative and outgoing `q` must be zero at every phase-zero location;
incoming at zero is allowed. Boundary incoming and litter outgoing donor
enthalpies remain the stage-selected values and energy remains finite. Equality
uncertainty is typed. This is expressly not a continuous vapor-branch,
controller, event, or production qualification.

Litter crossings of `H=0` or `H=Lf*M` return
`InteriorPhaseTransitionUnsupported`. Soil admission separately certifies
`T=Tf`, capped-water onset, `Sr=1e-7`, and warm `Sr=.1`; any crossing rejects.
At exact start/endpoint equality use the declared equality branch and certify
outgoing direction, otherwise return typed uncertainty. Only the single
outward-rounded interval algorithm above is authorized; no exact-rational
alternate certificate or general root finder is authorized.

For branch-fixed all-liquid/all-ice litter, both gross conversion receipts are
zero. For branch-fixed mixed litter, form
`C(theta)=H_l(theta)/Lf-W_l,0-(A_l,in(theta)-A_l,out(theta))`, split at its
interior derivative vertex if present, and sum positive/negative increments as
melt/freeze. For soil, split conserved enthalpy at its vertex and use monotonic
`W(H)` endpoint displacement, with at most one exceptional canonical inverse
per layer. Remaining mass residuals remain residuals, not fictitious phase
conversion.

### Fixed experimental assessment

Local classification uses existing `1e-3 kg m^-2` / `1 J m^-2` plus 0.01
relative component scales consistently for estimate and reference; protected
output comparison remains 0.1 K, 0.1 kg m^-2 stores, and 1 kg m^-2 separate
gross/signed receipts. Report admissions, false admissions, false rejections,
and unresolved outcomes. A positive support proof requires actually admitted
smooth warm and frozen 1800 s witnesses; shorter 900/450 s witnesses are
diagnostic only and cannot substitute.

Independent conserved-coordinate RK4 references use fixed 4, 2, and 1 s
widths, canonical inversion, and separate receipts. For 1800 s this is
450+900+1800 steps (12,600 RHS evaluations). Use the finest result and full
three-width spread `U`, require `U<=0.2B` and `E+U<=B` per protected quantity,
and report independent reference conservation. Minimum frozen matrix is smooth
warm/frozen, a 900+900 forcing jump, litter phase crossing, soil cap-onset
crossing, soil-Tf conductivity crossing, and vapor-zero/deadband crossing.
Transition rejects remain diagnostic results with reference/error evidence.

| Experimental invariant | Obligation |
|---|---|
| `INV-NATIVEGROUND-RADAU-SUPPORT-001` | One fixed bounded Newton/Radau candidate uses EXP-002 only; failure is typed, with no retry or substitute solver. |
| `INV-NATIVEGROUND-RADAU-SUPPORT-002` | Endpoint, raw receipts, residual discrepancy, filter estimates, and every attempted-work counter remain distinct and retained on physical nonadmission. |
| `INV-NATIVEGROUND-RADAU-SUPPORT-003` | Dense physical admission is an all-path branch/donor certificate with fail-closed unresolved/equality behavior; gross conversion is extrema-based, never endpoint net change. |

### Canonical dense-extremum soil projection

The detached EXP-003 helper reuses the printed soil forward caloric law and
the v2 inverse policy without altering EXP-002. For fixed layer mass, use the
exact affine all-liquid or dry inverse when its branch applies; otherwise
bracket 250..320 K and bisect at most 96 times. A cold candidate must meet both
width <=1e-10 K and residual <=max(1e-6 J m^-2,1e-12 sum_abs) at the same
candidate; sum_abs is dry, ice, liquid and target enthalpy magnitude. Failure
is typed and never another inverse. The helper reports its residual, bracket
width and iteration count; each requested extremum inversion is charged once.
It is one local copy necessitated by the frozen primitive's forward-only API,
not a replacement or fallback solver. Independent forward-value inverse tests
bind the duplication. Threshold calculations for this experiment use this one
helper's forward caloric outputs as represented values: Tf; capped onset from
X=(1000*dz*phi/M)^B and Tcap=Lf*Tf/(Lf+g*psi*X) for M>0; and saturation-ratio
branches evaluated from projected W/I. Out-of-range onset or nonfinite arithmetic
is typed, never silently replaced. Soil thermal/phase/conductivity bounds must
be established from enthalpy extrema, with uncertainty reported separately.


## Isolated implementation optimization: NG-RADAU-OPT-EXP-004

Status: experimental only, 2026-12-09. One detached candidate in
`20261209-native-ground-radau-optimization-001` implements the same equations,
selected-side derivatives, fixed Newton/Radau algorithm, error filter and dense
admission specified in EXP-002/003. All production authority remains v2.

The candidate may replace generic five-tangent arithmetic with explicit analytic
derivatives or physically sparse derivative blocks; use fixed arrays and typed
receipt indices; share exact stage projection, vapor thresholds/modes and other
constitutive operands; and retain immutable geometry/forcing caches. Validate
cache owners and all dependencies before reuse. State-dependent quantities may
be reused only for the identical evaluated coordinates/forcing or a proven
state-independent physical branch. Trial pore/thermal guards remain fail-closed;
sharing their calculation does not authorize their removal or delayed invalid
arithmetic. Historical experimental crates may be test/comparison oracles, never
runtime fallback. The new candidate owns one implementation per operation.

No approximate transcendental, finite-difference production derivative,
unchecked domain normalization, loosened residual/closure, new predictor or
modified controller is authorized by implementation equivalence alone.
Algebraic reorganizations need dimensional-tolerance and independent-derivative
evidence; exact branch/equality/owner/receipt-inventory semantics stay binding.
The initial guesses, correction/damping bounds and estimator factor remain
EXP-003. This fixes a complete combined optimization envelope before timing.

All candidate outputs, including nonadmission/error and attempted-work evidence,
remain available. Rich diagnostic materialization may be outside an internal
numeric core, but like-for-like complete-call measurement includes it and consumes
all outputs. Separately measured core/prepared-call costs must declare omitted
setup/materialization and cannot establish completed-day/whole-run feasibility.

| Experimental invariant | Obligation |
|---|---|
| `INV-NATIVEGROUND-RADAU-OPT-001` | Optimized physical values, selected-side derivatives, conservation and branch ownership satisfy unchanged canonical physics and independent controls. |
| `INV-NATIVEGROUND-RADAU-OPT-002` | All savings are measured with explicit workload boundaries; full support admission/estimator/error and actual work remain separate, and no historical fallback is reachable. |


EXP-004 interval-product implementation equivalence: after the unchanged
validity and literal-zero checks, compute all four represented corner products
and reject any nonfinite corner before extrema. It is equivalent to take the
raw finite minimum and maximum and apply one next_down/next_up respectively:
those outward successor functions are monotone, including both signed zeros.
This produces the same interval as rounding every finite corner first and then
taking extrema. This is an implementation of the same certificate, not a second
certificate or changed tolerance. Bind the optimization to bitwise comparison
with the literal four-rounded-corner algorithm across sign classes, zero,
subnormal, overflow and deterministic finite intervals.


## Final adaptive optimization: NG-RADAU-ADAPT-EXP-005

Status: experimental authority independently admitted, 2026-12-10, for detached
implementation after complementary correctness and QA review recorded in the
package. This addition owns one detached
candidate in `20261210-native-ground-final-optimization-001`. Production authority
remains v2. Physics, units, constitutive guards and supplied-receipt ownership
remain the printed native snow-free/rain-free equations; positive snow and
terminal material require their separate coupled authority. No default activation
or historical solver fallback follows this experiment. Owner direction is final
optimization before adoption; measured cost misses are reported, not an adoption
veto. Scientific correctness and truthful evidence remain required.

### Estimator, temporal allocations and controller

Use the EXP-002 two-stage Radau IIA tableau and analytic block algebra. Its third
order follows directly from b·1=1, b·c=1/2, b·c²=1/3 and b·A·c=1/6 with
c=(1/3,1), b=(3/4,1/4). From the same immutable start compute C=R_h(y) and
F=R_(h/2)(R_(h/2)(y)). Only the fine two supports commit. For every controller
observable use the undivided absolute difference abs(Q_C-Q_F) on every support.
For smooth third-order evolution, C has leading local error a*h^4 and F has
a*h^4/8; their difference is seven times the fine leading error. The optional
asymptotic division by7 is deliberately NOT used for admission: the same
undivided indication applies to smooth and nonsmooth supports without assuming
continuous vapor-branch smoothness. This is still an indication, not a universal
stiff/nonlinear error bound. Remove the EXP-002 factor-eight filter from candidate
admission; it remains historical evidence, not a selectable alternate estimator.

The complete controller vector is: projected temperature, liquid mass and ice
mass for litter and each of three soil layers (12 fields); gross melt and gross
freeze for those four owners (8 fields); litter liquid-in, liquid-out, ice-in and
ice-out vapor mass (4 fields); signed melt-minus-freeze per owner and signed
liquid/ice vapor inflow-minus-outflow (6 derived fields). Temperature B=0.1 K; all liquid/ice state B=0.1
kg m^-2; gross/transfer/signed B=1 kg m^-2. M_l, conserved H, external energy and
conductive face receipts are retained for strict independent closure/diagnostics,
not extra LTE fields with unspecified energy budgets. Fixed soil M is an exact
owner invariant, not a tunable error component. Retain conserved residuals and
all separate energy receipts for independent closure; do not replace physical
error scales with unnecessarily pessimistic global caloric bounds. Compute every coarse gross observable by the same piecewise reconstruction in
private scratch; fine gross is the componentwise sum of its two elementary
supports. Only fine ledgers can commit. Coarse conserved mass/energy closure,
finite arithmetic, complete domain and actual stage donor/own-phase checks remain
hard. Its derived gross/liquid/ice phase-balance discrepancy is private estimation
evidence, not a committed phase ledger or a hard phase-admission constraint: the
coarse event root need not coincide with the localized fine root. Retain and expose
the numerical coarse phase residuals in diagnostic evidence; never repair, net,
or commit them or assign them physical event identities. Coarse gross must still
use the same complete piecewise/extrema reconstruction and participate in every
applicable undivided controller indication. Every fine half and final event bridge
retain strict phase, mass and energy closure; only the named fine-bridge phase
mismatch may use bounded replay. Independent chronological reference acceptance
remains mandatory. Event/topology disagreement prevents step growth;
all supports already use the undivided difference. Independent refined
chronological references must test estimator reliability, including stiffness,
false admissions, false rejections and nonsmooth intervals.

Protected acceptance remains B=0.1 K for temperature, 0.1 kg m^-2 for stores,
and 1 kg m^-2 for each separate gross phase and directional vapor ledger.
State metrics are maximum daily endpoint differences, not sums of state errors.
Receipt metrics include maximum daily-increment and cumulative-prefix differences;
report cycle/final signed differences. This preserves the adopted temporal
interpretation in `20261208-practical-seasonal-stability-001`. Require reference
spread U<=0.2B and measured E+U<=B; spread is not claimed a rigorous error bound.

Runtime control reserves 0.8B for candidate indications. For every controller
field j retain a daily sum S_day,j of absolute accepted indications, initialized
to zero; gross/transfer/signed fields additionally retain S_prefix,j for the immutable
requested horizon T. The proposal allocations are q_day,j=0.8B_j*h/86400 and,
for gross/transfer/signed only, q_prefix,j=0.8B_j*h/T. Define eta as the maximum of
all e_j/q_day,j and all applicable e_j/q_prefix,j. Accept only eta<=1 and all
resulting daily/prefix sums <=0.8B_j, besides physical/closure guards. Commit
these sums with fine state only. At each exact daily output boundary emit the
state/receipt diagnostics then reset S_day for all fields; never reset S_prefix
until a new independently declared comparison transaction. State daily indication
sums are internal control bookkeeping, not reported cumulative physical state
error. The caller cannot split a frozen comparison horizon to regain prefix
allowance. Use the actual final proposal h after forcing/day/end clipping and
any retry. Failed transactions restore both sums and cursor/event state.

These allocations do not prove absence of nonlinear error amplification; actual
chronological reference comparison governs physical acceptance. Horizon T and
forcing boundaries are explicit validated inputs, never chosen after results.

Start at h=1800 s; cap by 3600 s, next forcing boundary, next daily output boundary
and remaining requested horizon. For smooth accepted supports choose
h_next=h*clamp(0.9*eta^(-1/3),0.5,2), where eta is the maximum normalized local
indication; eta=0 selects factor2. Hold h when the factor lies within [0.8,1.2].
The exponent is motivated by smooth error/allocation=O(h^3), but bounded growth
is a controller heuristic, not proof that stage agreement establishes smoothness.
Reject failed numerical admission
by halving and replaying this same method. After an event prohibit growth for one
accepted macro-support. No remainder may be skipped; time must advance representably.

### Predictor, modified Newton and reuse

For c in {1/3,1}, initialize stage coordinates from
z_pred=z_n+c*h*zdot_n+(c*h)^2*(zdot_n-zdot_previous)/(2*h_previous), where
zdot=(dy/dz)^-1*f. Startup, forcing change and event reset the history-difference
term to zero. Test displacements from z_n with multipliers
{1,1/2,...,1/128,0} and select the first finite domain-valid pair. This bounds an
initial guess only, never projects accepted physical state. Nonfinite constitutive
or arithmetic operands remain typed hard failures, not a generic retry.

Keep EXP-003 residual scales, eight total Newton corrections and eight damping
candidates. Evaluate fresh physical residuals at every trial. Analytic stage
Jacobians may be reused for at most four accepted macro-supports with identical
geometry/forcing identity and selected-side regime signatures. Reuse a factored
matrix only for identical h and cached matrix identity; changed h rebuilds it.
Invalidate on rejected support, event, branch-tag change or domain failure.
Use Phi=sum((R/tau)^2) from EXP-003. After an accepted correction from Phi_old>0,
refresh before the next correction if sqrt(Phi_new/Phi_old)>0.5 and convergence
has not occurred; if the current correction exhausts its eight damping candidates,
refresh at the unchanged last accepted iterate before the next correction attempt.
A correction attempt includes one linear solve and up to eight damping trials,
whether accepted or rejected; refreshing does not reset the eight-attempt counter.
A refreshed attempt counts as a new correction attempt. An initial build and at
most one refresh are allowed per elementary solve. A rejected reused cache counts
as the first matrix even if its factor was inherited: at most two matrix
identities and two new builds per elementary solve. Branch invalidation also
consumes this same refresh allowance. If refresh is requested after the allowance
is spent, return typed NonlinearSupportFailure for canonical support halving.
This is one specified modified Newton algorithm; no alternate factorization or
solver is selected. Failure at the bound
is typed and follows only the canonical adaptive support response.

### Piecewise physical admission, events and gross phase

The quadratic conserved-state interpolant through actual start and Radau stages
remains the numerical state path. Apply the EXP-004 outward interval arithmetic
to mass/capacity and global caloric thermal-envelope margins. Soil W(H) is the
canonical monotone caloric projection; validate its complete thermal/pore domain.
For EXP-005 only, a strictly signed outward derivative hull supplies an
additional sufficient range certificate. For the same constructed coefficient
intervals of P(theta)=c0+c1*theta+c2*theta^2, construct
D=c1+c2*[0,2] using the same outward operations. If D.lo>0 or D.hi<0, every
represented polynomial is monotone on [0,1], so the minimum lower and maximum
upper endpoint Horner bounds enclose its complete range. This certificate may
resolve an uncertain c2 sign or vertex location without division by c2. If the
finite derivative hull contains zero and the exact-linear/quadratic-vertex rules
do not provide a sharper certificate, outward Horner evaluation of P([0,1])
provides a conservative complete range. This hull encloses every represented
polynomial value without asserting monotonicity, a vertex location, or a zero
coefficient. A strictly signed complete hull may certify root absence; a hull
containing zero cannot establish absence or direction and retains the existing
root-isolation rules and their unresolved cases. A negative lower hull bound
alone is not a physical-violation witness: hard negative classification still
requires a separately certified endpoint or vertex value whose upper bound is
negative. Never treat a merely small coefficient as zero. Nonfinite arithmetic
retains its typed disposition. This
is an algebraic enclosure proof, not a tolerance, different physical law or
additional numerical solver. The historical EXP-003/EXP-004 certificate remains
unchanged. Require signed-slope almost-linear and nearly-constant domain controls,
strictly signed hull root-absence and zero-containing hull non-absence controls,
hard nonfinite controls, unchanged genuine-extremum controls and fixed-support
regression.

Litter uses its canonical three branches. Phase/conductivity threshold crossings
are permitted as piecewise canonical calorics, replacing EXP-003's same-branch-only
restriction. No epsilon mass, state clamp or fabricated heat receipt is permitted.

For positive litter mass, partition H=0, H-Lf*M=0 and soil enthalpy minus constant transition
enthalpies. Include Tf, capped-water onset and applicable conductivity thresholds.
At M=0,H!=0 retain the existing adjacent one-sided dry derivative; dry caloric
phase-root identities are inactive. At M=0,H=0 the Jacobian-bearing primitive
retains typed NondifferentiableStage, never a manufactured derivative.
Derived soil threshold enthalpies retain numerical construction uncertainty.
Bracket the actual represented canonical cap predicate (logcap<ln(M) versus
logcap>=ln(M)) or dry-conductivity predicate (Sr>1e-7 versus Sr<=1e-7) in the
applicable cold thermal domain, using the same operands and operation order as
the forward law. Equality selects its canonical side but never proves a point
root. Use at most96 bracket iterations; retain both endpoint classifications and
a temperature width at most1e-10 K, following the existing inverse precision.
Further refinement within this bound may serve the downstream root certificate.
No residual tolerance is introduced for these predicates. No representable
progress before the required bracket is established is typed unresolved.
Return explicit inactive/outside-domain evidence when endpoint predicates prove
no applicable crossing; nonfinite operands remain hard failures. Enclose the
whole bracket's caloric expression with outward arithmetic over its temperature
and water ranges, including the represented endpoint enthalpies. A direct powf
estimate or one output ULP around its result is not a threshold certificate.
Do not infer capped-side identity from rounded W==M or equality to approximate
cap enthalpy; retain the separate canonical Tf source identity. Centralize the
probe or verify bit/tag parity with the forward primitive. Charge every probe,
bracket iteration and subsequent inverse call/iteration, including failures.
Split each quadratic at its derivative vertex and isolate roots on monotone
pieces with outward sign/range checks and bounded bisection. Only sequential fine paths own committed phase/conductivity event identities;
coarse roots are scratch estimation evidence. Inspect fine supports in time order,
select the earliest root enclosure and form a nontransitive first-occurrence
window: an occurrence belongs only when its certified occurrence time/enclosure
is within1e-6s of that first occurrence, never by chaining overlap with a later
member. Ambiguous membership requires refinement. Each occurrence identity is
its physical event key (owner/layer, boundary and direction) plus chronological
ordinal for that key, so repeated crossings cannot alias. A final fresh replay
must reproduce exactly the selected membership and priority order before commit;
a missing/extra/reordered occurrence requires recertification/refinement, never
silent dropping or regrouping.
Priority remains phase equilibrium, then capacity/receiver constraints; no
simultaneous constraint is discarded. Preserve the actual represented state.

Localize before final physical/error admission. Propose the earliest fine group's
right endpoint as the shortened macro end; from the original immutable macro
start recompute the complete coarse support and both equal fine half-supports.
Never truncate/interpolate prior receipts. Recertify the fresh fine path: changing
h changes that path, so an old root is only a proposal. Maintain the pre-event/
post-event endpoint bracket from fresh replay results and bisect until the fresh
fine path's earliest group is in its final<=1e-6s, with an admissible outgoing-side
endpoint or canonical equality with certified outgoing direction. If a replay
ends strictly before the event, retain it as the lower bracket, not an event
commit. Replays use actual final h in every numerical allocation.

The narrow event-containing support is an explicit numerical bridge with a
continuous state path, not a state projection. Some canonical conductivity
transitions (notably soil Tf) have a discontinuous RHS: the cold Kersten factor
Sr and warm max(0,1+log10(Sr)) generally differ. Do not assume smooth Radau order
or exact coarse collocation solvability across such a jump. Exact scalar branch
inconsistency does not alone prove failure of this finite-residual algorithm;
acceptance still requires the printed nonlinear, error, domain, closure and
finite-work bounds. Focused transverse warming/cooling tests must retain actual
coarse/fine stages, residual-to-tolerance ratios, component indications, closures
and work, with independent physical reference checks. A failure under those
existing bounds remains typed and unqualified; no one-sided branch extension,
new bordered solver, saltation estimator or tolerance change is authorized here. Require domain,
stage donor, undivided error and all independent endpoint mass/phase/energy
closure checks. Conserved endpoint mass/energy closure failures and any nonfinite
or domain violation remain immediate typed hard failures, not event retries.
During localization, an otherwise hard-valid fresh C+2F scratch replay whose sole
fine-admission defect is the explicitly named scalar gross/liquid/ice balance
mismatch may establish or update the post-event upper bracket before its event
group lies in the final1e-6s. This requires certified root membership, chronological
ordinal and priority, and the actual outgoing-side endpoint or canonical equality
with certified outgoing direction. Such scratch is localization evidence only:
it cannot establish the pre-event lower bracket, satisfy error/eta admission,
commit, or publish state, receipts or a phase ledger. Interval-only uncertainty
supplies no bracket observation. The final fresh narrow bridge must independently
reproduce the selected group in its final1e-6s and pass every nonlinear, finite,
domain, donor, conserved mass/energy, scalar and entire-interval phase-closure,
undivided error/eta and work guard. This sequencing uses the same immutable start,
canonical C+2F method and shared64limit; it adds no acceptance tolerance.
Pure-phase gross remains zero; never adjust state/receipts,
turn a generic closure error into a retry, or relax closure. At most64
event-localization replays per macro-proposal are permitted, all charged to the
same solve/stage/day budgets. Unresolved root/direction and replay/work-limit
exhaustion remain typed failures with complete rollback. One bounded numerical
proposal-rejection case is admitted: if the event bracket's next midpoint equals
an endpoint in represented arithmetic before the shared64replay limit is spent,
and halving the original macro duration from its unchanged start yields a strictly
shorter, representably advancing support of at least1e-9s, discard the complete
coarse/fine/event scratch and reject that original macro-proposal. Charge every
attempted solve/probe/bracket/replay, count the outer consecutive rejection,
invalidate matrix reuse and retry the same canonical method at half the original
macro duration. Preserve the prior committed state, receipts, cursor and predictor
history; this rejection publishes no event or pre-side state. Do not reset daily
work or the outer64consecutive-rejection bound. A later root-free shortened
proposal may commit only through ordinary full admission. This exception does
not apply to hard nonfinite/domain/closure failures, exhausted replay/work bounds,
or unresolved membership/direction; all final bridge guards and the1e-6s window
remain unchanged. If the original macro cannot be halved as specified, report a
typed event-localization numerical failure with complete rollback; do not label
a finite long support as having reached the1e-9s macro minimum merely because
its event bracket can no longer be bisected.

After admission commit the two fresh fine supports in order once, with their
actual receipts and internal event journal. Only fine elapsed time advances the
source cursor; bracket widths add no time/transfer. Invalidate predictor/matrix
history. Rearm on strict outgoing interior; canonical equality uses certified
outgoing direction without a new zero-time identity. Rejection discards both fine
halves, all coarse/event scratch and uncommitted journals. Identically zero phase
functions are inactive. Forcing jumps split supports exactly. Snow terminal,
external material-source events and receiverless capacity crossing cannot use
this bridge; they retain typed unsupported/ownership handling.

Directional vapor receipts are the nonnegative stage fluxes with actual own-phase
donors integrated by positive Radau endpoint weights. The derivative of the dense
receipt polynomial is not physical instantaneous vapor; its sign is no longer an
admission predicate. Retain endpoint phase/mass/energy closure and stage donor
laws. Dense state checks, event accounting and independent coarse/fine reference
acceptance remain mandatory; removing that reconstruction predicate does not
permit negative stores, opposite-phase withdrawal or netting of directions.

Vapor deadband thresholds are continuous constitutive kinks: adjoining canonical
flux expressions reach zero at the same threshold. They cause no instantaneous
state jump, material handoff or independent source consumption. Evaluate the
unchanged vapor law at every actual stage and retain its selected-side derivatives.
Continuous vapor-root isolation/certification is not required by this numerical
method. There is no VaporEventUnresolved failure solely for unproved continuous
root topology, and no new transcendental interval library.

Record stage-observed unmultiplied vapor modes, including absent-phase cases, as
diagnostics only; do not claim continuous root absence/count/uniqueness, exact
time or duration from these observations. Such mode observations create no
physical event identity and no separate commit. An observed mode/tag change
invalidates reuse and prevents growth for the next accepted support. The universal
undivided step-doubling indication and independent directional-receipt comparison
remain mandatory. Actual vapor-domain, nonfinite, own-phase, closure, convergence
and work-limit failures remain typed. Validate evaporation/deadband/condensation,
absent phases, forcing changes and coincident phase/vapor transitions explicitly.

Gross conversion is total variation over accepted fine pieces, not endpoint
netting. On mixed litter branch pieces form
C(theta)=W(theta)-W_start-[A_liquid,in(theta)-A_liquid,out(theta)] with canonical
W=H/Lf; partition also at derivative roots and sum positive/negative increments.
The litter reconstruction separately encloses variation across each root-time
enclosure. An exactly zero-width open gap between those retained enclosures and
the support endpoints contributes nothing; skip that gap only, retaining every
root identity and its separately accumulated variation. Strictly overlapping
enclosures remain unresolved. This rule does not apply to soil threshold-water
variation, where touching time enclosures can retain distinct water intervals.
Pure-liquid/pure-ice branch pieces have zero physical phase conversion; mass
roundoff stays closure discrepancy, not fictitious melt/freeze. At branch changes
use continuous canonical boundary values and independently verify the overall
liquid/ice balance against the separate integrated vapor receipts. Soil partitions
include enthalpy vertices and branch thresholds; project W(H) at partition
endpoints and sum positive/negative changes. Preserve canonical bounded inverse
failures. All committed fine phase/energy identities must pass independently;
coarse phase residuals follow the explicit private-scratch diagnostic rule above,
while coarse conserved mass/energy remains hard. Do not repair receipts or state
to force closure.

Gross reconstruction enclosures remain visible through admission. Require finite,
ordered, nonnegative enclosures, preserving structural zeros. A deterministic
midpoint inside an enclosure may represent its published scalar; no numerical
uniqueness or collapse to one floating-point value is required. Certify the
entire fine liquid/ice balance enclosure against the existing dimensional closure
predicate, respecting known operand correlations. Mere overlap is insufficient;
do not enlarge the tolerance with an upper bound on its variable denominator.
Recheck scalar closure on the actual published operands. Never select a point to
repair closure. Fine scalar gross is the sum of its two half-support scalars;
retain the corresponding outward interval sum and derive signed values from
those same gross operands. Evaluate the existing abs(Q_C-Q_F) expression outward
where gross reconstruction has uncertainty, retaining both scalar indication and
its enclosure. Use its certified upper bound for proposal and daily/prefix sum
admission; refine or return unresolved if uncertainty prevents certification.
This bounds the same undivided expression, not another estimator or a changed
tolerance. Independent reference acceptance evaluates published scalars with
unchanged E+U and U limits; reconstruction uncertainty is not reference spread U.

### Finite work, transaction and required tests

Engineering termination guards, not runtime targets: at most64 consecutive
rejected macro-proposals, minimum h=1e-9 s with representable time advance,
64 bisections per event bracket,64 event brackets and64 event-localization
replays per macro-proposal,
16,384 elementary solves and2,200,000 stage evaluations per OFE-day including
replays. Existing bounded constitutive inverses remain. Typed work-limit failure
retains attempted counts; no hidden work is excluded or reset on rejection.

Snapshot state, source cursor, receipt ledgers, event identities and numerical
quota ledgers before the caller transaction. All coarse/rejected/event probes
use scratch. Commit accepted fine state, chronology and source consumption
atomically exactly once. Terminal error restores the whole caller transaction,
while retaining diagnostics of attempted work. Rejected scratch reuse tokens
cannot become committed history. Forcing discontinuities rebuild caches; their
left endpoint support uses left forcing through its endpoint stage.

Required preimplementation tests: order/Richardson derivation and counterexamples;
warm false-rejection recovery and frozen refinement against independent physical
references; predictor-domain and matrix-invalidation guards; exact work bounds;
piecewise phase/conductivity crossings and gross reversals; vapor deadband,
directional changes and own-phase guards; capacity failure; forcing/day boundaries;
transaction rollback including identity/event/quota history. Execution must verify
independent complete-day/prefix physical limits and all original hard guards.

| Experimental invariant | Source and obligation | Guard |
|---|---|---|
| `INV-NATIVEGROUND-RADAU-ADAPT-001` | EXP-002 tableau/order derivation above; accept fine-only doubled Radau with universal undivided indication, unchanged physics and physical limits. | Typed numerical rejection; independent reference qualification |
| `INV-NATIVEGROUND-RADAU-ADAPT-002` | Printed caloric laws and conservation; piecewise admissible state, own-phase receipts and reconstructed gross variation preserve separate mass/energy balances. | Domain/closure/event-localization failures; receiverless-capacity failure |
| `INV-NATIVEGROUND-RADAU-ADAPT-003` | Exact-one owner transaction and ADR-0044; bounded work, coherent reuse, complete rollback and one canonical solver. | Typed work/replay/identity errors; rollback and source-call-path tests |

## Revision 13: native PMET hydraulic availability and pore-volume cap (ADOPTED AUTHORITY)

**Lifecycle.** Adopted as static canonical authority following independent
correctness and QA acceptance and finding disposition in the active package.
This bounded v13 amendment preserves v9--v12 transport authority. Contract-derived
controls, A0/A1/A3 applicability, implementation evidence and qualification remain
required for runtime/default admission; scientific adoption does not establish
production reachability or default activation. Evidence mode is `Static`.

### Scoped regime selection and cross-contract supersession

This section is the sole applicability authority for the selected native route.
It applies only after a qualified native Direct boundary selects v13 and all
named custody/receipt guards pass. It does not amend, promote, or replace the
following inherited rules outside that selected route:

| Existing authority | v13 relation |
|---|---|
| `SC-EVAP-001#INV-EVAP-015,017,020,021,022,026` | Retain their source demand, layer/receipt, branch, and legacy-regime obligations. In v13, native availability replaces only their legacy floor/`fin`/`wfevp` and SWU-storage composition; the old and native writers must not coexecute. |
| `SC-WATBAL-001#INV-WATBAL-037,038,039,049,050,061,106` | Retain compatible hourly ordering, final flux/receipt custody, PMET branch evidence and WB14/WB19 requirements. v13 owns only the inserted anchored availability/cap and root edge; it is not a new WB14, WB18, or WB19 method. |
| `SC-PERC-001#INV-PERC-018` | The native pore-volume cascade is not a substituted `UL/frzw` cap and never satisfies or relaxes PERC018. In the selected v13 regime, executing PERC018's legacy redistribution cap as an additional cap is a typed duplicate-cap failure; PERC018 remains binding in its legacy regime. |
| `SC-SUBHYD-001#INV-SUBHYD-023` | Retain `Drainage -> LateralTransfer -> SaturationReturn` and actual receipt requirements. v13 runs its top-saturation edge at that tail without altering WB19 mechanics or adding another saturation writer. |

This explicit scoped supersession is new native composition, `[INFERENCE][Static]`,
not an assertion that legacy rules or current implementations are source-equivalent.
Missing selected-regime identity, any simultaneous native/legacy floor, cap, root,
or aggregate writer, or any unqualified receipt is a typed failure and blocks
promotion.

### Scope, provenance, and symbols

This new native composition retains the selected atmospheric PT/PMET equations,
coefficients, source `SWU` algorithm, source `K` selection, WB14 suction/storage
law, and frozen-water empirical impedance. It is not baseline-equivalence: the
native availability and pore-volume cap are an `[INFERENCE][Static]` composition
from the physical pore-volume invariant and the retained source interfaces.
`references/50201000` chapter 5 and pinned baseline
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70` (`evappm.for:181-297,365,407`,
`swu.for:122-191`, `watbal_hourly.for:286,471-590`) are the source anchors.
FAO-56 chapter 8 (`https://www.fao.org/4/X0490E/x0490e0e.htm`) supplies the
root-domain `TAW`/`RAW`/`Ks` form only; its coefficient clipping is explicitly
not imported.

| Symbol | Units | Definition / owner |
|---|---|---|
| `W_i,I_i` | `kg m^-2` | post-thermal liquid and ice native area-mass state; numeric `/1000` and `/917` projections use liquid-water and ice density respectively |
| `d_i,phi_i` | `m,1` | layer thickness and porosity |
| `L0_i,Zmass_i,Zpore_i,Ra_i,s_i,FCa_i,ULa_i` | `m` | `W_i/1000`, `I_i/1000`, `I_i/917`, `min(L0_i,R0_i)`, scratch liquid, `FC0_i+R0_i-Ra_i`, `UL0_i+R0_i-Ra_i` |
| `R0_i,FC0_i,UL0_i` | `m` | residual, field-capacity and upper-limit references; qualified initialization has `UL0=(phi-thetdr)d`, `FC0=(thetaFC-thetdr)d` |
| `L*_i,Rplant_i,Aplant_i` | `m` | provisional total liquid `Ra+s`; plant view `min(L*,R0)` and `max(0,L*-R0)`; deliberately distinct from v9--v12 gross-mass `a_i` |
| `f_i,Ks` | `1` | root-overlap fraction and water-stress coefficient |
| `r` | `m` | effective root depth |
| `Ar,TAW,RAW` | `mm` | root-domain actual availability, total available water, and readily available water |
| `Etp,E,UP_i,U_i,Ep` | `m` daily-event depth | PMET/PT potential, SWU demand/uptake, and final transpiration; conversion to area mass occurs only at a plant edge |
| `C_i,x_i,Qsat_i` | `m,m,m` | physical liquid cap `phi*d-I/917`, lower-to-upper cascade excess, top saturation return |
| `Ws` | `1` | final stress ratio |

Alias requirements: `W/I/thetdr/thetaFC/phi/d/ul/fc/rtd/pltol/LAI/Kcbadj/rawp/ET_o`
retain their source meanings; any Rust boundary must map the above canonical
symbols with the same stated units. `I/917` is an ice-volume conversion and
`I/1000` remains the source empirical frozen-water depth; neither aliases the
other. PMET pressure/elevation remains the source atmospheric input, never a
native relative-pressure alias. Missing typed boundary wrappers/registry rows are
an implementation HOLD, not permission for raw conversion literals.

### `NativePmetHydraulicAvailability`

After thermal/floor-drain work in an hour, anchor once: `L0=W/1000`,
`Zmass=I/1000`, `Zpore=I/917`, `Ra=min(L0,R0)`, `s=L0-Ra`,
`FCa=FC0+R0-Ra`, and `ULa=UL0+R0-Ra`. `Ra,I,FCa,ULa` remain fixed through the
ordinary source hydraulic plan; percolation/drainage must not rebase them.
Only scratch `s` evolves, and every hydraulic predictor reads `L*=Ra+s`.
The plant view is nonmutating: `Rplant=min(L*,R0)`,
`Aplant=max(0,L*-R0)`; the next
actual view exists only after an accepted caloric state.

For a qualified positive root, `r=min(rtd,zN)`. `z_i` is layer `i`'s lower
interface and the rooted set is layers with `z_(i-1)<r`; set
`g_i=min(z_i,r)` there and `f_i=max(0,g_i-z_(i-1))/d_i` (zero otherwise).
At hour 24 after ingress/percolation, `Ar=1000 sum(f_i*Aplant_i)`,
`TAW=1000 sum(f_i*FC0_i)`,
`Kcbcon=Kcbadj*(1-exp(-.45*LAI))`,
`p_adj=rawp+.04*(5-Kcbadj*ET_o)`, and `RAW=p_adj*TAW`.
`Ks=1` if `TAW-RAW<=0` or `TAW-Ar<=RAW`; otherwise
`Ks=Ar/(TAW-RAW)`. Pinned `evappm.for:280-297` sets `kcbadj` only when
`LAI>0 && rtd>0`; otherwise `kcbadj=0`, `Kcbcon=0`, and `Etp=E=0`.
In that qualified PMET branch, `Etp=max(0,.001*ET_o*Ks*Kcbcon)` and `E=Etp`.
When PT is selected, retain `Etp=Eu*min(LAI/3,1)` in its existing LAI domain
and set `E=Etp`; its potential may remain positive at `rtd=0`, but root extraction is zero,
`Ep=0`, and the printed `Ws` threshold applies. Neither branch substitutes the
other. No new `rawp` clipping/tuning is admitted.

This supersedes, only in this selected native route, the additive `fin` use at
`evappm:365` and the `wfevp+lastfraction` overwrite at `evappm:407`. Line 365
does **not** overwrite a root accumulator; line 407 does, creating the boundary
discontinuity. Do not add daily ingress,
`fin`, `resint`, `wfevp`, `TEW`, `REW`, `etkr`, or legacy floor-`Es` to this
availability calculation: ingress is already in `L*` and prior losses are
already removed. Existing legacy rules remain binding in their regimes.

### `NativePoreVolumeCap`, SWU, and chronology

After demand, cap liquid by `C_i=phi_i*d_i-I_i/917` without a rain/runon/thaw
switch. Traverse `i=N..2`: `x=max(0,L*_i-C_i)`, debit `s_i` by `x`, credit
`s_(i-1)` by `x`, and record that actual directed liquid edge sequentially.
Postthermal admission requires `C>=L0>=Ra`, so `C-Ra>=0`; no residual export or
negative scratch store is permitted. After drainage/lateral, run the existing top
saturation stage: `Qsat=max(0,L*_1-C_1)`, debit and record its actual runoff edge.
It is not WB14 ingress again. Scratch may exceed cap before this cascade only;
that predictor is not an admitted physical state. A thermal pore violation is a
typed no-heave failure, never repair authority.

At hour 24 retain source `swu.for:139-179`: with
`B_i=E*(1-exp(-3.065*g_i/r))/.953346` and prior **actual**
`Xprev=sum(U_previous)`, `UP_i=B_i-Xprev`. The existing prior-potential helper
discrepancy is retained under `INV-EVAP-013/017` as an implementation obligation,
not asserted source-equivalent. Preserve source-normalized `pltol`; with
`ULplant=phi*d-Rplant`, use the source management branch only when
`itype(nowcrp)>0`: normalize `pltol` with the source `.25` fallback and clamp
`[.1,.4]`, then use `Aplant/(pltol*ULplant)` below its positive threshold and
1 otherwise. At a threshold `<=0`, factor is 1 and division never occurs. For no crop,
factor is 1. The adopted native positive-root branch
governs `rtd<=0`: no root withdrawal, rather than the differing legacy root-zero
fallback; this is an owner-authorized `[INFERENCE][Static]` boundary choice, not
baseline equivalence. Invalid constitutive inputs fail closed separately. Then
`U=min(UP*factor,Aplant,E-Xprev)`, debit `U<=Aplant<=s`, and set `Ep=sum(U)`;
`Ws=1` when `Etp<=1e-12`, otherwise `Ws=Ep/Etp`. Tiny `U<1e-10` omission leaves
storage unchanged. Retaining positive root-store remainder and the
`E-Xprev` remaining-demand cap are owner-authorized native conservation
`[INFERENCE][Static]` deviations from `swu.for:177`, not source equivalence and
not `INV-EVAP-029` authority. The rounded cap `1.000000165874` changes no
coefficient. PMET `f_i` does not add a
fractional SWU availability cap: source whole-layer availability remains.

The native route owns floor vapor/condensation. It must not execute legacy
`Es/Er`, residue cleanup, PMET condensation return, stage-memory floor
withdrawals/frost writers, or aggregate repair. A plant edge exports mass
`1000U` and paired `H=integral h_liquid(T_i(lambda)) dm` on the approved
transport plan to an identical external plant credit. It makes no leaf-latent
soil debit or canopy-energy-closure claim. Actual WB14 ingress is once only:
`I_GA+Dret` with its paired H; raw rain/litter-held/runoff are not added again.
Runon/subsurface inflow requires actual qualified receipts with area/topology.

The required hour order is thermal/floor-drain; segmented WB14; source
ingress/percolation using the anchored view; hour-24 PMET plant demand; native
cap; drainage/lateral/top saturation; hour-24 SWU; seal all gross edges including
root export; then approved v9/v11/v12 caloric transport. The predictor is
provisional source auxiliary state, not post-transport phase. Phase inadmission
rolls back the same plan: it cannot recompute demand, trim edges, or invoke a
new solver.

### Native Direct daily custody, inventory, and private publication

For an admitted 24-hour native Direct candidate, completed hourly receipts are
the only daily inventory source. Retain initial/final litter and each soil-layer
`M [kg m^-2]`, `W [kg m^-2]`, `I [kg m^-2]`, `H [J m^-2]`; supplied rain and
floor-drain/WB14 ingress/retention/runoff `M/H`; and every gross edge.  Vapor
and condensation retain mass and energy separately by liquid/ice phase and
in/out direction.  Every internal layer transfer retains a paired donor debit
and receiver credit; every external plant export retains its matching explicit
plant `M/H` credit; and gross melt/freeze remain separate `W/I` closure operands.
Vapor/condensation stay separate from `Es`, `Er`, and PMET storage-return
aliases. Supplied `NATIVEGROUND_LIQUID_V1` M/H is copied unchanged and never
rederived from air temperature.

`Q_SW`, incoming-positive `Q_LW`, sensible, and conductive terms are rates
`[W m^-2]`, not daily energy operands. The day audit retains their exact accepted-
step quadrature `J m^-2` from the native receipt, including paired owner/receiver
conductive faces. It must not sum endpoint or hourly flux samples to fabricate
energy.

An independent daily reconstruction applies existing `INV-NATIVEGROUND-005`
uncancelled mass/energy tolerances to retained pre/post inventory and receipts.
It exposes sealed PMET `Ep`/`Ws` without recomputation. The audit is read-only,
never a second state writer. Before replacing a Direct lane, validate identity,
inventory, closure and sealed final `Ws`; then atomically transfer the owner,
retain the qualified prior `R0`/`FC0` (and `UL0` where stored/consumed) unchanged
for next-day admission, and replace the existing lane
`plant_water_stress` with sealed `Ws`. The native branch executes no legacy ET
shadow/floor/`Es`/`Er` writer. Failure leaves owner, inventory, publication and
cursors unchanged. The next candidate begins from the exact final retained
litter/layer `M/W/I/H` and same owner/cursor, with no legacy reprojection, and
consumes lane-owned `Ws` through the established plant-growth chronology.

Existing publication dispatch selects a closed native/legacy record before the
legacy row constructor and ET-shadow/frost closure. A native record contains
only the validated structured audit and is rejected before legacy callbacks
outside the revision-26 RME singleton: no fabricated legacy evaporation/water-
balance fields. Legacy records retain their path unchanged. This does not amend
five-minute WAT5, activate draft WATBAL/C3, restart, routing, or normal input
authority.

**Thaw/freeze discriminator.** With no external hydraulic addition, thawing
`dm>=0` changes liquid by `+dm/1000 m` and the cap by `+dm/917 m`; therefore
`(L*-C)'-(L*-C)=dm*(1/1000-1/917)<=0`. It cannot create cap excess from an
initially admitted state, so no native wetness switch or upward-flow rule is
needed. The required vector starts at `L*<=C`, thaws a positive `dm`, and proves
the nonincreasing excess algebraically and in the represented calculation.
Freezing can reduce pore capacity; a resulting pore violation remains the
thermal no-heave typed failure and is not cap-repair permission.

### Invariants, guards, evidence, and gaps

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-012` | Frozen hourly anchors and nonmutating plant availability are fixed through ordinary hydraulic planning; no double ingress/`fin`/`resint` credit. | source anchors above `[DIRECT][Static]`; composition `[INFERENCE][Static]` | typed failure for nonfinite/negative auxiliary stores or invalid qualified initialization; no commit |
| `INV-NATIVEGROUND-013` | Root overlap, PMET demand, prior-actual SWU recurrence and no-crop factor retain their pinned source branches. Positive-root eligibility composition, positive remainder, and `E-Xprev` cap are explicit owner-authorized native deviations with exactly one plant mass/H receiver. | `evappm:181-297,280-297,390-428,458`; `swu:122-191` `[DIRECT][Static]`; FAO Ch.8 URL above `[DIRECT][Static]`; deviations `[INFERENCE][Static]` | typed branch/domain/receiver/closure failure; no legacy duplicate writer |
| `INV-NATIVEGROUND-014` | Ice-volume pore cap cascades lower-to-upper sequentially, then top saturation after drainage/lateral; it neither changes WB14 nor source frozen impedance. | physical pore invariant `[INFERENCE][Static]`; source order `[DIRECT][Static]` | typed nonfinite, cap, no-heave, or directed-edge closure failure |
| `INV-NATIVEGROUND-015` | One immutable hourly plan seals gross hydraulic/root edges before caloric admission; rejection restores state, cursor and outputs. | v9--v12 transaction authority `[DIRECT][Static]` | typed stale/conflicting custody, grid, caloric-plan or rollback failure |
| `INV-NATIVEGROUND-016` | Native Direct daily inventory is receipt-derived, preserves separate phase/direction, gross paired/internal/external credits, gross melt/freeze, supplied `M/H`, and accepted-step integrated energy; it independently closes before atomic lane commit, retains qualified prior `R0/FC0/UL0` unchanged, and carries sealed `Ws` to the lane stress surface. | v13 receipts/transport and `REF-NG-005` `[DIRECT][Static]` | typed inventory/closure/identity/stress failure; no lane/cursor mutation |
| `INV-NATIVEGROUND-017` | Typed native publication dispatch occurs before legacy row/ET-shadow closure. The general native audit is private/read-only and cannot fabricate legacy fields or reach legacy callbacks. Revision 26 admits one separately typed RME result projection. | v13 exclusive writer authority and revision 26 `[DIRECT][Static]` | typed rejection outside the revision-26 singleton; no legacy coexecution |
| `INV-NATIVEGROUND-018` | Except under INV-NATIVEGROUND-019, before the immutable hourly PMET/WB14 packet is consumed, native Direct executes the selected shared plant biological result after callback assembly using sealed prior biological state and `Ws`; its post-growth root depth and LAI must exactly agree with the immutable packet witness. The packet supplies native PMET demand only and is not rewritten from a preview. Native no-transfer material admission is limited to authenticated actual decomposition prestate/result/day/management provenance with explicit zero applicable incoming tissues, no event/pending-litter mutation, unchanged native litter geometry/dry capacity, and existing operator diagnostics proving exact unrounded zero gross transfer; rounded unchanged pools/factors, absent external-litter status, and net biomass are insufficient, and a positive occupied-pool source factor is rejected. Commit carries biological state, sealed `Ws`, native owner, cursor and hour-24 final state together; any late hourly or commit failure restores its candidate while preserving earlier committed lanes. | INV-PLANT-004,007,017,042,043; v13 receipt custody `[DIRECT][Static]` | typed provenance/witness/gross-transfer/identity failure; no hourly work or partial lane commit |
| `INV-NATIVEGROUND-019` | Only for the authenticated one-lane, first and sole June day under INV-PLANT-044 and INV-NATIVEPARAM-010, the empty biological identity replaces shared growth and no-transfer proof. Require closed assembly from immutable sources, no unrelated overrides, unchanged dry material and the actual positive PT potential Eu. Root depth and LAI are zero, so Etp=Eu·min(LAI/3,1)=0, all uptake and actual Ep=0, the no-crop availability factor=1 and Ws=1. Keep the separate neutral hydraulic coca=1. Retain normal hourly PT/WB14 and thermal custody. Preserve INV-016/017, all material ledgers and rejection rollback. No continuation. | INV-PLANT-044, INV-NATIVEGROUND-013 [INFERENCE][Static] | reject conflict or unbound record before hourly consumption, retain publication guard |
| `OBL-NATIVEGROUND-P-001` | Actual boundary implementation must retain forcing/parameter/crop/root/residue snapshots, demand branch/coefficient row, receipts, grid identity, independent mass/root-H reconstruction, and no-duplicate-writer proof. | unit/BEI governance `[INFERENCE][Static]` | runtime/default HOLD until vectors, A0/A1/A3 applicability and implementation evidence exist; not a precondition to static authority adoption |

Reject nonfinite operands/intermediates, invalid `d/phi/R0/FC0/UL0`, invalid root
geometry, missing/stale/conflicting custody, unqualified receipts, mismatched grid,
negative auxiliary stores, and caloric plan/receiver closure failure. Preserve
fixed WB14 suctions and native vapor-pressure bounds. Existing profile cap 900 s,
mass LTE `1e-3 kg m^-2`, energy LTE `1 J m^-2`, and relative LTE `1e-2` remain
unchanged. Cost is estimated O(24N) hourly gauge/cap plus O(N) daily demand/SWU; extra transport
edges may add adaptive cost. No new performance claim: recorded targets are
500/750/1500/2500 us per completed OFE-day and ET 250 us; prior 5.57--66.42 ms/day
component measurements exceed targets and are not whole-model evidence.

Required contract-derived vectors include: equal ingress/export yielding equal
final predictor and `Ar`; runoff-only/no availability and ingress-once; `R0=.010,
L0=.005` with `.003` ingress giving `Aplant=0`, `.007` giving `Aplant=.002`; root continuity
and uniform refinement (`d=.1,.2;R0=.01,.02;L=.02,.04;FC0=.02,.04;r=.2` gives
`Ar=20 mm,TAW=40 mm`); interface and outside-root-water controls; equal M with
different W/I; `d=.2,phi=.45,I=18.34 kg m^-2` giving `C=.070 m` and a `.075 m`
scratch excess `.005 m`; cascade/top return; compensating/noncompensating SWU,
partial roots, zero demand, tiny uptake and retained remainder; hour-24 drainage
before SWU, no earlier root edge, immutable phase failure and late-day full
rollback; independent mass/root-H reconstruction; and no legacy duplicate writer
or IRS-proof minting. Normal qualified forcing/parameters, snow transition,
actual Direct join/restart, full hillslope and watershed remain open qualification
gaps; this draft does not close unrelated legacy/C3 gaps.

Growth/carry vectors additionally require: a genuine initial-provider receipt
admits the pinned initial `Ws=1` while a generic constructor value does not; two
connected committed days execute nonzero selected growth with `REG=min(Ws,TS)`
from the sealed prior `Ws` and seed the third-day biological state; a callback
attempt to replace prior stress/state fails; root-depth or LAI witness mismatch
fails before hourly execution without rewriting the packet; a late hour failure
rolls back biology, `Ws`, owner and cursor while preserving already committed
lanes; and a no-transfer candidate rejects each missing/dirty provenance,
pending/event, nonzero applicable incoming tissue, positive occupied-pool source
factor without exact gross-zero diagnostics, or nonzero gross senescence/loss.

V14 controls independently reconstruct phase/directional vapor/condensation,
gross melt/freeze, paired internal and plant external credits, and accepted-step
integrated signed incoming `Q_LW`; prove real commit→seed carries exact final
litter/layer `M/W/I/H`, same owner/cursor, unchanged qualified `R0/FC0/UL0`, and
sealed `Ws` to the existing consumer; prove malformed final closure rolls back
owner, cursor and publication; and prove native dispatch does not execute legacy
row or ET-shadow closure.

`artifacts/pmet-native-design-witnesses.json` is a static arithmetic witness,
not model, empirical, or independent-acceptance evidence. Its required exact
controls are: `C=.070 m`; three-layer pre-cap `L=(.065,.068,.082) m` produces
deep-to-mid `.012 m`, mid-to-top `.010 m`, top `Qsat=.005 m`, and final
`(.070,.070,.070) m`; thaw pore-margin change per kg is `83/917000 m`; the root
control reconstructs `Ar=20 mm, TAW=40 mm`; and SWU `E=.005` with a dry upper
half-root and nonbinding wet lower layer produces source-actual compensated
`.005` rather than the current noncompensating `.00088814114914`, with
`Bfull=.005000000829` exercising the retained remaining-demand cap. These are
implementation test obligations, not changed coefficients.

## Revision 16: native actual biological growth and carry (CONTRACT AUTHORITY)

This amendment adds custody and test obligations only. It neither changes a
plant/decomposition/PMET equation nor admits normal inputs, snow, restart,
public/default activation, a new solver, or a scientific fallback.


## Revision 17: closed plant-free RME diagnostic

Require the eight source extrema and dated scenario controls in
SC-NATIVEPARAM-001. Exercise wrong sources, nonzero tissues and root
conflicts, prior-frame preservation, zero plant uptake, actual rain,
energy and inventory reconciliation before the publication guard.
The exception is confined to the closed runner. The general biological
join, native publication and default activation remain open.


## Revision 18. Receiving ground at an interior exhaustion event

This separate entry applies only after the snow owner has localized
exhaustion and frozen its pre-event ledger and the corresponding ground
state. The caller owns that localization and the new bare forcing.
It supplies the live cover proposal, ending observation and a single
terminal receipt for the same tile and provider. Require positive
pre-flux cover, absent end representation and zero remaining snow.
Complete the existing SC-SNOWCOVER-001 clock once, retaining its drainage
and history rules. Require distinct event and remainder identities,
consistent support and owner, and an unused receipt. Require the live
ground cursor at the event time, bound to provider:<provider> and
tile:<tile> using the cover clock's unsigned decimal identifiers. An
unbound seed cannot establish a pre-event ledger. A real snow owner
must supply this cursor before any production use.

Bound this first receiver to unresolved ice at clock start. Exclude
new snowfall, other history inputs and drainage before the transfer.
Retain the start observation on the proposal. Reconcile its tile mass
against terminal liquid plus explicitly ledgered prior sublimation.
The donor must reproduce its stored starting mass by exact addition
of those two binary quantities. Reject unrepresentable splits.
Other pre-event mass paths are unsupported. The snow owner retains
the sublimation energy debit. Never replay that debit in the receiver.
The terminal identity is scoped by the original clock and proposal ID.
Derive its lineage by appending `:terminal:<proposal ID>` to the
snowfall receipt identifier, including on a zero-snowfall clock.
The receipt type fixes tile area, liquid phase and the melting-point
snow caloric law. Other phases, bases or laws require separate admission.

For terminal liquid at freezing on tile area, validate the donor relation
H = L_f m under SC-SNOWENERGY-001. Credit supplied H exactly once.
With M in kg m^-2 and H and Q in J m^-2, the intermediate litter owns
M' = M + m and H' = H_litter + H + Q_unallocated. Keep signed energy
operands separate even when m = 0. Use the existing native inverse,
capacity domain and material closure tests. Reject unsupported solid
return or excess capacity. Do not route excess by clipping. Apply the
ordinary dry, plant-free bare boundary from event time to the original
clock end with no repeated precipitation or pre-event fluxes. Commit
donor removal, cover, ground and replay state together after success.

### Hard invariants

| ID | Requirement | Authority | Failure |
|---|---|---|---|
| `INV-NATIVEGROUND-020` | Independently reconstruct intermediate and final mass and energy, including positive Q without liquid. Reject stale clock, foreign owner, invalid caloric receipt, overflow, replay and late failure without changing any owner. | INV-SNOWENERGY-035, INV-SNOWENERGY-036, INV-SNOWENERGY-037, INV-LANDSURFACEENERGY-046 [DIRECT][Static] | Typed native ground rejection with full rollback. |

Ordinary terminal flags, positive-snow requests and publication remain
guarded. This receiver grants no pre-event solver, restart schema change,
production snow activation or waiver of P-006 or P-010.


## Revision 19. Dry snow and litter contact at the clock boundary

[DIRECT][Static] CTSM fdfc03a0abec838ec0b66663a6a2f5e619cd2611
`SoilTemperatureMod.F90` lines 789–790, 1296–1311 and 1335–1365
combine heat capacities and melt snow first. [INFERENCE][Static]
Use the persistent native litter as the receiving floor, retaining
its water labels. This operation is the instantaneous equilibrium
on initial contact or collapse to unresolved dry ice. No external
energy or mass enters during the projection. It does not integrate
a snow-covered time interval or change the continuous-snow holds.

Bind the input inventory to the next SC-SNOWCOVER-001 clock by
tile, provider, time and source identity. Require positive initial
cover, no new snowfall, no prior application of this event and a
nonzero proposal ID. A fresh ground owner can start on the initial
clock at zero only. Otherwise require its exact cursor and binding.
Use the existing cover begin operation once and its sealed fraction f.
At clock begin select the start observation from S and previous
cover. Use ResolvedIceLiquid for S above the previous covered mass
threshold, otherwise UnresolvedIce. The prior drainage update can
change cover. Classify contact on the sealed new fraction only.
For a resolved dry start the deposition layers already own the
extensive ice and cold content across both thermal volumes. Collapse
by summing the original strata once, regardless of the previous
0.25 m active cut. No interpolation of volume temperatures is needed
or permitted. There is no positive-time exchange in the old volumes.
If the new fraction still requires a resolved state, reject without
changing any stratum. Retain the original ordered
DirectSnowLayerState strata on the horizontal tile basis. Each index
identifies one stratum under the clock and source. Do not import a
Stage 3 shadow trajectory, albedo, CoE state or a detached liquid store.

For each stratum convert mass_swe_m with the named SWE to area mass
conversion in INV-SNOWENERGY-027. Require represented mass above
1e-9 kg m^-2, positive finite thickness and density at most 917 kg m^-3,
consistent mass and geometry, finite nonnegative age, no liquid and a
refrozen subset within ice. Require temperature from 250 K to melting.
Use actual signed H_s = -sum(cold_content_j_m2) in J m^-2. Check
each stratum in the producer's arithmetic direction. With m the
converted layer mass, require thickness_m = m/density_kg_m3 and
temperature_c = -cold_content_j_m2/(m × 2100) exactly, following
SnowDensityLayerWorkState::depth_m and
stage3_temperature_from_cold_content_values on the represented branch.
Direct stores both caches as quotients. Multiplication back to an
exact numerator is not generally representable. Require nonnegative
finite deficit, nonpositive temperature and exactly zero deficit at
zero offset. Reject inconsistent caches without rewriting them.
Do not synthesize a missing deficit from temperature. The cover
transformation divides extensive tile densities by f to obtain
covered densities, preserving tile totals. Only S ≤ f times 1 kg m^-2
is unresolved, where S is total tile ice. Reject unresolved positive
mass at zero cover, invalid strata or unrepresentable stores.

Let B be current litter total water, W its liquid, in kg m^-2, and
H = H_litter + H_s. Use the existing dry litter heat capacity Cd
in J m^-2 K^-1, latent heat Lf = 333600 J kg^-1, and temperature
offset dT from 273.15 K. For negative H, all water is ice and
dT = H/(Cd + 2100 S + 2106 B). For 0 ≤ H ≤ Lf (S+B), dT = 0 and
total liquid is H/Lf. For higher H, all water is liquid and
dT = (H - Lf (S+B))/(Cd + 4218 (S+B)). Allocate any increase
in liquid to melting snow first, then litter ice. Cooling freezes
litter liquid first. Preserve both owner masses and independently
reconstruct signed heat with the respective ice capacities. Reject
unsupported reverse solid transfers or capacity excess.

For the complete melt branch require enough energy for all initial
litter liquid and the full snow mass, H ≥ Lf (W+S). Compare energies
before dividing. If snow survives, no bare interval is available.
Return typed unsupported without committing a partial projection.
For exhaustion the terminal material credit is Lf S. Paired internal
heat from litter to snow is Lf S - H_s. Debit it exactly once and
credit the melt once, so intermediate litter owns B+S and H. Keep
this internal transfer separate from external unallocated heat,
which is zero here. Preserve the existing material closure bounds.
There is no elapsed time before this event. Reuse the revision 18
bare receiver and its ordinary forcing checks over the full 1800 s
from the exact clock start. The public interior event entry retains
its strict interior cursor requirement. Commit donor removal, end
cover, replay identities and ground together only on success.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-021` | Dry equilibrium conserves actual signed donor heat and snow-first mass labels. Test several strata, cold/plateau/warm boundaries, capacity, zero cover, foreign/replayed events, unsupported surviving ice and late rollback. | INV-SNOWENERGY-020/026/027/035–037, INV-SNOWCOVER-001/005, INV-NATIVEGROUND-020 [INFERENCE][Static] | Typed domain, unsupported or closure error without mutation. |

No new optical law, precipitation adapter, C3 path, publication,
default activation or new tolerance is admitted. P-006 and P-010
remain in force for positive-duration snow.


## Revision 20. Discrete right-endpoint dry snow arrival

[DIRECT][Static] Adopt the SC-SNOWENERGY-001 revision 14 discrete
solid balance and INV-SNOWENERGY-020/026/027 thermal geometry for
a single new dry stratum. Use SC-PRECIPCALORIC-001 revision 3 and
INV-SNOWCOVER-001 through 005. [INFERENCE][Static] Assign a genuine
point event to the clock ending at its timestamp. A distributed
source, an accumulation or an earlier arrival cannot use this entry.

Start with the live cover at zero fraction and history, no ground snow
material, no rain or canopy and the same dry bare request and clock
checks as revision 19. The bare interval is exactly 1800 s, ending at
the event. Require distinct nonzero unused interval and event IDs.
The arrival source is a SnowReceiptIdentity with the identical cover
clock and a nonblank receipt ID. Require an immutable positive-mass
EXTERNAL_HP_CALORIC_V1 DrySnow / EXTERNAL_DRY_SNOW_V1 receipt whose
source_identity equals that ID. The exact support string is
`tile:<tile>:provider:<provider>:clock:<ordinal>:end:<exact_end_seconds>:event:<event_id>:kg_m2_tile`
using unsigned decimal integers. This tags the original event and tile
area. Reject aliases, wet material, duplicates or missing provenance.
Do not call the precipitation solver from the receiver.

Use supplied m in kg m^-2 and H in J m^-2 without recomputation.
Require finite m > 1e-9 kg m^-2, H/m in [2100(250-273.15),0] J kg^-1,
and explicit finite density in (0,917] kg m^-3. Initialize one
DirectSnowLayerState on tile area with SWE m/1000 m, thickness
z = m/density m, cold content -H, temperature_c = H/(2100 m),
zero liquid, refrozen subset and age. Require lossless SWE readback
through the named conversion and positive finite geometry. Preserve
the sealed donor for provenance. Its diagnostic temperature is not
the receiving ice temperature. Never normalize the source temperature.

Begin cover once with Absent, S=0 and the sealed P=m. Its fraction
f=tanh(0.1m) must be positive. It controls the new geometry only.
No snow energy, vapor, conduction or melt acts before the timestamp.
The new covered mass m/f exceeds 1 kg m^-2. Retain one ordered
depositional layer. For its resolved thermal partition cut at
tile volume 0.25f m. If z exceeds this cut, lower mass is
m times (z-0.25f)/z. Keep two volumes when lower mass is at least
f times 1 kg m^-2, including equality. Otherwise use one whole
volume. Split actual signed H by the same geometric fraction and
retain the complementary upper mass and H. Require positive finite
retained mass and geometry and separate mass and heat closure within
the existing 1e-9 kg m^-2 and 1e-6 J m^-2 absolute guards. These
volumes describe the same material, never additional stores.

Complete cover as ResolvedIceLiquid with end mass m, no in-clock
history additions or drainage. Validate the entire candidate before
the existing transactional bare advance. Only after that succeeds
commit cover, the new material, the event ID and removal of the
arrival packet, leaving no fallible work after ground commit. The
caller owns ground, cover and material together. The ordinary bare
advance must never be used to advance an occupied snow clock.
There is no positive-time snow solver, integrated-rate conversion,
C3, restart expansion, default activation or publication exception.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-022` | Check the preceding bare trajectory against an independent no-arrival run, reconstruct one and two volume mass and signed energy, and exercise timing, donor, replay, geometry and late rollback guards. | INV-SNOWENERGY-038, INV-SNOWCOVER-005, INV-PRECIPCALORIC-003 [INFERENCE][Static] | Typed rejection preserves all owners. |

## Revision 21. Enforce occupied-clock exclusion

[DIRECT][Static] Enforce INV-NATIVEGROUND-022 on subsequent calls.
On successful deposition the consumer must retain the nonzero deposit
event identity with its cursor. This records an outstanding obligation
to the external material and cover owners. It carries no second mass
or energy. Cloning must preserve the obligation. Empty external slots,
replacement packets, changed IDs or cover cannot clear it.

Before further bare advance (including nonempty batch and Direct
hourly), material event, deposition, contact, interior exhaustion or
ground-only checkpoint serialization, reject an occupied consumer
with a typed unsupported error. Preserve all inputs and owners.
An empty batch remains a no-op. Immutable reads remain available.
No current transition has authority to retire this obligation. Only
a future joint transition that consumes the matching snow and cover
can do so. Never infer absence from caller omission or advance a
clock by rejecting its snow. New bare owners and restored existing
ground-only checkpoints have no deposit. Do not change the checkpoint
schema or claim support for restoring snow. Prove post-deposit
rejection, clone custody, rollback and bare checkpoint compatibility.

The obligation belongs to the trajectory that committed deposition
and its subsequent clones. An independent clone or checkpoint made
before the event represents the earlier history. Restoring that history
for rollback does not continue the occupied trajectory.

## Revision 22. Draining isothermal unresolved ice

[INFERENCE][Static] Select the common snow/litter node in the
positive-power, ice-only, free-draining melting regime below.
This approved contract alone resolves the continuous selection in
OBL-LANDSURFACEENERGY-P-006 and OBL-SNOWENERGY-P-010 for this subset.
Neither companion draft grants runtime permission. All other exclusions remain.
This is a modeled forcing and material prescription, default off.
The production bare and native snow branches share the same binary64
Stefan-Boltzmann constant 5.6703744191844294e-8 W m^-2 K^-4, nearest
to 2 pi^5 k^4/(15 h^3 c^2) using exact SI constants. This supersedes 5.670374419e-8 for all native
bare and prefix stages, including equilibrium fixtures. Leave separate
historical radiation branches unchanged. No adjustment of incident flux.

### Support and chronology

Use a separate explicit June 30 UTC first half-hour entry with a
move-only request, ground consumer and actual cover. Require pristine
ground cursor, start zero, ordinal zero, 1800 s, same nonzero distinct
event and bare interval ID rules, provider/area, clock, receipt and
pretrial checks as revisions 19 and 21. Require a nonblank source,
no canopy, precipitation, terminal flag, prior drainage or occupied
deposition. The only snow input is a single dry unresolved store with
finite tile ice 0 < S <= 0.001 kg m^-2, zero deficit and liquid,
at Tf=273.15 K and fixed effective ice radius 100 micrometres.
This explicit initial inventory is independent of the June snow-free
job. Begin cover exactly once as UnresolvedIce, P=0, with matching
source and event identity. Require pre and working fraction f=0.4.
Require initial dry or wholly liquid free litter at Tf with exact
H_l=Lf B for total water B. Other regimes fail closed. Require the exact June provider parameters and ten initial soil
states reconstructed for 20240630T00Z analysis SHA256
1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1.
Use the runner test's numeric aliases provider 2 and tile 1, site
sigma_topo_m=25, no canopy identity. Match the first row of forcing
SHA256 780b2ab912b1c76eb578e7aa8406dab5167a6b069164cdc21d30b5c5df13cc0c
exactly, including 298.90000000000003 K, q=0.005375398786315919,
82034.73125000001 Pa, wind hypot(−1.7,−2.49) m s^-1, height 10 m,
zero displacement and momentum and ground roughness 0.01 m.
These checks bind model values, without asserting observed snow. Require no ice formation in soil
during this branch (temperatures at least Tf). Apply the normal
bare solver to any admissible post-event state.

### Radiative source

Use the first RME GFS 20240630 00 UTC runner hour, exact binary64
SW direct VIS, diffuse VIS, direct NIR, diffuse NIR and down LW
(22.184,175,26.752,163.808,369.2) W m^-2, floor albedos .10 and .18,
emissivity .96. Reject conflicting optical operands. The prescribed
beam cosine is 0.503230284455169, the daylight horizontal-energy
weighted NOAA solar cosine for that hour with uniform direct normal
irradiance. Use the frozen response defined below.
Let y=2 sqrt(S/0.001)−1. For each of four columns multiply S by
the degree-31 Chebyshev series at y evaluated by Clenshaw recurrence.
Column order is SW snow, SW litter change from bare, LW snow, LW
litter change from bare. Add changes to the corresponding ordinary
bare rates at Tf. At S=0 all four contributions are exactly zero.
Require all finite and passive for the prescribed warmer sky.
No threshold, endpoint projection or replacement of a missing table.

### Fixed optical response

For clean independent ice spheres of radius r=100 micrometres,
density 917 kg m^-3 and tile ice S over f=0.4 use the direct and
diffuse SNICAR five-band mass extinction, single-scattering albedo
w and asymmetry g at radius index 100−30. Use the UCAR
snicar_optics_5bnd_c090915.nc table SHA256
a17f1b42616ce0b5c0534ccc0f92c33f0020db574bcc2888d326c7da6b69c305.
Apply band 1 response to each GFS VIS component. For NIR take the
weighted response of bands 2–5 with separate direct and diffuse
weights divided by their respective sum (CTSM SnowSnicarMod.F90,
SHA256 b88800d933c158ee4416d397ead0c067dbb20c5bfab28ca835c73848a9836a7a,
lines 432–477, 563–575, 627, 957–968). These are modeled group
coefficients, not recovered spectra. With tau=extinction S/f use
delta quadrature (Toon family, doi:10.5194/tc-13-2325-2019).
For a=1−w g², x=a tau, o=w(1−g²)/a, b=g/(1+g),
p=sqrt(3)(2−o(1+b))/2, q=sqrt(3)o(1−b)/2,
c=(1−sqrt(3)b mu)/2 integrate in x
D'=−pD+qU+o(1−c)B/mu, U'=−qD+pU−ocB/mu, B'=−B/mu.
D,B are supplied diffuse and beam irradiance. At the bottom
U=albedo (B+D). Credit floor net and snow net flux divergence,
checking against integrated absorption. Weight by f once with bare
complement. All radiant powers are W m^-2 of tile.

LW sky is diffuse Planck at (LW_down/sigma)^(1/4). Both materials
emit at Tf. Use exact SI h, c_light and k, and the native SI sigma in
INV-NATIVEGROUND-023. Use the Warren–Brandt 2008 ice table SHA256
891d0e0690cc6c6ed2dfe81291fa20a3af177fa85ef93127c58c5f86d3c370af,
linear interpolation of complex index, spherical Mie extinction Qext,
scattering and azimuthal phase. In 2.5–1000 micrometres solve plane
parallel discrete ordinates at depth 3 Qext S/(4·917·r·f) in SI.
Use delta-free reciprocal transfer and the positive half-range rule
and fine angular order of the reviewed broadband calculation (Fejer
phase moments through twice the Mie coefficient count, half-range
order 2 max(64,degree/2+2)). Integrate each table interval [a,b]
in micrometres with 16-point Gauss-Legendre on equal panels, count
max(ceil((b−a)/(.1a)),ceil(100 pi (1/a−1/b))). Outside this band
assign a transparent snow layer with unchanged bare floor. Report
the separate passive bound on the omitted correction. No rescale.

Let R and T be diffuse slab reflection and transmission, e=.96,
u=1−e. Multiply Planck sky minus node spectral exitance by
f(1−R−T)(1+u T/(1−u R)) for snow and f e(T/(1−u R)−1) for the
change from bare litter. These follow by summing floor reflections
and Kirchhoff reciprocity for the isothermal system. Net changes
vanish at zero depth. Precompute these two terms and the analogous
solar pair at S_j=.001 sin^4(j pi/64), j=1..32. Interpolate each
power divided by S_j at y_j=2 sqrt(S_j/.001)−1 as the unique
Chebyshev polynomial of degree at most 31. Multiply back by actual
S at every stage. Require all-node readback, alternating-knot and
dense refinement below 1e-4 W m^-2, thermal angular refinement
below 1e-6 W m^-2, integrated-vs-face absorption within 1e-8 W m^-2,
and certified signs over the interval by the absolute coefficient
sum bound. Use zero contributions at absence. This tabulation is
exclusive to the fixed atmospheric and material domain. It cannot
stand in for a wet, resolved, or changing-temperature layer.

### Joint rates and event

The melting interface drains immediately into the continuous litter.
Use the same neutral sensible and liquid-facing condensation law as
the native bare floor over the whole tile, including the covered
part at the common temperature. Immediate drainage leaves no retained
liquid optical layer. For positive melt power use the snow/litter
and soil equations of INV-NATIVEGROUND-023. Snow exports each
increment as liquid at melting, with actual energy 333600 J kg^-1.
No liquid is exported twice at the endpoint. The only remaining
advance is bare. Keep the entire preceding trajectory, including
soil conduction, within the same rollback boundary.

The unresolved node has no thermal gradient. Use native stage_rates
for bare radiation, positive neutral conductance, sensible loss Hs,
top conductive loss G, soil faces and vapor. Require humidity at or
above liquid saturation at Tf. Condensate c=−E_l >=0 enters liquid
litter with h_v(T_air). No ice vapor, retained snow liquid, snow
vapor loss, rain, drainage from litter, refreeze or solid overflow.
This is the liquid-facing melting boundary on the whole tile.
The same vapor/sensible law applies at absence. Melt is immediately
transferred from the ice to the liquid litter store. At every stage

    F = SW_s + LW_s + SW_l + LW_l − Hs − G + c (h_v − Lf)
    dS/dt = −F/Lf          dB/dt = c + F/Lf
    dH_l/dt = Lf dB/dt     H_s = 0          Lf = 333600 J kg^-1

Require F>0. Snow receives signed internal heat F−SW_s−LW_s from
litter and releases melt with H=Lf dm. These balanced internal terms
cancel in the column. For each soil layer use native face divergence
and the existing enthalpy inverse at fixed soil water. Keep the top
face paired and the bottom insulated. No exchange after the event
may be charged to the prefix.

For this strictly monotone branch use melted mass as the independent
coordinate of the conservative first-order carrier step doubling
(SC-VEGETATION-001 revision 6). This is the sole method in this
regime. For proposed dm, h=Lf dm/F from stage inputs. Advance face
energies and external ledgers by h, add dm+c h to B, project H_l=Lf B
and debit dm from S. Compare one step with two half mass steps,
recomputing all rates at the midpoint. Accept the fine path only.
Compare every owner phase mass and enthalpy, cumulative external and
internal mass and energy components including top conduction with
abs(coarse−fine) <= a + 1e-8 max(abs(coarse),abs(fine)), a=1e-9
kg m^-2 or 1e-6 J m^-2. Also require the local elapsed time difference
<=1e-6 dm/S_initial seconds, budgeting at most 1e-6 s in total.
Apply this same fractional budget at 1e-6 J m^-2 to each soil
face divergence before adding stored enthalpy. Start with all S. Halve dm on numerical error estimate or time cap,
grow by at most two after acceptance, bounded by remaining mass.
Require finite advancing states, no step over 60 s, at least 1e-9 s
per accepted pair, no more than 64 consecutive rejections. A time
cap violation can be retried by halving before evaluating a candidate.
Unsupported physics, domain failure or unrepresentable progress is
typed failure. End at exact S=0 by consuming the remaining mass. The
event is an exact coordinate endpoint, needing no time-root iteration.
Verify independently against a refined time integration. Require
strictly interior time. No truncation of a residual ice store.

Close prefix snow, vapor, litter, paired heat, soil faces and column
before commit at 1e-9 kg m^-2 and 1e-6 J m^-2 absolute. Export event
state, duration, accepted counts and separate signed integrated
operands. Material is already transferred continuously. No second
terminal credit or unallocated heat. Finish the sealed clock once as
Absent with current snow drainage S_initial, no history receipts and
P=0. Advance the ordinary bare interval from event time for exactly
1800 minus event time with unchanged forcing. The remainder uses the
original interval ID. On a candidate owner bind the prefix cursor,
provider/area and event ID, then run the remainder and commit ground,
cover, replay identities and removal of the request together. Any
failure preserves all owners, including on late bare rejection.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-023` | Resolve monotone ice exhaustion under a finite-depth radiative boundary, conserving all phase, conductive and external receipts and advancing only the remainder. | INV-NATIVEGROUND-020–022, OBL-SNOWENERGY-P-010, OBL-LANDSURFACEENERGY-P-006 [INFERENCE][Static] | Reject inconsistent support, underflow, cooling, capacity, missed event, duplicate ledger or failed closure atomically. |

## Revision 23. One resolved volume after a sealed June arrival

[INFERENCE][Static] Select this native branch only, retaining revision
21 exclusions on every other entry. It advances the actual first
deposit and its ground together. No Stage 3 shadow activation, C3,
default, restart or publication authority. No claim of observed snow.
The test is an imposed cold point arrival between two halves of one
authenticated forcing hour. No new forecaster input.

### Chronology and custody

Require the exact June column (including initial dry litter at 307 K)
and atmosphere of revision 22 on the first bare advance, the same
numeric site aliases and initial zero cover, history and drainage,
clock 0 and revision 20 deposition. Select tile mass 0.125 kg m^-2,
density 150 kg m^-3 and one upper volume. Keep the original dry donor
and its actual negative H0 with 265 K <= Tf+H0/(2100 S0) < Tf.
Bind eligibility at arrival. Preserve ordinary valid deposition
outside this subset, without granting continuation. The demonstration
uses the prescribed 268.15 K air, 321.37663485394324 Pa vapor source
of the dry caloric qualification vector. Do not regenerate its heat.

Keep exact immutable material and cover witnesses with the occupied
consumer for swap protection, without double counting them as stores.
Require matched witnesses, ordinal one, 1800–3600 s, distinct nonzero
unused event and interval IDs, exact cursor, binding, nonblank new
receipt on the current clock, P=0, all atmospheric and surface operands
unchanged. Begin actual cover once as ResolvedIceLiquid. Require
f=tanh(.0125), fixed throughout. Apply SC-SNOWCOVER-001 revision
in force, including separate tile frost and condensation receipts on
unique identities, actual drainage to next clock, no history replay.
Commit only after all checks. Refresh the external material, cover,
occupied witnesses, clock cursor, identities and remove the request
together. No partial state after any failure. The end state remains
occupied and ineligible for another application of this branch.
The original receipt remains provenance. Update current upper mass
and enthalpy, SWE m=S/1000, tile thickness S/150, cold content and
temperature zero upon melt onset, no retained liquid or refrozen
subset, age 1800/86400 days. Upper mass is authoritative. Verify
the redundant SWE readback with the mass closure bound.

### Finite depth exchange

Use revision 22 optical constants, Planck sky and separate direct
and diffuse responses. Replace S/.4 by m=S/f in kg m^-2 of covered
area, 4 <= m <= 11, z=m/150 m. Require z<=.25 m and all material
resolved. For the common diffuse thermal slab use reflected and
transmitted face fluxes R,T directly, A=1-R-T. Check both faces and
the integrated absorption. No correction by clipping. With floor
emissivity e=.96, u=1-e, d=1-uR, reciprocity and multiple reflection
give spectral exchange factors

    a=A(1+uT/d)        b=eT/d        c=eA/d.

Multiply each by its own Planck difference. Snow receives
f[a(Bsky-Bs)+c(Bl-Bs)] integrated over the ice band.
Litter receives its full bare rate plus the integral of
f[(b-e)(Bsky-Bl)-c(Bl-Bs)]. Thus the covered and uncovered floor,
internal exchange and upward escape account for all incident and
emitted energy. Outside the band snow is transparent, as in revision
22. SW uses the same two recipients as revision 22 weighted by
actual f. Use tensor Chebyshev interpolation of powers on 33 mass
extrema and 17 temperature extrema (265–320 K). Subtract Planck at
Tf before fitting temperature terms. Compare alternating nodes and
interior points within 1e-4 W m^-2 tile, both angular resolutions
within 1e-6 W m^-2 and integrated versus face snow absorption within
1e-8 W m^-2 tile. For runtime retain mass degrees 0..20 for
the SW and sky columns, and mass degrees 0..12 and temperature
degrees 0..10 for emission terms. Require the absolute sum of
omitted coefficients per column <=1e-12 W m^-2. This bounds
uniform error because every Chebyshev basis factor has magnitude
at most one on its support. Require passive optical inputs. Reject missing
support. Prescribe fixed 100 micrometre radius and density during
this single unaged clock. No use at other optical conditions.

### Material and thermal balances

[DIRECT][Static] Use INV-SNOWENERGY-020/021/025/026 for one volume,
SNOBAL thermal conductivity and geometry. [INFERENCE][Static] Use
the actual supplied June pressure in the existing SNOBAL KTS+efcon
primitive in place of an elevation estimate. Both consumers share the
meteorology `snow_conduction` material law. Native execution does not enter
the Stage 3 surface flux path. Model center-to-center
heat transfer with the same series half-cell rule as soil. For litter
temperature Tl, snow temperature Ts and native conductivities kl,ks,
G=f(Tl-Ts)/(.5 z/ks+.5 dz_l/kl) is positive into snow. Use native
ground-to-soil and internal soil faces unscaled. Require unfrozen
soil and liquid or dry litter strictly above Tf and below capacity.

Use the native neutral air density and heat capacity. For exposed snow
use the logarithmic neutral bulk limit with equal scalar and momentum
roughness 0.005 m and virtual height 5 m (INV-SNOWENERGY-031),
g=wind*(.4/ln(5/.005))². Use the supplied wind as the prescribed
virtual wind. Snow sensible input is f rho cp g (Ta-Ts). Snow vapor
input v=f rho g (q-qsat(Ts)) must be nonnegative. Use native Murphy–Koop
ice during warming and liquid at active drainage, with the native
incoming vapor enthalpy hv(Ta). Bare litter sensible and vapor rates
are native stage rates times 1-f, with the native wetness law and
donor enthalpy. No covered floor atmospheric exchange or precipitation.

Q is total snow radiation plus sensible plus v hv plus G. Require
positive Q throughout. While Hs<0, Ts=Tf+Hs/(2100 S), dHs/dt=Q
and dS/dt=v as frost. At Hs=0 switch to liquid-facing free drainage,
Ts=Tf. With Lf=333600 J kg^-1, export D=Q/Lf, containing condensation
v and ice melt D-v>0. Set dS/dt=v-D. Require remaining resolved ice
throughout. Add D to litter and debit and credit Lf D exactly once.
Litter gains its radiative, signed sensible and vapor heat plus Lf D
minus G and downward top conduction. Soil gains face divergence with
insulated bottom. Reject refreeze, retained liquid, capacity contact
and changes of representation. No snow-depth extrapolation.

### Integration and verification

Use classical four-stage explicit Runge–Kutta with step doubling
on each smooth segment, stage rates from current reconstructed states.
For monotone warming integrate time and every ledger in enthalpy
coordinate d/dHs=(1/Q)d/dt up to exact Hs=0. Then integrate in
seconds to the exact clock end. Use one-sided cold rates including
the last warming stage. Reconstruct owner masses and enthalpies
from initial extensive operands and accumulated fluxes. Compare
one step and two half steps, accept only the latter. Bound proposals
by the segment remainder. Require finite advancing support, <=60 s
per step and native soil CFL, >=1e-9 s per accepted pair. Halve
on excess time support or discrepancy, at most 64 consecutive
rejections, grow by at most two. For coordinate fraction w of its
segment bound each integrated discrepancy by w times 1e-6 J m^-2,
1e-9 kg m^-2 or 1e-6 s respectively. Reject invalid physics with
typed failure. Require independent time-domain refinement and
phase timing within 1e-6 s. Close every material, internal heat,
snow, litter, soil and whole column ledger to 1e-9 kg m^-2 and
1e-6 J m^-2 absolute. Preserve separate signed flux receipts.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-024` | Advance only a matched one-volume deposit, preserving frost, drainage, signed energy, cover and live owner continuity across warming and melt. | INV-NATIVEGROUND-022/023 and INV-SNOWCOVER-003 [INFERENCE][Static] | Typed rejection of mismatch, invalid stages, missed phase, closure error or unsupported next clock. Verify replay and atomicity. |

## Revision 24. Resolved depletion through the next forcing boundary

2026-12-14 [INFERENCE][Static]. Extend revision 23 only by the following
separate transaction. No change to its original eligibility or the
exclusions on restart, C3, public output, defaults or wider snow regimes.
Only its successful live result may enter. Require exact cover and material
witnesses including the prior receipt, clock 2 at 3600–5400 s, current
ground cursor and binding, the same site and unique identity checks as
revision 23, positive prior drainage, zero deficit and no retained liquid.
Use the second authenticated hour of the same June runner forcing. Preserve
all surface properties and flags, changing air K, specific humidity kg/kg,
wind components m/s, pressure Pa, rain kg m^-2 s^-1, LW and four SW
fluxes W m^-2 in runner order to the binary64 values

    297.8 0.0053987350686645515 -2.3000000000000003 -1.98 82054.19375 0 327.4 81.416 55.016 118.192 27.024

Begin SC-SNOWCOVER-001 once with actual remaining tile ice S0, resolved
representation and zero snowfall. Use its sealed depleted fraction f,
including prior drainage and history cap. Preserve all extensive stores.
Require 1 < S0/f <= 3 kg m^-2. Apply revision 23 with the same material,
instantaneous drainage, liquid-facing vapor and heat rates, angular and
wavelength rules, now over 1–3 covered kg m^-2. Use hour 1 UTC beam
cosine 0.33582862332196667 from the same quadrature and the second
hour sky. Fit the same powers per fixed reference fraction f0=tanh(.0125)
and multiply only the four covered corrections by f/f0. Check the
revision 23 interpolation, angular, absorption and omitted-series bounds
after scaling up to f=0.04. Increase retained polynomial degrees as
needed within the same 33 by 17 grid. Reject outside support.

Integrate the draining equations to the exact 1 kg m^-2 suspension
threshold of SC-SNOWENERGY-001. With x from zero to one, terminal
tile mass St=f times 1 kg m^-2, S=St+(S0-St)(1-x) and
dt/dx=(S0-St)/(Q/Lf-v), require positive finite rates. Use S for
every stage including the one-sided endpoint. Independently check
S0+condensation-drainage=St, all revision 23 balances and time against
an independent integration to the original tolerances. Use the same
adaptive method, bounds and typed failures. Require a strictly interior
event and retain the signed prefix ledgers and state.

At suspension apply revision 19 common-node equilibrium immediately
to the actual litter and St at Tf with zero snow enthalpy. Require
complete melt, valid phase and capacity. Debit Lf St from litter for
melting and credit the same liquid energy exactly once. Litter total
enthalpy is unchanged across contact. Preserve all soil stores. Complete
cover once as absent, retaining resolved condensation and drainage
receipts, with no unresolved history or drainage for the instantaneous
contact. Clear occupied custody and consume the exact bare remainder
on the candidate only, using the same interval ID and forcing, start
3600 s plus prefix time, duration 5400 s minus that start. Require
exact end and preserve event and interval replay protection. Verify
combined water and energy including the bare receipt. Commit ground,
cover, snow retirement and request together only on success.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-025` | Carry live stores across a drainage-driven area change, suspend at the exact resolved threshold, exhaust on the common node and return only remaining time to bare ground. | INV-NATIVEGROUND-021/024 and INV-SNOWCOVER-003 [INFERENCE][Static] | Reject incorrect custody, forcing, replay, invalid contact, unsupported optical or time domain and failed closure atomically. |

## Revision 25. Isothermal two-volume arrival through exhaustion

2026-12-14 [INFERENCE][Static]. Extend only the same live June clocks
and site as revisions 23 and 24. Preserve all existing guards outside
the explicitly selected alternative arrival. Use revision 20's sealed
0.125 kg m^-2 dry deposit with density 25 kg m^-3 and exactly zero
supplied enthalpy, temperature Tf, two positive thermal masses and
zero enthalpy in each. The demonstration uses 273.15 K and 611.15 Pa
in the real external dry caloric producer. Never turn a small negative
deficit into zero. Retain the previous 150 kg m^-3 branch unchanged.
Bind eligibility on the original column and retain exact immutable
witnesses and replay checks. Use the combined tile ice for cover.

Apply SC-SNOWENERGY-001 INV-SNOWENERGY-020/021/026 and the revision
23 shared material and vapor laws. For constant density rho=25,
the active cut is U=f rho (0.25 m), in kg m^-2 tile. Let S be current
tile ice and L=S-U the lower inventory while split. Initially and
at equality L=f times 1 kg m^-2 keep both volumes. The threshold is
St=U+f times 1 kg m^-2. For the strictly decreasing crossing use
the two-volume limit up to and including St. The outgoing derivative
for S<St belongs to the single whole pack. No positive duration
at equality. Preserve the extensive masses and energies at the cut.
A change in representation has zero external flux and zero elapsed time.

Both volumes are at Tf with zero cold content. The SNOBAL interface
flux is exactly zero. Conduct from litter to the center of the bottom
volume using revision 23's half-cell formula with thickness L/(f rho)
before remap and S/(f rho) after. Use actual rho in KTS and depth on
both clocks. Solar and thermal optical depth depend on covered mass
and the unchanged grain properties. For homogeneous equal-temperature
ice the internal radiative exchanges cancel. Each part absorbs
nonnegative solar power and exchanges thermal power with warmer sky
and litter via passive reciprocal transport. Require sky and litter
above Tf, nonnegative net snow solar and thermal power, positive
sensible heating and condensation with positive net ice loss.
Use a single whole-pack phase ledger per SC-SNOWENERGY-001. All
heat first meets zero deficit. Immediate liquid release precludes
retained water. Replenishing active melt from below carries zero
specific enthalpy. With the fixed active cut the net lower loss is
all net ice loss, independent of its local partition. This reduction
is valid only on the melting plateau. It does not license averaging
a gradient or assigning layer-specific radiative fluxes.

Use the revision 24 depletion coordinate with St above and the
first-hour revision 23 radiation. Locate the strictly interior
remap time, check the prefix independently for all revision 23
ledgers and require agreement of net loss with initial lower mass
minus f times 1 kg m^-2. Record the elapsed time, both masses at
equality, liquid release, condensation and signed heat supplied to
snow through the crossing. Carry the actual accumulated prefix into
the revision 23 time-coordinate drainage for exactly the remainder
of 1800 s with no warming or frost. Require 4 <= S/f < 7.25 at
clock end, single-volume geometry under INV-SNOWENERGY-026, unchanged
density and zero retained liquid and deficit. Keep the original
receipt as provenance only. Carry that actual state into revision 24
at hour two, recompute the fraction and require its one-volume support
before suspension, common-node contact and bare completion. No change
to closure, numerical or time thresholds, C3, activation or publication.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-026` | Conserve a dry two-volume melting plateau through strict lower-volume remap, clock carry and exhaustive contact. | INV-NATIVEGROUND-024/025 and INV-SNOWENERGY-020/021/026 [INFERENCE][Static] | Reject cold, mismatched, unsupported or nonconservative starts and stages atomically. Check both one-sided balances and independent transition timing. |

## Revision 26. Authenticated RME native daily result

2026-12-14 [INFERENCE][Static]. The closed one-lane, one-day RME job under
INV-NATIVEGROUND-019 may mint one sealed `NativeDailyResultV1` after its native
inventory has passed the existing independent closure and the lane commit has
succeeded. The orchestrator may compute an explicitly untrusted daily audit,
which carries no authentication or publication claim and cannot reach a writer.
Only the runner-private closed RME job may validate that audit and mint the
sealed result. The result contains its run/lane/calendar identity, immutable source
binding, receipt count, initial and final total water and enthalpy, signed rain,
vapor and floor-drain daily operands, signed radiative and sensible daily energy,
and sealed `Ep` and `Ws`. Values come only from the validated inventory and
committed native state. It is not a legacy row projection. Native audit capture
admits ProductionDirect only, rejects lane-active routing, and cannot relax
existing native guards.

The RME runner and supervised worker may stage the one result file, validate its
identity and finite values, then publish new regular files only through atomic
create-if-absent hard links. The manifest is the sole commit marker. A result
is not successful or visible to a reader until the manifest and its linked
digest verify. A write, validation, link or digest error publishes no result
and never replaces a prior target. The private candidate frame is discarded on
any native execution error, so no owner, cursor or daily result survives. The
result cannot call legacy ET, erosion,
WAT, WAT5, PASS, HBP, routing, restart, or any downstream legacy callback.
The general `DirectPublicationDayRow` path continues to reject native records.

| JSON member | Units | Sign or domain |
|---|---|---|
| `schema` | text | exactly `openwepp-native-daily-result-v1` |
| `run_id`, `hillslope_id`, `lane_id`, `lane_index`, `day_index`, `calendar`, `source_id` | declared identity | exact committed native RME identity. A watershed worker job identifier is external provenance and cannot replace `hillslope_id`. |
| `receipt_count` | count | exactly 24 |
| `initial_total_water_kg_m2`, `final_total_water_kg_m2` | `kg m^-2` | finite and nonnegative |
| `initial_enthalpy_j_m2`, `final_enthalpy_j_m2` | `J m^-2` | finite, native enthalpy sign convention |
| `rain_mass_in_kg_m2`, `floor_drain_mass_out_kg_m2`, `vapor_liquid_mass_in_kg_m2`, `vapor_liquid_mass_out_kg_m2`, `vapor_ice_mass_in_kg_m2`, `vapor_ice_mass_out_kg_m2` | `kg m^-2` | finite and nonnegative. The closed bare RME case asserts all vapor terms are zero. |
| `rain_energy_in_j_m2`, `floor_drain_energy_out_j_m2`, `vapor_energy_in_j_m2`, `vapor_energy_out_j_m2`, `q_sw_j_m2`, `q_lw_j_m2` | `J m^-2` | energy into the native column is positive. Outgoing drain and vapor values are nonnegative magnitudes. |
| `sensible_energy_out_j_m2` | `J m^-2` | finite nonnegative outgoing magnitude. The daily balance uses `q_sw + q_lw - sensible_energy_out + rain_energy_in`. |
| `sealed_ep_m`, `sealed_ws` | `m`, dimensionless | finite, `sealed_ws` in `[0,1]` |

The companion manifest has schema `openwepp-rme-native-result-manifest-v1`, the
native result path and SHA-256, the Direct identity above, and the external
worker job identifier where one exists. The worker supplies that identifier in
its launch environment and the ordinary CLI records null. Result and manifest are staged as new
regular files only. Existing files, symlinks and nonregular targets reject
before a write. On either write, digest, validation or link failure, remove
only newly created staging files and any result link created by that attempt.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-027` | The RME native result is receipt-derived, committed before publication, identifiable, finite and written atomically through both admitted runners. | revision 26 `[INFERENCE][Static]` | typed native inventory, result, file or sink failure; no legacy callback or published result |

## Revision 27. Native Direct midnight custody

The authenticated one-day RME plant-free job may export a versioned opaque
midnight custody record after native lane commit. It carries the native consumer
checkpoint, Direct binding, sealed `Ws`, cursor and exact static hydraulic
references already compared by native lane commit. It contains no forcing,
fabricated receipt, solver replay, legacy row or public output. Restore requires
a matching preconstructed native Direct lane and validates every field before
replacing any custody surface.

The exporter supplies bytes to the caller. The runner requires their independently
retained SHA-256 on import. Never infer trust from an embedded digest. Import
is limited to the first midnight, with hourly identities 1 through 24, end
86400 s, the same provider, area, profile, parameters and qualified static
hydraulic inputs. The plant-free job requires sealed stress 1. Direct validates
the source and clock again on continuation and keeps prior custody until the
new day commits. A failed attempt cannot consume the marker. The sealed
stress enters both annual and perennial growth inputs on seed. Reject a
callback that changes either stress before applying any publication input.
This protects the existing prior-day growth requirement on both paths. Restore
rejects a mismatched digest, malformed or uncommitted record, crossed binding,
progressed owner without valid custody, or changed invariant hydraulic reference.
Day-varying forcing, calendar, rain and interval inputs stay packet-owned. No
second date, general restart, routing, legacy output or physics is admitted.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-028` | Native Direct midnight custody preserves committed owner, binding, sealed stress, cursor and exact static hydraulic admission state for one validated continuation. | revision 27 `[INFERENCE][Static]` | typed checkpoint, digest, binding, cursor or static-reference failure before hourly work or mutation |

## Revision 28. Dry RME continuation

[INFERENCE][Static] INV-NATIVEGROUND-029 admits the exact pair under
INV-NATIVEPARAM-011 with run 20220622, hillslope and lane 1, one lane,
two days, production Direct, source `GFS-sflux-20220622T00Z-f000-diagnostic-only`.
Use June 22 and 23 2022 UTC, ordinal days 173 and 174, water year 2022.
Apply INV-019, INV-PLANT-044 and INV-027 separately on each day. Commit
day index 0 before 1. Its actual ten-layer and litter state, binding,
hydraulic references, stress, cursor and complete replay lineage are the
only prestate for day 1. No fresh water seed on continuation. Do not
expose general multi-day or replacement-day admission. Retain the complete
INV-028 validation for the pair's first midnight. Reject skips, replay,
changed source, clock, stress or configuration before advancement.

Use the exact selector `schema = "openwepp-rme-pair-v1"` plus LF.
The first commit uses `rme-20220622.json` and `rme-20220622.manifest.json`.
The last commit uses the existing result and requested manifest paths.
Allow ordinary day-two recovery via the sealed library with externally
trusted midnight digest. Prefix Direct bytes with SHA-256 of the concatenated
raw SHA-256 digests of the first result and its manifest, in that order.
Validate the complete envelope and both committed files on restore.
Recheck the commit before advancement. Ordinary library publication carries
no worker identity. The CLI does not infer restart from existing files.

Stage dated result and independent manifest for day one before starting
day two. Use the existing manifest commit protocol for each result. A
failure in the second day or its publication must preserve day one and
publish no second manifest. Allow retry from the immutable midnight state.
Require equivalent uninterrupted and separately restored outputs and
receipt-derived balances for both dates, including actual CLI and worker
runs, late fault injection, independent accounting and full regression.
No legacy publication, routing, general biological activation or default change.

## Revision 29. First modeled May snow event

[INFERENCE][Static] INV-NATIVEGROUND-030 admits only the authenticated
RME May 1 2024 prefix under INV-NATIVEPARAM-012. The runner owns input
authentication. The lower Direct operator alone cannot attest to the files.
Direct independently requires the complete unadvanced frame and exact
typed projection, including all 24 atmospheric rows of INV-NATIVEPARAM-012.
The embedded may_point.txt must be byte-identical to that source. Check
the derived no-adjustment WB14 and daily PT witnesses against the fixed
scenario. These checks do not supply any physics operands.
Use ProductionDirect run 20240501, hillslope 1, one lane (ID 1), day 0
of 1, ordinal 122, water year 2024, starting at midnight with the unchanged
GFS-sflux-20240501T00Z-f000-diagnostic-only column. Require unadvanced
custody. Runtime remains non-blocking. This is a prefix experiment only.

Use the same hydraulic and thermal transaction as the dry June route
through the first five complete 3600 s intervals, IDs 1–5. Require no
rain, unbound ground snow or terminal marker. Keep all atmospheric and
soil bindings. Cover clocks subdivide these hours exactly in two without
duplicating the parent forcing. Run the SC-SNOWCOVER-001 begin and complete
maps with Absent material and zero snowfall and drainage on ordinals
0–8. Tile 1 and provider 2 are local numeric aliases of the matched
RME tile and modeled provider only. Use the revision 23 scenario site
sigma 25 m and zero initial history, fraction and drainage.

Only for this explicitly modeled scenario, prescribe the full fifth-hour
precipitation as one dry point input at second 18000. The exact integral
determines mass only. Its timing and dry phase are imposed boundary
conditions, not observed event data or a general accumulation converter.
Assign no snow flux during the preceding bare hour. Bind event ID 25,
source identity `GFS-sflux-20240501T00Z-f005-RME-dry-endpoint` and
`tile:1:provider:2:clock:9:end:18000:event:25:kg_m2_tile`.
Use the sealed revision 3 SC-PRECIPCALORIC-001 dry receipt for
0.0036 kg m^-2 at 273.7 K air, e=81949.63437500001 q/(0.622+0.378 q)
Pa, q=0.0027493922210693363. Reject changed mass, phase, support,
provenance or heat. Use 100 kg m^-3 fresh density from INV-SNOWFREEZE-004.
Apply revision 20 geometry, enthalpy and cover completion on clock 9.
The prior bare duration was already consumed. Do not repeat it. Keep the
direct provider and area names on the ground trajectory. Advance the
cursor to second 18000 with event ID consumed, retain cover ordinal 10,
material and occupied owner together. No eligibility for June continuation.

Use a private candidate. Failure even after material installation must
leave caller state unchanged. Retain five receipts, check independent
mass and signed enthalpy, bare exclusion, provenance and rollback.
Return only a prefix result. Any day publication, restart expansion,
automatic phase selection, C3, default change or bare continuation
through occupied time remains forbidden. Invalid input, crossed clocks
and unsupported continuations require typed rejection. The closed
selector `schema = "openwepp-rme-may-arrival-v1"` plus LF may publish
a distinct prefix result and manifest by the existing create-new protocol,
with no daily success or routing output.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-030` | Complete five ordinary Direct hours, advance ten cover clocks and install the May receipt once. | Revision 29, INV-NATIVEPARAM-012, INV-NATIVEGROUND-022 | Fail before publishing any incomplete or crossed candidate. |

## Revision 30. Cold resolved May continuation, 2026-12-15

[INFERENCE][Static] INV-NATIVEGROUND-031 extends only revision 29
and the sealed plant-free inputs of INV-NATIVEPARAM-012. Use the
immutable May arrival owner and sealed sixth request, with no external
substitutions. Advance cover ordinal 10 on [18000,19800] s. Assign
interval 26 and cover event 27 under the same site aliases and original
provider/area. Retain source event 25. The sixth hour uses held air
271.8 K, specific humidity 0.0027769600010000006, wind components
4.41 and −0.27 m s^-1, pressure 81973.203125 Pa, LW 213.7 W m^-2
and exactly dark SW. Prescribe all sixth-hour precipitation at 21600 s
outside this clock. No rain, snowfall or hydraulic replay. This partial
thermal interval cannot close an hourly water balance or advance the
hourly hydraulic transaction. Prior ground and soil stores carry forward.

Use revision 23 finite-depth exchange, SNOBAL snow conductivity,
series contact, uncovered litter, internal faces, geometry and neutral
transfer with unchanged fixed grain radius 100 micrometres. Use actual
cover f and density 100 kg m^-3, covered mass S/f in [4,11] kg m^-2.
Select one dry, cold, resolved volume at 265 K <= Ts < Tf and dry litter
265 K <= Tl <= 320 K with Tl >= Ts. Dry litter may cross Tf without
water phase change. Require zero litter vapor in both phases, no
drainage, liquid, refreeze or soil freezing. Keep the revision 23
emission basis, multiply by f/tanh(.0125), and regenerate only its
two sky terms with Bsky at (213.7/sigma)^(1/4), using the same spectral
quadrature, mass interpolation, refinement and omission bounds.
Use zero solar power on both surfaces. No extrapolation, adjusted
forcing or substitution of June solar or sky power.

[DIRECT][Static] Use the revision 23 neutral vapor law over ice and
the native donor convention of the surface flux equations. Require
v=f rho g (q-qsat_ice(Ts)) < 0 kg m^-2 s^-1 throughout. Sublimation
exports -v and specific vapor enthalpy
hv(Ts)=333600+2501000+1846(Ts-Tf) J kg^-1. Apply v hv(Ts) once.
Integrate dS/dt=v and dHs/dt=LW_s + sensible_s + v hv(Ts) + G,
Ts=Tf+Hs/(2100 S). Require finite negative Hs throughout. Litter gains
its net LW and sensible input minus G and downward top conduction.
Apply revision 23 adaptive RK4 step doubling directly in seconds over
the 1800 s clock with its stage limits, rejection policy and tolerances.
Start this segment at 1/64 of the clock. The first 1/32 trial leaves
the permitted Tl >= Ts domain in stage four during fast litter cooling,
while 1/64 keeps all four stages in the supported domain. This selects
the initial proposal only. Reject any unsupported physical stage.
Reconstruct mass and heat from the integrated rates. Close snow, litter,
each layer and full column at 1e-9 kg m^-2 and 1e-6 J m^-2. Verify
independent time integration and signed receipts within the same bounds.

Apply SC-SNOWCOVER-001 begin and completion once as ResolvedIceLiquid,
zero snowfall and drainage, no history additions for sublimation.
Preserve history and cover fraction. Refresh actual S, SWE, thickness,
temperature, signed Hs, cold content and age 1800/86400 days. Preserve
the immutable arrival receipt as provenance. Require matching occupied
witness, cursor, identities and material. Retain the occupied successor,
updated ground, cover, clock 11 and receipts together on success. Use
a private candidate with typed rejection and no partial mutation.
No further continuation, daily output, restart, C3 or default change.
Only selector `schema = "openwepp-rme-may-night-v1"` plus LF can
publish this extended prefix through the revision 29 create-new protocol.
Keep the earlier selector and bytes unchanged.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-031` | Advance occupied clock 10 once with signed cold vapor and paired heat. | INV-NATIVEGROUND-024/030, INV-SNOWCOVER-003 | Reject altered custody, phase, domain or ledger failure atomically. |

For INV-NATIVEGROUND-031, NG-E-001 rejects invalid identity or inputs,
NG-E-002 rejects failed conservation or material readback, NG-E-003
rejects unsupported stages and NG-E-004 covers numerical failure.
Exercise the sealed half hour, optical limits, strict thawed soil and
each receipt budget in the May and resolved solver tests.

## Revision 31. May occupied hour through 06 UTC, 2026-12-15

[INFERENCE][Static] INV-NATIVEGROUND-032 extends revisions 29–30 only
on INV-NATIVEPARAM-012, INV-PLANT-044. Reproduce the five transactions
and clock 10 once on a private Direct candidate. On the sealed May night
owner advance ordinal 11 on [19800,21600] s under identical held forcing,
initial-step rule, vapor, optics, phase and closure guards. Require
unchanged custody, site, cover, material, source, order and support.
Use ID 28 for this thermal subinterval, ID 29 for cover and the endpoint
event, ID 6 for the enclosing hour. No bare calls or reused identities.

The modeled precipitation is a point source at 21600 s. Use the carried
fraction for all positive-duration exchanges before that instant.
Apply SC-SNOWCOVER-001 begin/complete once for ordinal 11 with immutable
start S,f,A and zero prior drainage. Its snowfall-updated f_pre_flux
applies at the endpoint and forward only. Use the existing-snow P>0
branch, the same P in begin and complete and actual end mass. Sublimation
does not alter history. No other history receipts or drainage.

Bind the actual SC-PRECIPCALORIC-001 DrySnow receipt under the revision
29 humidity convention, hour-six air, humidity and pressure from revision
30. Require P=2e-7 times 3600 kg m^-2 (binary64 0.0007199999999999999),
269.83492690887067 K and −5.0267116295411896 J m^-2, source
`GFS-sflux-20240501T00Z-f006-RME-dry-endpoint` and support
`tile:1:provider:2:clock:11:end:21600:event:29:kg_m2_tile`.
Keep both immutable receipts. Add P and its signed heat once to surviving
S and H. Model immediate homogeneous mixing in one cold volume at the
same 100 kg m^-3 and grain radius. Require resolved one-volume geometry
and 4 <= S_end/f_end <= 11 kg m^-2. Reconstruct depth, SWE, cold content
and T=Tf+H_end/(2100 S_end). For this fixed-density diagnostic only, age
is the first mass moment divided by total mass. Use survivor mass times
its prior age plus 1800/86400 days of aging on that mass, and zero age
on fresh ice. No compaction, liquid, refreeze or new optical physics.

[DIRECT][Static] Atomically bind both thermal intervals to request 6
and its zero rain and drain. Retain the ground-only litter and face
integrals and explicit snow exchanges including paired contact with
opposite signs. Total ground input includes the litter side of contact.
No snow enters WB14. Mint the same single-use hydraulic proposal and
continue the actual WB14 and WB19 sequence from hour five, with the
same tail, admitted neutral factors, zero root demand, gross edges,
caloric transport, closure and occupied consumer. Require a poststate
consistent with those receipts. No rerun of earlier hydraulic hours.
Fail before publication on invalid identity or receipt (NG-E-001),
failed material or coupled balance (NG-E-002), unsupported physics
(NG-E-003), numerical failure (NG-E-004) or typed Direct failure.
Retain 1e-9 kg m^-2 and 1e-6 J m^-2 closure per receiver and column.

Only selector `schema = "openwepp-rme-may-six-v1"` plus LF may
publish this prefix under revision 29. Retain earlier selectors and
bytes. Test crossed deposition, atomic retry, standalone Direct, worker,
independent mass, heat and cover reconstruction. No continuation beyond
06 UTC, daily publication, default, restart or C3 expansion.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-032` | Advance May through the second deposition and sixth hydraulic transaction exactly once. | INV-NATIVEGROUND-030/031, INV-SNOWCOVER-002 | Reject altered custody, phase, support or balance before commit. |

## Revision 32. Dark May sequence through noon, 2026-12-15

[INFERENCE][Static] INV-NATIVEGROUND-033 extends revision 31 on the
same immutable May day under INV-NATIVEPARAM-012 and INV-PLANT-044.
Continue the actual Direct chronology, with the original WB14 and
drainage state. Take hourly requests 7 through 12 inclusive, two
1800 s cover clocks per hour on [21600,43200] s, ordinals 12–23.
Require authenticated point rows, zero solar and precipitation, no
plant demand, drainage, melt, liquid, soil freezing or litter vapor.
Use the revision 30 optical and temperature domain, density, geometry,
dry transfer and conductivity laws unchanged. At each right-endpoint
air state hold forcing through its hour. Use the revision 30 Planck
projection separately at 204.9, 210.3, 203.4, 200.6, 199.8 and 199.0
W m^-2, in this order. Require the same refinement and omission checks.

[DIRECT][Static] Extend the signed ice exchange of revisions 23 and 30.
At every stage v=f rho g (q-qsat_ice(Ts)). Integrate gross sublimation
L=-v when negative and gross frost F=v when positive, zero otherwise.
Use Ts for exported vapor and air temperature for imported vapor in
hv of revision 30. Credit v hv once. Retain both gross mass integrals
and both directional vapor heat magnitudes. Require their differences
to reproduce net mass and vapor heat. Evolve dS/dt=F-L and dHs/dt as
in revision 30. Keep one well-mixed cold volume, diagnostic mean age
a in days. Zero-age frost enters and uniformly removed ice exports its
current age. Differentiating S a gives da/dt=1/86400-F a/S.
Require finite nonnegative age. Never infer gross history from net v.

Use the single revision 23 RK4 step doubling solver with the cold
initial proposal. Apply its discrepancy limits to each gross mass and
heat integral as well as net receipts and 1e-9 days times coordinate
fraction to age. Refine a trial spanning opposite signs until the
accepted transition is localized to at most 5e-7 s. Evaluate both
donors by stage sign, retain the crossing offset from the start of
the physical clock and check against an independent zero of q-qsat
within 1e-6 s. Require one sublimation-to-frost change on ordinal 18,
sublimation before and frost after, for this qualified trajectory.
Reject unresolved or additional changes. Preserve all prior guards
for the earlier occupied clocks and warming and depletion paths.

Apply SC-SNOWCOVER-001 once per clock with zero snowfall and drainage,
start S, preserved f and actual end S. Add positive gross F integral
as one resolved Frost history receipt with distinct clock-bound source.
No cover change on sublimation. Retain original event 29 source, mixed
inventory and advancing age. Use interval and cover IDs 30+2(k-12)
and 31+2(k-12) for ordinal k. Reserve the enclosing ID 7–12 once per
hour. Bind both clocks on the same occupied owner to the actual hourly
request before minting its single-use proposal. Apply revision 31
paired contact, ground closure and hydraulic conditions. Require
actual zero gross edges and unchanged thermal stores after transport.
Verify each layer, snow, litter, clock, enclosing hour and complete
prefix within 1e-9 kg m^-2 and 1e-6 J m^-2. Preserve typed invalid
lineage, conservation, unsupported and numerical failures NG-E-001
through NG-E-004 respectively and atomic Direct rollback.

Publish only with selector `schema = "openwepp-rme-may-noon-v1"`
plus LF via the revision 29 protocol. Preserve earlier schemas and
bytes. Test crossed inputs, gross versus net history, onset and donor
heat, independent reconstruction, real CLI and worker and late retry.
No later forcing, daily success, restart, C3 or default activation.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-033` | Complete the next twelve cold clocks with separate frost and sublimation receipts. | INV-NATIVEGROUND-031/032, INV-SNOWCOVER-002 | Reject unsupported chronology, forcing, transfer or closure before commit. |

## Revision 33. May first daylight hour, 2026-12-15

[INFERENCE][Static] INV-NATIVEGROUND-034 extends revisions 31 and 32
only on the sealed INV-NATIVEPARAM-012, INV-PLANT-044 column. Continue
the noon owner, hourly hydraulics and chronology without replay.
Use hour 13, clocks 24 and 25 on [43200,46800] s and interval and
cover ID pairs (54,55), (56,57). Hold row 13 air, humidity, pressure,
wind and 200 W m^-2 LW. Retain revision 32 donor, frost age, history,
soil, one-volume, geometry and dry phase guards. Require frost only
on this hour. Use the same solver, accuracy, failure and closure rules.

[INFERENCE][Static] Select the site NOAA GML geometry of INV-NATIVEPARAM-012
at 43.068584402488334 N, 243.24110665529216 E on leap day number 122.
Only clock 25 has geometric daylight. Model the GFS hourly energy as
clock means. For each of direct VIS, diffuse VIS, direct NIR and
diffuse NIR use zero in 24 and twice the immutable hourly mean in 25.
No sub-clock irradiance claim. Require exact group energy preservation.
Use the revision 23 uniform direct normal prescription, ratio of
integrals of positive solar cosine squared and positive cosine over
the hour. Use midpoint quadrature at 16 samples per second and check
against 4 per second to 1e-8 absolute cosine.

[DIRECT][Static] Apply the same revision 23 CTSM weights, 100 micrometre
dry optics, floor properties and Planck projection on [4,11] kg m^-2
covered mass. Regenerate the two solar columns for clock 25 and two
sky columns for both clocks with the same normalization, nodes and
refinement and tail limits as revisions 30 and 32. Check passivity,
split invariance and snow plus floor plus reflection by group before
projection. Multiply by actual cover divided by tanh(.0125).
Include absorbed bare litter power once and integrate separate snow
and total litter solar heat. Include both in receiver and column
checks. No use of June power. Use carried cover during both solves.

[DIRECT][Static] Apply the third dry precipitation only at second
46800, with the revision 31 start and completion rule on clock 25
and actual gross frost as a separate positive history receipt on
each clock. Require SC-PRECIPCALORIC-001 under the same provenance
and H&P rules for row 13 at 269 K, 82075.84062500001 Pa, specific
humidity 0.0028545660461425787, mass 4e-7 times 3600 kg m^-2, source
`GFS-sflux-20240501T00Z-f013-RME-dry-endpoint` and support
`tile:1:provider:2:clock:25:end:46800:event:57:kg_m2_tile`.
Bind the exact produced heat and temperature. Apply revision 31
mixing with surviving age after frost dilution, zero age incoming.
Use event 57, retain all three receipts and close final material,
layers, paired contact, zero-edge transport, hour and entire prefix
at 1e-9 kg m^-2 and 1e-6 J m^-2. Reject conflicting inputs, earlier
deposition or failed conservation before commit.

Publish only under `schema = "openwepp-rme-may-sunrise-v1"` plus LF
via revision 29. Require independent reconstruction and refinement,
crossed inputs, actual CLI and worker, late failure, retry and prior
bytes. No later hour, daily completion, restart, C3 or default use.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-034` | Resolve the two clocks and third endpoint once. | INV-NATIVEGROUND-032/033, INV-SNOWCOVER-002 | Reject conflicting forcing, receipts or closure. |

## Revision 34. May daylight through 16 UTC, 2026-12-15

[INFERENCE][Static] INV-NATIVEGROUND-035 extends revision 33 only on
the INV-NATIVEPARAM-012, INV-PLANT-044 singleton. Carry the actual
hour 13 owner through hours h=14,15,16 without replay. Use clock
ordinals k=26..31, [1800k,1800(k+1)] s with thermal interval ID
30+2(k-12), cover proposal ID one higher and enclosing ID h. Require
unchanged binding, preceding event and consumption lineage. All
three authenticated hourly rows have daylight throughout both clocks.
Hold each GFS group mean, air, wind, pressure, humidity and longwave
unchanged for its two clocks. No redistribution between groups.
Use the revision 33 NOAA site and beam quadrature separately on
each hour, unchanged SNICAR spectral weights and bands, floor
and grain properties, actual carried cover, the same solar and
thermal normalization, planarity, passivity, split, interpolation,
angular and omitted-energy checks. Project the sky separately at
201.2, 203.3 and 209.5 W m^-2 in order. Retain both absorbed solar
receipts and include both exactly once.

[DIRECT][Static] Retain the single revision 32 cold solver and
revision 31 mixing rules. Require strictly negative vapor exchange
from the hour 14 forcing change onwards on this sequence. Export
enthalpy at snow temperature, integrate sublimation and the mean
age of the survivor. No within-clock vapor reversal, frost, liquid,
litter vapor, freezing, melt, plant demand or drainage. Dry litter
may cross freezing under revision 30. Preserve previous temperature,
phase and covered mass bounds. Use the same ground and WB14/19
custody and zero-edge hydraulic checks on each hour.

At each second clock endpoint add the matching SC-PRECIPCALORIC-001
dry receipt once using the revision 33 humidity and H&P conventions,
hourly rate times 3600 s and the exact signed donor heat. Require
the entire reconstructed receipt, including source and support.
Use source GFS-sflux-20240501T00Z-fHHH-RME-dry-endpoint with three
digit hour HHH, support tile:1:provider:2:clock:k:end:t:event:e:kg_m2_tile
with decimal substitutions below. Keep the previous event until
that endpoint. The positive-duration solver uses the carried cover.
Apply SC-SNOWCOVER-001 once per clock with actual start inventory,
matched snowfall and end inventory. Retain all earlier receipts.
Dilute the survivor age with zero-age input at each deposition.

| h | k | t (s) | e | precipitation rate (kg m^-2 s^-1) |
|---|---|---|---|---|
| 14 | 27 | 50400 | 61 | 4e-7 |
| 15 | 29 | 54000 | 65 | 4e-7 |
| 16 | 31 | 57600 | 69 | 2e-6 |

Require separate receiver, layer, clock, hour and cumulative prefix
closure through each endpoint within 1e-9 kg m^-2 and 1e-6 J m^-2.
Use the previous typed failure and rollback protocol. Verify with
independent time and mass-node reconstruction, crossed receipts,
forcing, actual Direct, CLI, worker, publication failure and retry.
Preserve existing results. Expose only via selector
`schema = "openwepp-rme-may-daylight-v1"` plus LF under revision 29.
No later hour, daily completion, restart, C3 or default activation.

| Invariant ID | Statement | Authority/evidence | Guard / failure posture |
|---|---|---|---|
| `INV-NATIVEGROUND-035` | Carry six cold daylight clocks and three deposits in sequence. | INV-NATIVEGROUND-033/034, INV-SNOWCOVER-002 | Reject altered support, phase, transport or closure before commit. |
