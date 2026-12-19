# Adopted bounded native WCF clarification

Adopted static authority, 2026-12-19, after independent correctness and QA
review. Runtime/source qualification remains HOLD.
This clarifies NG50/NP24 using existing NativePmetHydraulicAvailability; it adds
no frost-front law, forcing law, or physical water normalization.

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

Add `residual_reference_m:nn` and `liquid_projection_residual_m:number` to the
closed `WcfCellV5` grammar. `residual_reference_m` is R0, separately qualified
from `residual_theta=Ra/dz`. Retain
`liquid_projection_residual_m=contribution-L0`; this signed binary64 diagnostic
is not a water flux or a correction to native state. Require exact replay of
the displayed primitives, finite results, and the existing physical mass bound
`abs(1000*residual)<=1e-9+1e-8*(abs(1000*contribution)+abs(W))`.
Do not require impossible bitwise division/multiplication round-trip equality
to L0 and never modify water to force it. Independent evidence reconstructs W
from `pre_native`, R0 from the qualified input, all cell operations and WCF.
Replace NP24's conflicting instruction to retain an actual evolved frozen depth
with this phase-based projection and actual-ice retention requirement.

The existing adapter's `anchored_residual_m`/`capped_residual_m` return R0 where
its scratch representation requires Ra. Correct that implementation mismatch;
retain R0 independently for plant thresholds. This is recovery of existing
native availability authority, not a newly selected solver or fallback.
Required focused cases: below/equal/above R0, positive ice with positive liquid,
zero liquid with ice, stale packet water, changed source geometry, nonfinite
intermediate rejection, and no water mutation by projection. Reject a retained
diagnostic whose IEEE bits differ from displayed replay, including a signed-zero
substitution. A legitimately recomputed signed zero remains valid; never force
positive zero or round-trip equality.
