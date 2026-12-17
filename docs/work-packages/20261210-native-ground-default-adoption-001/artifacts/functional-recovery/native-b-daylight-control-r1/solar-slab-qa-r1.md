# Secondary QA — fixed-256 solar slab component

**Scope:** frozen component files `resolved/fixed256.rs`, `resolved/solar_slab.rs`, `resolved/raw_optics.rs`, their parent module declarations, and the exact `astro-float-num = 0.3.7` dependency.  This is not a production shortwave join, strict-lint, full-regression, trajectory, or default-adoption review.

## Static evidence inspected

- The slab is crate-private and has no public bypass.  It receives authenticated trailing optical triples and NIR weights only through `ColdRawBasis`, which validates embedded length, header, layout, finite values, and SHA-256 before extraction.
- Arithmetic failures are closed `SolarSlabError`/`FixedError` results.  The implementation rejects non-finite or out-of-domain operands, nonpositive cover/cosine/denominator, negative radiation, failed snow-face/integral closure, and invalid NIR weights; it does not introduce a fallback or a normalization-by-clamping path.
- Matrix/reference tests compare production fixed-256 Taylor output against separately computed, hash-bound mpmath/expm vectors.  They cover all 540 matrix and 80 boundary cases, preserve exact zero bits, require same-sign finite values before the explicit two-ULP comparison, and assert runtime passivity.  Split-layer closure, reversed NIR order, and nonpositive/nonfinite NIR cases are non-tautological controls.
- The exact pinned, std-only `astro-float-num` dependency and no new public API are appropriate for the component boundary.  Earlier backend acceptance is reused for raw binary64 import, ties, subnormals, and fixed-precision conversion.

## Ran evidence inspected

`solar-vectors-finish-r4.log` records 14 focused tests passing (849 skipped), including the 540/80 vector receipts, group-order and invalid-weight negatives, unequal split, and face/integral closure.  I did not run Cargo.  The log also truthfully records existing dead-code warnings because this component is intentionally unconnected.

## Findings

No blocking component defect found.

## Non-blocking / required integration follow-up

- The observed dead-code warnings are acceptable only at this isolated-component stage.  The actual production join must make the component live without broad `allow` suppression, then pass the package-required strict clippy and relevant full gates.
- The present tests establish component receipts, not ordinary runtime dispatch, publication, or end-to-end conservation.  Those remain required at the join.

## Bounded verdict

**PASS — component QA.** The reference comparison, custody, typed guards, and test controls are adequate to proceed to the separately reviewed production integration.  No production/default qualification is implied.

## Same-review fix verification — r5

**Static:** `solar_slab.rs` SHA-256 `cd58eecef04802123fbff0f382aaf0780f362759af29adcd372fc82847bfea40`; `raw_optics.rs` SHA-256 `e39b7698bd8e836a2477f0ad03de076a8fbce0493a5ae526b4a035ac90437ad2`.

The previous permissive boundary shape is closed: `boundary_response` now requires exactly one layer, cover in `(0, 0.04]`, and mass in `[4, 11]`; the added discriminating test exercises two layers plus both cover and mass sides.  The raw-basis test reads the independently hash-pinned r5 JSON and checks all ten direct/diffuse, five-band triples by exact binary64 bits, including the out-of-range band-5 rejection.  The comparator fixture itself remains SHA-pinned in the slab matrix test, so a local JSON change cannot silently redefine acceptance.

**Ran evidence inspected:** `solar-vectors-finish-r5.log` records 19 focused tests passed (846 skipped).  I did not run Cargo.

**Disposition:** PASS for the narrow fixes.  The component-only limitations above remain unchanged: actual production use, warning-free strict lint, full regression, and real CLI evidence are still pending.
