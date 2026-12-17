# Ordinary GenericCold cap authority QA r1

Reviewer: `native_recovery_qa` (secondary QA/evidence). Scope: prospective
SC-NATIVEGROUND-001 revision 38 and its pre-implementation test/evidence
posture only. No production implementation, trajectory, B, or default-adoption
acceptance is granted.

## Evidence limits

**Static:** contract SHA-256
`6df82f9fa4db7c7ef23bdd40ecf27923021170f76556b88db38fee57ab5f6557`,
index SHA-256 `fcbc4a7232288b42aed34e2c37e044fa4eff9d872d1c9c0bd5cc085dba80c2e0`,
and test-only solver SHA-256
`b76446ad441b5d07e5b89e65244aadeb04f0d338e1164b3e9ae95a4ce54df57a`.

**Ran (author-supplied):** A0 admission, strict binding-exposure, and unit
checks PASS in `native-b-cold-cap-r1-authority.log`. The original r1 expected-
red summary is not raw evidence and incorrectly reports exit 0. Its limitation
is retained. The raw reproduction `native-b-cold-cap-r2-expected-red.log`
reports nextest exit 100 and the intended first assertion failure: current
GenericCold 60 s versus required `225/256 s`. Later CFL and historical-control
assertions are not claimed as executed yet.

## Assessment

Revision 38 is bounded: it selects only uniform ordinary GenericCold
`min(soil_CFL, 225/256 s)` after the existing initial proposal. It expressly
retains RK4 step doubling, accepted-fine path, controller limits, tolerance,
typed failures, historical 60-s controls, and rejects selectors, TLS,
diagnostic-arm routing, fallbacks, and phase changes. The registry preserves
implementation/full-B/default HOLDs.

The contract-derived test maps the required ordinary default, CFL precedence,
and historical non-GenericCold 60-s control. Its expected-red evidence is now
truthful; a future green must execute all three assertions, then use the same
frozen input/oracle/tolerances for the planned full ordinary-day discriminator.
The six-clock diagnostic supports cap selection only and cannot substitute for
that full-run evidence.

## Disposition

**Draft/pre-implementation QA PASS.** The authority and gate posture are
adequately bounded for implementation to begin. This is not an implementation,
full-run, numerical qualification, B, or default-adoption disposition.
