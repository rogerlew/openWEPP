# SC47 reducer implementation map

Static: science adviser `/root/cold_support_design` inspected the actual source;
root condenses and adopts its returned map under unchanged SC47. Not execution
or independent acceptance evidence. No new producer all-clock API is required.

## API and accumulation

Output public `reduce_native_daily_energy_v4(raw: &serde_json::Value) -> Result<EnergyAccountingV4, NativeDailySinkError>`.
Exact SC47 public types have Serialize, Deserialize, PartialEq, deny_unknown_fields.
Inputs: initial_state, final_state, cold_snow.initial_snow/final_snow/clocks[48],
diagnostics.hourly[24], diagnostics.wb14_partitions[24]. NEVER use advertised
energy_accounting, any serialized residual/scale, or authoritative summary totals
as balance operands. Writer invokes before inserting accounting; runner invokes
same pure reducer and compares advertised typed object. Independent v5 remains
separate scientific reconstruction.

Private leaf: owner Snow/Litter/Joint/Soil(i), pre_H, post_H, original signed
residual terms. Validate each leaf before accumulation:
`r=post_H-pre_H+sum(terms)`;
`scale=abs(post_H)+abs(pre_H)+sum(abs(each original term))`.
Use existing applicable thresholds and fixed source arithmetic order.

OwnerBook retains active epoch {start_H,last_H,terms} and completed epochs.
Append requires existing endpoint custody join, appends original terms, and
updates last_H. Never add prior residuals/scales. Close/open only actual owner
birth/disappearance/merge/retirement. Finish residual from sum(epoch.end-start)
plus original terms; scale from absolute epoch endpoints plus original term
magnitudes. Null means no owner interval/instantaneous transaction; zero H is
not absence. Positive-mass endpoint snowfall creates an instantaneous snow epoch even at zero H. A structural non-null exact-zero receipt creates no owner, just as null does; validate its zero material/enthalpy before treating it as structural zero.
Separate clock, hour and day books consume identical RAW leaves/terms.
Hour/day include later hydraulic transport; clock accounting does not.

System endpoints are lists of original owner H, not pre-netted scalars for
scales. Count joint H once. Validate internal pairs before cancellation and
retain original face magnitudes required by adopted scale convention.

## Ordinary ground and snow

Ground endpoints come from g.pre_state/post_state. Litter residual terms
(l=g.ledger; Hd=actual paired snow-to-litter drainage H):
`-l.q_sw,-l.q_lw,+l.sensible,+g.snow_contact_out,+g.top_litter_debit,
-l.liquid_energy_in,+l.liquid_energy_out,-l.ice_energy_in,+l.ice_energy_out,
-l.rain_energy_in,+l.drain_energy_out,-Hd`.
Do not double-count vapor_energy aggregates; validate them against phase terms.
Soil i residual is delta_H+incoming_credit+outgoing_debit; incoming is
top_soil_credit at i=0, else internal_receiver_credits[i-1]; outgoing is
internal_owner_debits[i] at i<9, else0. Strict ten states/nine faces and pairs.

Cold snow endpoints pre_snow.H→post_snow.H; terms
`-vapor_in,+vapor_out,-sw,-lw,-sensible_in,-contact_in,-endpoint_H`.
Endpoint appears once. Pair contact with ground. Absent snow requires zero
exchange; a zero-filled flux object alone does not create a snow owner.

Phase mapping follows v3_snow_terms (~1829), preserving FOUR separate vapors:
`-frost_vapor_in,+sublimation_vapor_out,-condensation_vapor_in,+evaporation_vapor_out,
-snow_sw,-snow_lw,-snow_sensible,-litter_to_snow,+drainage_H,-endpoint_H`.
Ground Hd=phase.litter_drainage.H, paired with integrals.drainage_H; null requires
zero integrated drainage. phase_heat and Lf*melt are not extra energy inputs.
Retain onset/material/duration checks. Phase transition does not change energy
owner; existing integrated ground ledger is valid across unchanged litter/soil
ownership without inventing intermediate ground states.

Cold_v2 and phase_v3 dispatch: append ground/snow leaves and actual system
endpoints; system external terms are original snow/litter radiation/sensible,
all vapor phases, rain, ground drain and endpoint snowfall. Exclude validated
paired contact, inward snow drainage and conduction. Finish clock; retain raw
leaves for hour/day.

## Common chronology

1. Prefix: ordinary prefix_ground with Hd=0. Snow pre.snow→contact_snow using
   prefix_snow cold signs WITHOUT endpoint. Validate contact pairs/joins.
2. Projection: Q=projection.litter_to_snow_heat; D=projection.meltwater_H;
   Hs0=contact_snow.H; Hl0=prefix_ground.post_state.litter.H;
   Hs1=Hs0+Q-D; Hl1=Hl0-Q+D. Append snow Hs0→Hs1 terms[-Q,+D],
   litter Hl0→Hl1 terms[+Q,-D]. Soil unchanged. Retain actual canonical
   projector/material checks; these identities alone do not prove validity.
3. Merge: close separate snow/litter epochs. Transfer exact identity,
   kind merge_surface, elapsed=prefix_elapsed_s;
   r=event.H-Hs1-Hl1; scale=abs(event.H)+abs(Hs1)+abs(Hl1).
   Open joint at event.H. Never external energy.
