# Rust solar slab primary correctness review R1

**Reviewer:** `/root/native_recovery_correctness` (independent primary correctness/numerics)  
**Evidence class:** Static source/canonical-authority review; supplied focused execution evidence inspected. I did not run Cargo or a trajectory.  
**Scope:** Standalone fixed256 solar slab, raw solar/NIR getters, focused reference comparators, and narrow authority-routing metadata. GenericCold production connection, strict integrated lint, and full regression remain out of this component review.

Reviewed identities:

- `fixed256.rs`: `f284b4b05765dfc7eb02d069284284855c47f8051f0be273c3154850b2270b13`
- `solar_slab.rs`: `95c739430701e6f6305259bf2fe7873cffb82aa0703f9a2e866b4f2bd5ac6b1f`
- `raw_optics.rs`: `9f89574079f886b9e2681244f26fe62a5c163f0b7b593ab83193b279886d13aa`
- resolved parent: `6bca8cb75c115aaffc0e0279e322fbf3fc3d871fe3d830fedc6d093b7bc00f17`
- impact map: `c0862f0d029ce8d7640c589958059609d918600776ada6a45c9125367f3a4e1d`
- supplied final focused log: `solar-vectors-finish-r4.log` (14 PASS, 849 skipped)

## Findings

1. **HIGH — the production-facing boundary accepts multiple layers but proves only aggregate closure.** `solar_slab.rs:306-321` composes every supplied layer into one slab and discards the canonical per-layer `top`/`bottom` maps. Lines 327-370 then check only total-slab passivity and face-versus-integral closure. Opposing internal layer defects can therefore cancel. The canonical Python boundary reconstructs and checks every layer separately. Ordinary NG39 has exactly one resolved dry volume, so the narrow correction is to reject `layers.len()!=1` in `boundary_response`; keep `response`/`join` private for transparent and unequal-split mathematical tests. A multi-layer production API would instead require retained per-layer receipts and checks.

2. **MEDIUM — the same ordinary boundary admits states outside the qualified NG36/39 domain.** `response()` accepts any nonnegative covered mass and `boundary_response()` accepts cover through 1.0. Ordinary GenericCold authority is `4<=covered_mass_kg_m2<=11` and `0<cover_fraction<=0.04`. Enforce those exact limits at the one-layer production boundary. Current cover-1 smoke tests demonstrate the mathematical operator, not an admitted ordinary runtime state, and should use an admitted boundary vector or remain on a private mathematical helper.

3. **MEDIUM — the new authenticated solar-triple getter is bypassed by all reference comparisons.** `raw_optics.rs:118-134` computes the offset/order used by future production, but the 540/80 slab tests construct `RawLayer` directly from the r5 JSON. A wrong direct/diffuse offset or band order in `solar_triple()` would leave every comparator green. Add exact binary64-bit checks for all two directions x five stored triples against the accepted r5 input identities and reject band index 5. The NIR getters and ordered fixed256 normalization already have exact-vector coverage.

4. **MEDIUM — comparator expectations are not cryptographically bound to the reviewed artifacts.** `solar_slab.rs` uses `include_str!` for r5 and `fixed256.rs` does the same for the independent scalar JSON, but neither test asserts the accepted SHA. Editing either JSON can silently redefine expected matrices or normalization while Rust remains unchanged. Pin r5 SHA-256 `7ecaf3e806403ec134442c654e82c7ddf0884e9599506dbe9bcaeceedace6268` and scalar SHA-256 `fb72e57c26c2d7488e9b5c11be03d3c0209299041b1854a5b9c6dbbe5fc3966e` in the tests before parsing. The r5 schema/source custody may be asserted additionally, but it does not replace the immutable-byte identity.

## Verified portions

- The implementation imports every operand exactly into fixed256 and uses nearest-even 256-bit arithmetic throughout. The generator matrix matches the canonical delta-scaled equations; infinity-norm scaling is `<=1`; the Taylor recurrence includes terms `k=0..64` exactly; transfer-to-boundary recovery and repeated slab joining match the accepted reference.
- The corrected join includes the complete reflected denominator and all three interface products. Its `top`, `bottom`, response, and absorption composition have the canonical dimensions and orientation. No transparent shortcut or fallback remains.
- The one-slab boundary algebra correctly distinguishes total top net, snow face absorption, independently integrated snow absorption, floor absorbed power, and downward floor power. Cover weighting is tile-horizontal and applied once. Passivity and the fixed256 face/integral `1e-40` check are fail-closed.
- The r5 comparator enforces exact analytic zeros, same sign, finiteness, passivity, and at most two integer ULP for all 540 x 12 response coefficients and 80 x 5 receipt values. The focused tests also retain unequal split closure, denominator/domain negatives, exact authenticated NIR stored order, both independent normalized limb groups, reversed-order discrimination, and invalid-weight rejection.
- The direct dependency remains pinned `astro-float-num=0.3.7`, defaults disabled with `std`; the previously accepted fixed256 import/export backend is unchanged except `Debug` and ordered positive-group normalization. The new BEI paths and two exact-path CRITICAL impact-map entries conservatively route the affected component without weakening a suite or guard.

## Residual risk and missing evidence

The component remains unused by production, so dead-code warnings in the supplied log are expected but not accepted as final strict-lint evidence. The forthcoming integration must bind authenticated band direction, fixed floor albedo, per-clock geometry/allocation, four named NG39 operands, typed error mapping, independent end-to-end reconstruction, performance, full regression, dependency/security gates, and the frozen CLI. Phase crossing, full B, and default adoption remain HOLD.

## Verdict

**HOLD for solar slab component acceptance** until findings 1-4 are corrected and same-review verified. The fixed-precision Taylor/transfer/join arithmetic and the reviewed one-layer receipt equations otherwise have no primary numerical blocker.
