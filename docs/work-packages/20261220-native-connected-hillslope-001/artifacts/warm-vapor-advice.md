# Warm-vapor adviser recommendation

Source: `/root/warm_vapor_advice`, independent of the implementation author but
material design adviser, not an acceptance reviewer. The following preserves the
substantive recommendation and concrete formulas from its two final messages.
Static source inspection plus independent coefficient arithmetic only; no
simulator qualification. Base `bb88f816e0547616330b2ec268adba570b897d88`.

## Scope and prefix proof

Extend only the ordinary snow-free, free, warm all-liquid litter regime, with
fixed-water warm/all-liquid soil and no rain/material ingress or drainage.
Preserve excluded regimes and receiverless capacity failure. Apply the extension
to the entire warm regime, including zero-vapor starts: otherwise a start exactly
at a humidity deadband boundary can repeatedly reject every nonzero support.

Keep `stage_rates`, physical Euler increments, donor enthalpy, receipts, LTE,
event tolerances and rejection budgets unchanged. Replace the warm fixed-mass
support certificate with the following two components.

Write `Mdot=-El`, `Hdot=Q-G-El*hv`, and `g=H-Lf*M`. Warm outgoing selection at
`g=0` must use `gdot=hdot-LF*mdot`, not `hdot`. For an elementary Euler piece:

```
M(t)=M0+t*Mdot
H(t)=H0+t*Hdot
T(t)=Tf+(H(t)-Lf*M(t))/(Cd+cw*M(t))
```

While the denominator is positive, this fractional-linear temperature is
monotone or constant: its derivative numerator is constant. Thus start/prefix-end
temperatures bound the entire warm Euler prefix despite changing mass.
Compute the certificate endpoint from the earliest actual directed intersection
of `g(t)=0` or a soil warm-boundary function, using variable `M(t)`. Preserve
capacity classification and the existing own-phase withdrawal check. Certify
positive mass, applicable capacity, thermal bounds and warm soil through that
prefix. As in revision46, this endpoint is certificate arithmetic only; it must
not shorten receipts, project state or replace the fine trajectory's event
chronology. Genuine phase crossings remain provisional localization evidence.

Retain existing conductive and atmospheric limits, adding `h*L<=0.5`, where
`L>=sup ||S^-1 J_F S||_infinity` for the unchanged vector field in coordinates
`(M,H_l,H_soil...)`. Obtain an initial ceiling from the immutable start, then
certify the ceiling over a bounding box covering the complete warm prefix after
constructing an otherwise admissible candidate. Failure uses the existing
`NumericalSupportLimited` halve/replay path. Refresh at coarse, both fine starts
and localization replay. Do not use sampled derivatives as a bound.

This is bounded stiffness resolution, not global nonlinear contractivity.
Refinement and perturbation evidence remain necessary.

## Concrete scalar bound

Let the certified warm prefix have:

- `0<Mlo<=Mhi<=B`, `Tf<=Tlo<=Thi<=320`.
- Soil temperature ranges `[Ti_lo,Ti_hi]` within `[Tf,320]`, fixed soil mass and zero ice.
- `Cd>0`, `Cmin=Cd+cw*Mlo`, `hlmax=Lf+cw*(Thi-Tf)`.
- `r=rho*g`, `As=r*1004.64`, using existing validated forcing operands.

Use one fixed scale for the whole forcing interval:
`hv_ref=Lf+2.501e6+cpv*(320-Tf)=2921085.1 J/kg`.
Mass coordinate scale is `B`; every enthalpy coordinate scale is `B*hv_ref`.
This requires the existing admitted boundary-air temperature range through320K.
These are coordinate scales, not physical parameters or acceptance tolerances.

### Murphy-Koop derivative bound

```
u(T)  = .0415*(T-218.8)
V(T)  = 53.878-1331.22/T-9.44523*ln(T)+.014025*T
V'(T) = 1331.22/T^2-9.44523/T+.014025
A'(T) = 6763.22/T^2-4.210/T+.000367
```

On `[Tf,320]`, `A'` decreases; `V<0` decreases; `V'<0` has its sole interior
extremum, a minimum, at `2662.44/9.44523 K`. Consequently:

