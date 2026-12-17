# Ordinary daylight stage primary correctness review R1

**Reviewer:** `/root/native_recovery_correctness` (independent primary correctness/science review)  
**Evidence class:** Static review; supplied executed evidence inspected. I ran no Cargo test, CLI trajectory, or numerical optical calculation.  
**Base:** `dbdfb0df7b3d7b085d1cb61e8f8579fdfa2ad87b` plus the prospective authority/test/input cut below.

Reviewed identities:

- `SC-NATIVEGROUND-001.md`: `03e3032617e5c0328ca69ca77d5804c3038e64fd02654add2a2f6ade801042db`
- `SC-NATIVEPARAM-001.md`: `87544c3d8afea974fd53457a6c15c43d89a337691ba2c565f6df777dadb726a6`
- science-contract index: `4b9a64a1de5ff4c00fc335ee57cd1e721581180ea6b27357dbd9e4dfc49fcf08`
- expected-red `resolved.rs`: `50024dac3ef0d0711a709f2bc19b6406a85c80d2f6ef2225d3bb23f55887c8cb`
- corrected, unrun daylight input: `366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72`
- fixture validator: `f8121ecbe0ba27f1e903b41232ef86a7569e115f032fc0f8bea544901e9d669d`

## Findings

1. **MEDIUM — the new four-operand authority gives passive solar absorption the wrong/ambiguous sign domain.** In `SC-NATIVEGROUND-001.md:2045-2052`, `snowSW` is grouped with the signed LW receiver terms. The canonical NP16 slab is passive, and the existing physical join treats snow solar absorption as nonnegative while only `litterSW_change_from_bare` is a signed correction. Bind `snowSW >= 0` explicitly; bind installed bare litter SW plus `litterSW_change_from_bare >= 0`; retain the delta itself as signed; retain `snowLW` and `total_litterLW` as signed receiver-oriented terms. Otherwise an implementation could admit negative snow solar absorption while still satisfying the literal “finite signed” interface.

2. **MEDIUM — the four new internal operands have no explicit dimensional declaration.** `SC-NATIVEGROUND-001.md:2045-2055` names the operands but does not say that each is a tile-horizontal instantaneous rate in `W m^-2`. They are integrated by the RK4 ledger into `J m^-2`, whereas the adjacent V2 publication fields are already integrated energies. Bind the rate units and area basis at this interface to prevent a rate/energy or covered-area/tile-area implementation mismatch.

3. **LOW — binding-exposure source coverage is incomplete for the stated implementation.** The new row at `SC-NATIVEGROUND-001.md:2100` lists only `resolved.rs` and `resolved/radiation.rs`, while the prescribed raw solar projection and four-operand solver join necessarily affect `resolved/raw_optics.rs` and `resolved/solver.rs`. Add those paths before production adoption, or identify the existing canonical exposure entry that owns them. This does not invalidate the prospective physics, but leaving the map partial weakens the anti-drop purpose of the index.

## Verified portions

- NP19 freezes a separate assumed control without claiming actual-May forcing, calibration, numerical qualification, or default activation. Its `Q` components sum to the stated `93.38365878105594 W m^-2`; the `n/2` storage rule correctly yields zero/Q/Q clock allocation for `n=0/1/2` without sunrise doubling.
- The corrected r2 input preserves the original first five hours and changes the intended 48 physical SW leaves only. The supplied independent self-check reports the expected masks (dark hours 6-12, second half of hour 13 illuminated, both halves of hours 14-24), energy conservation, non-solar equality, and five discriminating negative controls. The earlier malformed r1 input and failed CLI remain visibly rejected evidence.
- The final expected-red uses explicit UTC hour 0 with the matching May site/date geometry and the complete fixed Q vector. The retained log selects exactly one test and reaches the current production boundary `Unsupported("occupied generic cold shortwave")`; it is materially stronger than accepting an arbitrary error. The UTC comment correction accurately distinguishes explicit UTC input from relative clock identity.
- The intended receiver join is otherwise correct: bare-ground SW is installed once; occupied litter receives only the occupied-minus-bare SW correction; GenericCold litter LW is the full occupied litter LW and must not be added to bare LW; snow receives its own SW and LW once. Per-clock allocation before both bare and occupied preparation prevents a dark half-clock inheriting hourly SW.
- The corrected NG39 Binding Exposure row now has `status=active`, `classification=unpromoted-binding`, and retains `dual-review-required`/HOLD posture. Supplied stage-1 admission, exposure, units, and anti-evasion checks report PASS after retaining the first exposure failure.

## Residual risk and missing evidence

No production implementation, multiprecision dependency/admission, binary64 conversion, slab response, independent optical reconstruction, corrected-input CLI run, full-day result, performance measurement, or default/security qualification exists in this cut. The red test is deliberately expected to fail and does not prove a four-operand implementation. Those omissions are correctly declared rather than waived.

## Verdict

**HOLD for authority adoption and the corrected preimplementation CLI run** until findings 1 and 2 are corrected and same-review verified. The corrected fixture, input custody, expected-red boundary, allocation schedule, and four-operand no-double-counting structure otherwise have no primary correctness blocker. Finding 3 must be closed no later than production adoption.
