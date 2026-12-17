# NG40 production kernel primary review R1

**Evidence class: Static + supplied focused logs.** I reviewed the eight frozen orchestrator files recorded by `phase-source-preservation-r2/source.json` against adopted SC-NATIVEGROUND-001 revision 40 and SnowCover revision 3. Their live SHA-256 values exactly match the preservation record. I inspected the supplied `cold-wet-daylight-r2.log` and `phase-runid-inward-focused-r2.log`; each records one focused passing kernel/owner test. The retained NG40 red logs are failures, not current green evidence. I did not run Cargo, inspect the actively changing runner/output files, or review the independent Python reference.

## Findings

1. **HIGH — an exact `Hs == 0` cold RK stage is rejected instead of becoming the phase boundary.** In `native_ground/resolved/solver.rs`, `Clock::stage` returns `ColdCrossing` only when `initial_heat + y.heat() > 0`. If an RK stage lands exactly at zero, it continues to calculate `Ts == Tf`, then the cold `phase_ok` branch requires `ts < TF` and returns `Unsupported("resolved snow phase")`. Revision 40 expressly permits `Ts == Tf` only as the exact endpoint/isothermal response and requires an exact-end vector. Route the equality through the dedicated immutable crossing/endpoint path (without retaining the trial), and add a test whose cold proposal lands bit-exactly at zero, including a clock-end case with zero liquid-facing integrals.

2. **HIGH — the generic warming prefix accidentally re-enables the historical May vapor reversal selector.** `Clock::integrate` disables `historical_vapor_guard` only for `Segment::Cold { optics: GenericCold }`. The NG40 `Segment::Warming { optics: GenericCold }` therefore applies `multiple cold vapor reversals` / `reverse frost trajectory`, even though revision 36 states that the ordinary generic physical clock has no historical nonnegative-exchange trajectory guard and revision 40 requires disjoint gross frost/sublimation reconstruction. Disable this historical selector for the entire GenericCold phase-capable sequence while retaining gross directions, refinement and closure. Add a warming-prefix direction/reversal vector demonstrating accepted gross F/S and correct age/history, plus corrupt gross/sign controls.

3. **MEDIUM — the canonical adaptive accept/reject loop is substantially duplicated and has already diverged.** `integrate_generic_cold_prefix` copies most of `Clock::integrate` (proposal ordering, coarse/two-half comparison, support cap, growth, rejection count, progress and telemetry) solely to surface `ColdCrossing`. The two copies now differ in vapor-guard behavior and are liable to drift when the canonical cap/refinement rules change. Centralize the loop with a typed crossing outcome/policy; the dedicated crossing must alter only its terminal outcome, not duplicate the numerical controller. Per the package duplication policy, retaining both requires explicit proof of intentional equivalence for every shared controller rule.

## Verified source behavior

- The candidate owner is cloned before either half-hour clock, and the live owner is not mutated on first/second-clock, closure or hydraulic rejection. Phase material, cover/history, IDs, ground state and receipts commit only through the returned pending carrier.
- The phase continuation carries the forcing-bound GenericCold thermal/solar response into Warming and Draining; it does not fall back to the historical arrival optics.
- The remainder retains signed C/E, melt, drainage, phase heat, directional vapor energies, snow/litter radiation, contact and all ten soil faces. `thermal_closure` includes the paired inward snow-drain mass/enthalpy exactly once, and Direct verifies that pair against each retained phase record before hourly aggregation.
- Wet litter is carried through subsequent cold clocks on the liquid-capable ground path. Snow remains on the cold saturation law; litter vapor uses the native ground receiver projection.
- Frost then condensation history IDs include the sealed run/tile/provider/clock identity; endpoint mixing occurs after the positive-duration phase interval, and the stored survivor age is distinct from the later endpoint-mixed age.
- The current phase endpoint focused test demonstrates a positive drainage/history/right-endpoint case, and the wet-daylight test demonstrates nonzero receiver vapor exchange. These are meaningful component tests, not the required NG40 matrix.

## Mandatory missing evidence

Before kernel acceptance, execute source-bound positive and negative cases for every revision-40 boundary: independent onset time within `1e-6 s`; coarse/fine prefix and remainder; inward-only, outward-only and zero-vapor remainders; exact-end; carried `Hs == 0` next-clock entry; endpoint recooling; signed gross/age/history reconstruction; nonpositive/reverse Q, D or melt; cold/incapable litter; capacity and optical exits; exhausted/disappeared ice; second crossing; and late second-clock rollback/retry equality. Each positive must check snow, litter, every soil face, elapsed time, report operands, cover/history, IDs and whole-hour atomic closure rather than only outcome discriminants.

The supplied evidence does not include a current passing run of the direct solver crossing test, the full critical regression, strict lint, V3 publication, or an authentic full-May phase trajectory. Those omissions are not converted into acceptance by the static source review.

## Verdict

**HOLD.** The implementation has a coherent transactional phase carrier and materially correct gross/receiver plumbing, but the exact-zero boundary defect and the misplaced historical reversal guard violate the adopted physical regime. The duplicated adaptive controller is an additional maintainability/correctness blocker. No production phase, full-May, full-B, publication, security, or default qualification is granted.
