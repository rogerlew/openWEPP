Static proposal: SC46 physical production-path matrix, 2026-12-19. Author: /root/sc47_conservation_impl, named scientific fixture escalation. No Rust edits or Cargo execution. Read-only Python binary64 arithmetic was used only for the explicitly reported prospective rounding witnesses below. This is not acceptance evidence.

Authority: SC-NATIVEGROUND-001 revision46 and the retained continuation-2-cold-implementation-review. Source APIs below are private functions in crates/openwepp-hillslope-orchestrator/src/native_ground.rs. Production writer remains checkpoint_impl until root grants a new lease. No tolerance, forcing search, solver, or schema change is proposed.

## Shared construction and assertions

Use existing parameters(): litter depth .02m, dry density100, dry cp1500; soil depth .1m, porosity .45, solid volumetric capacity2e6, suction .2m, b4, solid conductivity2.5, dry conductivity.2. Duplicate these entries when adding soil layers. Use boundary() unchanged. Soil H always comes from soil_phase(T,M,p,index).2; litter H/W/I comes from its canonical map. Never pair a chosen temperature with arbitrary enthalpy. For frozen litter M=.2, capacity B=2.4, a=.5*(1-cos(pi*M/B)); use midpoint ice humidity between a*qs_i(Tl) and qs_i(Tl). Use forcing(Tair,q), no SW, no forcing rain; altered longwave below is one analytically prescribed physical heat input, not a fitted residual.

At every immutable start calculate stage_rates, wet_thermal_step_limit and cfl_limit. For starts returning WetThermalSupport::Limited, require proposed piece h below the actual wet ceiling, all-layer CFL, 900s and remaining/profile support. Intentional NotApplicable cases have no wet ceiling and retain their existing CFL/profile/support admission. Recompute these checks at each actual fine half and replay start. An unexpectedly inadmissible fixture is a scientific blocker, not permission to silently shrink its support or change forcing. Run None and Some(hourly_rain(0,Tf)) and require exact physical/receipt parity.

For every accepted piece: total litter and each soil M remain fixed; all external rain/drain and directional vapor mass/energy operands are zero; internal faces retain both sides; closure succeeds. Fixed W/I is required through the selected certified prefix only. An adjacent-phase physical endpoint retains canonical inverse W/I and corresponding gross melt/freeze, rather than being clipped to the prefix. Compare elementary results exactly against fresh elementary_with_rates outputs (state AND receipt), retaining crossed raw H/T. Test helper snapshots must not stand in for production execution.

## A. Top soil first, both halves and next-start dispatch

Litter272K,M=.2; two soils M20 each; top Tf+1e-6, deeper Tf. Atmospheric T272 and midpoint ice humidity, default blackbody LW at272. Obtain F0=faces[0]-faces[1]<0, tc=(Lf*M-H0)/F0. Prescribe total supports1.5tc and2.5tc. Verify actual first-half/end signs to establish respectively second-half and first-half crossing; fresh rates mean coarse tc is NOT the fine event time. FineOutcome::Complete must retain SoilFreezeTransition{layer:0} in the actual corresponding half journal/piece.

localize_boundary must return positive Complete duration, bracket width within unchanged1e-6 rule, actual crossed endpoint, canonical closure and exactly replayable fine pair. Do not demand equality to coarse tc. Replay the localized endpoint: frozen litter plus soil belowTf must select NotApplicable, and a positive-duration subsequent elementary/fine piece uses the existing cold-soil route without a repeated zero-time event. Retain bitwise input/candidate/receipt snapshots around certificate and failed probes.

## B. Litter first and litter/soil simultaneity

Use frozen litter Tf-.01K,M=.2 and top soil Tf+1e-8,M20; one soil layer suffices. Derive soil tc from actual face and canonical H. Set target litter rate Fl=-Hl/tc for simultaneous affine crossings, or Fl=-2*Hl/tc for litter first. With Tair=Tl and zero SW/vapor, prescribe LW=SIGMA*Tl^4+(Fl+faces[0])/epsilon. General source equation is hdot=qsw+epsilon*(LW-SIGMA*Tl^4)-sensible-faces[0]. Require LW finite/nonnegative and record its numerical value before execution. This construction needs radiation of order hundreds of W/m², not the tens-of-kW forcing implied by trying to melt litter at272K in the original short soil-first interval.

