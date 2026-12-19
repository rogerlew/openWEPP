# Continuation-2 cold-support implementation review

Reviewer: `/root/correctness`  
Scope: revision-46 fixed-mass wet support in `native_ground.rs`; no review acceptance of the broader package diff, common-node/V4 work, or production qualification.

Static: reviewed canonical `SC-NATIVEGROUND-001.md` SHA-256 `c83b2cd0a4bc9d953e1983998fee6e0b2ba352539496a9f7891139bbf76879d9`, checkpoint `artifacts/continuation-2/implementation-r1/source.diff` SHA-256 `4be9a7c25d88c59bb63c27516e5aee6ecd5f1849aeb962b2b26bd33a1c03f964`, and current `native_ground.rs` SHA-256 `7e4744219b207d37ad6acbce1bbc2a427df9f645a279d3b74c4ba71fa27de9d5`.

Ran: no new commands exercising production behavior. Inspected retained red/green and six-test warm logs; those commands were author-run evidence.

## Findings

### High — revision-46 earliest litter/soil prefix certification is absent

`crates/openwepp-hillslope-orchestrator/src/native_ground.rs:4138-4204` computes only a litter crossing and then checks every soil layer at the full candidate endpoint. It does not construct the canonical affine `H_a(t)`, find the earliest genuinely directed litter/soil intersection `tau`, or evaluate litter humidity and every soil envelope only through that shared prefix.

Consequences:

- a soil-first `Tf` crossing is returned as `NumericalSupportLimited` before `event_keys` can retain it as provisional physical evidence;
- a litter-first crossing is also rejected if a soil layer leaves the warm envelope later in the uncommitted candidate;
- distinct/simultaneous soil boundaries cannot participate in the certificate prefix;
- the full-end litter temperature is used when soil should truncate the certificate first.

Calling the same helper from coarse, both fine halves, and localization replays does not repair missing semantics. Implement the revision-46 certification-only earliest prefix for both wet branches. It must not alter the Euler candidate, receipt, fine-owned event identity/time, existing bracket/grouping/priority, LTE, or closure.

### High — frozen cold-soil and exact-`Tf` dispatch uses the wrong response

`wet_thermal_step_limit` at `native_ground.rs:4103-4108` returns `WetThermalSupport::Rejected` for every cold or ice-bearing soil start regardless of litter branch. Revision 46 requires a frozen-litter start with any cold/icy soil layer to be `NotApplicable`, preserving the existing canonical cold-soil method and typed responses. `Rejected` instead enters the selected support halve/replay path.

The helper also admits every ice-free soil at exactly `Tf` without computing the canonical soil enthalpy tendency from physical face divergence. A frozen-litter/soil-`Tf` start departing cold is therefore incorrectly selected rather than excluded. Implement branch-specific dispatch for every soil layer: frozen litter uses the existing route for cold/icy soil or `Tf` with negative outgoing tendency; warm litter retains its established selected-envelope `NumericalSupportLimited` response. Positive/zero `Tf` direction and refresh at every immutable elementary start must follow revision 46 without a zero-time event or new hard guard.

### Medium — the retained red/green record changes the vector and does not evidence a production correction

The two retained failing runs (`revision46-frozen*.stderr`, SHA-256 `d628908a...` and `06e5b824...`) fail the named test with `NumericalSupportLimited`. The later green run (`frozen-green.stderr`, SHA-256 `0db2ff41...`) uses the current fixture at `native_ground.rs:6912-6924`, which changes/freezes longwave forcing and places humidity exactly at the lower ice-deadband boundary `a*qs_i(272)`. No per-run source hashes or retained exact pre-green source establish that production behavior, rather than the fixture, changed.

This is not an acceptable same-vector red-to-green demonstration. It also does not implement the required prospective vector's interior humidity, fixed-support two-sign perturbation/non-expansion, or boundary/crossing matrix. Preserve the adjusted run only as a diagnostic.

## Binding correction and test list

Before same-review verification:

1. Add the shared earliest certification prefix across frozen/warm litter and all soil `Tf` boundaries, including soil-first, litter-first, distinct soil times and simultaneous constraints. Prove the prefix is certificate-only and that fine localization still commits the actual adjacent-phase endpoint and unchanged receipts.
2. Correct branch-specific cold/icy-soil and exact-`Tf` outgoing-direction dispatch. Retain cold active-vapor's old method, warm active-vapor NG-E-003, selected certificate no-fallback, and warm selected-envelope failure.
3. Exercise the unchanged prospective frozen vector with interior humidity against an isolated pre-support source and retain exact source/test hashes: red must be missing production behavior, then the identical fixture must pass green. Do not substitute stationary forcing or a deadband endpoint between runs.
4. Add focused vectors for top/deeper soil-first and litter-first prefixes; simultaneous litter/soil and soil/soil crossings; both fine halves and localization replay; `Tf` negative/positive/zero direction; frozen cold/icy-soil `NotApplicable`; warm cold-soil selected rejection; failed selected prefix no-fallback/rollback; actual endpoint/receipt preservation.
5. Retain the adopted both-sign fixed-support perturbation, Jacobian/ceiling and above-ceiling counterexample, humidity endpoints plus interior, second-half refresh, hard-error precedence, dry/capacity/active-vapor exclusions, and unchanged warm-focused tests.

