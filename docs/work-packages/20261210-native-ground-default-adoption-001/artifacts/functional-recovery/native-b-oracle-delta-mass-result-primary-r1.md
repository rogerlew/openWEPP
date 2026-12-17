# Native B delta-mass corrected result — primary correctness review R1

**Static:** inspected the two frozen result logs and execution records against the corrected protocol and prior exact-source production regression. I did not rerun a command or edit source.

Evidence identities:

- full-oracle log: `99f0b6819b8b9de29900b2de408b4367ba5028e6f91b828630bbed9f11cc13b9`
- carried-pair log: `560f3744c7f38a6e41e4910ef6f992c430ccd8c65ed28f4cf42544503ef94799`
- full-oracle execution record: `d01781001a454e871ec3f30a0f570963559eb854aad05bf776a6e75f2daeb538`
- carried-pair execution record: `5459f97e1dc1f7c1266150b1ad2d1e22ad66073eb7595b3e80fd00ada0bc6ca2`
- oracle/wrapper: `f3b5d205725aeccbcfc5c8d9a9a93e10972115d45b7ec6d36c9d8a8e566afc94` / `6ae9e527446c6e26d0b41d472a9b46e5a066de9d8e66372d16823b61a8b58869`
- immutable manifest/producer: `973f21a6765c8545d07a3f4039d1dce5744d0ecd066592d2d39ce4f2103e333f` / `b984bfe3f74e14fe489f34354a20d4add22dd368817effc86d334450eb685422`

## Findings

No blocking findings for the bounded ordinary prescribed-cold full-day milestone.

The two execution records bind the exact reviewed sources, immutable comparison manifest and producer output, record source unchanged, and show the prospectively authorized runs starting together at `2026-12-17T10:06:30.505Z`. The current full oracle exits 0 after 44.334 s with `result:"PASS"` and no failed predicates. It evaluates 38 occupied clocks and retains independent ground/snow/gross/closure checks; whole-day mass and ice residuals are about `-3.40e-18 kg m^-2`, energy residual about `-5.33e-9 J m^-2`, and the detailed litter residual about `6.24e-10 J m^-2`, all accepted by the unchanged oracle predicates.

The separate carried run exits 0 after 49.644 s. Both the 10-s and 3-s arms report producer comparison PASS with no failed predicates across the same 38 occupied clocks. Their history refinement also passes: the worst difference is clock 19 at `-5.820766091346741e-11 kg m^-2`, within the unchanged `1e-9 kg m^-2` limit; there is no first history failure.

The execution diagnostics are internally consistent with the reviewed coordinate correction. Coarse/fine arms record 7046/22959 accepted steps and 84640/275584 RHS evaluations. Observed translated-coordinate error scales remain `1e-14` to `1.0002958777126748e-14`; corresponding absolute-coordinate scales are `1.1078014870299937e-14` to `1.4904739978172885e-14`. These are reported observations, not identical-grid or universal-accuracy claims. Maximum per-clock solved-mass minus independent P/F/-L gross fold is `1.734723475976807e-18 kg m^-2` for both arms; cumulative maxima are `3.469446951953614e-18` coarse and `1.734723475976807e-18` fine. No reference state was replaced by a producer or gross-fold value.

The retained absolute-mass/RNG failures remain historical evidence and were not relabeled. No producer rerun, input change, tolerance widening, seed/cap sweep, or production source change occurred. The exact production patch had already passed the full workspace profile (2936 PASS, 40 skipped) plus formatting, strict Clippy, doctests and applicable authority/security-source gates.

## Residual risk and disposition

This evidence qualifies only the admitted ordinary prescribed-cold full-day control: its frozen zero-shortwave/support domain, exact input and existing typed failures. It does not exercise or qualify positive-shortwave daylight, phase crossing, melt/refreeze, drainage, disappearance/bare return, wider mass/material domains, all-weather behavior, or deployable cost.

**PASS for the bounded ordinary prescribed-cold full-day functional/scientific milestone.** Full B transition/disappearance work, broader security qualification, performance, C–F, release and default adoption remain HOLD; legacy remains default.
