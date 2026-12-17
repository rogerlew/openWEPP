# Fixed256 backend primary correctness review R1

**Reviewer:** `/root/native_recovery_correctness` (independent primary correctness/numerics)  
**Evidence class:** Static source and pinned-upstream inspection; supplied focused execution evidence inspected. I did not run Cargo.  
**Scope:** The standalone fixed-256 arithmetic boundary and pinned dependency only. No solar slab, production SW join, trajectory, full-B, security, performance, or default qualification.

Reviewed identities:

- `fixed256.rs`: `50be83d2ddc101503b948ae6b59bdfd7c64c6631eaa594229844cddcdb0c3e08`
- orchestrator manifest: `b8fb2941b41f318bc1a915081292d7fde2fbf587697ff76b5b137249679bb8b8`
- lockfile: `fd4eaefe8115f677ef1894eafe42250e9806c2a061974180e3a2cc459e0d9f61`
- independent exact scalar record: `fb72e57c26c2d7488e9b5c11be03d3c0209299041b1854a5b9c6dbbe5fc3966e`
- final focused raw log: `40cc91bfe2545afafb643917b07bc3ebb33ef4d094c42eebc756668daa72bdba`

## Findings

No blocking correctness finding in this bounded component.

## Correctness assessment

- The f64 importer decodes sign, exponent, and fraction bits directly. For a normal it constructs `(2^52+fraction)<<203` with raw exponent `exponent_bits-1022`; for a subnormal it normalizes the nonzero fraction and uses exponent `highest-1073`. Under the upstream public representation `M * 2^(e-p)`, both are exactly the original IEEE value. Signed zero is separately preserved. This avoids the inspected upstream `from_f64` subnormal exponent defect rather than silently patching or falling back to it.
- The exporter derives the physical top exponent as `e+highest-p`, rounds a normal to 53 significant bits, and rounds a subnormal in exact `2^-1074` units. Guard/sticky/tie-to-even handling is integer-only; significand carry increments the exponent; subnormal carry produces minimum normal; overflow is typed. Sign is applied after magnitude rounding, so the same rule covers negative values and signed underflow zero.
- `add`, `sub`, `mul`, `div`, and `sqrt` all request exactly 256 bits with `RoundingMode::ToEven`; invalid arithmetic is returned as `FixedError::Operation`. Comparison remains at fixed precision rather than converting to f64. There is no alternate precision, retry, default, or fallback path.
- The independent integer/rational record agrees with the exact 256-bit nearest-even `sqrt(3)` mantissa asserted by the Rust test. The final focused evidence exercises exact normal/subnormal imports, signed zero, max finite input, normal ties/neighbors/carry, minimum-subnormal and normal boundary behavior, typed overflow, arithmetic/domain errors, the independent sqrt vector, and a comparison distinguishable only beyond f64 precision. It reports 6/6 PASS. Earlier provisional r4 PASS and later r7 FAIL remain retained and are not treated as acceptance evidence.
- The code uses public `Word`/`WORD_BIT_SIZE` and reconstructs canonical `u64` vectors through that layout, avoiding a hidden 64-bit-word dependency. The pinned crate is exactly `astro-float-num=0.3.7`, defaults disabled with `std`, and its registry manifest declares MIT.

## Residual risk and missing evidence

The module is intentionally not yet used by production and therefore emits dead-code warnings in the focused log. Integration must remove or narrowly justify those warnings and retain strict workspace lint. Dependency/security admission and the repository's known cargo-deny posture remain separate gates. The backend review does not establish matrix/Taylor implementation, normalized band weights, slab passivity/denominator/face closure, binary64 optical agreement, performance, or any daylight trajectory.

The prospectively frozen supplementary comparison of finite nonzero response coefficients/unit-power receipts within 2 integer ULP of independently and correctly rounded `mp.expm` binary64 results is acceptable only as a cross-implementation check. Analytic zeros remain exact; sign, finiteness, passivity, denominator, raw/scalar identity, and physical closure criteria cannot be relaxed by that allowance.

## Verdict

**Bounded PASS for the fixed256 backend component.** It is suitable for use by the forthcoming reviewed slab implementation, subject to integration, independent slab vectors, dependency/security gates, and all existing scientific HOLDs. This is not production daylight, full-B, or default acceptance.
