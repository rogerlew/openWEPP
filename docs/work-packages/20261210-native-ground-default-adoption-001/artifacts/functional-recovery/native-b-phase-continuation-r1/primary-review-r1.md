# Ordinary phase-continuation authority primary review R1

Static authority review only. I did not edit authority or production source, run Cargo, or execute a trajectory. I reviewed the worktree diff against `10a760b20`, SC-NATIVEGROUND-001 revisions 22–23 and 36–39, SC-SNOWCOVER-001 source/history obligations, the retained frontier diagnostic, and the proposed revision-40/revision-3 amendments. This is not implementation, numerical qualification, full-B, disappearance, C3, publication, or default acceptance.

## Findings

1. **HIGH — the draft overstates what the frontier probe established and leaves the phase-outcome boundary ambiguous.** The probe observed one rejected RK trial stage with `Ts>Tf`; it did not establish an accepted crossing, event time, or physical onset. Revision 40 currently says the rejection “identifies ... that the cold representation crossed” and selects a prospective outcome for `Hs>=0`. Correct this to state that a rejected trial extrapolated beyond the cold domain and only motivates prospective support. Define three distinct cases: immutable/accepted `Hs<0` remains cold; an attempted trial whose stage state would have `Hs>0` returns a dedicated crossing bracket/outcome before raw optics and may only trigger localization from the last accepted `Hs<0` state; immutable `Hs==0` is admitted only as an exact localized endpoint or carried isothermal next-clock state, while immutable `Hs>0` rejects. Arbitrary optical/domain errors remain unchanged and cannot select the event.

2. **HIGH — the canonical numerical event method is not specified tightly enough to implement without inventing solver behavior.** “Integrate every carried ledger in the monotone enthalpy coordinate” names the coordinate but not its exact normalized variable, existing RK4 step-doubling map, initial proposal, coarse/fine acceptance, state/ledger error predicates, proposal growth/halving, minimum progress, or shared rejection limit. A reference to the 225/256-second cap and CFL is insufficient. Bind the existing `Clock::stage`/RK4 fine-path method explicitly: normalized enthalpy progress from the last accepted `Hs<0` state to zero; the current Warming-stage proposal/cap/rejection rules and existing ledger tolerances; recomputation of all rates at every stage; accepted-fine ownership only; exact endpoint consumption; and independent time-domain reconstruction within `1e-6 s`. State how a crossing outcome causes localization without committing the rejected cold trial. No time-root solver, error catch, alternative integrator, or reset of accepted prefix state is permitted.

3. **HIGH — rate and integral notation is dimensionally inconsistent and does not yet define independently reconstructable phase closure.** `F`, `S`, `C`, `E`, `D`, and `m` are introduced as rates, but `Iend-Istart=F-S-m` compares mass with rates and also obscures prefix versus remainder support. Define separately named clock-integrated operands, for example `M_F=integral_prefix F dt`, `M_S=integral_prefix S dt`, `M_C=integral_remainder C dt`, `M_E`, `M_D`, and `M_m`, then require `I_event-I_start=M_F-M_S`, `I_end-I_event=-M_m`, `M_m+M_C-M_E-M_D=0`, and their combined identity. Do the same for each vapor enthalpy, `Lf*M_D`, phase heat, age moment, litter M/H transfer, contact, and soil-face operand. Prefix and remainder must have disjoint time supports whose union is exactly the physical clock.

4. **HIGH — supersession, output grammar, and atomic transaction custody are incomplete.** Revision 36 currently requires `Hs<0`, zero drainage, phase crossing as failure, cold-only V2 `SnowState`, zero daily snow liquid, and its exact V2 grammar; revision 39 adds radiation custody without changing those limits. Revision 40 must explicitly enumerate the clauses it narrowly supersedes for its selected event/remainder and carried `Hs=0` state. Preserve exact V1/V2 bytes, schemas, residual arithmetic, old `NightReport`, and all unrelated guards. A successful ordinary phase clock requires a new versioned phase-capable sink/report grammar, not silent reinterpretation of V2: exact event/prefix/remainder times and identities; initial/event/final material and age; gross frost, sublimation, liquid condensation, evaporation, melt and drainage masses; separately paired vapor/drainage enthalpies and phase heat; history receipts; litter receiver M/H; contact and soil faces; residuals and uncancelled scales. Define its private/result owner and atomic publisher now, while legacy/default activation remains HOLD.

   Require begin/complete cover once, one snow material debit and litter receiver credit, one cursor advance, retained accepted prefix even when `dt_rem=0`, no draining receipt for exact-end, remainder start at the exact event without replay, same-/next-clock continuity, and rollback of material, cover/history, ground, cursor, hydraulic candidate, sink and publication on any late failure. Without these clauses, implementation would invent once-only posting and version behavior.