```
vprime_max = max(V'(Tlo), V'(Thi))
ell_max = A'(Tlo)
        + tanh(u(Tlo))*vprime_max
        + .0415/cosh(u(Thi))^2 * V(Tlo)
```

is an upper bound on `d ln(es)/dT`. Evaluate `es_lo,es_hi` with the canonical
saturation-pressure expression. Require finite positive values, `P>es_hi`, and
finite positive `ell_max`.

```
qlo = .622*es_lo/(P-.378*es_lo)
qhi = .622*es_hi/(P-.378*es_hi)
qprime_max = .622*P*es_hi/(P-.378*es_hi)^2 * ell_max
```

Monotonicity of `es` and of the rational prefactor proves the bound. No derivative
sampling or fitted coefficient is involved.

Independent arithmetic references at `P=97964.67119656302 Pa`:

| Interval K | es_hi Pa | ell_max K^-1 | qprime_max K^-1 |
| --- | --- | --- | --- |
| [273.15,273.15] | 611.2126978267946 | .07267562980908104 | .0002833694048568529 |
| [280,282] | 1136.7552720718224 | .06875421372467128 | .0005006167641193181 |
| [319,320] | 10545.481658386181 | .051131131569344145 | .0037201021872803304 |

These are formula-regression references, not new physical tolerances.

### Vapor and conduction bounds

```
alo = .5*(1-cos(pi*Mlo/B))
ahi = .5*(1-cos(pi*Mhi/B))
sin_max = 1 if Mlo<=B/2<=Mhi,
          max(sin(pi*Mlo/B),sin(pi*Mhi/B)) otherwise
aprime_max = pi*sin_max/(2*B)
evap_possible = qair <= ahi*qhi
cond_possible = qair >= qlo
ET = r*qprime_max*max(if evap_possible {ahi} else {0},
                     if cond_possible {1} else {0})
EM = if evap_possible {r*aprime_max*qhi} else {0}
Eout = r*max(ahi*qhi-qair,0)
hv_out = Lf+2.501e6+cpv*(Thi-Tf)
hv_in = Lf+2.501e6+cpv*(Tair-Tf)
hvmax = max(hv_out,hv_in)
```

Include both one-sided derivatives at exact deadband boundaries. `ET` bounds
the temperature partial; `EM` bounds the mass partial at fixed temperature.
The max operations bound derivatives/flux magnitudes and never alter physical
fluxes. Soil conductivities are the existing fixed-water warm `k_soil` values.

```
kl_lo = .1+.03*Mlo/(1000*dl)
kl_hi = .1+.03*Mhi/(1000*dl)
Klo = 1/(dl/kl_lo+d1/k1)
Khi = 1/(dl/kl_hi+d1/k1)
KM = .03/[1000*(dl+d1*kl_lo/k1)^2]
R = 4*epsilon*sigma*Thi^3
D = As+R+Khi+hvmax*ET+cpv*Eout
```

`KM` bounds `dK/dM`; its maximum occurs at `Mlo`. This is tighter than separately
maximizing numerator and denominator.

### Jacobian and row bounds

All derivatives follow the existing physical equations. With `C=Cd+cw*M`,
`hl=Lf+cw*(T-Tf)`, `T_H=1/C`, `T_M|H=-hl/C`. Vapor has `E_T>=0`;
evaporation has `E_M=rho*g*a'(M)*qs`; condensation/deadband have `E_M=0`.
`K_M=K^2*.03/(1000*kl^2)`. Define
`D_actual=As+4*epsilon*sigma*T^3+K+hv*E_T+E*hv_T`, where `hv_T=cpv`
for evaporation and zero for condensation. Then:

```
J_MM = -E_M+E_T*hl/C
J_MH = -E_T/C
J_HH = -D_actual/C
J_HM = D_actual*hl/C-K_M*(T-T1)-hv*E_M
J_1M = K_M*(T-T1)-K*hl/C
```

The top soil has the opposite paired-face terms. Internal warm-soil terms
retain their existing constant-conductivity derivatives.

Let each fixed warm-soil heat capacity be `Ci=Cd_i+cw*Mi`, with existing
internal half-cell conductances `K12,K23,...`.

