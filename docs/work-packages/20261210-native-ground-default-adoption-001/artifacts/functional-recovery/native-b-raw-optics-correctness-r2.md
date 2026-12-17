# Native B raw-optics correctness review r2

Reviewer: `native_recovery_correctness`

Evidence class: **Static**. I inspected the frozen source, focused tests, canonical
NG36/NP16 authority, and the revised passive-tail calculation. I did not run
Cargo, the focused test binary, or a trajectory in this review.

## Verdict

**HOLD.** The prepared two-dimensional response now uses the stored mass nodes
and the angular check visits all four channels, but three parts of the original
review remain incomplete. This verdict is bounded to raw thermal preparation
and its tail evidence. It is not a cold-solver, ordinary-trajectory, full-B, or
default-adoption verdict.

## Findings

1. **HIGH — the direct raw projection still bypasses the stored mass nodes.**
   `ColdThermalPrepared::{from_actual_longwave,fit_boundary,fit_2d}` now decodes
   `ColdRawBasis::mass_node` and solves the exact stored-node Chebyshev
   Vandermonde. However, public `prepare_cold_thermal_optics` still calls
   `chebyshev_factor`, which regenerates `cos(j*k*pi/32)` DCT coefficients and
   never reads the stored node values. That direct result is also the focused
   tests' raw reference/golden, so prepared-versus-raw comparison does not
   independently establish stored-bit projection. Use one shared canonical
   stored-node interpolation operator for both direct and prepared projections;
   do not retain a parallel regenerated-node algorithm.

2. **HIGH — boundary/sky columns still have no alternating-node dense
   refinement guard.** `fit_boundary` checks the omitted mass coefficients only.
   Unlike `fit_2d`, it constructs no alternating stored-node coarse fit and makes
   no dense/interior full-versus-coarse comparison, although the canonical r23
   qualification applies that comparison to the sky/boundary columns as well.
   The injected test calls only `qualify_boundary_omitted`; it cannot demonstrate
   rejection of a between-node boundary defect. Add the stored-node coarse
   boundary interpolant, dense mass comparison at the prescribed `1e-4 W m^-2`
   tile bound, and an injected between-node rejection.

3. **MEDIUM — actual-longwave domain/custody coverage remains incomplete.** The
   new finite check correctly rejects `ColdThermalForcing::new` when finite sky
   temperature produces nonfinite `sigma*T^4`. But `from_longwave` still forms
   `(lw/SIGMA).sqrt().sqrt()`: sufficiently large finite `lw` overflows during
   division and is rejected even though the admitted actual forcing is finite
   and sky is not material-fit bounded. Use an overflow-safe fourth-root
   association and test zero, negative/nonfinite, and large finite actual LW.
   Also retain explicit nonfinite/boundary cases for cover, snow and litter.
   The current added matrix covers huge-sky rejection and infinite LW, but not
   zero-sky or large-finite exact actual-LW custody.

4. **MEDIUM — tail r2 correctly bounds the bilateral formulas per omitted band,
   but does not yet report their combined omitted correction.** The revised script uses
   `Ts=270 K`, all six bilateral sky/litter vectors, actual `LW=213.7 W m^-2`,
   `f=.04`, and passive intervals `a in [0,1]`, `c in [0,.96]`, and
   `b-.96 in [-.96,.04]`. Its interval multiplication and cross-term addition
   correctly bound the authoritative snow and litter correction formulas.
   However, it leaves the short- and long-wavelength intervals separate and
   provides no outward combined interval or maximum absolute omitted correction.
   For example, the conservative
   `300/270/280 K`, `f=.04` snow upper bounds combine to approximately
   `1.25119e-4 W m^-2`. Publish the combined bounds and maximum absolute value
   as the separate passive omitted-correction report required by r22/r23. The
   authority intentionally models snow as transparent outside the band and
   specifies no quantitative tail acceptance threshold; therefore this finding
   does **not** request a new PASS/FAIL tolerance, and the `1e-4` interpolation
   bound must not be repurposed as one.

## Verified corrections

- The embedded asset digest, size, and layout remain unchanged.
- The prepared boundary and emission fits decode the stored 33 mass nodes and
  use pivoted finite Vandermonde solves; the 2-D coarse fit uses alternating
  stored mass nodes and the dense full/coarse comparison.
- The former DCT-I upper-endpoint-normalization defect is absent from those
  stored-node prepared fits.
- Angular preparation iterates all four thermal channels rather than channel
  `a` alone; the face-absorption guard remains separate.
- The constructor rejects nonfinite derived downward longwave.
- Existing signed snow/litter formulas, material-temperature support, strict
  cold snow endpoint, and raw asset custody remain unchanged.

## Evidence limits

The author reported a seven-test focused matrix and Clippy success, but no new
focused log was present in the reviewed artifact directory and this reviewer did
not rerun it. The revised tail calculation is static qualification evidence, not
a result-bearing trajectory. Wavelength-tail acceptance, cold-solver coupling,
ordinary V2 output, performance, full B, and default adoption remain open.

## Reviewed hashes

- `raw_optics.rs`: `ddf14b0b01d38c622e95d6578f4290ad616da54bc7b8d3261f185e38dcdb9c2e`
- `native_cold_raw_optics_contract.rs`: `3322f68e4e32d492c7ac5aecd9485e325e0e35021d8ade4d5e0e8b20e717344c`
- `cold_raw_basis_v1.bin`: `183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`
- `native_b_raw_tail_r2.py`: `91d15439576b68dacc22c383de54fc206a89cc3028e18941b7e806ae3156644f`
- `native-b-raw-tail-r2.json`: `b3e8dde4353cd2f43dbc97e62701c8dd3baf5884c12d5b7f271eea73d625a580`
