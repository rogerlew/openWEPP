# Complete independent owner-period reconstruction

Scientific adviser `/root/cold_support_design`, 2026-12-18; principal adopted
for implementation. Static source/schema inspection only, no acceptance claim.
Canonical SC-NATIVEGROUND-001 revision46 remains authority. This is the
implementation map for a replacement proof, not an extension of the invalid
residual-summing wrappers.

## Critical raw normalization

`extract_r11_owner_operands.py` calculates wet vapor but its gross output omits
completed wet-ColdComplete terms and emits remainder-only phase litter vapor.
Some extracted water endpoints are null. Use the retained R16 RAW owner vectors
as primary evidence, cross-check extracted fields where present. Never treat
null as zero or carry missing water forward without a source equation.

One record per continuous segment or instantaneous transaction must retain:
arm, clock, segment, start/end time, source hash/JSON pointer and tile-area basis;
pre/post snow ice/liquid/H, litter M/W/I/H, optional joint S/B/W/I/H,
all ten soil M/W/I/H, cover/history; every separately named directional vapor
mass/energy, radiation/sensible, material endpoint, melt/freeze/drainage,
contact heat, face transfer and ownership transformation. Missing required
operands fail schema. Structural zeros require explicit source-regime reasons.
Residuals are outputs, never higher-level proof inputs. Preserve signed and
absolute operand lists.

## Source field map

- Prefix0–9: `rows_by_producer_profile_arm[arm]`, accepted traces
  `state_pre_j_m2`, `state_mid_j_m2`, `state_post_j_m2` contain litter H then
  ten soil H. Integrate `fine_first_operands`/`fine_second_operands` rates over
  `duration_s/2`; `interfaces_downward_w_m2[0:10]` are the faces.
  `fine_*_external_components` are already integrated despite rate-like names;
  independently verify them against rates times half duration.
  Top-level `arrival.mass_kg_m2`/`enthalpy_j_m2` acts only at clock9 right end.
  Row endpoint mass/H are resulting snow stores, not arbitrary external fluxes.
- R16 RAW `arms[arm].rows`: pre/post absolute snow mass and H; retain endpoint
  receipt separately. `full_clock_closure.post_state` slots:2 litter H;
  3:13 soil H;13/14 frost/sublimation mass;15/16 their energy;17/18 snow/litter
  LW;19/20 snow/litter sensible inward;21 litter-to-snow heat;22:32 faces;
  33/34 snow/litter SW.
- Phase extras:35/36 snow liquid condensation/evaporation;37 snow melt;
  38 drainage to litter;39/40 snow liquid vapor H;41 final litter water;
  42:46 remainder litter condensation/evaporation and their energies.
- Wet ColdComplete: `owner_wet_vectors.initial_wet/final_wet` slot35 litter
  water; differences36:40 are litter condensation/evaporation and energies.
- Phase wet prefix: `prefix_wet[36:40]-initial_wet[36:40]` PLUS remainder42:46;
  initial water is initial_wet35, final is phase41.
- Clock52 event: corrected R16 event JSON `[arm].event_state` uses same
  cold/wet mapping, including H2, soil3:13, contact21, faces22:32, water35,
  wet vapor36:40. Bind counter origins to source initialization. Snow mass is
  `base_ice_mass_kg_m2+event_state[0]`, compare threshold; H is1.
  **Do not use event.litter_column as threshold endpoint**: its H is stale
  59225.21683796211 versus actual event_state2=51213.65803229391 in arm10.
- Projection seeds: melt, signed contact heat, meltwater enthalpy, before/after
  stores in `contact-r16-independent-seeds.json`.
- R20 row52: common_pre_state, s0_state, state, common_ledger, bare_ledger.
  Later rows state/ledger. States s,b,w,i,h,soil_h. Directional fields
  ice_in/out, liquid_in/out, litter_ice_in/out and all corresponding `_h`.
  Retain incoming as well as outgoing terms. Radiation/sensible constituents:
  snow_sw,snow_lw,litter_sw,litter_lw,covered_sensible,bare_sensible;
  rs,rl,sensible are redundant aggregates, not extra inputs.
  soil_faces[0:10], soil_debit=face0, soil_credit=-face0.
  Common melt/drainage is internal snow→litter; ordinary bare melt/freeze is
  litter phase conversion, and this retained bare method has zero drainage.

## Equations (post minus pre is delta)

Separate snow:

```
rI = dI - arrival_ice - frost + sublimation + snow_melt
rW = dW - arrival_liquid - snow_melt - snow_condensation
     + snow_evaporation + snow_to_litter_drain
rH = dH - arrival_H - SW - LW - sensible_in - contact_to_snow
     - frost_H + sublimation_H - condensation_H + evaporation_H + drain_H
```

Snow liquid is immediately drained, but its zero retained store does not remove
the liquid equation: melted water may evaporate, so melt is not drainage.
Check raw drainage H against Lf*drainage before mapping the transfer.

Separate litter:

```
rW = dW - liquid_vapor_in + liquid_vapor_out - incoming_liquid
     + outgoing_liquid - litter_melt + litter_freeze
rI = dI - ice_vapor_in + ice_vapor_out - incoming_ice
     + outgoing_ice + litter_melt - litter_freeze
rH = dH - SW - LW - sensible_in + contact_to_snow + top_face
     - incoming_material_H + outgoing_material_H
     - liquid_vapor_in_H + liquid_vapor_out_H - ice_vapor_in_H + ice_vapor_out_H
```

Prefix sensible is OUTWARD, so its residual sign is positive. Incoming liquid
includes snow drainage once.

Soil i, downward F_i entering, bottom F_10=0:

```
rH_i = dH_i - F_i + F_(i+1)
rM_i = dM_i                         (prove hydraulic no-flow)
rW_i = dW_i - melt_i + freeze_i
rI_i = dI_i + melt_i - freeze_i
```

Use input-derived fixed masses and independent phase projection. Zero gross
soil phase totals require source-enforced all-stage warm restriction, not just
warm clock endpoints; otherwise report missing proof rather than invent zero.

Common joint time:

```
rS = dS - ice_in + ice_out + snow_melt
rW = dW - liquid_in + liquid_out - snow_melt + litter_freeze
rI = dI - litter_ice_in + litter_ice_out - litter_freeze
rJointH = dH - snow_SW - snow_LW - litter_SW - litter_LW
          - covered_sensible - bare_sensible + soil_debit
          - ice_in_h + ice_out_h - liquid_in_h + liquid_out_h
          - litter_ice_in_h + litter_ice_out_h
```

Check B=W+I, common drainage=melt and drainage_h=Lf*drainage. Do not subtract
common drainage from joint mass/H. Bare uses ordinary litter equations, all
directional litter vapor, litter melt/freeze and no snow contact.

## Clock52 order and period telescoping

1. Clock51 endpoint→actual resolved contact, separate owners and ten soils,
   all event-vector gross terms including contact heat/faces.
2. Zero-duration canonical projection from actual contact stores and input
   dry capacity. For this melting case dS=-m, dW_l=+m,
   dH_s=Qcontact-Lf*m, dH_l=-Qcontact+Lf*m; unchanged soil. Retain both heat
   operands and signed snow cold H. General projection freeze remains explicit.
3. Projected joint→s0_state with joint equations.
4. Zero-duration retirement: H_l:=H_joint, M=B,W=w,I=i, exactS0, unchanged
   soil and no new physical heat/melt receipt.
5. Bare remainder→row52 state.
6. Right-endpoint material/hydraulic receipt exactly once, including checked
   structural zero when absent.

Durations prefix+common+bare=1800s. Respect source origin of s0_elapsed_s; do
not mistake a clock-relative coordinate for a segment duration.

For day1/day2/two-day, fold START/END STORES and original signed gross operands
for every owner epoch, not precomputed residuals. Explicit ownership ingress/
egress connects separate, joint and retired litter energies; it is not external
physics. All ten soil owners persist, each interface pair retained. Whole-system
external closure comes only after internal pairs/ownership checks.
Gross scales sum absolute values of EACH endpoint and operand, never abs(net).
Keep mass1e-9kg/m², energy1e-6J/m², time1e-6s unchanged.
Check exact0..95 chronology, all segment joins, unique projection/retirement,
contiguous time and copied state identities. No repair to force a join.
Retain R16 actual history; D52=projection melt+common drainage once. Prove
next-clock carry/reset from zero snow/no new arrival. Prefix history derived
from actual inputs/recurrence must be labeled derived, not observed.

## Same-validator poison paths

One normalizer/validator with injectable raw paths: prefix rate/integral,
duration/area/arrival; R16 wet-prefix vapor/final water/missing vectors;
event contact heat/face/projection melt/heat/duplicate projection;
R20 incoming vapor/common drainage as external/missing retirement/brokenS0join;
opposite owner energy and directional vapor changes preserving net;
swapped/deleted face/day-boundary mismatch/reordered clock/staleDprev.
Each poison undergoes full reconstruction. A sign-negated copy of a single
face is algebraic consistency, not independently recorded two-sided custody;
report any such limitation accurately.

## Native test clarification

The supplied enormous-H binary64 example alone does not prove an in-envelope
production defect. Under conductive CFL, warm-soil Euler weights are
nonnegative; deeper soil cannot be FIRST to crossTf, and warm litter plus warm
soil cannot cause soil freezing before another branch departure.
Use physically initialized frozen litter272K, topsoilTf+delta, remainingsoilTf,
interior ice deadband humidity, and h within actual thermal/conductive ceiling.
Choose delta<h*Ktop*(Tf-272)/Ctop and verify rates predict crossing. Exercise
actual elementary/fine/localizer, both half placements, no state projection.
Deeper freezing belongs after admitted topsoil cold transition on existing
cold-soil route, not a fabricated selected-piece endpoint.