```
delta_lo = Tlo-T1_hi
delta_hi = Thi-T1_lo
delta_positive = max(delta_hi,0)
delta_negative = max(-delta_lo,0)
BMM = max(EM,ET*hlmax/Cmin)
BHM = max(D*hlmax/Cmin+KM*delta_negative,
          KM*delta_positive+hvmax*EM)
B1M = max(KM*delta_positive,
          KM*delta_negative+Khi*hlmax/Cmin)
L_mass = BMM+hv_ref*ET/Cmin
L_litter = D/Cmin+Khi/C1+BHM/hv_ref
L_soil1 = Khi/Cmin+(Khi+K12)/C1+K12/C2+B1M/hv_ref
L_soili = Kprev/Cprev+(Kprev+Knext)/Ci+Knext/Cnext
L = max(all row bounds)
h_vapor = .5/L
```

Each mass-column derivative is a difference of nonnegative contributions,
so the larger possible positive/negative part bounds its absolute value.
Omit K12 terms for one-layer soil and nonexistent bottom terms. Require finite
positive denominators, finite nonnegative row bounds and finite positive `L`.
Retain existing conductive/atmospheric ceilings and proposal limits. Certify
`h*L<=.5` for the elementary support `h`, even if the certificate box ends at an
earlier provisional physical crossing.

The mass/temperature-bounded domain is convex in `(M,H)` because caloric upper
and lower surfaces are affine in M. The derivative bounds therefore cover
intervening state segments, not only endpoints. This proves bounded Jacobian
resolution and `||I+hJ||<=1.5` in the stated norm, not contraction.

## Guards, refresh and tests

Compute singleton-start bound and recompute with start/prefix endpoint ranges.
Refresh coarse, both fine starts and every localization replay. Preserve soil-Tf
outgoing direction; never certify a cold prefix. Initial mass is positive.
Own-phase withdrawal reaching zero retains support rejection; no invented dry
event. Capacity/localization/receiver guards remain. `Mhi=B` is allowed only as
certificate boundary evidence under those guards. Pressure/saturation,
nonfinite and invalid-start failures remain hard typed failures. Finite eligible
candidates exceeding the numerical ceiling use shared halve/replay. No epsilon,
clipping or roundoff normalization is introduced.

Required tests use existing warm fixture/boundary with T280K:

1. Evaporation: M=B/2, qair=0; independently reconstruct outgoing donor vapor H.
2. Condensation: same state, Tair285K, qair=qs(280,P)+.001; independently reconstruct hv(285).
3. Both deadband endpoints qair=a(M)*qs and qair=qs, plus adjacent representable values either side; cover/refesh both derivative branches.
4. Mass derivative boxes [.1B,.2B],[.4B,.6B],[.8B,.9B]; middle sin_max=1.
5. Support helper accepts .49/L, rejects .51/L, bracketing adopted .5 safety factor without tolerance changes.
6. Moving Tf: use humidity offsets +/-1e-8 at relevant boundary; choose canonical radiative forcing so hdot=-.5*Lf*E, giving gdot=.5*Lf*E opposite sign. Select by gdot.
7. Positive near-dry mass, capacity contact, Tf crossing, P=es_hi rejection; existing failure classes and rollback.
8. Litter-first, soil-first, simultaneous phase crossings with fine-event ownership unchanged.
9. Independently check analytic Jacobian entries against bounds; perturbation and support refinement under unchanged tolerances.
10. Frozen wet upper, connected/isolated, restart and protected workflows; original independent reviewers verify evidence.

Formula reference assertions may use existing floating assertion conventions;
never transfer an assertion allowance into production admission.

## Seams and cost limits

`wet_thermal_step_limit` in native_ground.rs replaces the active-vapor guard
with amended warm support; `wet_thermal_candidate_certificate` replaces warm
exact-mass/humidity requirements with changing-mass prefix/support certificate.
Frozen zero-vapor support remains. `elementary` and outer controller keep the
same support rejection path; do not put support machinery in shared stage_rates
or change common-node RK4.

Frozen-input preliminary coefficients: Cd about41.32 J m^-2 K^-1,
B about.16528 kg m^-2, As about51.28 W m^-2 K^-1. Existing dry-capacity thermal
ceiling estimate is .284s. This indicates substantial stepping workload, not
measured runtime. Prefer local bounds and measure completed OFE-day CPU/wall
immediately after focused correctness. The proposal does not establish that the
full job passes the next frontier, or authorize broader rain/cold/snow support.
