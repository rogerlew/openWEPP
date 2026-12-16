Ran manufactured self-check + Static review — **HOLD for audit reliability**

Review interval: `2026-12-16T00:53:13Z`–`2026-12-16T00:56:10Z`
Source HEAD: `e4418297529203a1ac7443085ef63ce5b4c5830f`
No files modified; no simulation or Cargo execution.

## Findings

1. **HIGH — Supplied rain receipts are not reconciled to the hourly ledger.**
   `reconstruct.py:101-121` checks only receipt ID and interval. It never compares retained receipt `mass_kg_m2`/`enthalpy_j_m2` to ledger `rain_mass_in_kg_m2`/`rain_energy_in_j_m2`.

   A manufactured probe changed receipt mass to `99` and enthalpy to `-123` while leaving the ledger/state unchanged; `audit.check()` still passed. This defeats receipt-derived reconstruction and the raw-rain/receipt mismatch obligation.

   Required fix: for every hour, require exact receipt-to-ledger M/H correspondence, request raw rain zero, and matching receipt/request support and binding identity.

2. **HIGH — Edge topology, lineage, mass domains, and plant-free exclusion are not enforced.**
   `reconstruct.py:158-188` checks only kind, index bounds, non-self internal edges, and debit/credit equality. It does not enforce:

   - `Percolation`: receiver = donor + 1;
   - `NativePoreCap`: receiver = donor − 1;
   - `TopSaturation`: donor layer zero;
   - `BottomPercolation`: donor is the final layer;
   - exact donor/receiver lineage strings;
   - positive gross internal/egress mass and nonnegative ingress mass;
   - absence of Plant egress in this exact-zero plant-free lane.

   A probe changed the valid internal edge to enum-valid `NativePoreCap` with the wrong direction and both lineages set to `"wrong"`; the checker passed.

   Required fix: encode the adopted/source topology and lineage rules and reject every Plant edge or nonzero plant-export total for this lane.

3. **MEDIUM — Multi-day replay and identity custody are incomplete.**
   `reconstruct.py:83` creates the receipt-ID set inside each day check, so receipt IDs may replay across files. Lines 241–245 check only binding, state, and ordinal continuity. They omit run/lane/day-interval identity, UTC date/support succession, and global receipt uniqueness.

   Required fix: retain receipt IDs across `main()` inputs and validate complete `SinkId`/`DayIdentity` succession.

4. **MEDIUM — State layer cardinality is not fail-closed.**
   `reconstruct.py:77,189-195` fixes `n` from the daily initial state but does not require every hourly pre/post and final state to have exactly `n` soil layers before `zip`. A short vector can be truncated; a long vector can produce an uncaught `IndexError`.

   Required fix: explicitly validate every state’s soil cardinality before owner reconstruction and catch `IndexError` as invalid evidence.

5. **MEDIUM — “Exact” aggregate/scale comparisons use a broad generic tolerance.**
   `reconstruct.py:50-53,203-230` uses `rel_tol=1e-12`. At the manufactured energy scale this permits roughly `6.9e-5 J m^-2`, allowing a small omitted gross operand despite the contract requiring uncancelled exact operand custody.

   Required fix: use source-order binary64 reconstruction where exact parity is required, or a documented operand-count/ULP rounding bound rather than a fixed relative tolerance. Keep physical closure tolerances separate.

## Self-check evidence and missing coverage

The manufactured self-check ran successfully and rejected its nine declared corruptions. It currently exercises rain, one internal Percolation edge, signed longwave/sensible energy, aggregate forgery, replay within one day, and nonfinite energy.

It does not positively exercise external ingress/WB14, external egress, NativePoreCap, ice/melt/freeze, nonzero conductive pairs, Plant rejection, or consecutive-day custody. Add those vectors plus negatives for findings 1–4.

## Crate-routing note

There is no contradiction with using `crates/openwepp-hillslope-output` for the native serializer during transition. `RUNNER-HILL-INV-009` explicitly names it as the transition predecessor. Validation and serializer tests should remain crate-owned; this task does not require unrelated consolidation into the future `openwepp-output` target.

This HOLD concerns the future independent evidence checker only. It is not a verdict on the model, the active Rust implementation, or simulation acceptance.
