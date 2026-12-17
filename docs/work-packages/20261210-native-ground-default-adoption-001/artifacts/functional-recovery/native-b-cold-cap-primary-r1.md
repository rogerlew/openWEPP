# Native B ordinary GenericCold cap — primary correctness review R1

**Static:** reviewed the revision-38 authority draft, registry row, completed three-arm discriminator record/report, and pre-implementation expected-red test. **Supplied evidence:** inspected the authority log and corrected `native-b-cold-cap-r2-expected-red.log`; I did not run Cargo or a trajectory.

Reviewed hashes supplied/found at review freeze:

- `SC-NATIVEGROUND-001.md`: `6df82f9fa4db7c7ef23bdd40ecf27923021170f76556b88db38fee57ab5f6557`
- science-contract index: `fcbc4a7232288b42aed34e2c37e044fa4eff9d872d1c9c0bd5cc085dba80c2e0`
- pre-implementation solver/test source: `b76446ad441b5d07e5b89e65244aadeb04f0d338e1164b3e9ae95a4ce54df57a`

## Findings

### HIGH — the expected-red seam can be made green without changing production

`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs:211-224` has separate `cfg(test)` and `cfg(not(test))` stage-cap implementations. The new test at lines 1944–1962 is a unit test and therefore exercises only the `cfg(test)` branch. A change to `generic_cold_stage_cap_s()`'s test default could satisfy all three assertions while leaving the production `cfg(not(test))` cap at `60 s`.

Before implementation admission, bind both branches to one non-test-only canonical constant/value selection, or add a production-compiled behavioral seam that cannot pass through the test override. The final evidence must demonstrate the actual ordinary GenericCold path uses `225/256 s`, while the test-only historical 60-s diagnostic arm remains an explicit override and non-GenericCold historical regimes remain at 60 s. This is also the correct place to prevent duplicated cap constants from drifting.

### MEDIUM — revision 38 conflicts with and interrupts the existing canonical clauses

Revision 36 still states that every ordinary GenericCold clock uses a “maximum 60 s” (`SC-NATIVEGROUND-001.md:1827-1831`), while inserted revision 38 states `h=min(soil_CFL,225/256 s)` without explicitly superseding that exact clause. Revision 38 is also inserted inside revision 36 before its V2 schema/balance body; revision 37 follows later at line 1996. The resulting canonical reading has two simultaneous maxima and an ambiguous revision boundary.

Place revision 38 after the complete revisions 36–37 (or amend revision 36 in place) and explicitly say that it supersedes **only** revision 36's ordinary GenericCold 60-s maximum. Preserve every other revision-36 algorithm, tolerance, domain, closure, and typed-failure clause.

Define `h` as the coarse RK4 proposal duration `dx*1800 s`; the committed fine solution consists of two `h/2` RK4 supports. This matches the actual controller and discriminator instrumentation and avoids interpreting `225/256 s` as each fine half-support. Link the direct claim to the retained raw/report/execution artifacts and their frozen identities rather than leaving “retained three-arm discriminator” unbound.

## Scientific assessment and residual risk

The method selection itself is acceptable for draft authority once the two binding defects above are corrected. The retained experiment used the same equations, state seed, forcing, controller and accepted-fine RK4 path. Both `225/256 s` and `225/512 s` arms reduced the bounded six-clock history discrepancy below the existing `1e-9` mass/history acceptance scale, with no meaningful improvement from the second halving; selecting the larger tested ceiling is a conservative accuracy correction relative to 60 s, not a new solver or fallback.

The draft correctly labels this as six-clock evidence and inference, preserves CFL precedence, the initial `1800/64` proposal, tolerances, floor, rejection limit, closures and typed failures, and makes no full-day, general-domain, performance or default-adoption claim. The completed discriminator cannot by itself qualify the full 24-hour trajectory; the package's one-run prospective gate remains necessary.

The corrected r2 red log is genuine: the first assertion fails at production-default `60.0` versus `0.87890625`; later CFL/historical assertions are specified but were not reached. A0, exposure and unit checks passed on the draft, but those structural gates do not resolve the contradictory clause or cfg-separated production seam.

**HOLD authority adoption and production implementation until the two findings are corrected and same-review verified.**
