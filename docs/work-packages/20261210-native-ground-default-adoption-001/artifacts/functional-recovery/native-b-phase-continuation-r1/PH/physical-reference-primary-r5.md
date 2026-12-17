# Physical phase-reference primary review R5

**Evidence class: Static + supplied focused log.** I same-review verified the two R4 defects in V3 audit SHA-256 `48c846a651c379c323777711c61931cf1ca98d61e790417557807d437afaf5f1`; reference and self-check remain unchanged from R4. The supplied `r4-ground-fix-r1.log` reports the existing self-check passing with trajectory `NOT_RUN`. I did not run a trajectory or edit source.

## Findings

1. **HIGH — retained cold GroundClock closure is still incomplete.** `_cold_ground_closure` now reconstructs litter *total* water, litter enthalpy, face pairing, and all ten soil enthalpies. It does not reconstruct litter `liquid_kg_m2` and `ice_kg_m2` separately against `liquid_in/out`, `ice_in/out`, `litter_melt_kg_m2`, and `litter_freeze_kg_m2`. Nor does it validate the retained soil melt/freeze vectors against the pre/post soil phases. A cold clock can therefore alter the liquid/ice partition or its gross melt/freeze operands while preserving total water and enthalpy and still pass. Complete the accepted V2 local closure rather than a total-water subset; this remains part of the shared-seed admission blocker.

2. **MEDIUM — neither localized fix has a meaningful negative test.** The self-check source is unchanged. Its positive 48-clock fixture can traverse the new cold-ground function, but it does not mutate retained cold litter water/H, face pairing, any soil H, liquid/ice partition, or melt/freeze operands. It also does not exercise a null top snow endpoint through `_v3_inherited_top`. Add direct actual-path controls for null-initial/present-final and present-initial/null-final, plus one corruption for each ground balance family. The supplied PASS alone cannot distinguish the repaired nullable branch and does not prove the new closure rejects corruption.

## Verified fixes

- **R4 nullable-source defect is closed.** `_v3_inherited_top` now invokes `_snow` only for non-null initial/final states, preserving NG40's independently nullable top endpoints. Evidence remains open as finding 2.
- **R4 ground source defect is partially closed.** The new helper correctly pairs top/internal conductive faces and reconstructs litter total-water and energy signs consistently with the canonical NativeGround ledger. It checks all ten soil enthalpy face balances and is invoked for every retained `cold_v2` member. The missing phase-partition/gross closure prevents full disposition.

## Residual risk and verdict

The previously acknowledged mixed hourly/request/rain joins, hydraulic edges, global daily/prefix folds/scales, dependency custody and authentic trajectory remain open without re-review.

**HOLD.** Nullable top-state handling is corrected, but the retained cold GroundClock audit is not yet equivalent to the accepted V2 closure and the two repairs lack discriminating mutation evidence. No physical-reference, full-May, full-B or default qualification is granted.
