# Attributed numerical advice

Static: /root/zero_snow_advisor, advisory design, not independent acceptance.
Parent-incorporated from the adviser's final response; conversation retains original.
Ran by adviser: source/binary hash verification only. Failure trace execution
was supplied by the implementer. Base f67e1ee4a; trace source d0320e52d0a1e1700300b353b38fc8433f99758bcbf6d656e9fcf346928ab29b.

History replacement alone does not repair the demonstrated failure. Final
trial dt=1.74623e-9s has normalized cover error1.02449 and history error0.03240.
Full/two-half snow differs5.551115123e-17kg/m², one ULP of ~0.25kg/m² liquid.
Square-root cover amplifies this cancellation. Earlier trials reject raw history
(up to2.083). These states still contain positive snow: exact zero reset is not
the immediate demonstrated cause.

## Same-equation stable caloric arithmetic

Define sensible B=(Cd+CS*S+CI*I+CW*L)*(T-Tf). Construct reduced enthalpy
z=H_target-LF*L_old directly, without subtracting large total enthalpies:
- Carrier: z=B+external_heat-conducted_heat.
- Snowfall: z=B_before+CI*a*(Tsource-Tf); use the projection label state after
  snow mass a is credited. Do not include that mass in B_before a second time.
- Mixed phase: d=z/LF directly. For d<=0, freeze litter liquid (I'=I-d,L'=L+d,
  S'=S). For d>0, melt min(S,d) snow first, then litter ice; L'=L+d.
- All frozen: z<-LF*L; S'=S,I'=I+L,L'=0 and
  T'=Tf+(z+LF*L)/(Cd+CS*S+CI*(I+L)).
- All liquid: z>LF*(S+I); S'=I'=0,L'=S+I+L and
  T'=Tf+(z-LF*(S+I))/(Cd+CW*(S+I+L)).

This is exactly the previous caloric map in real arithmetic. Preserve existing
mass/enthalpy closure against actual H_target=old actual enthalpy+credited heat,
not merely a circular target reconstructed from z. Keep source ledgers, domain
guards and exact-zero semantics. No arbitrary tolerance floor, state clamp,
physics change or alternative solver/fallback is authorized.

## Physically scaled history admission

Retain stored Wmax. For positive snow in both candidates, define
r*=min(Sa/Wa,Sb/Wb), xa=Wa*r*, xb=Wb*r*. Compare xa,xb with existing mass
absolute/relative admission tolerances. If either S is exactly zero, use xa=xb=0;
existing phase-mass and current-cover comparisons remain mandatory. Each operand
is bounded by its actual remaining snow mass. Report raw Wmax differences too.

Proof: the depletion curve's remaining mass at normalized fraction r is W*r;
over the shared reachable cover/depletion range, 0<=r<=r*, the maximum horizontal
remaining-mass displacement is |Wa-Wb|*r*=|xa-xb|. Current endpoint mass and cover
comparisons constrain the nonshared range. Subsequent accumulation uses current
snow and cover and recalibrates history. Direct ratios avoid inverse-cover
rounding near saturation. This is a changed numerical error norm, not a claim
that original raw-coordinate reference admission was preserved.

## Required focused evidence and frozen study

Test tiny heat increments, both phase boundaries, unequal-caloric snowfall,
independent closure and near-saturated current cover with materially different
future depletion curves. Preserve original failed source/trace and controls.
No claim of repaired chronology completion before execution.

Reference triangle (multiplier,cap): R0=(0.1,60s), R1=(0.01,60s), R2=(0.01,30s),
each on three original one-day fixtures and unchanged90day chronology. BOTH
R0-R1 and R1-R2 differences must be <=10% of each declared output panel; compare
candidates with R2. Candidates fixed1e4/1e5/1e6 ×60/300/900/3600s, declared
repetitions and complete support accounting. Do not retune after results.

If residual cover roundoff, reference failure or event ambiguity persists,
retain it unresolved and continue independent cells. Completion is not
production accuracy, event convergence or budget qualification. In-scope
numerical corrections need no additional owner decision; production adoption
is outside this recommendation.
