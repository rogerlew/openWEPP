# Solar reference primary correctness review R1

**Reviewer:** `/root/native_recovery_correctness` (independent primary correctness/numerics)  
**Evidence class:** Static source/canonical-method review plus a read-only exact binary64 geometry-order comparison and JSON passivity scan. I did not run the generator, Cargo, or a trajectory.  
**Scope:** Independent solar reference only; no Rust slab or production integration acceptance.

Reviewed identities:

- `solar_reference.py`: `2661e75700f0787c8f4223ef22ddcaf2b79a622880197edda469ddc9e0ec53c5`
- `solar-reference-r4.json`: `deafd3602b5485d4c7aeb297b0f7d44587fb40bb373ed2a8d5f1863be2b51e97`
- supplied r4 log: `d1f42c41b3c4ff1dd1ed6afb0692868827164940ddfbd9e9253af6cbc0a8e224`
- canonical slab source: `81f00f59b4b9e92bdb67f63c0553cf3867cced95c86547c5d1c5ca4bb653ea3a`

## Findings

1. **HIGH — the claimed actual-control effective cosines use a different binary64 fold from production.** `solar_reference.py:182-202` accumulates separate Neumaier sum/correction pairs for each half-clock and then combines the two totals. `resolved/radiation.rs` uses one ordered `CompensatedSum` for all positive samples in the hour. Replaying both orders gives one-ULP differences at UTC hours 0, 2, 13, 16, 19, and 20; for example hour 0 is reference `0x3fd9ef36ae9dc113` but production-order `0x3fd9ef36ae9dc112`. The r4 response vectors therefore do not bind the exact production input at six advertised `control_hour_*` cases, including the UTC0 expected-red fixture. Keep the independent geometry/refinement check separate, but generate component input vectors with the exact canonical production ordered fold. Add fixed expected-mu bits or a mutation negative so the per-half refactor cannot recur, then regenerate the one corrected artifact.

2. **MEDIUM — the source does not enforce passivity over the advertised 540 response-matrix domain.** `response()` at lines 102-126 returns its matrix after only domain, denominator, and join checks. The passivity assertions at lines 142-154 occur only in the 80 boundary cases at mass 7.5 and mu 0.5/1.0; they do not cover masses 4/11 or the fixed and actual-control cosine response matrices. My direct scan found no negative rounded coefficient in the frozen r4 JSON, so this is an evidence/guard defect rather than a demonstrated bad optical value. On regeneration, assert every full, equal-split, and unequal-split response coefficient is finite and nonnegative before encoding, so the claimed passivity domain is executable and a wrong-sign reference cannot become a comparator target.

3. **LOW — invalid-domain negatives do not exercise the finite-input obligation.** The predicates at lines 102-103 and 129-131 omit explicit finiteness for `response` and for boundary incidence; the retained negatives cover negative tau/mu, omega > 1, and a zero join denominator only. Authenticated production vectors are finite, so this does not alter the current numeric outputs, but the corrected run should add at least a nonfinite optical operand and nonfinite boundary-incidence rejection and require `DomainError`, matching the canonical fail-closed domain instead of relying on a later mpmath failure.

## Verified portions

- Raw asset length/header/SHA, offsets, direct/diffuse ordering, binary64 import, solar triples, and positive NIR weight normalization are consistent with the canonical raw-basis layout. The normalized NIR values are not serialized here; that is acceptable only because the separate exact integer/rational scalar record and integrated Rust normalization tests own that identity.
- The delta-scaled generator, horizontal-beam convention (no division by mu), `mp.expm` scaled transfer, upward-boundary recovery, canonical join, floor composition, layer face orientation, tile cover weighting, snow/floor receipts, and integrated-versus-face equations match the canonical slab source. The 1e-40 tolerance is constructed inside each precision context.
- Equal and unequal split composition are meaningful; the unequal 1/3+2/3 path prevents the equal-half test from merely replaying the same doubling path. The retained r4 precision record shows 70/100-digit binary64 projection agreement.
- The response/boundary coverage cardinalities and raw cases match their declared inventories. The transparent analytic zero is correctly distinguished from an arbitrary underflow-rounded zero. The original r1 passivity defect and overwritten first two generator failures remain disclosed custody limitations rather than acceptance evidence.

## Residual risk and missing evidence

Even after these reference fixes, Rust comparison within the prospectively frozen 2-ULP rule, exact NIR normalization, production-domain guards, face/closure checks, performance, full-day trajectory, full-B phase handling, security, and default adoption remain separate and HOLD.

## Verdict

**HOLD for solar-reference acceptance and Rust comparator qualification.** The underlying high-precision slab/boundary method and the frozen physical vector inventory are sound, but the exact actual-control input custody must be corrected and the response-domain passivity claim made executable before r4 can serve as the independent oracle. No production or trajectory conclusion follows from this HOLD.
