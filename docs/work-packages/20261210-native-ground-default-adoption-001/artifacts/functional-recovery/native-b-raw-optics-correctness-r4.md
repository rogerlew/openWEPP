# Native B raw-optics correctness review r4

Reviewer: `native_recovery_correctness`

Evidence class: **Static**, with retained author/root execution logs inspected.
I did not rerun Cargo or execute a trajectory.

## Verdict

**PASS for the bounded raw-optics component.** The three remaining r3 findings
are closed. All previously accepted raw source and tail dispositions are reused
unchanged. This is not cold-solver integration, ordinary-trajectory, full-B, or
default-adoption acceptance.

## Verified corrections

- One checked `sky_temperature_from_longwave` helper now performs the
  overflow-safe fourth-root association and is called by both
  `ColdThermalForcing::from_longwave` and
  `ColdThermalPrepared::from_actual_longwave`.
- The boundary-path regression constructs the degree-17 Chebyshev mode on 33
  nodes and drives `fit_boundary` itself. It reaches the alternating-node
  full/coarse dense guard and rejects `thermal refinement`, so it would detect a
  removed or bypassed boundary guard.
- Public tests cover zero actual LW through direct and prepared evaluation;
  negative, NaN, positive and negative infinity rejection; nonfinite cover,
  snow and litter; and `f64::MAX` actual LW. The maximum finite input reaches a
  finite direct response while preserving the supplied broadband term, and the
  prepared path reaches the later typed angular-refinement guard rather than a
  ratio/Planck overflow.
- Direct raw factors continue to use exact stored mass nodes and the shared
  Chebyshev-Vandermonde solve. Prepared boundary/emission stored-node fits,
  all-four-channel angular checking, face/omission guards, and signed response
  formulas are unchanged from the accepted r3 source.
- Tail r3 remains closed as separate passive omitted-correction reporting:
  combined outward intervals and maximum absolute values are published without
  inventing a physical acceptance threshold.

## Retained execution evidence

- `native-b-raw-optics-r4-qualification.log`: 3 qualification tests passed.
- `native-b-raw-optics-r5-root-focused.log`: 10 focused tests passed, nextest
  run `d9298919-c09e-4ea1-9630-ccbd54a8066d`.
- `native-b-raw-optics-r5-root-clippy.log`: strict Clippy completed successfully.

## Residual limits

No result-bearing V2 fixture, cold solver, solar response, ordinary trajectory,
performance measurement, full-B transition/disappearance behavior, or default
adoption was reviewed here. Those remain separate package gates.

## Reviewed hashes

- `raw_optics.rs`: `9e2df52f3c88e51672d7701e641ae24b251ed1798ffa4657b703a3576ee12dbf`
- `native_cold_raw_optics_contract.rs`: `905984c0c921bbad6ddf28d9c061a601741df332b1755d4488e82a022d77af56`
- embedded raw asset, reused: `183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`

