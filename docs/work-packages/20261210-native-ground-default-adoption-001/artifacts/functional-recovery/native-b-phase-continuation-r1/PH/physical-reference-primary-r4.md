# Physical phase-reference primary review R4

**Evidence class: Static + supplied self-check log.** I reviewed only the R3 inherited-audit/seed-join and dependency-custody findings on frozen reference `ad8f3823bc9d4e8436b5bdcc8ca820d3ae42b2a0803b8662a84d223189e34476`, self-check `cc39df7ee57b6c17178eacbad92f5e20b3563a6656b1fd0d836638005039fda0`, and V3 audit `d6a1bb4722561b30eafbab1e61cdbc3000f5add4a4a5abde0ee96b4c60f721b7`. I inspected the supplied `r3-phase-ground-r1.log` (PASS, trajectory `NOT_RUN`). I did not run a trajectory, Cargo, or re-audit unchanged physics/comparator code.

## Findings

1. **HIGH — the inherited top audit rejects an authority-valid bare initial or final snow endpoint.** `_v3_inherited_top` unconditionally calls `_snow(cold["initial_snow"])` and `_snow(cold["final_snow"])`, while `_snow` requires a dictionary. NG40 explicitly defines both top fields as `PhaseSnowStateV3|null`; the full-May ordinary input begins bare, so its valid `initial_snow:null` cannot pass this audit. Validate each non-null endpoint with `_snow` while preserving null independently, then add null-initial/present-final, present-initial/null-final and both-present controls through the actual mixed audit path.

2. **HIGH — retained `cold_v2` GroundClock conservation is still not audited.** `_audit_cold_clock` checks closed keys, finite column states, vector cardinalities, contact pairing and snow closure, but never reconstructs litter water/enthalpy or the ten soil enthalpy balances from that clock's pre/post ground state, ledger and faces. The new `_phase_ground_closure` applies only to `phase_v3`. Consequently a mixed sink can corrupt a retained cold clock's ground poststate or a face/ledger value while preserving snow closure and still pass. Reuse the accepted V2 per-clock GroundClock reconstruction for every retained cold member, including liquid/ice mass, energy, face pairs and all ten layers; add local corruption negatives before relying on the shared seed.

3. **HIGH — the known mixed-day joins remain incomplete.** The frozen manifest itself records missing hourly request/rain joins, hydraulic-edge reconstruction and global daily/prefix ground folds/scales. `_v3_input_joins` currently binds the top binding/raw basis and each clock's identity/request/thermal/cover/endpoint IDs, but does not establish those retained hourly/hydraulic/global relationships. This remains the substantive completion of R3 finding 3, not optional follow-up.

4. **MEDIUM — executable dependency custody remains incomplete.** `physical-reference-review-r4/source.json` explicitly retains this limitation. R3 finding 6 is therefore not closed; all imported result-bearing Python sources/assets and the numerical environment still need exact manifest identities before execution.

## Verified partial corrections

- Phase GroundClock rows now reconstruct litter liquid water, litter enthalpy, face debit/credit pairing and all ten soil enthalpies, while treating snow drainage as its paired internal phase receipt rather than rain/vapor/native drain. The corruption controls cover litter water/H, soil H and vapor energy.
- Mixed clock dispatch now validates retained cold closed keys, snow state/flux closure, radiation presence, contact pairing and cross-variant snow/cover continuity, rather than accepting the discriminant alone.
- Input controls are joined to the V3 binding, raw basis, exact clock identity, request interval, thermal interval, cover proposal and endpoint receipt before factory integration.
- `ColdComplete` can retain its real 40-coordinate wet initial/final states and a mandatory wet receiver closure; the carry uses final wet water and rejects malformed/missing metadata or a bad residual.
- The accepted protocol's one producer pre-GROUND seed remains a permissible conditional boundary only after the complete inherited local/hourly/hydraulic audit above succeeds.

## Residual risk and missing evidence

The self-check uses a manufactured phase-only sink with non-null top snow for the top audit, so it does not expose the null-endpoint defect. No authentic mixed 48-clock producer sink, nonzero-day case, hourly/hydraulic/global reconstruction, dependency-bound execution, or physical trajectory has run.

## Verdict

**HOLD.** The R4 cut materially improves phase GroundClock closure, retained cold grammar and wet-carry custody, but it does not close R3 findings 3 or 6. The null top-snow rejection is an immediate actual-path blocker, retained cold ground conservation remains unaudited, and the acknowledged mixed hourly/hydraulic/global joins are still absent. No physical-reference, full-May, full-B or default qualification is granted.
