# V4 energy ownership: closed proposal

Scientific adviser `/root/cold_support_design`; principal adopts for independent
authority review. Static design only, not qualification. This changes unreleased
V4 accounting, not solver states, forcing, tolerances or V1/V2/V3 behavior.

## Internal custody

Use typed `SeparateLitter`, `JointSurface`, `CompositeSurfaceEpochs` energy
accounting. Separate receipts retain ordinary closure. Joint receipts require
matching common-node endpoints, integrals and soil records. Composite receipts
require ordered constituent records. Neither can be admitted from aggregate
scalars alone. Preserve scope through hourly aggregation and Direct retention;
existing common-node records remain primary custody, not a second mutable
trajectory. Missing custody is typed failure, never a skipped energy check.

Positive-duration common `snow_contact_out` is zero. Preserve literal litter
radiation/sensible/vapor, material labels, faces, soil phase and inward snow
melt labels. `Lf*melt` is internal to joint energy, not external input. Snow
external energy remains in CommonNodeIntegrals. Genuine zero-duration contact
projection heat/meltwater remains separately recorded. Whole-clock contact
sums only resolved contact and that genuine instantaneous projection.

## Closed wire schema

Every listed field required; all objects deny unknown fields. `number` is finite
binary64, scales nonnegative. Existing ClockIdentity is unchanged. Balance
numbers are assertions independently recomputed from raw fields.

```
EnergyBalanceV4 = {residual_j_m2:number, scale_j_m2:number}
OwnerEnergyBalancesV4 = {
  snow:EnergyBalanceV4|null,
  litter:EnergyBalanceV4|null,
  joint_surface:EnergyBalanceV4|null,
  soil:[EnergyBalanceV4;10],
  system:EnergyBalanceV4
}
ClockEnergyBalancesV4 = {identity:ClockIdentity, balances:OwnerEnergyBalancesV4}
EnergyOwnershipTransferV4 = {
  identity:ClockIdentity,
  kind:"merge_surface"|"retire_joint",
  elapsed_s:number,
  balance:EnergyBalanceV4
}
EnergyAccountingV4 = {
  scope:"snow_litter_soil_owner_epochs",
  clocks:[ClockEnergyBalancesV4;48],
  ownership_transfers:[EnergyOwnershipTransferV4;2..96],
  daily:OwnerEnergyBalancesV4
}
MaterialResidualsV4 = {
  mass_kg_m2:number, liquid_kg_m2:number, ice_kg_m2:number,
  mass_scale_kg_m2:number, liquid_scale_kg_m2:number, ice_scale_kg_m2:number
}
```

Add required V4 root `energy_accounting:EnergyAccountingV4`. Exactly two
ownership transfers per common clock, in clock order and merge-before-retire
order. Existing bounded path exhausts within every admitted common clock; no
surviving joint owner across a clock/day is authorized.

V4-only `residuals`, `cold_snow.snow_residuals`, and
`cold_snow.combined_residuals` become MaterialResidualsV4: remove their energy
residual/scale fields, preserve all material meanings. Keep and independently
recompute existing common_node_continuation bounded joint summary.

Only these two common-clock ground objects gain required fields:

```
common_node.common_ground.energy_owner = "joint_surface"
common_node.ground.energy_owner = "composite_surface_epochs"
```

Prefix and bare ground shapes remain ordinary. Existing cold_v2 and phase_v3
payload shapes remain unchanged. V4 hourly diagnostics gain required
`energy_scope:"separate_litter"|"composite_surface_epochs"`, composite iff
either associated half-hour clock is common-node. Existing chronology binds
hour to clocks. Authoritative physical totals retain literal meanings: do not
insert snow radiation/vapor under litter names to force closure.

## Deterministic source mapping

Energy accounting clock entry k has exactly cold_snow.clocks[k]'s identity.
Clock kind determines source fields and signs; no arbitrary paths or generic
reference graph is introduced.

- cold_v2: separate snow/litter, ten soil owners, endpoint material, system.
- phase_v3: existing resolved/phase segments and joins, distinct melt,
  evaporation and drainage, separate snow/litter, ten soils, system.
- common_node_v4: resolved prefix, contact projection, merge, joint segment,
  retirement, optional bare remainder, endpoint material, ten soils, system.

Null means no interval or instantaneous transaction for that owner in scope,
never unchecked or zero residual. Active zero-energy owners have a balance.
Derive presence from raw records. Snow/litter balances cover separately owned
epochs only; no diagnostic partition of joint H. Multiple disjoint epochs fold
their raw endpoints/operands. Every constituent segment must pass before an
aggregate can pass; opposite segment errors cannot cancel into acceptance.

## Physical equations and transformations

Separate owners retain canonical equations. The actual zero-duration projector
must independently satisfy