For simultaneous coarse elementary evidence compare both physical crossing times and retain both keys. For actual fine/localizer tie evidence use the same fixed forcing and inspect the actual refreshed trajectories and canonical1e-6 grouping window. A coarse algebraic tie does not establish a fine tie. If the fixed trajectory separates outside that window, report the measured separation and stop that fixture; do not relabel it simultaneous or tune by search. The canonical event priority orders LitterFreezeTransition before SoilFreezeTransition{layer:0} for a genuine grouped tie, retaining both simultaneous constraints. Litter-first must show its earlier prefix permits a later soil crossing in the unchanged raw candidate.

## C. Deeper first exclusion and constructible soil/soil ties

For warm fixed-water soil define Ci=depth*(1-phi)*Csolid+CW*M. Interior Euler row is Ti'= (1-h*(Kleft+Kright)/Ci)*Ti +h*Kleft/Ci*Tleft+h*Kright/Ci*Tright. The bottom row has only its upper face and no imposed cold bottom boundary. cfl_limit uses half the dry capacity divided by incident conductance; Ci>=Cd makes every row weight nonnegative with diagonal>=.5. Thus an interior/bottom layer whose start and neighbors are all at/aboveTf cannot become the first layer belowTf in one selected Euler piece. The top row can cross because its litter neighbor is cold. Prove these inequalities with actual rates/conductances, including the top and bottom rows. After top crossing the fresh frozen branch is excluded; do not claim continued selected support.

Deeper-first existing-route fixture: top soil Tf-1K, layer1 Tf+1e-6, optional bottom Tf. Canonical soil_phase determines every H and ice amount. Derive layer1 tc from its actual negative divergence. Require frozen NotApplicable before executing elementary, both fine halves and localization with layer1 identity. This is explicitly excluded-regime evidence.

Constructible soil/soil grouped tie: three equal-depth layers, cold middle272K, warm outer layers nearTf, frozen litter272K. Let A=K12*(Tf-Tmiddle), B=Ktop*(Tf-Tlitter)+K01*(Tf-Tmiddle), with equal warm outer capacities and K01=K12. Choose delta_top=1e-6 and delta_bottom=delta_top*A/(Ktop*delta_top+B). This equates outer affine crossing times using physical boundary rows; canonical H is then computed at those T. Cold middle makes the frozen support NotApplicable. Verify actual fine/localizer grouping and layer0/layer2 priority; do not substitute synthetic endpoint labels. Exact binary equality is not promised; canonical grouping, not an invented tolerance, determines the tie.

## D. Exact soil-Tf outgoing directions

Use immutable starts and canonical face divergence, never fabricated StageRates. Frozen negative: Tl272, topTf, no warmer lower neighbor -> NotApplicable. Frozen positive: Tl272, topTf, next layer280; verify internal heat gain exceeds top loss -> Limited. Frozen zero: one soilTf and litterTf,Hl0,W0,I=M, airTf-1 with blackbody LW at that air and interior ice humidity -> litter outgoing hdot<0 but soil divergence0; selected frozen support is eligible. Advance a positive piece and demonstrate next-start refresh as litter cools.

Warm positive: litter280, topTf -> Limited with zero vapor. Warm zero: litterTf,Hl=Lf*M, airTf+1 giving positive outgoing hdot; soilTf has zero divergence -> warm branch selected. Warm negative requires a colder neighboring soil (e.g. litter280/topTf/deeper250); verify actual negative top divergence and Rejected. This cannot be represented with an all-warm closed interior neighborhood: do not falsely claim the colder neighbor is inside the global warm envelope. Confirm the branch-specific existing response, not a new hard guard.

## E. Two-half non-expansion

