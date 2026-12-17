# Native B ordinary GenericCold cap — primary correctness review R2

**Static:** same-review verification of the two R1 stage-one corrections only. **Supplied evidence:** inspected the corrected expected-red, preservation, and authority logs under `native-b-cold-cap-r3-*`; I did not run Cargo or a trajectory.

Reviewed hashes:

- pre-implementation solver/test source: `ed7fa45bb96b25ae1e240e8ff783f9d89de65351db26dd390065c9c7f68953f4`
- `SC-NATIVEGROUND-001.md`: `3b066def95f81f0d733a7e45045ecdcb29b7c674b3595fdf660833f0796d8956`

## Findings

No blocking findings in the corrected stage-one scope.

### R1 HIGH — closed

`ORDINARY_GENERIC_COLD_STAGE_CAP_S` and `ordinary_stage_cap_s` now form one all-build production seam. `capped_stage_support` always obtains that ordinary value first; the `cfg(test)` TLS hook can only take a stricter minimum for GenericCold and cannot replace or loosen the production value. Non-GenericCold regimes retain their separate 60-s value. Changing the one ordinary constant from the intentionally retained pre-implementation `60.` to `225./256.` will therefore affect test and non-test ordinary selection together rather than permitting a test-only green.

The expected-red directly exercises this shared seam plus CFL precedence and the unchanged non-Generic historical control. The corrected r3 log records the intended first failure, `60.0` versus `0.87890625`, with exit 100. The supplied preservation log records the existing override/restoration/seed controls PASS before the production-value edit.

### R1 MEDIUM — closed

Revision 36 no longer states a competing literal 60-s ordinary maximum; it delegates that one maximum to revision 38 while retaining the original algorithm, domain, tolerances, closures and failures. Revision 38 now follows the complete revisions 36 and 37 and explicitly supersedes only revision 36's ordinary GenericCold 60-s maximum.

The controller quantity is unambiguous: `h=dx*1800 s` is the coarse RK4 proposal and the committed fine solution consists of two `h/2` RK4 supports. The draft binds the direct numerical claims to the retained three-arm report (including its SHA-256) and execution record, and states the six-clock/general-domain/performance/default evidence limits. It preserves CFL precedence, initial `1800/64 s`, step-doubling/accepted-fine ownership, floor, rejection limit, binary64 arithmetic, cover-history criterion, all other tolerances and typed failures.

## Residual risk and disposition

The production cap is deliberately still 60 s on this reviewed pre-implementation hash; this review does not claim the correction has been implemented. The six-clock discriminator supports the conservative authority choice but does not qualify the full day or general domain. The package's frozen-input full-day producer/oracle/reference gate and immediate correctness/quality checks remain required after the single production-value change.

**PASS for revision-38 static authority adoption and the narrowly specified production constant change.** No implementation, trajectory, performance, full-B or default-adoption acceptance is granted here.
