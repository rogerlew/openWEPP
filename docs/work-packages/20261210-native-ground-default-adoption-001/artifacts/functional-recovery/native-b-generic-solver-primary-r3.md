# Native B generic cold solver — primary correctness review R3

Static: same-review verification of only the two accepted R2 evidence fixes. I
inspected frozen source and the retained final log; I did not run Cargo or a
physical trajectory. All unchanged R1/R2 source and equation conclusions are
reused.

Reviewed `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`
at SHA-256 `f4223ac1ce9de86f8c4ea43beaa14b135e2a2863643cf9a9167269e6869d852e`.
`native-b-solver-fix-r18.log` has SHA-256
`d68ebcceefcfaf676ed56f54ceda1d32d480ea5daf6ad6347778fe6a5891ee80`
and reports both focused tests PASS in 8.258 s. I did not treat the retained R14
compile failure, R15 wrong-uniform-error assumption, or R16 broad-error assertion
as final acceptance evidence.

## Findings

No blocker remains in this bounded solver R1/R2 scope.

## Verified corrections

- The new seam regression first executes a canonical `generic_cold_clock`
  control successfully, then invokes that same production seam for conflicting
  PAI, canopy, VIS albedo, NIR albedo, and emissivity values. It checks the exact
  typed error at the actual precedence point: PAI fails canonical pretrial as
  `Unsupported("missing external canopy provenance")`; the other four fail the
  fixed cold support as `Unsupported("generic cold support")`. Owner and deposit
  remain equal to their pre-call values for every rejection. This closes R2's
  helper-only evidence gap and binds the already-correct admission ordering.
- The snow energy residual now explicitly reconstructs
  `initial_heat + sum(snow components) + contact - LF*drainage - final_heat`.
  It no longer calls the production `Ledger::heat()` aggregate under test. The
  previously reviewed explicit litter, ten-layer soil, whole-column, and
  sign-corruption checks remain unchanged. This closes R2's self-derived
  residual finding.
- The previously reviewed six bilateral combinations, canonical 1800-s RK4
  integration, stage/raw-response scaling, signed contact reconstruction, and
  production closure are retained in the same final passing test.

## Residual risk and verdict

The test seam is private to the owning module and its immutable arguments make
mutation impossible by type as well as by the equality assertions. That is
appropriate for this component review; owner/frame atomicity remains covered by
the separate owner review and is not inferred here.

**PASS for the bounded generic cold solver component and its R1/R2 fixes.** No
solver blocker remains in this exact source freeze. Owner/public batch sealing,
output/sink acceptance, an actual cold trajectory, independent result
reconstruction, full regression, performance, full B, and default adoption
remain separate and unaccepted.
