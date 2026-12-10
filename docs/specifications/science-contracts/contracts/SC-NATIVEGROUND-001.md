---
contract_id: SC-NATIVEGROUND-001
title: Native Snow-Free Litter and Soil Receiving-Ground Contract
status: approved
maturity: active
owner: openWEPP maintainers + land-surface-energy/soil reviewer
contract_version: 6
producer_scope: [default-off native-ground caller and forcing packet]
consumer_scope: [persistent native litter and fixed-grid finite-volume soil state]
evidence_level: static
last_reviewed: 2026-12-09
supersedes: []
superseded_by: []
---

# SC-NATIVEGROUND-001 Native Snow-Free Litter and Soil Receiving-Ground Contract

## Purpose and scope

`OPENWEPP_NATIVE_GROUND_V1` is callable default-off snow-free/rain-free
litter-to-soil coupling, not full C3/ET, whole-OFE, snow, calibration, or
activation. It persists paired litter/soil poststate; receipt/no-op is invalid.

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
`snow_free_native_ground`. Soil hydrology-layer M is fixed absent future receipt.
Actual, never prescribed-net-heat components are `Q_SW=sum_b[(1-alpha_l,b)SW_l,b]`,
`Q_LW=epsilon_l(LW_down-sigma*T_l^4)`,
`H_sens=P/(287.05*T_boundary)*1004.64*g_ground*(T_l-T_boundary)`,
`sigma=5.670374419e-8 W m^-2 K^-4`. Murphy--Koop/common-air vapor exports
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

## Invariants and typed guards

| ID | Requirement | Failure |
|---|---|---|
| `INV-NATIVEGROUND-001` | Explicit SW/LW/sensible/Murphy--Koop vapor operands, units and lineage occur once; no net heat/compatibility alias. | `NG-E-001` |
| `INV-NATIVEGROUND-002` | Litter/all-soil transaction and full-thickness receipt are equal/opposite; all layers persist/rollback together. | `NG-E-002` |
| `INV-NATIVEGROUND-003` | Snow, terminal, rain, non-neutral/calm, missing canopy provenance, receiverless overflow unsupported. | `NG-E-003` |
| `INV-NATIVEGROUND-004` | One snow-free step-doubling/CFL algorithm; typed failure on exhaustion/nonconvergence. | `NG-E-004` |
| `INV-NATIVEGROUND-005` | Independent floor/soil/interface/system reconstruction uses uncancelled operands: `1e-9 kg m^-2+1e-8 sum_abs_mass`; `1e-6 J m^-2+1e-8 sum_abs_energy`; LTE is not closure. | `NG-E-002` |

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
| `native_ground_litter_mass` | `native_ground.seed.litter_raw_liquid` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.seed.litter_raw_ice` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_litter_mass` | `native_ground.mass_temperature_seed.litter_total_water` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.litter_enthalpy_j_m2` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.soil_enthalpy_j_m2` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.seed.litter_enthalpy` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_enthalpy` | `native_ground.seed.soil_enthalpy` | native API | `J m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.litter_temperature_k` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.soil_temperature_k` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.forcing.boundary_temperature` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.mass_temperature_seed.litter_temperature` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_temperature` | `native_ground.mass_temperature_seed.soil_temperature` | native API | `K` | SC-NATIVEGROUND-001 |
| `native_ground_soil_water` | `native_ground.soil_total_water_kg_m2` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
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
| `native_ground_elapsed_time` | `native_ground.request.duration_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.trace.dt_s` | native API | `s` | SC-NATIVEGROUND-001 |
| `native_ground_elapsed_time` | `native_ground.trace.event_time_s` | native API | `s` | SC-NATIVEGROUND-001 |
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
| `native_ground_phase_mass` | `native_ground.receipt.ledger.liquid_in` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.liquid_out` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.ice_in` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.ice_out` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.melt` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.ledger.freeze` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.soil_melt` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |
| `native_ground_phase_mass` | `native_ground.receipt.soil_freeze` | native API | `kg m^-2` | SC-NATIVEGROUND-001 |

