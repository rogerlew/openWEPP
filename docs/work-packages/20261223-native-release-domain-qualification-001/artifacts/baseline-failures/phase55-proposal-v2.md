# Phase55 prospective canonical patch — resolved litter phase

Status: untracked proposal only; not adopted authority or production permission.

## Gap and amendment locations

At base `819d90cea291a38659eff50022deb0d0ca3eed24`, frozen ordinary-V2 refreeze
input `685663645a80f6441a2d3c3b5422ef0da32109d1d3d4eea24bb192b6814d6959`
failed `NG-E-003 resolved litter phase`. `Clock::ground` calls
`litter_inverse(H_l,M_l,0,...)` but rejects ice and wet-cold litter (resolved
`solver.rs:756–775`) before the V4 common node. It was a rejected RK trial, so
it establishes no event time or accepted phase state.

Add Revision55 after Revision54 in `SC-NATIVEGROUND-001`; amend general litter
law lines164–190/227–264/380–386, Revision40 lines2175–2269, Revision45
lines2565–2767, and V4/restart lines2768–3159. Scope is plant-free,
one-volume GenericCold V2 with ten thawed layers. V1–V4 bytes are unchanged;
no live common persistence or cold-two-volume response is included.

## Actual state, rate and ledger amendment

Every stage has actual `(M,W,I,H,T)` with `M=W+I`, derived only by
`litter_inverse(H,M,0,parameters)`. Capacity, finiteness, inverse equality and
nonnegative phases are checked before rates. With actual cover `f`, existing
outward-positive litter vapor `E_l,E_i`, snow-to-litter liquid drainage `D`,
and existing signed surface terms, define inward:

```
q_l=-(1-f)E_l; q_i=-(1-f)E_i; a=q_l+q_i+D
P=R_l+S_l-Qcontact-G0+q_l*hvl+q_i*hvi+Lf*D
```

Integrate `dM/dt=a`, `dH/dt=P`, then invert `(H,M)`; no extra latent source is
allowed. With `b=q_l+D`, diagnostic `r=dW/dt-b` is `-b` cold,
`P/Lf-b` plateau and `q_i` warm. Record `melt=max(r,0)` and
`freeze=max(-r,0)` independently with the same RK weights. Every coarse/full
and two-half ledger carries four gross liquid/ice vapor in/out masses, four
donor-energy magnitudes, gross melt/freeze, `D/LfD`, signed
SW/LW/sensible/contact/G0, soil faces and actual endpoints. Fine acceptance
independently closes:

```
ΔW-∫(q_l+D)dt-melt+freeze=0
ΔI-∫q_i dt+melt-freeze=0
ΔH-∫P dt=0
```

Rejected trials mint no time, receipt, state or phase/history total.

## Event chart and controller

The existing RK4 full-versus-two-half controller, CFL, cap, progress, shared
rejection budget, ownerwise LTE and closure remain sole authority. `g_c` owns
the H chart; `g_w` owns the coupled `(H,M)` chart, and the other state is
independently reconstructed by the stage inverse. From immutable accepted
prefix, compete in exact tie order `(clock_end,snow_phase,suspension,capacity,
g_c,g_w)`. At **every** RK stage require a finite nonzero derivative directed
toward its selected surface (`P` for `g_c`, `P-Lf*a` for `g_w`), then use
`g(x)=g_a(1-x)`, `dt/dx=-g_a/dot_g`. `k1..k3` use incoming chart; `k4` is its
analytic incoming terminal limit. Full/two-half compare all state and gross
operands, with independent time subdivision within `1e-6 s`. Outgoing/tangent
surfaces create no event. Rejected proposals provide identities only;
localization replays immutable prefix. No snap, fallback or beyond-forcing time.

## Cold zero-time contact correction

For accepted resolved-to-common contact, apply exactly one zero-time joint
inverse. Given projected `(S',T')`, old resolved snow enthalpy `Hs`, joint
enthalpy `Hjoint`, and projector melt `m`:

```
Hs'=2100*S'*(T'-Tf); Q_l_to_s=Hs'-Hs+Lf*m; Hl'=Hjoint-Hs'
```

This replaces plateau-only `Lf*m-Hs`, which is wrong when the receiver is
newly cold. It is a zero-time contact record, not common-node duration.
Common-node thereafter retains existing litter-first freeze/no-snow-fabrication.

## Closed V7 and restart-v3 plan

`NativeDailySinkV7={schema:"openwepp.native-daily-sink",version:7,
origin:"plant_free_resolved_litter_phase_v7",sink_id:SinkId,binding:Binding,
identity:DayIdentity,requests:[Request;24],rain_receipts:[Receipt;24],
initial_state:ColumnState,final_state:ColumnState,authoritative:Authoritative,
diagnostics:DiagnosticsV4,residuals:MaterialResidualsV4,
plant_free:PlantFreeDay,cold_snow:ResolvedLitterColdSnowV7,
resolved_litter_phase:ResolvedLitterPhaseV7,
common_node_continuation:CommonNodeContinuationV4|null}`. Header-first dispatch
retains exact V1--V6 parser/render bytes; V5/V6 remain live vegetated branches.
V7 rejects non-plant-free origin. V7 with no common clock has null continuation
and no common metadata; with common clocks it carries complete V4 continuation.
`ResolvedLitterColdSnowV7={control:"ASSUMED_FOR_EXECUTION",raw_basis_sha256:
string,initial_snow:PhaseSnowStateV3|null,final_snow:PhaseSnowStateV3|null,
initial_cover:Cover,final_cover:Cover,clocks:[ClockV7;48],
snow_residuals:MaterialResidualsV4,combined_residuals:MaterialResidualsV4}`.

