# Native B generic cold solver — primary correctness review r1

Reviewer: `/root/native_recovery_correctness`

Role: independent primary correctness/science reviewer

Evidence class: **Static plus supplied execution evidence.** I reviewed the
complete frozen `solver.rs` diff against `9bee3ce79`, the two read-only
`raw_optics.rs` accessors, and the applicable NG36/37 authority. I read mutable
owner tests/call sites only as context and do not accept the evolving owner,
executor, or sink. I did not run Cargo or a physical trajectory.

## Findings

### HIGH — the public generic-solver seam does not enforce its complete physical/optical boundary

`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs:830-878`
performs a partial hand-written boundary check rather than the canonical
boundary/forcing pretrial. It checks pressure, wind finiteness/nonnegativity,
and humidity finiteness/nonnegativity, but omits the canonical humidity upper
bound, temperature range, albedo/emissivity domains, reference/roughness
geometry, PAI/canopy and other shared guards. `GenericColdClock::solve` is a
public component entry, so correctness cannot depend only on an upstream TOML
parser having run.

There is also a silent optical inconsistency. The prepared raw response is
canonically fixed to litter emissivity `.96` and the prescribed floor material.
At `solver.rs:473-480`, GenericCold deliberately discards `stage_rates`'s
boundary-emissivity `r.qlw` and uses the prepared full litter LW. Consequently,
a finite conflicting boundary emissivity such as `.5` can be accepted but
ignored while the response still uses `.96`. With zero SW, alternative
in-range VIS/NIR albedos are similarly invisible; a nonzero PAI with canopy
identity can enter the ordinary conductance path even though this plant-free
cold owner is bare/shared litter.

Call the existing canonical boundary/forcing pretrial or its shared read-only
primitives before any snow-temperature division or RK stage; do not create a
third validator. Add the bounded cold optical/material checks for PAI zero,
absent canopy, and the fixed floor albedos/emissivity (plus any other exact
prescribed static boundary operands required by the adopted control). Retain
typed failures and prove each formerly ignored operand rejects without owner
mutation. This must not normalize a conflicting operand or silently continue
with the raw basis value.

### MEDIUM — required bilateral solver-path qualification is missing

The source formula at `solver.rs:417-445` is correctly signed: covered mass
sets finite-depth resistance, contact is positive into snow as `Tl-Ts`, snow
receives `+contact`, and ground closure applies `-contact`. The GenericCold
phase predicate removes the historical `Tl>=Ts`/nonnegative-exchange selector,
and the raw response retains opposite reciprocal LW terms.

However, the supplied generic solver tests exercise one fixture with `Tl>Ts`.
The accepted raw-optics component vectors do not exercise the solver's contact
ledger, phase predicate, RK stages, report signs, or final closure. NG36
requires qualification at `Tl<Ts`, `Tl=Ts`, and `Tl>Ts`, with supported colder
and warmer actual skies and equal/opposite reciprocal exchange.

Add solver/stage-level vectors for all three temperature orderings and both sky
directions. Independently reconstruct the initial signed contact and raw LW
receivers, then verify the integrated snow/litter contact pairing and component
closures. Include a corruption/sign control so merely obtaining `Ok` is not the
acceptance criterion.

## Confirmed correctness in the bounded source

- GenericCold carries no date, ordinal, sky-row, hash, or historical response
  selector. `ColdThermalPrepared` is bound to actual LW and cover; the solver
  requires exact equality with its forcing/fraction and reevaluates material
  mass plus snow/litter temperatures at every RK stage.
- Zero SW, 1800-s support, one density-100 volume, no lower volume, positive
  cover through `.04`, covered mass `[4,11]`, negative cold H, and snow
  temperature `[265,Tf)` are fail-closed support checks. Per-stage raw-optics,
  thawed-soil, dry-litter, material, phase and final closure guards remain.
- The existing canonical RK4 step-doubling controller is reused with its 1/64
  initial proposal, 60-s/CFL cap, minimum support and 64-rejection limit. There
  is no alternate solver or fallback. Generic exchange records gross frost and
  sublimation without applying the historical May reversal-order rejection.
- Historical paths receive `prepared:None` and retain their original optical
  formulas and sign/order guards. The raw-optics diff adds only immutable cover
  and actual-LW getters; it changes no accepted raw arithmetic.

Supplied `native-b-generic-owner-09.log` reports 6 focused owner tests plus one
guard test PASS, and `native-b-radiation-wiring-focused-r5.log` reports 13
focused tests PASS. These are author executions, not reviewer-run commands, and
do not cover the findings above.

Reviewed frozen SHA-256 values:

- `solver.rs`: `092c1c672e6f5561b5bd9a50e0cf7ae4c30b010af1fb17797c2f085cdd4a71f1`
- `raw_optics.rs`: `9981dbe5db4320e4be8474a5a90accb98e4c8a6a3907c6e8922bb33220505a85`

## Residual risk and verdict

**HOLD for the complete solver boundary and bilateral solver-path evidence.**
Owner chronology, atomic commit, endpoint mixing, V2 sink publication,
result-bearing trajectory, numerical qualification, runtime cost, full B, and
default adoption remain outside this review and are not accepted.
