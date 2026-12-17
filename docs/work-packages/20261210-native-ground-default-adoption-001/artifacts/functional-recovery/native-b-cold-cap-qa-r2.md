# Ordinary GenericCold cap authority QA r2

Same reviewer and bounded pre-implementation scope as r1.

**Static:** solver SHA-256
`ed7fa45bb96b25ae1e240e8ff783f9d89de65351db26dd390065c9c7f68953f4` and
contract SHA-256
`3b066def95f81f0d733a7e45045ecdcb29b7c674b3595fdf660833f0796d8956`.

The production `ordinary_stage_cap_s(Optics::GenericCold)` is now the sole
ordinary authority (still 60 s at this expected-red stage); the test-only TLS
override only takes a `min` with that production value under `cfg(test)`.
Thus future replacement of the shared ordinary constant changes the tested and
production path together, while Arrival/historical paths remain 60 s.

Revision 38 now follows revision 37 and explicitly supersedes only revision
36's ordinary GenericCold maximum. It defines coarse `h <= min(soil_CFL,
225/256 s)` and the committed two fine `h/2` RK4 steps, while preserving every
other controller/guard/tolerance obligation and the non-selector prohibition.

**Ran (author-supplied):** raw r3 expected-red is genuine exit 100 at the
first required 60-s-versus-225/256-s assertion. Preservation tests are 4 PASS;
A0, exposure, and unit checks pass. No production value, trajectory, or full
ordinary-day result is claimed.

**Same-review disposition: PASS for the affected authority/test-structure
fixes.** Implementation and all later numerical/default qualifications remain
open.
