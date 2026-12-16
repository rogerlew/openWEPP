Ran expanded manufactured self-check + Static verification — **HOLD on one source-conformance issue and one test gap**

Review interval: `2026-12-16T01:01:51Z`–`2026-12-16T01:04:15Z`
Source HEAD: `e4418297529203a1ac7443085ef63ce5b4c5830f`
Checker SHA-256: `ee764613b5abe0b6a4e1fcdce668c5dda83660a72254a4b92f46b292446cafb1`
Self-check SHA-256: `c9ae2702193948f217824ee8a59e20a0eb5ae259f8b2709e21508f3a7c12c0`
No files modified; no actual sink or model evidence evaluated.

## Findings

1. **HIGH — Exact rain-ledger and vapor-aggregate equality can reject valid source receipts after accepted-piece accumulation.**
   Locations: `reconstruct.py:98-101,222-224`.

   The native owner derives rain rates by dividing receipt M/H by 3600, integrates `h * rate` per accepted piece, and accumulates pieces separately. Binary64 reassociation can therefore produce a small difference from the original receipt. Vapor aggregate energy is likewise accumulated per piece separately from accumulated liquid/ice components; existing source explicitly permits up to `1e-6 J m^-2` difference.

   Relevant source: `native_ground.rs:3411-3416,3714,3723,3775,3784,4808-4811`.

   Required fix: use a documented arithmetic-only bound for receipt-to-ledger M/H based on the canonical maximum piece count, and use the existing vapor diagnostic acceptance bound. Do not use the physical daily closure tolerance or silently normalize the raw retained receipt.

2. **MEDIUM — The new rain mismatch self-test does not reach the receipt/ledger guard.**
   Location: `reconstruct_selfcheck.py:114`.

   It changes `mass_kg_m2` but leaves `rain_rate_kg_m2_s` unchanged, so rejection occurs at `"rain rate/mass"` before `"rain receipt/ledger"`.

   Required fix: change mass, rate, and caloric enthalpy coherently while leaving the ledger unchanged, then assert rejection specifically by the receipt/ledger guard. Add a nonzero vapor test covering accepted arithmetic roundoff and rejection beyond the source bound.

## Closed findings

The expanded checker now correctly covers:

- full day/sink UTC identity and deterministic intervals;
- receipt binding/support and raw-rain ownership;
- edge source/sink topology, lineage, gross-mass domains, and Plant exclusion;
- fixed layer cardinality and caught `IndexError`;
- global cross-day receipt replay;
- source-order exact scalar/aggregate reconstruction;
- operation-count ULP bounds limited to independently summed residuals/scales.

The expanded self-check successfully ran WB14 ingress, bottom egress, upward NativePoreCap, conductive transfers, gross melt/freeze, and two-day custody cases, plus the requested corruption vectors.

This HOLD applies only to reliability of the future independent checker. It is not model, Rust, or simulation acceptance.
