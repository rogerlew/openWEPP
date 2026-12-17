# Native B raw-optics correctness review r3

Reviewer: `native_recovery_correctness`

Evidence class: **Static**, with retained author-run logs inspected. I did not
execute Cargo or a trajectory.

## Verdict

**HOLD.** The direct stored-node projection, boundary dense-refinement source
guard, and combined passive-tail reporting are corrected. One actual-longwave
conversion site and the mandatory meaningful negative coverage remain open.
This is only a raw-optics fix-verification verdict; it is not solver,
trajectory, full-B, or default qualification.

## Remaining findings

1. **HIGH — the prepared path retains the overflow-prone actual-LW conversion.**
   `ColdThermalForcing::from_longwave` now uses the safe association
   `(sqrt(lw)/sqrt(SIGMA)).sqrt()`, but
   `ColdThermalPrepared::from_actual_longwave` still uses
   `(lw/SIGMA).sqrt().sqrt()`. A sufficiently large finite actual LW therefore
   overflows before the prepared path reaches its physical/angular guards.
   Centralize one checked `sky_temperature_from_longwave` helper and call it
   from both sites.

2. **MEDIUM — the boundary guard lacks a path-sensitive injected regression.**
   The source now constructs an alternating 17-node stored-mass fit and compares
   it with the full fit on 257 dense points. The test still calls only generic
   `qualify_refinement` directly, so it would pass if `fit_boundary` stopped
   invoking the guard. The smallest meaningful negative is a degree-17
   Chebyshev vector on the 33 nodes: it leaves boundary coefficients 21--32
   effectively zero while aliasing on the alternating 17-node fit, and must make
   `fit_boundary` return `Domain("thermal refinement")`.

3. **MEDIUM — the promised actual-LW/domain matrix is incomplete.** The focused
   test now proves `ColdThermalForcing::from_longwave(..., f64::MAX)` is accepted,
   but does not exercise that forcing through a response, does not cover the
   prepared conversion site, and omits zero and negative actual LW plus explicit
   nonfinite cover/snow/litter controls. Add negative/NaN/infinity rejection,
   zero-LW direct and prepared finite responses, a large-finite direct response,
   and a unit check that the shared conversion remains finite at `f64::MAX`.
   If the prepared maximum later fails its legitimate forcing-dependent angular
   qualification, assert that later typed cause rather than a ratio/Planck
   overflow.

## Closed r2 findings

- Public direct `chebyshev_factor` now reads the exact stored mass nodes and
  values, uses the shared pivoted Chebyshev-Vandermonde solve, and evaluates the
  resulting coefficients. The regenerated-node DCT path is gone.
- `fit_boundary` now uses alternating stored nodes for a coarse fit and performs
  its dense full/coarse comparison before truncating to degree 20.
- The prepared two-dimensional stored-node/coarse refinement and all-four-
  channel angular checks remain intact.
- Tail r3 exactly sums the r2 short/long Decimal interval endpoints and publishes
  a combined outward interval and maximum absolute omitted correction for each
  bilateral vector and the actual 213.7 W m^-2 control. It correctly states that
  this is separate uncertainty reporting with no invented physical threshold.

## Retained execution evidence

- `native-b-raw-optics-final-qualification.log`: 2 qualification tests passed.
- `native-b-raw-optics-final-focused.log`: 7 focused contract tests passed.
- `native-b-raw-optics-final-clippy.log`: strict `-D warnings` passed.

Those logs bind the reviewed source behavior but do not exercise the remaining
prepared-site conversion or boundary-path negative.

## Reviewed hashes

- `raw_optics.rs`: `e921ec4085d5b63fe853cafbe33fd73ed0a3283c58bffbee48b36f9b14c9e8f7`
- `native_cold_raw_optics_contract.rs`: `bd4f027c6df988ec1ff1dac4a0034ece530342bb00cd7b9d3bcbcd34534692f7`
- `native_b_raw_tail_r3.py`: `85182c05a3c2e57cc7da8e53aca53cc9e5e1d94fb43ccdeec59198921309eb9a`
- `native-b-raw-tail-r3.json`: `92eafee0ab54d79686e76210b32e9db7a2b42ff040169c20f0575da3905b90d2`
