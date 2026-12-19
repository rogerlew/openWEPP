# Correctness review: frozen r3 core fixes and protocol mapping

Reviewer: `/root/correctness` (same reviewer as
`common-node-numerics-fix-review.md`)

Static reviewed cut, matching
`artifacts/transaction-diagnostic-r3/source.before.json`:

- `native_ground/common_node.rs` SHA-256
  `07ceedb209a247acded4f56451ead519ee26e3c032e5cfe12f0911c39a1be604`
- `native_ground/resolved.rs` SHA-256
  `59cecd4465d47f820cbfa18867a8e69ea889406d9f1ff24c989459ad7292e252`
- `native_ground/resolved/solver.rs` SHA-256
  `537c190659e27fa32b1f5879863bf3d285b3f440099e8fbd215a8fdef324da84`
- `native_ground/resolved/raw_optics.rs` SHA-256
  `c601eb523f14e9138cbb1560153d6521feb4dc5ee34066b27541b6137217cb5e`
- `native_ground/resolved/solar_slab.rs` SHA-256
  `ee09aadb4b0c7e3debaa32ae369c2d7ef94e94d24d60cd68b6ae3583f0d50147`
- embedded unresolved asset SHA-256
  `620907c850a6f374c59727c9fc144eefd6a4c12e7cd48c5f0aed057205fa8dfa`

Scope: same-reviewer verification of the four blockers in the preceding review,
the distinct unresolved-solar entrance and zero-mass identity, and the bounded
10 s/3 s contact-arm protocol mapping. This is not V4, asset, comparator, restart,
or production admission.

## Findings

### High: unresolved thermal optics do not implement the exact zero-mass identity

SC-NATIVEGROUND-001 r45 requires all four SW-snow, SW-litter-delta, LW-snow and
LW-litter-delta contributions to be **exactly zero** at `S=0`. The new solar
path implements that identity explicitly for the sqrt-mass response
(`raw_optics.rs:673-675`), but both thermal entrances still evaluate the fitted
Chebyshev series at zero mass (`ColdThermalPrepared::evaluate`, approximately
`raw_optics.rs:850-916`, and `evaluate_isothermal`, beginning at line 918).
Consequently LW snow and the departure of LW litter from the bare-floor value
are only interpolation-close to zero. The golden uses a `1e-4 W m^-2` tolerance
and therefore cannot prove the required exact identity. The mass-chart endpoint
stage can sample `S=0`, so this is not merely a reporting discrepancy.

For the unresolved sqrt-mass regime, zero covered mass must return exact
`snow_lw_w_m2 = 0` and exact bare litter
`0.96 * (lw_down_w_m2 - sigma * T_l^4)` in both cold and isothermal entrances.
Keep resolved V1/V2 behavior unchanged and add exact-equality tests for both
thermal entrances as well as the already explicit solar identity.

### Medium: the new thermal golden is not an executable qualification of the prepared response

`unresolved_prepared_thermal_matches_frozen_reference_rows` sends every row
through the strict physical cold evaluator with the same temperature for snow
and litter (`raw_optics.rs:1516-1523`). The retained focused run fails on the
`273.15 K` row with `Domain("thermal evaluation")`, correctly preserving the
physical `Ts<Tf` guard. More generally, a prepared-response qualification must
exercise the authority's full 265--320 K material interpolation support; it
must not broaden the physical cold entrance merely to make representation
samples callable. Use a private qualification-only prepared-response evaluator
over the fitted domain (and the typed isothermal entrance for the physical Tf
case where applicable), while retaining the existing cold/phase runtime guards.
The solar golden is structurally callable and uses the new unresolved entrance,
but neither golden is accepted while the focused gate is red.

## Verified fixes and bounded mapping

- The successful exhaustion transaction now assigns the fully advanced inner
  candidate to the speculative owner only after all fallible work
  (`resolved.rs:1670-1673`). Both thermal and cover identities are committed
  independently of whether the bare remainder is zero (`resolved.rs:1639-1641`).
  Failures before that point retain rollback.
- Prefix frost plus positive common-node snow-ice influx is retained as one
  explicit Frost history receipt and passed to the single cover completion
  (`resolved.rs:1606-1637`); litter refreeze is not mislabelled as snow history.
- Snow exhaustion later than either proposal or remaining clock is now rejected
  strictly, so no tolerance-authorized negative bare duration is returned
  (`common_node.rs:935-946`).
- Phase and mass charts accept a nonterminal coordinate step only when its
  reconstructed physical elapsed time meets `COMMON_NODE_MIN_STEP_S`
  (`common_node.rs:565` and `:915`). Exact coordinate-owned S remains installed
  only after finite-projector agreement (`common_node.rs:1086-1094`).
- The unresolved solar preparation enters a distinct closed `[0,1]` slab guard
  (`solar_slab.rs:295-302`; `raw_optics.rs:539-543`) without broadening the
  ordinary `[1,11]` guard or falling through to V1/V2. Solar evaluation returns
  exact `(0,0)` at unresolved zero mass.
- The wet-bare applicability mapping is coherent: the 10 s and 3 s values are
  retained only as distinct contact/input seeds; both captured R4 arms identify
  the same source and inputs and use `cap_s=900` plus the same native CFL/LTE
  controller for clocks 52--95. The strict comparison retains `1e-9 kg m^-2`,
  `1e-6 J m^-2`, and `1e-6 s` limits. This does not relax the inherited
  comparison and does not retrospectively accept unequal-cap R2 evidence.

## Static/Ran evidence and residual risk

- **Static:** inspected the frozen files/hashes above, the two golden fixtures,
  `wet-bare-r4.source.py`, both R4 payloads, and the strict comparison source and
  JSON result.
- **Ran by parent; inspected, not rerun by this reviewer:**
  `transaction-diagnostic-r3/focused.log` records 42 selected tests: 41 pass and
  the thermal golden fails as described; exit artifact is `100`. No CLI build or
  resume result exists for this cut.
- **Ran independently by the reference worker; inspected, not rerun by this
  reviewer:** both R4 arms complete 44 rows (clocks 52--95), but the strict
  comparison exits 1 with 9 differences; the first is litter enthalpy
  `-1.937549313879572e-5 J m^-2` at clock 75 versus the unchanged `1e-6 J m^-2`
  bound. R4 remains diagnostic FAIL, not qualification.
- Concurrent S0 versus H0/W0 earliest-event ordering remains an acknowledged
  numerical gap. Complete V4 segmented custody/publication is still unwired.
  Neither is accepted by this bounded fix verification.

## Verdict

**The four prior core transaction/controller fixes and the bounded contact-arm
protocol mapping are accepted. Overall activation remains HOLD.** Correct exact
zero-mass thermal identity and the invalid/incomplete thermal prepared-response
golden, then rerun the focused gate. Concurrent-event ordering, V4 wiring,
independent R4 difference resolution, asset/trajectory admission, restart and
final dual review remain separate required gates.
