# Native B ordinary GenericCold cap — primary correctness review R3

**Static:** same-review stage-two verification of the adopted authority metadata and minimal production change. **Supplied evidence:** inspected `native-b-cold-cap-r2-stage2.log`; I did not run Cargo or a trajectory.

Reviewed hashes:

- `solver.rs`: `a61ab3af4e19673ed4f1bd0175e2d94bee322832737b5893c5926c4832b5fedd`
- `SC-NATIVEGROUND-001.md`: `b9299c9086f2bbb5f333dc9c1cac7e6f28a8d3cfee428f2870115eccb8e7cf19`
- science-contract index: `406294b4c5cd0be20d7312445a424d14108269cc07b7a025da59f98aae5b91b5`
- supplied release binary: `f267b888250103edad2777d493c7d1284332b84c6e0d45e9bbd4161787230cab`

## Findings

No blocking findings in the frozen stage-two delta.

The single all-build `ORDINARY_GENERIC_COLD_STAGE_CAP_S` is now exactly `225./256.`. `ordinary_stage_cap_s` selects it only for `Optics::GenericCold`; every non-Generic historical regime retains `60.`. `capped_stage_support` still applies the soil CFL through `min`, and the test-only TLS hook can only impose a smaller GenericCold ceiling. The implementation therefore cannot use a test selector, date, forcing identity, fallback, or duplicated production constant to bypass revision 38.

The surrounding controller remains unchanged: initial cold proposal `1800/64`, canonical coarse/fine RK4 step doubling, accepted-fine commit, growth/halving, support floor, rejection limit and typed failure paths are untouched. I found no changed physical equation, forcing projection, domain guard, closure arithmetic, numerical tolerance or output schema in this narrow correction.

The permanent contract test checks the ordinary ceiling, CFL precedence and non-Generic 60-s control. The scoped TLS tests now use ceilings below the ordinary default and verify restoration/thread locality without permitting a looser override. The supplied focused run reports all four tests PASS, targeted strict Clippy PASS, and release CLI build PASS.

Revision 38 is marked adopted static authority and the registry row accurately limits the claim: the ordinary cap is adopted while full-B/default qualification remains open. The canonical text still binds the completed six-clock evidence and retains the explicit whole-day, general-domain, performance and default limitations.

## Residual risk and disposition

No ordinary full trajectory or oracle/reference comparison has run on this source. The archived three-arm diagnostic was intentionally not rerun; its frozen `f1fe08...` source remains the authority-bound historical experiment and is not a runtime fallback. Debug experiment timings do not establish deployable cost.

**PASS for the minimal production cap implementation and for proceeding to the frozen-input full-day producer/oracle/reference gate.** This is not trajectory, performance, full-B or default-adoption acceptance.