## Residual risk and verdict

The existing warm active-vapor hard guard is retained at `native_ground.rs:4093-4098`, and elementary/replay call sites do refresh the helper. Those bounded portions do not offset the missing revision-46 prefix and dispatch rules.

**Verdict: HOLD implementation readiness.** The current cut is not revision-46 conformant and its adjusted-fixture green is not red-to-green production evidence. No trajectory, V4/restart, performance, or qualification claim is accepted. Reuse this reviewer for the corrected stable cut.

## Same-reviewer R4 static correction check — 2026-12-18

Static: reviewed frozen `native_ground.rs` git blob `b646e5f00e6d4c66424a8cb6f4809e96069985a5` (file SHA-256 `ad93d6f6aacd583ba5fa46fc112a47bd7a90789a1c3b938e91afb6df5035c62b`) and `artifacts/continuation-2/implementation-r4/source.diff` SHA-256 `95941b8f766168c02b66eb6e6c8d80500a6a7d64a99f93c398352bf5bd8c05e5`.

Ran: no cargo command or tracked-source mutation, per source freeze. Inspected the retained two-test production log (`production.exit=0`) and fmt record; these are author-run evidence.

### High — true soil-crossing certification remains rounding-sensitive

The prior structural findings are substantially corrected: `wet_thermal_step_limit` now distinguishes frozen `NotApplicable` from warm `Rejected` for cold/icy soil and uses each layer's physical face divergence at exact `Tf`; `wet_thermal_candidate_certificate` now considers litter plus every soil boundary and truncates all envelopes at their earliest certification prefix.

However, `native_ground.rs:4182-4232` computes a soil crossing time with rounded multiply/divide, recomputes `fraction=tau/step_s`, reconstructs prefix enthalpy with another multiply/add, and then requires strict warm-side inversion (`after_i==0`, unchanged liquid, `prefix_temperature>=Tf`). A mathematically exact crossing can therefore reconstruct a few ulps below `Lf*M` and be misclassified as a failed support certificate, contrary to revision 46's rule that a genuine soil crossing is provisional event evidence rather than automatic support rejection.

Read-only binary64 evaluation of the implemented formula gives one concrete witness:

```text
step_s  = 13.447940328218861
M       = 0.16338477017481454
boundary= Lf*M = 54505.159330318129 J m^-2
before  = 10040454.549439758 J m^-2
after   = -6456473.0324682863 J m^-2
tau     = 8.1403310314630843 s
prefix  = 54505.159330314025 J m^-2
error   = -4.1036400943994522e-9 J m^-2
```

The correction must make certification of an already established directed crossing branch-aware and roundoff-stable without projecting or clipping the physical candidate, committed state, event time, or receipts, and without adding a physical tolerance. The fine trajectory/localizer must remain the sole event-time owner.

### Accepted R4 portions

- Frozen cold/icy soil now returns `NotApplicable`; warm litter retains `Rejected`. Exact-`Tf` negative face divergence follows those branch-specific responses, while positive/zero remains eligible/inactive and selection refreshes at each elementary start.
- The shared prefix considers frozen/warm litter plus all soil enthalpy boundaries and uses one earliest fraction for litter humidity and every soil envelope. Candidate state and receipts are not mutated.
- The R4 production tests use the real `elementary` path with midpoint humidity, a conductance derived from the generic fixture, a common fixed perturbation step, and actual rejection at `next_up(limit)`. They are meaningful bounded evidence for production-path non-expansion and support enforcement.
- Warm active-vapor NG-E-003 and cold active-vapor's existing route remain unchanged.

The older manual-map tests at `native_ground.rs:7048-7099` and the hard-coded `Ktop=2.964604...` next-up test at `:7190-7202` retain the rejected R3 coefficient/tautology limitations. They must not be cited as scientific evidence; the R4 production tests supersede them. The older frozen fixture at `:6943-6990` also retains a hard-coded `2.964604...` despite its stationary-balance comment and remains diagnostic only.

### Minimal remaining execution obligations after the rounding fix

1. Add exact-boundary/roundoff witnesses for top and deeper soil crossings that would reconstruct on both sides of `Lf*M`; show they remain provisional evidence without modifying candidate bytes/receipts.
2. Exercise actual fine controller/localization paths, not only direct certificate calls: soil-first, litter-first, distinct-soil and simultaneous litter/soil and soil/soil crossings in each fine half and localization replay, with actual adjacent-phase endpoint and unchanged receipt closure.
3. Exercise frozen and warm starts at soil `Tf` for negative/positive/zero divergence, including frozen `NotApplicable`, warm selected rejection, no zero-time loop, and next-start refresh.
4. Retain a selected-prefix failure showing shared halve/replay, rollback, and no fallback; retain active-vapor, dry, capacity and icy-soil exclusions and hard-error precedence.
5. Run the frozen prospective vector unchanged against a retained isolated pre-support source and the corrected source, with exact source/test hashes; red must reflect missing behavior and green must use identical forcing/state. Also complete the adopted two-half composition non-expansion check at fixed support, since R4 covers one production elementary map only.

**R4 verdict: HOLD for the certificate-rounding defect and the listed controller evidence.** The corrected dispatch and shared-prefix structure are accepted subject to same-review verification. No scientific qualification is inferred from the separately reported 96-clock candidate or strict reference comparison.
