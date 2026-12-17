Reviewer: native_recovery_correctness. Original same-reviewer R3 response.

Evidence class: **Static review plus inspection of author-run logs.** I did not
execute Python, a producer, or a result-bearing trajectory. I reviewed oracle
SHA-256 `dbfe3e27b16e0763101f0817440155ac426c35aa2f80215bf5c3af8eb81d9456`,
protocol SHA-256 `ea88b886d70a6f1586d0bf8be7af6bff03721e908122b8b815ed3542df2ebef2`,
and frozen control SHA-256
`aa85c2a970f362bdcb915f48f54aebc753d6ec7e62e8fc687c8bbc8b3e616dff`.
The unchanged accepted `audit_v2_ground`, `ground_posting_selfcheck`, H6 tail,
and raw-optics component were reused without review.

Verdict: **HOLD before the first result-bearing V2 measurement.**

## Findings

1. **HIGH — H1 is still not a complete recursively closed RunV2/DayV2/SinkV2
   admission and custody join.**

   `native_b_oracle.py:386-413` closes the outer initial, hydraulic, and
   plant-free records, but does not close or validate the nested plant-free
   state, operations, tissues, demand witness, or litter. Lines 625-682 leave
   DayV2 `wb14`, `root_demand`, `plant_free_day`, request `trace`, and forcing
   `terminal_packet` unparsed; `cold_snow` itself and each input dry-snow receipt
   are not recursively closed. Numerous required scalar types/domains and exact
   support equalities are therefore unchecked. Support-cover provenance at
   lines 600-602 is any nonempty map rather than the closed supplied provenance.
   Complete dry-snow caloric provenance at lines 725-739 is likewise accepted as
   any nonempty map instead of the required convention, method/reference, source,
   support, and literal-Pa record. Endpoint-receipt IDs are checked only within
   the selected output day, not globally across every preflighted day.

   The output parser at lines 486-519 does not parse or close top-level sink
   `requests`, `rain_receipts`, or `plant_free`. It also does not equate
   `cold_snow.initial_*`/`final_*` to clock 0 prestate/cover and clock 47
   poststate/cover. Exact input/output run/day equality in `run_v2` does not cure
   these unvalidated nested bodies.

   The retained input log reports only `INPUT-WIRE POSITIVE+NEGATIVES PASS`; the
   sink log covers six nested mutations, none covering these open subtrees or a
   crossed caloric provenance/global receipt. Close every authority-named nested
   DTO, validate its typed/domain rules, and add targeted mutations for each open
   subtree and the top cold endpoints before numerical reconstruction.

2. **HIGH — The new 48-clock/24-hour bridge preserves state ordering but does
   not bind the detailed thermal gross operands to the hourly receipt.**

   `v2_ground_fold` lines 849-925 now checks hourly pre = first-clock pre,
   first-clock post = second-clock pre, applies hourly edges and transport phase
   to second-clock post, and continues hourly post into the next clock. The edge
   signs and transport melt/freeze signs are statically consistent.

   However, each detailed GroundClock's liquid/ice receiver equations are never
   reconstructed from its `soil_melt_kg_m2`/`soil_freeze_kg_m2`, and the hourly
   `soil_melt`, `soil_freeze`, qLW, sensible, top debit/credit, and internal-face
   gross operands are not checked against ordered sums of the two detailed
   clocks. Endpoint equality constrains only net state; it can accept offsetting
   gross melt/freeze or energy operands and wrong uncancelled scales. Only snow
   contact receives an explicit two-clock aggregate check.

   No dedicated bridge negative was executed, as disclosed. Add exact ordered
   two-clock gross joins, independently close detailed mass/liquid/ice receivers,
   and execute nonzero edge, nonzero transport-melt/freeze, sign-flip,
   duplication, omission, and same-net/different-gross negatives.