5. **MEDIUM — SnowCover phase-receipt identity is underspecified.** Revision 3 says every phase receipt preserves an ID and is applied once, but does not define whether adaptive stages mint receipts or how stable aggregate IDs are derived. Require one sealed clock-aggregate history receipt per eligible kind (frost and liquid condensation), derived deterministically from the existing run/tile/provider/clock identity plus kind, formed only from accepted fine pieces, and supplied as the complete set to the single completion. Rejected/coarse stages mint no receipt. Define drainage as one integrated current-clock material receipt that becomes exactly the next physical clock's `D_prev`; it is not a history receipt. Include duplicate, reordered, crossed-kind, restart, exact-end, and late-rollback negatives.

## Physical equations verified as directionally consistent

- On the cold prefix, with positive vapor into snow, `dI/dt=F-S` and the printed vapor enthalpy terms are consistent with the existing GenericCold sign convention and donor-temperature rule.
- For the isothermal no-retained-liquid remainder, `m+C-E-D=0`, `Q-Lf*D=0`, and `dI/dt=-m` consistently express ice melt plus liquid condensation balancing drainage and evaporation. Requiring positive `Q,D,m`, surviving ice, optical support, and a warm capable litter receiver correctly leaves refreeze, disappearance, and reverse regimes unsupported.
- The mean-age laws are consistent with zero-age frost dilution during warming and well-mixed melt export during the remainder. Existing SnowCover authority supports process-time frost/condensation history, no sublimation/evaporation decrement, and current drainage reaching cover only as next-clock `D_prev`.
- The draft correctly retains the fixed ordinary support cap, CFL, physical input, optical, identity, and rollback guards and prohibits an error-catching fallback. These sound equations do not close the findings above.

## Residual risk and verdict

The diagnostic stage is not an onset vector. No accepted prefix, endpoint, remainder, receiver transfer, cover update, versioned phase sink, or rollback has been executed. The lower optical-support exit and disappearance remain explicit later boundaries; full-May success must not be inferred from adopting this narrower authority.

**HOLD.** The proposed physical partition is plausible and its local sign conventions are coherent, but the authority is not implementation-ready until the probe claim, exact event algorithm, integral closure, narrow supersession, versioned once-only transaction/output grammar, and phase-receipt identities are corrected. Same-review verification should inspect one consolidated amendment before any adoption or Rust authoring.

## Same-review R2 verification

Static review only. I inspected SC-NATIVEGROUND-001 SHA-256 `a5a25d3a775eda9591d7fc1110685745b17b18378507e081ef5e4219c1660936`, SC-SNOWCOVER-001 `deb6abd10330cd3092b17de17e3ede83cd2348e0b1723cea19ac910a0be3ebbd`, index `6561d1f1e1b60b8f71c6ce167e2a2cde1fa5efdb45cf6aa57eb9658e76eb9010`, and the retained R2 check log. I did not run the checks, Cargo, or a trajectory.

### Findings

1. **HIGH — the V3 phase-state type is internally inconsistent with the retained V2 type.** Revision 40 says `PhaseColdSnowV3` retains the V2 `initial_snow`/`final_snow` field types and uses `SnowState` for `PhaseClockV3.pre_snow`, `onset_snow`, and `post_snow`, while the unchanged V2 `SnowState` contract requires a present state to be strictly cold (`Hs<0`, `Ts<Tf`). The same V3 grammar then requires `onset_snow.enthalpy_j_m2=0` and permits carried isothermal final/next-clock state. An implementation cannot satisfy both. Define a distinct closed V3 snow-state type (or an equally explicit V3-only domain override) with positive mass, exact `Hs=0`/`Ts=Tf` isothermal support and cold `Hs<0` support, while keeping the V2 type and bytes unchanged.

2. **HIGH — required `litter_drainage` contradicts exact-end no-receipt semantics.** `PhaseClockV3` requires `litter_drainage:DrainageReceiptV3`, but the physical clauses say an exact-end event has no draining substep, zero liquid-facing integrals, and no draining receipt. A required zero-valued receipt would itself contradict the no-receipt rule and blur absence versus a material transaction. Make this field required-nullable (or use a closed tagged absence/presence type): null exactly for zero remainder/no drainage, present exactly once for a positive draining remainder, with `mass=M_D` and `enthalpy=Lf*M_D`.