```
dHs - Q_litter_to_snow + H_meltwater_to_litter = 0
dHl + Q_litter_to_snow - H_meltwater_to_litter = 0
```

with material/phase checks and unchanged soil. These are checks of separately
recorded projection operands, not equations to invent missing heat.

Merge transfer elapsed_s=prefix_elapsed_s. Projected donor energies are

```
Hs_projected = contact_snow.H + projection.heat - projection.meltwater_H
Hl_projected = prefix_ground.post_state.litter.H
               - projection.heat + projection.meltwater_H
r_merge = event.H_joint - Hs_projected - Hl_projected
s_merge = abs(event.H_joint)+abs(Hs_projected)+abs(Hl_projected)
```

Check donors against the canonical projector. Projection precedes merge at the
same timestamp. No extra time/physical transfer occurs.

Joint energy:

```
r_joint = dH_joint - snow_SW - snow_LW - litter_SW - litter_LW
          - sensible_in + soil_top_debit
          - ice_vapor_in_H + ice_vapor_out_H
          - liquid_vapor_in_H + liquid_vapor_out_H
          - litter_ice_vapor_in_H + litter_ice_vapor_out_H
```

No common contact or external melt/drainage term. Separate snow/litter material
labels still balance. Soil i uses dHi - incoming_downward_face + outgoing_face.

Retirement elapsed_s=prefix_elapsed_s+common_elapsed_s; require exact S=0.
The receiving litter is common_ground.post_state, also bare.pre_state if bare
exists:

```
r_retire = common_ground.post_state.litter.H - post.H_joint
s_retire = abs(common_ground.post_state.litter.H)+abs(post.H_joint)
```

Require unchanged material labels/soil. No repeated heat, meltwater, latent or
cold-content receipt. Bare remainder uses ordinary equations.

## Clock/day/two-day folds

Validate each segment and transformation, exact copied-state joins, then
telescope contiguous same-owner intervals. Fold disjoint epochs from original
boundary stores and gross physical terms, not previously calculated residuals.
Ownership birth/death is not external physical flux. System closure uses true
snow+litter+soil endpoints and external physical terms, counting joint H once;
validate internal pairs and ownership transformations before cancellation.

Each scale sums absolute values of each endpoint and original operand before
directional terms are netted, including every relevant face side. Preserve
adopted tolerances. Two-day verification uses both days' raw records/boundary
joins; no new serialized period engine is required.

## Required propagation

- resolved.rs generic_common_node_receipt: remove inferred contact, mark joint
  scope; preserve actual projection receipt.
- native_ground.rs receipt add/hourly completion: retain scope/ordered custody;
  joint-containing hours validate complete constituent epochs before commit.
- direct_runtime/00_core_frames.rs validate_v2_custody and
  reconstruct_daily_closure: retain material checks; route V4 energy through
  complete owner/soil/system equations, never old residual plus correction.
- native_daily_sink.rs V4: do not first enforce V3 ordinary energy closure;
  share preparation helpers, retain V1–V3 byte/math paths, emit V4 material
  residuals and new energy accounting. Remove fictitious common snow-energy
  equation from V4 snow residuals.
- supplied_native_publication.rs: strict new schema, common contact=0, direct
  raw joint/epoch validation; genuine component sums; replace V3 daily energy
  reuse with V4 owner proof, retaining valid material/identity/face checks.
- Restart: scope and epoch custody bind immutable clocks/segments; reject
  missing, reordered, mismatched or duplicate transformations before mutation.

Audit every ordinary thermal_closure caller. A boolean suppressing energy
checks is not a valid replacement. Implement producer→Direct→writer→reader
together, with the complete alternative proof active before removing old checks.

## Proposed canonical scope statement

EnergyAccountingV4 is authoritative V4 energy admission/publication. Fixed
source mapping follows clock variants and segment custody. Reported balances
do not replace raw reconstruction. Every separate segment, projector, joint
segment, ownership transform, soil owner and complete system must pass before
clock/hour/day admission. V4 material residual objects carry no energy residual.
No ordinary litter-energy equation spans a joint epoch; no inferred continuous
contact, correction scalar, or conservation omission is permitted. Missing or
mismatched custody is typed atomic failure. Only unreleased V4 and associated
internal admission change; V1/V2/V3 schema, numerical order and bytes remain.

## Acceptance

Independent authority review before transcription/implementation. Actual
producer→Direct→writer→reader controls and mutations: nonzero common contact,
projection, missing/duplicate merge/retirement, altered joint H, dropped incoming
vapor, common melt as external, mismatched scope/hour custody, opposite owner
or segment errors cancelling globally. Each fails before publication. Retain
unchanged R5 states/forcing, independent day/two-day proof, V4 restart, full
regression and strict lint. Two independent reviewers; no author self-acceptance.