3. **HIGH — The prescribed zero-solar occupied forcing is not joined to the
   radiation and published operands.**

   `check_v2_cold_sink` lines 568-571 correctly leaves bare-ground qSW alone and
   requires occupied snow/ground SW to be zero. This preserves the nonzero bare
   May prefix. But `validate_v2_join` lines 741-751 binds only LW, raw-basis/site,
   and clock time; it never requires the occupied request's four SW components
   to be zero/equal to `RadiationCustody.hourly_sw_w_m2` and
   `clock_sw_w_m2`. `RadiationCustody.carried_fraction` is not equated to the
   pre-clock cover fraction. Thus an input with nonzero occupied SW can be
   silently reconstructed as the dark control and pass.

   Bind these fields for occupied clocks only. Continue accepting the frozen
   bare-prefix nonzero SW and reject nonzero occupied SW until the separately
   qualified solar oracle exists. Add request-SW and carried-fraction mutations.

4. **MEDIUM — RHS guarding is substantially improved but still does not fully
   enforce the admitted physical domain before arithmetic.**

   Lines 259-281 now reject nonfinite scalars/arrays, nonpositive material terms,
   invalid cover, humidity, pressure, wind, and roughness. Lines 787-817 add
   ten-layer, saturation, conductivity, capacity, and resistance checks. The
   remaining boundary guard allows air temperature outside the authority's
   `[250,320] K` range and permits
   `(reference_height-displacement)/momentum_roughness <= 1`, so the logarithm
   at line 282 can be zero or negative. The single retained `RHS-GUARD NEGATIVE
   PASS` does not demonstrate those boundaries or the complete ten-layer value
   domains.

   Reject those cases before evaluating the log and retain focused lower/upper
   air-temperature and log-geometry negatives. The exact frozen h6--24 forcing
   vector should also be checked as the named prospective control, not merely
   trusted because an input SHA was supplied.

5. **MEDIUM — H4's operand reconstruction is mostly corrected, but combined
   daily acceptance still replaces the required relative predicate with a hard
   absolute test.**

   The frozen quantity-specific state/refinement tolerances, extensive age
   refinement, immutable sigma/shape comparison, global-day endpoint snow scale,
   and absolute prefix fold are now present. `fold_v2_day` lines 960-972 correctly
   rebuilds combined residuals/scales as ground plus snow, but then requires
   combined residuals to satisfy only `1e-9 kg m^-2` / `1e-6 J m^-2`. Revision 37
   retains the existing daily scale-dependent predicate in addition to absolute
   per-clock/prefix limits. The hard combined test can reject a valid large-scale
   day that satisfies the authorized `absolute + 1e-8*scale` daily limit.

   Apply the scale-dependent daily predicate to each combined axis while keeping
   the absolute per-clock and prefix guards unchanged. Add a vector that is above
   the prefix absolute constant but within its authorized daily scale-dependent
   limit.

## Verified corrections and residual evidence limits

- The result-bearing path no longer runs synthetic corruption controls. It now
  preflights all supplied days, selects the sink-bound day, and uses global
  `48*d+k` identities with numeric slots 0/0. A one-day input is valid; the
  earlier reviewer correction that `n==10` means soil layers remains in force.
- Raw-basis ID/digest/length, fixed material, site/run identity, relative UTC
  date/year/day, request/proposal namespace, first bare cover/cursor, post-cover
  cursor, snow/cover carry, and bare endpoint arrival are materially improved.
- H2's nineteen gross-integral comparisons, cumulative discrepancy, sensible
  sign conversion, and extensive age-moment refinement are present.
- H4's daily snow endpoint/operand scale and absolute snow prefix are present.
- The protocol now cites NativeGround 37 and NativeParam 17 and correctly states
  that bare daylight with supplied SW is allowed while the occupied dark control
  rejects solar energy.
- The inspected self-check/input/RHS/sink logs are author-run focused evidence,
  not an actual V2 fixture/output comparison. The sink grammar positive is
  explicitly synthetic and its ten layers are structural rather than physical.
  No dedicated bridge-negative log or result-bearing V2 output exists.

This is not scientific trajectory, full-B, or default qualification.
