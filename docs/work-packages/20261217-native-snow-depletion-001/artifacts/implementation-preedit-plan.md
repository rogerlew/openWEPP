# Pre-edit continuous-response plan

State: `IMPLEMENTATION`; this is a frozen plan, not canonical science
authority or a qualification result.

## Localized boundary

The unchanged frozen May CLI is reproduced at source `a38384255d825295a3778b6e24a69c7f882cd520` and fails before publication with `NG-E-003 generic endpoint snow support`.  The current `generic_endpoint_mix` combines the accepted survivor and one sealed right-endpoint receipt, then enforces the Revision-36 covered-mass interval `[4, 11] kg m^-2`.

At clock ordinal 35, retained producer-localized operands are:

| Field | Value | Units | Role | Owner/source |
| --- | ---: | --- | --- | --- |
| survivor mass | 0.045769227138582863 | tile `kg m^-2` | accepted pre-endpoint material | GenericCold transport |
| endpoint receipt mass | 0.03456 | tile `kg m^-2` | one right-endpoint credit | frozen NP20 wire receipt |
| final mass | 0.08032922713858286 | tile `kg m^-2` | post-endpoint material | material owner |
| `f_pre_flux` | 0.027676284124843353 | 1 | post-endpoint covered geometry denominator | SC-SNOWCOVER proposal |
| `S/f` | 2.902457092008103 | covered `kg m^-2` | response-support coordinate | resolved optical admission |

This is not a tile/covered-unit alias: mass is tile-horizontal, and the denominator is the source-defined post-endpoint cover candidate.  The elapsed clock uses carried fraction, and endpoint P/H is applied once, as required by SC-SNOWCOVER-001.  The endpoint final state is outside the current cold-only response support.

## Regime and solver map

| Physical predicate, selected before iteration | Canonical algorithm | Result / no-success boundary |
| --- | --- | --- |
| no material | existing bare ground transaction | no snow response |
| resolved dry material, `Hs < 0`, supported response | `solver::generic_cold_clock`, RK4 step-doubling | ordinary cold result |
| accepted warming prefix reaches `Hs = 0`, or carried `Hs = 0` | Revision-40 Warming coordinate plus isothermal drain remainder | V3 phase result or typed unsupported boundary |
| missing/corrupt/foreign response asset, nonfinite/outside 1--11 coordinate, unsupported phase/receiver state | typed rejection with no owner/publication mutation | no fallback or clipping |

`generic_endpoint_mix` is a material/receipt join, not an alternate numerical solver.  The proposed 1--4 and retained 4--11 response intervals are selected from the physical covered-mass coordinate before the existing RK4 method begins; they are not a convergence or failure fallback chain.

## Bounded source-backed design

Generate a new immutable low-support raw transport asset for `1 < S/f <= 4 kg m^-2`, using the reviewed full-spectrum slab transport at 33 Chebyshev nodes on `[1,4]`, two angular levels, and the retained 4,336 wavelength quadrature.  Keep the frozen `OPENWEPP_COLD_RAW_BASIS_V1` digest and input field unchanged.  Bind the extra engine asset by a new identifier, exact layout/length/digest and producer provenance; reject absent, foreign, corrupt, nonfinite, or wrong-layout bytes atomically.

The low asset and unchanged V1 asset join at exactly 4.  Qualification must demonstrate their one-sided material response agreement at 4; there is no interpolation across the old 3--4 gap and no extrapolation beyond either asset.  Inside each qualified interval, the existing source-backed spectral/thermal interpolation method may be used only after the new asset's angular, spectral, omitted-series, interpolation, passivity, and reciprocal-exchange bounds are regenerated and accepted.

The bounded workload is one new transport generation: 4,336 wavelengths x 2 angular levels x 33 mass nodes with the reviewed eight-worker driver.  A direct timing probe is currently blocked because the active `.venv` has SciPy 1.16.3/NumPy 2.5.2 but lacks the recorded `miepython==3.0.2`; the retained reference environment requires NumPy 2.2.6, SciPy 1.15.3, miepython 3.0.2 and mpmath 1.3.0 with `libstdc++.so.6`.  No generation result is accepted from the mismatched environment.

## Required pre-production predicates

1. Contract-first amendments to SC-NATIVEGROUND-001 and SC-NATIVEPARAM-001 name the low-support asset, exact domain, selector, boundary continuity, typed error, V1 preservation, and no-fallback rule.
2. Raw transport asset: independent angular-level difference, spectral quadrature/refinement, omitted-series bound, finite/passive face response, and reciprocal snow/litter exchange across 1, 3, 4, and 11.
3. Response tests: strict rejection at `S/f <= 1`, `S/f > 11`, corrupt/foreign asset, and mutation-free error; accepted two-sided points around 3 and 4, with exact 4 assigned to the existing V1 path.
4. Chronology tests: unequal carried/proposed fractions, one right-endpoint P/H credit, nonzero process drainage becoming only next-clock `D_prev`, history receipt uniqueness, and late-second-clock rollback.
5. Actual forcing: ordinal-35 response computation is finite and passes response qualification under frozen May forcing; this does not itself claim a successful May day.
6. Phase/publication tests remain required if the integrated day reaches an isothermal/depletion event: no forced melt, one receipt, mass/energy/elapsed-time closure, V3 readback, and no orphaned output on rejection.

Selected focused execution order after authority/test edits: low-asset generator and independent qualifier; raw-optics and response-boundary tests; GenericCold endpoint/cover chronology tests; unchanged-May CLI candidate.  Root retains full validation and qualification scheduling.