4. Joint event.H→post.H terms from integrals, individually:
   `-snow_sw,-snow_lw,-litter_sw,-litter_lw,-sensible,+soil_top_debit,
   -ice_vapor_in,+ice_vapor_out,-liquid_vapor_in,+liquid_vapor_out,
   -litter_ice_vapor_in,+litter_ice_vapor_out`.
   Soils use common_ground. Require common_contact=0, energy_owner tags,
   integral/ground face equality. NO melt/drain/projection/constituent partition.
5. Retirement: exact post.snow_ice=0, unchanged material/soil.
   receiver_H=common_ground.post_state.litter.H; kind retire_joint;
   elapsed=prefix_elapsed_s+common_elapsed_s;
   r=receiver_H-post.H; scale=abs(receiver_H)+abs(post.H).
   Close joint/open litter at receiver_H.
6. Bare if present: ordinary ground Hd=0, exact common prestate and duration.
   Otherwise require zero remainder and common-to-whole-clock endpoint join.
7. Endpoint snow AFTER elapsed segments: null or a validated structural
   non-null zero receipt creates no owner; positive-mass receipt creates supplied
   snow H and instantaneous arrival leaf, including when that H is zero. No effect
   on earlier exhaustion. System initial stores are separate snow/litter/soil;
   final stores ordinary litter/soil plus endpoint snow. External terms are
   original prefix+joint+bare+endpoint, NOT whole common-ground legacy ledger.

## Hydraulic and plant bridge after each second clock

Clock2h+1 whole ground.post_state is thermal post; hourly[h].post_state is
transported post. Validate hour pre against first clock pre and both clock
joins. Read hourly.edges with existing tagged grammar/lineage/pair validation.
Append soil transport leaves thermal→transported:

| Edge | Soil residual terms | System external term |
|---|---|---|
| external_ingress | receiver -receiver_credit_H | -receiver_credit_H |
| external_egress (Plant included) | donor +donor_debit_H | +donor_debit_H |
| internal | donor +debit_H; receiver -credit_H | none after pairing |

Existing external_egress grammar REQUIRES receiver_credit absent. Donor debit is the sole numeric and system export term; Plant label fields are assertions only, never another numeric operand. Reject a present receiver credit rather than accepting or netting it. Existing runner helpers: fold_v3_raw_ground_edge_sides (~5017),
fold_v3_raw_ground_edge (~5066), validate_v3_raw_ground_transport_soil (~5115).
Litter H unchanged across this bridge; soil phase changes conserve H.
Check edge ingress against wb14_partitions[h].ingress_H and preserve all WB14
partition checks. Partition summaries are not additional transfers. A thermal
drain followed by soil ingress retains both actual transactions.
Transport post joins next-hour first pre; final transport post equals root
final_state. Root initial equals first ground pre. Never append transport to
a clock balance whose raw record ends before transport.

## Integration

Implement exact types+reducer first with actual raw/poison tests. V4 renderer
prepares raw clock/hour/material objects without legacy ordinary ENERGY closure;
retain material/cardinality/receipt/transport checks. Replace V4 old constituent
snow-energy and combined-energy paths with material-only variants, leaving
V1–V3 helpers/arithmetic unchanged. Compute accounting before accepting V4.

Reader retains projector/state/material/joins/segment checks; replace its V4
validate_v3_raw_ground_daily call with material/receipt/transport admission plus
reducer and typed advertised-object comparison. V3 footer stays four-axis;
V4 uses three material axes plus owner energy. Direct typed joint/composite
receipts require equivalent complete retained segment proof, with no later
ordinary-energy check spanning joint ownership.

Hourly energy_scope is ONLY on V4 diagnostics.hourly; common grounds use
energy_owner. No extra energy_scope belongs on common_node.


## Same-review correction: Direct admission precedes publication

The public output wrapper is not sufficient admission. Direct commits inventory
before rendering; the complete owner/soil/system proof MUST execute before
clock/hour/day mutation. Place canonical primitives in a dependency-safe shared
or orchestrator-owned module, with the output API as wrapper, OR implement the
complete typed Direct proof and parity-test it against the public raw reducer.
Do not maintain unconstrained duplicate sign tables. Normalize typed internal
records and wire records into shared energy primitives where practical.
Retain exact owner-scope/immutable segment custody through receipt aggregation
and restart. Failed leaf, owner, soil, system or transfer proof must reject the
Direct candidate before mutation, independently of whether a writer is invoked.
Root accepts these three corrections from independent reviewer /root/correctness;
same-review verification of this corrected map and actual implementation follows.


## Premeasurement system-scale interpretation

System scale retains both original sides of physical internal face/contact
transactions before cancellation, including the actual zero-duration projection
heat and meltwater enthalpy pairs. It also includes original system boundary
owner-store magnitudes and external physical terms. Merge/retirement are
ownership transformations, not additional physical heat operands: their
original H magnitudes are checked in their separate transfer balance scales
and are not added again to system physical terms. Owner books still retain
their disjoint epoch endpoints. This follows the accepted proposal's true
system endpoints and gross physical terms and the adviser's SystemBook; root
records it before new output measurement for common implementation/audit scope.
Same-review verification remains part of the completed implementation/audit.