## Constants, unit governance, and calibration

`kappa=.4`, `rho_w=1000`, `rho_i=917`, `g=9.80616`, `k_water=.57`,
`k_ice=2.29`, `Tf=273.15`, `Lf=333600`, `ci=2106`, `cw=4218`, `cpv=1846`,
`cp_air=1004.64`, and sigma are fixed authority constants. Registry rows
`native_ground_litter_mass`, `native_ground_enthalpy`, and
`native_ground_temperature` require typed wrappers; no publication exists and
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
| sigma,R_air,cp_air | 5.670374419e-8 W m^-2 K^-4, 287.05 J kg^-1 K^-1, 1004.64 J kg^-1 K^-1 | Stefan–Boltzmann/ideal moist-boundary approximation as selected; fixed |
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
| output state/receipts | same tile basis, typed state plus explicitly unit-labeled component receipts | no legacy output-field or default ownership cutover |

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

## Gap register and promotability labels

Thin-snow optics/vapor-history/geometry is `AUTHORITY_MISSING, NON_PROMOTABLE`.
Full C3/ET, whole-OFE, calibration, release cost and activation are
`IMPLEMENTATION_MISSING, NON_PROMOTABLE`.

## Binding exposure and change log

| Entry ID | Source | Status | Binding classification | Canonical binding IDs | Review gate |
|---|---|---|---|---|---|
| `NATIVE-GROUND-V2` | `20261208-native-coupled-consumer-admission-001` | `active` | `flagged-binding-addition` | `INV-NATIVEGROUND-001, INV-NATIVEGROUND-002, INV-NATIVEGROUND-003, INV-NATIVEGROUND-004, INV-NATIVEGROUND-005` | dual review |
| `NG-JM-EXP-001` | `20261209-native-ground-joint-method-feasibility-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-EXP-001, INV-NATIVEGROUND-EXP-002, INV-NATIVEGROUND-EXP-003, INV-NATIVEGROUND-EXP-004` | dual review; no production promotion |
| `NG-RADAU-EXP-002` | `20261209-native-ground-radau-proof-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-001, INV-NATIVEGROUND-RADAU-002, INV-NATIVEGROUND-RADAU-003, INV-NATIVEGROUND-RADAU-004` | dual review; no production promotion |
| `NG-RADAU-SUPPORT-EXP-003` | `20261209-native-ground-radau-support-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-SUPPORT-001, INV-NATIVEGROUND-RADAU-SUPPORT-002, INV-NATIVEGROUND-RADAU-SUPPORT-003` | dual review; no production promotion |

| `NG-RADAU-OPT-EXP-004` | `20261209-native-ground-radau-optimization-001` | `experimental` | `isolated-binding-addition` | `INV-NATIVEGROUND-RADAU-OPT-001, INV-NATIVEGROUND-RADAU-OPT-002` | dual review; no production promotion |

| Date | Version | Change |
|---|---:|---|
| 2026-12-08 | 1 | Dual-reviewed bounded native snow-free receiving-ground authority; no default activation. |
| 2026-12-08 | 2 | Thermal trial admissibility with explicit outward-boundary tendencies; conjunctive cold inverse termination; no tolerance or physical-law change. |
| 2026-12-09 | 3 | Isolated BS3(2)/safeguarded-Newton feasibility authority; active approved production algorithm remains v2. |
| 2026-12-09 | 4 | Isolated two-stage Radau forward/residual/block-solve and augmented double-filter proof authority; no runtime or trajectory admission. |
| 2026-12-09 | 5 | Bounded disconnected Radau support experiment with fixed Newton globalization, dense-path physical admission, gross conversion diagnostics, and fixed reference matrix; no controller or production authorization. |

| 2026-12-09 | 6 | Isolated integrated implementation optimization of EXP-003 with unchanged physical and numerical acceptance; historical sources immutable, no default/controller activation. |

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