3. **HIGH — the new history transactions still have no closed identity-bearing wire representation.** SnowCover revision 3 requires stable clock aggregates and says every phase receipt preserves `(tile,provider,clock_ordinal,receipt_id)`, but `PhaseClockV3` publishes only scalar frost/condensation history amounts inside `AgeHistoryV3`. It has neither receipt IDs nor process kind, so the sink cannot reject crossed-kind, replayed, duplicate, or foreign history transactions as required. Define the sealed frost and condensation aggregate receipt objects, including deterministic identity derivation from the run/binding, tile/provider, clock and kind; bind them to the single cover completion and V3 sink; and require rejected/coarse/stage/event-localizer paths to mint none. Add the already-requested duplicate, crossed-kind, reordered, restart, exact-end, and late-rollback obligations.

4. **HIGH — the V3 atomic boundary remains ambiguous and is worded in the unsafe order.** The draft says V3 output is permitted only *after* its physical transaction commits. That does not require sink validation/publication failure to restore material, cover/history, ground, hydraulic candidate and cursor, and can leave committed state without its required V3 result. Specify one candidate transaction: reconstruct and validate V3 before commit, stage publication without visibility, and atomically commit state/cursors/sink/publication; any validation, write, link/manifest, or late failure preserves the prior owner and publishes no V3 bytes or orphan. Reuse the existing native create-only publication mechanism explicitly rather than inventing a parallel publisher.

5. **MEDIUM — daily V3 is lossy relative to the required gross caloric custody.** `PhaseIntegralsV3` carries four directional vapor-energy operands, but `PhaseDailyV3` omits all four while claiming its gross fields are ordered clock sums. Add ordered daily frost-, sublimation-, condensation-, and evaporation-vapor energy totals (and their uncancelled contribution to the stated energy scale), or explicitly place an equally closed ordered daily reconstruction elsewhere. The daily residual/scale equations must name their operands rather than merely refer to “the stated closure.”

### Closed R1 findings

The R2 text correctly downgrades the frontier observation to a rejected trial, distinguishes attempted `Hs>0` from immutable exact/carried `Hs=0`, preserves arbitrary-error precedence, binds the normalized enthalpy coordinate to the existing Warming RK4 method and its proposal/rejection limits, separates rate and integrated operands, and states the prefix/remainder mass and vapor-energy closures. It also narrowly scopes supersession to revision 40 and preserves exact V1/V2/NightReport behavior. Those portions of R1 are closed.

### Residual risk and verdict

The supplied structural and unit logs are useful but cannot detect the contradictory type/optionality and missing transaction identities above. No phase endpoint, remainder, V3 serializer/publisher, or rollback has been implemented or run.

**HOLD.** R2 materially improves the science and numerical authority, but the phase-capable wire/transaction contract is still not implementation-ready. Correct the five bounded schema/custody defects above; no Rust phase authoring or authority adoption should proceed from this cut. Full-B, disappearance/refreeze, C3, runtime qualification and default remain HOLD.

## Same-review R3 verification

Static verification only. I reviewed SC-NATIVEGROUND-001 SHA-256 `24b6a75971fa22944fb27196b89d515783b0256fe73f5714b73eb90c0d30bf45`, unchanged SC-SNOWCOVER-001 `deb6abd10330cd3092b17de17e3ede83cd2348e0b1723cea19ac910a0be3ebbd`, unchanged index `6561d1f1e1b60b8f71c6ce167e2a2cde1fa5efdb45cf6aa57eb9658e76eb9010`, R3 diff `9e22d6c160b2cd9bf5a230809188968903f84cb156482ac22f125e00815fd6cb`, and its retained PASS check log. I did not run checks or review the separately evolving reference adapter.

### Findings

1. **HIGH — the newly explicit snow-energy residual reverses the remainder vapor signs.** Revision 40 defines condensation as energy into snow and evaporation as energy out (`Q=...+C*hv(Tair)-E*hv(Tf)`), but `PhaseDailyV3.snow_energy_residual_j_m2` currently subtracts `H_C` and adds `H_E`. The residual must use `+H_C-H_E`; otherwise a scientifically valid condensation/evaporation clock fails, while a sign-corrupted record can pass.

2. **HIGH — the pre/post state boundary and endpoint receipt are inconsistent between mass and energy closure.** The energy formula includes `H_P`, so its `H_end` is evidently after the right-endpoint dry-snow receipt, but the mass formula omits the corresponding `M_P`. Define the chronology unambiguously. If `post_snow` is the final post-endpoint state needed for next-clock continuity, require `I_end-I_start=M_P+M_F-M_S-M_m`, include `M_P` in the uncancelled scale, and retain `H_P` in energy. If a pre-endpoint thermal poststate is also required for phase reconstruction, publish it as a separate typed state rather than silently giving mass and energy different endpoints.

3. **MEDIUM — receipt reordering is declared invalid without defining the canonical order.** `AgeHistoryV3.history_receipts` is an ordered array and the text says reordered sets reject, but it does not state the order. Bind the sole canonical order (for example frost then condensation, omitting absent kinds) so serialization and independent validation cannot diverge.

