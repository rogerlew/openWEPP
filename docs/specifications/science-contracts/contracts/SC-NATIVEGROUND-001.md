---
contract_id: SC-NATIVEGROUND-001
title: Native Snow-Free Litter and Soil Receiving-Ground Contract
status: approved
maturity: active
owner: openWEPP maintainers + land-surface-energy/soil reviewer
contract_version: 2
producer_scope: [default-off native-ground caller and forcing packet]
consumer_scope: [persistent native litter and fixed-grid finite-volume soil state]
evidence_level: static
last_reviewed: 2026-12-08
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

| Date | Version | Change |
|---|---:|---|
| 2026-12-08 | 1 | Dual-reviewed bounded native snow-free receiving-ground authority; no default activation. |
| 2026-12-08 | 2 | Thermal trial admissibility with explicit outward-boundary tendencies; conjunctive cold inverse termination; no tolerance or physical-law change. |

## Amendment record

- v1: retained historical authority for the frozen baseline measurement artifacts.
  Its physical run is incomplete/negative; it does not grant default ownership.
- v2 (same-reviewer authority admission PASS): finite thermal-stage eligibility and
  explicit boundary-tendency signs; existing cold inverse requires simultaneous
  width/residual acceptance. V1 is not an independently active alternate solver.
  Dependent implementation is now admitted by approved/active v2; execution and cost acceptance remain separate. The named
  practical numerical profile remains OPENWEPP_NATIVE_GROUND_V1 with unchanged
  tolerances, physical laws and supported processes.