`ResolvedLitterPhaseV7={segments:[ResolvedLitterSegmentV7;N]}`. N is exactly
the ordered positive-duration resolved partition emitted by accepted controller
events, not a 48 cap: a clock may have multiple intervals. Admission derives N
from the 48-clock accepted event grammar and rejects ungrammatical count, gap,
duplicate, nonpositive duration, non-bit-identical join or common/bare overlap.

`ResolvedLitterSegmentV7={identity:ClockIdentity,start_elapsed_s:f64,
end_elapsed_s:f64,kind:"cold"|"warming"|"draining",start_litter:LitterStateV7,
end_litter:LitterStateV7,start_soil:[SoilStateV7;10],end_soil:[SoilStateV7;10],
liquid_vapor_in_kg_m2:f64,liquid_vapor_out_kg_m2:f64,ice_vapor_in_kg_m2:f64,
ice_vapor_out_kg_m2:f64,liquid_vapor_in_energy_j_m2:f64,
liquid_vapor_out_energy_j_m2:f64,ice_vapor_in_energy_j_m2:f64,
ice_vapor_out_energy_j_m2:f64,gross_melt_kg_m2:f64,gross_freeze_kg_m2:f64,
drainage_kg_m2:f64,drainage_energy_j_m2:f64,sw_j_m2:f64,lw_j_m2:f64,
sensible_j_m2:f64,contact_j_m2:f64,soil_top_j_m2:f64,
soil_faces_j_m2:[f64;10],boundaries:[CaloricBoundaryV7;0..2],
pre_cover:Cover,post_cover:Cover}`. `LitterStateV7` and `SoilStateV7` each
have `{total_kg_m2,liquid_kg_m2,ice_kg_m2,enthalpy_j_m2,temperature_k:f64}`.
Four vapor masses are nonnegative gross direction quantities; their four energy
fields are signed donor-energy operands, whose abs values alone enter scales.
`CaloricBoundaryV7={kind:"liquid_exhaustion"|"ice_exhaustion"|"capacity"|
"snow_phase"|"suspension"|"clock_end",elapsed_s:f64,direction:"entering"|
"leaving"}`. Validation recomputes signs, inverse/soil joins, equations,
vapor totals and owner/day closure from uncancelled fields.

`RestartV3={schema:"openwepp.supplied-native-v2-restart",version:3,
run_id:u64,hillslope_id:u32,lane_id:u32,binding:Binding,runfile_sha256:string,
supplied_sha256:string,committed_day_ordinal:u64,committed_day_interval_id:u64,
committed_sink_sha256:string,committed_sink_version:7,consumer_checkpoint:bytes,
resolved_litter_segments_sha256:string,retired_common_metadata:
RetiredCommonMetadataV3|null,clock_cursor:u64}`. Metadata is null iff no V7
common clock; else `RetiredCommonMetadataV3={v4_basis:BasisV4,
common_node:CommonNodeStateV4,event_clock_ids:[ClockIdentity;1..48],
clock_cursor:u64}`. Restore authenticates sink before V3 header dispatch and
canonical reserialization, then validates origin/version/digest, segment
digest/count/order and every common metadata/cursor field before installation.
V1/V2 stay exact and reject V7; V3 rejects non-V7, old-field injection,
unknown fields and foreign schema. Different-schema vegetated checkpoint v3 is
unaffected.

## First milestone and sequence

1. Contract-derived constant-rate chart test: `P=-p`, zero vapor/drain,
`H0=Lf*M+eps` reaches warm→plateau at absolute `eps/p`, then plateau→cold at
absolute `(eps+Lf*M)/p` (plateau duration `Lf*M/p`); cover reverse, earlier
clock and exact endpoint. This is the first functional milestone, not
production permission or the frozen refreeze case.
2. Add phase-aware ledger/state and immutable-prefix localizer, then contact
correction; add V7/restart-v3 and poison/restart tests.
3. Run unchanged refreeze input once only after adoption; stop first unsupported
boundary. CLI/worker/reconstruction qualification follows independent review.

Required publication poisons reject atomically before mutation: V7 downgrade to
restart V1/V2; V1/V2 field injection masquerading as V7; any changed V5/V6
bytes; forged segment count/order/clock/energy sign; stale or foreign sink
digest; and late-publication failure/retry. The last proves one permitted retry
preserves committed prefix bytes and completed replay remains refused.

Estimated solver 2–4h plus publication/qualification 2–4h; feasibility within
this release window is uncertain. No implementation before design review and
principal adoption.