### Verified fixes

The distinct `PhaseSnowStateV3` closes the V2 cold-state conflict; nullable drainage now matches exact-end absence; identity- and kind-bearing history receipts close the replay/cross-kind seam; the candidate/state/sink/create-only publication transaction now has explicit rollback/no-orphan behavior; and daily V3 includes all four directional vapor-energy totals with uncancelled scales. Those portions of the five R2 findings are accepted.

### Verdict

**HOLD on the three bounded R3 corrections above.** The remaining defects are local closure/ordering errors, not a rejection of the accepted phase method or the other R3 repairs. No production phase authoring, authority adoption, or trajectory is accepted from this cut; full-B/default and all previously stated limits remain HOLD.

## Same-review R4 verification

Static verification only. I inspected SC-NATIVEGROUND-001 SHA-256 `d2e26cfd163b49f7c1a65d2e50f3d441168497144c1f64c57268c8ffcb98bc32`, R4 diff `61836c8ed6b27b807bf433caf5c082c6fbbd302fa109bfb53215db45988eff81`, and retained PASS check log `da3ea42fa647659790c4c475364b36de3b743daae41096e4ee84498e5afe001a`. I did not rerun checks or reopen unchanged science.

All three R3 findings are closed:

- The energy residual now follows the governing signs, `+H_C-H_E`.
- `post_snow` is explicitly the state after sealed right-endpoint `P/H`; mass closure and its uncancelled scale now include `M_P`, while null receipts contribute exact zero.
- History receipts have the sole canonical order `frost`, then `condensation`, omitting absent kinds.

**PASS for bounded static authority adoption readiness.** R4 is internally consistent with the previously accepted phase equations, event method, V3 state/receipt grammar, and atomic transaction boundary. This is authority approval only: it does not accept a production implementation, reference implementation, trajectory, phase/full-May success, full-B, disappearance/refreeze, C3, security qualification, or default activation. Those require their separately declared implementation, evidence, and independent reviews.

### R4 disposition correction after reconstructability audit

The preceding PASS is withdrawn before adoption. One **HIGH** wire defect remains: `PhaseClockV3` replaces the V2 `Clock.snow:SnowFlux`, but `PhaseIntegralsV3` does not publish the signed integrated snow SW, LW, sensible, or contact operands. `RadiationCustody` is input custody, not the accepted integrated physical result, and `GroundClock` alone cannot replace all four snow-side operands. The V3 residual nevertheless requires `Q_SW,Q_LW,Q_sens,C`, so an independent consumer cannot evaluate the printed equation without inventing them. Add these four signed J m^-2 fields to `PhaseIntegralsV3`, add their ordered daily totals (or an explicitly closed common projection) to `PhaseDailyV3`, and bind the per-clock/daily residuals and uncancelled scales to those exact fields. Do not reintroduce or reinterpret the cold-only `SnowFlux` report.

The separately raised initial/final state concern is already closed in this exact source: `PhaseColdSnowV3.initial_snow` and `final_snow` explicitly use `PhaseSnowStateV3|null`, not V2 `SnowState|null`.

**Corrected verdict: HOLD** only on the missing signed integrated radiation/sensible/contact wire operands. The three assigned R3 fixes remain accepted; all implementation, trajectory, full-B and default limits remain unchanged.

## Same-review R5 verification

Static verification only. I inspected SC-NATIVEGROUND-001 SHA-256 `08433f8bbe6c159b748fa0011858774387e73e3337b807df968f399107deee3f`, R5 diff `2ba3043136e037565ac634cfd3953f7364e253d1d03db431fd7ac01aab3196c9`, and retained PASS check log `d186ae7c5b182c67cb4c0448752c1cc1a3e9a1a03c75a79de9f91a787c2c0bbf`. I did not rerun checks or reopen unaffected authority.

The final R4 finding is closed. `PhaseIntegralsV3` now carries signed integrated `snow_sw_j_m2`, `snow_lw_j_m2`, `snow_sensible_j_m2`, and `litter_to_snow_j_m2`; these bind exactly to `Q_SW`, `Q_LW`, `Q_sens`, and `C`, with snow contact joined to the ground contact operand. `PhaseDailyV3` carries their ordered sums, and the printed residual and uncancelled scale use those exact operands. The nonnegative restriction remains correctly limited to directional vapor/drain/phase-heat magnitudes rather than the four signed exchanges.

**PASS for bounded static authority adoption readiness.** All findings from R1 through R4 are closed on this frozen source. This does not accept any implementation, reference adapter, result-bearing trajectory, full-May phase success, full-B, disappearance/refreeze, C3, security qualification, publication qualification, or default activation; each remains subject to its declared evidence and independent review.
