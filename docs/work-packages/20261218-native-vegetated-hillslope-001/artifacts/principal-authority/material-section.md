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
