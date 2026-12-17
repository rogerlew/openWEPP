# Native B generic cold solver — primary correctness review R2

Static: same-review verification of the two findings in generic-solver R1 only.
I inspected the frozen source and supplied retained logs. I did not run Cargo or
a physical trajectory. Owner/public-seal R3 remains separately HOLD; evolving
executor/output code and accepted unchanged PC5/oracle/raw/radiation components
are outside this verdict.

Reviewed source identities:

- `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`
  — SHA-256 `f9fa4d4d2e2331debe3a92a85468ff2164b2b0cea1c1d40ee00ee0562c416979`
- `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/raw_optics.rs`
  — unchanged SHA-256 `9981dbe5db4320e4be8474a5a90accb98e4c8a6a3907c6e8922bb33220505a85`

Retained final evidence inspected:

- `native-b-solver-fix-r13.log` — SHA-256
  `60965679311a583e1b282ff11350be05c803bd67082ea7015da37213f71b0575`,
  reports the one bilateral matrix test PASS in 8.441 s.
- `native-b-solver-fix-r10.log` — SHA-256
  `01836d0866126dbadf19360b0660070998cce4eed4bbc462eb83a72d2860a50d`,
  reports one fixed-floor helper test PASS.

I also inspected the retained R4–R6 arithmetic failures, R7 finite-only PASS,
R11 producer-close-only PASS, and R12 compile failure. They truthfully show the
test development sequence, but only R13 is relevant to the final bilateral
matrix claim.

## Findings

### MEDIUM — the fixed-floor negative tests do not execute the solver seam they claim to guard

The production source correction is present and correctly ordered:
`generic_cold_clock` calls the canonical `validate_pretrial` before reading snow
mass or dividing by it (`solver.rs:847–854`), then rejects any nonzero PAI,
present canopy provider, or floor operand other than exact `.10/.18/.96` through
`generic_cold_fixed_floor` (`solver.rs:855–875`). This closes the R1 HIGH source
defect without duplicating the canonical boundary validator.

The retained R10 test, however, calls only `generic_cold_fixed_floor` for five
mutated boundaries (`solver.rs:1126–1157`). It never invokes
`generic_cold_clock`, so it would remain green if the helper were later omitted
or moved after solver work. It also does not establish the typed pre-stage
failure at the component seam. Add one valid seam control and invoke the seam
for each PAI/canopy/VIS/NIR/emissivity mutation, asserting the expected typed
rejection before any result and unchanged input owner/deposit. This is a focused
regression requirement, not a request to change the now-correct production guard.

### MEDIUM — the claimed independent snow closure uses the production aggregate and is algebraically self-derived

The final R13 test explicitly reconstructs litter, every one of ten soil layers,
and whole-column energy residuals. Its contact corruption is meaningful and
causes both the local predicates and production `close` to reject. But the
accepted snow residual is written as
`initial_heat + integrated.heat() - LF*drainage - final_heat`, while
`final_heat` was immediately defined as `initial_heat + integrated.heat()`
(`solver.rs:1273–1279`). `Ledger::heat()` is the production aggregation under
test (`snow.sum + contact`), and cold drainage is zero, so this accepted-path
check is tautological rather than an independent operand reconstruction.

Use the explicit test-local expression already present in the corruption branch:
`initial_heat + integrated.snow.iter().sum::<f64>() + integrated.contact
- LF*drainage - final_heat`. Together with the explicit litter equation, this
then proves the same contact enters snow and litter with opposite signs rather
than relying on production's aggregate helper. Retain the existing sign-flip
failure and production-close failure.

## Verified source and evidence

- The R1 HIGH implementation finding is closed in source: canonical shared
  boundary/forcing admission is first, and the bounded cold floor/plant-free
  operands cannot be silently ignored.
- The bilateral matrix covers snow 270 K against litter 269/270/271 K for both
  205 and 340 W m^-2 actual longwave. Initial-stage ledger LW is compared after
  the correct 1800-s scaling with the already accepted raw response, and signed
  contact is reconstructed from conductivity, geometry, and `Tl-Ts`.
- All six cases execute the canonical RK4 step-doubling integration over 1800 s,
  reconstruct litter, ten soil layers, and whole-column energy, and run the
  production closure. Unequal-temperature cases require nonzero contact.
- Corrupting the integrated contact sign makes the explicit snow/litter
  predicates or production closure fail. No date/hash/scenario selector or
  fallback was added; historical paths retain `prepared: None`.
- The accepted raw component is reused only through its unchanged typed response;
  this review does not reopen its previously accepted interpolation and tail work.

## Residual risk and verdict

No cold trajectory, result-bearing owner transaction, independent daily sink
reconstruction, full regression, or runtime measurement has run in this scope.
Those remain mandatory and cannot be inferred from a private solver matrix.

**HOLD on solver evidence, not on the corrected production equations.** The R1
HIGH source defect and substantive bilateral RK coverage are closed. Exact seam
negatives and a genuinely test-local snow residual remain required before the
solver R1 acceptance packet is complete. This is not owner, trajectory, full-B,
or default-adoption approval.
