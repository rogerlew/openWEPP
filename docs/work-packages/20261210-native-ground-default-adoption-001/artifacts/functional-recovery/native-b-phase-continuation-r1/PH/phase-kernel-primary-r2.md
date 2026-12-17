# NG40 production kernel primary review R2

**Evidence class: Static + supplied focused runs.** I performed same-review verification of the three R1 findings on the frozen 11-file cut recorded by `phase-source-freeze-r3/source.json`. The reviewed solver SHA-256 is `b32299b7295e20e7df58f0e46c449658104634de60e9ec56f7c6e4ddfe7f477c`; the preservation manifest reports exact reconstruction from checkpoint `c1d11f02bcb91983464e073e7bbb8307a224c24c`. I inspected `controller-unify-r2.log`, `kernel-warming-direction-r2.log`, `kernel-exact-end-r2.log`, `kernel-exact-zero-r1.log`, and `final-kernel-focused-r1.log`. The final focused record reports six orchestrator and five runner tests passing. I did not run Cargo concurrently with the full regression, review an authentic trajectory, or re-audit unchanged kernel science.

## Findings

No new source blocker was found in the three corrected scopes.

## Same-review fix verification

1. **R1 HIGH exact-zero boundary — CLOSED.** `Clock::stage` now detects `initial_heat + y.heat() >= 0` for the GenericCold cold segment before ground-state inversion or raw-cold optics. It returns the typed `ColdCrossing` outcome, leaving the attempted ledger uncommitted so the warming solver restarts from the immutable accepted prefix. The bit-exact zero test constructs an exact `Hs == 0` trial, verifies the crossing outcome and verifies that the trial ledger is unchanged. The exact-end report test separately requires zero remainder and bit-exact zero C/E/melt/drain/drain-H/phase-heat operands. A physical cold trajectory whose event lands at clock end remains part of the mandatory NG40 matrix; the component test does not overclaim that trajectory.

2. **R1 HIGH historical vapor selector — CLOSED.** The one controller now exempts `Cold`, `Warming`, and `Draining` whenever their optics are `GenericCold`; historical May/arrival paths retain their original guard. The physical warming fixture selects humidity between the start and Tf saturation values, runs the actual solver and obtains both positive frost and sublimation gross operands with finite age and accepted steps. The gross-cancellation test also proves that opposite directional operands cannot compare as a net-zero ledger.

3. **R1 MEDIUM duplicated controller — CLOSED.** The duplicate `integrate_generic_cold_prefix` loop has been removed. `integrate_outcome` is now the sole coarse/full plus two-half accept/reject controller, owning the initial support, cap/CFL application, fine/coarse agreement, growth, halving, progress minimum, 64-rejection bound, vapor policy and test telemetry. Ordinary callers use a typed `Complete` wrapper that rejects an impossible crossing; GenericCold alone consumes `ColdCrossing(prefix)`. This preserves one numerical controller while keeping the crossing outcome explicit.

## Residual risk and missing evidence

- The required revision-40 scientific matrix remains incomplete: authentic independent onset; physical exact-end; inward-only, outward-only and zero-vapor remainders; coarse/fine prefix/remainder comparisons; endpoint recooling; signed age/history; reverse/nonpositive Q/D/m; cold/incapable/capacity/optical exits; disappearance/exhaustion; second crossing; and late-clock rollback/retry equality.
- The final focused runs are not a full critical regression, full V3 inherited-body/conservation audit, or independent physical trajectory. The parent full suite was still running during this review.
- Publication, runner/output completeness, full-May success, full B, security and default activation remain outside this bounded fix verification.

## Verdict

**PASS for the three R1 kernel fixes; overall phase qualification remains HOLD.** The exact-zero dispatch, GenericCold gross-direction policy and canonical controller are corrected and supported by discriminating focused tests. This does not waive the missing NG40 matrix, independent trajectory, full regression or publication qualification.