Use canonical positive-water soils M20,T280, litter272,M.2 and interior ice humidity. Hold one forcing fixed for origin and +/-1e-6K perturbations; rebuild H from the caloric maps. Optional stationary litter forcing is analytically derived once from the origin's actual face, never a hard-coded conductance. Prescribe common total h=.25s, then apply TWO fresh-rate elementary steps of h/2 to each sign. Assert all first/second supports admit that same h/2; do not choose different steps by trajectory. Measure full-column temperature max norm from actual initial binary64 differences. Require first-map and composed two-map non-expansion with the existing observational roundoff allowance, without changing production tolerances. Cover litter perturbation and soil-coordinate perturbation directions, keeping masses identical.

## F. Humidity/exclusion/error and rollback

At frozen272K test q exactly a*qs_i and exactly qs_i: stage vapor rates zero and support selection correct. Endpoint humidity certificates may fail if actual T moves out of an endpoint band; do not assume completion merely because start rates vanish. Test next_down(lower) and next_up(upper): actual cold active-vapor rates nonzero and frozen support NotApplicable, followed by the existing cold route. Record these as exclusion cases, not zero-vapor cases. Dry M0 and capacity-bound M=B/CapacityActive must remain nonselected; choose humidity from their actual phase availability and retain existing typed behavior. Warm active-vapor behavior is unchanged and already covered.

NaN LW must fail surface-flux arithmetic in stage_rates before support selection. Separately use a finite cooling prefix with q just inside the upper ice band, proving start-selected but candidate humidity certificate false -> NumericalSupportLimited, unchanged scratch/input and no fallback. Actual public-owner rollback requires an actual terminal failure with sentinel state/trace; immutable helper calls alone are insufficient. Preserve the existing hard-failure transaction test and add the selected-support rejection/replay trace without replacing a failed transaction with an expected successful one.

## G. Physical lower/upper binary64 certificate witnesses

One soil layer with the shared parameters, M=1e-8kg/m², T=Tf+1e-5, litter272K,M=.2, interior ice humidity and forcing272. At this water content sr<=1e-7, so production k_soil returns its declared dry conductivity. Source arithmetic with canonical CW4218 gives:

Hstart=1.1033359976445671 J/m²; boundary=.003336; face=-1.6428714285713601 W/m²; tc=.6695593937019931s.

Upper witness h=1.5tc=1.0043390905529896 (hex0x1.011c5ddc04fc3p+0): uncorrected reconstructed prefix boundary+5.637851296924623e-18.
Lower witness h=third next_up(1.5tc)=1.0043390905529903 (hex0x1.011c5ddc04fc6p+0): reconstructed prefix boundary-2.1640675362810669e-16. Raw H endpoints are about-.546664J/m², i.e. physical near-Tf soil, not huge inconsistent energy.

These numeric values were obtained from read-only Python binary64 evaluation of the source expressions, with no forcing change. Rust must confirm the exact signs from ACTUAL stage_rates and elementary_with_rates; require the actual support/CFL limits. Call wet_thermal_candidate_certificate and elementary, compare original candidate/receipt before and after, and run actual fine_probe/localize_boundary/replay. Retain the witness as stage-level rounding evidence even if refreshed fine pieces have a different rounding sign. Remove the copied-if test as production evidence.

## RED/GREEN and unresolved execution gates

For rounding-specific RED, recover the reviewer-identified pre-rounding R4 blob b646e5f00e6d4c66424a8cb6f4809e96069985a5 into an isolated source copy and transplant the exact same prospective physical test. Lower witness must fail the production certificate, not typed admission. For prefix RED use the independently recoverable pre-prefix R1 source, likewise identical tests. Store full source identities, shared test hash, complete commands/logs/exits; do not infer exact recovery from an excerpt or edit the test between RED and GREEN. Current reference scope remains static until actual execution.

Remaining scientific execution uncertainties are explicit: exact Rust rounding signs and support bounds; actual refreshed half placement; physical fine tie grouping for B/C; next-start existing-regime behavior; real terminal rollback. None may be waived based on an algebraic prediction or copied assertion. If any fixed prospective fixture fails its premise, return the concrete raw operands and failure before changing it. Independent reviewer must assess this proposal and later the execution evidence; it is not a completed matrix.

Root incorporated independent Sol plan corrections: canonical litter-before-soil grouped priority and Limited-only wet ceiling. No physical fixture or production priority changed.
