# Independent phase-reference endpoint protocol primary review R1

Static protocol review only. I did not author or run a reference implementation or trajectory. This review covers the package section “Prospective independent phase-reference endpoint protocol — review pending” as an independent time-domain comparator method; it does not review or modify the production enthalpy-coordinate method.

## Findings

1. **HIGH — the DOP853 rejected-stage interception needs an executable one-step/restart contract.** A normal SciPy terminal event cannot prevent internal superheated stage evaluations, and a generic `solve_ivp` call does not expose a supported “discard this attempted step and halve” outcome. Specify use of the low-level one-step DOP853 controller or an equivalently explicit wrapper: snapshot immutable accepted `(t,y,gross ledgers)` before each proposal; compute `cap=min(clock_end-t,0.5*(-H/Q),arm_max_step)` only for finite `H<0,Q>0`; set both the proposal maximum and explicit first step on each fresh/restarted attempt; raise/catch only a dedicated pre-optics `ColdBoundaryTrial` when an internal stage has `H>=0`; discard the solver object and all its counters/dense output; restart from the snapshot at half the failed support. Every other exception is terminal reference failure. Define the minimum representable step and shared retry bound. Otherwise the implementation could accidentally reuse contaminated adaptive state or catch an unrelated physical error.

2. **HIGH — endpoint-corrector convergence is underspecified.** Successive `dt` change <=`1e-10 s` is not sufficient to prove the coupled implicit trapezoidal equations for mass, ground state, age, and gross ledgers. Define the simultaneous unknown vector and iteration order, initialization, and a full residual vector: `R_H=Ha+dt/2*(Qa+Qe)`, `R_j=ye[j]-ya[j]-dt/2*(Fa[j]+Fe[j])`, plus the exact `He=0` constraint. Require all residuals to satisfy their existing quantity-specific absolute predicates, require consecutive state/ledger iterates to satisfy those predicates as well as the `dt` bound, and independently reconstruct receiver/column closure. Gross cumulative coordinates must be corrected from their accepted `ya` values, never recomputed from a producer terminal record or used as physical RHS inputs. Nonconvergence by 64 iterations is reference failure.

3. **MEDIUM — the “closer physical state” repeat must be made genuinely independent of the first corrected endpoint.** Define its target as exactly `ta + dt_first/2`, advanced from the original accepted physical `ya` by the same guarded DOP853 arm with an exact `t_bound`; it must not use the first corrected `ye`, its endpoint RHS, or a superheated dense interpolation. Run a fresh endpoint correction from that closer accepted state. Compare both endpoint times, every state/gross coordinate, and closure residual, not only time. Retain both complete inputs/outputs and require the second tail to be strictly smaller and physical.

4. **MEDIUM — endpoint-to-remainder custody needs an explicit once-only handoff.** Each 10-s/3-s arm must retain its own accepted prefix, corrected `H=0` state, event time, gross ledgers, and remaining duration. The isothermal remainder begins exactly once from that arm's corrected state at its event time; prefix gross coordinates are carried, not reintegrated or zeroed, and prefix plus remainder time is exactly the clock duration. A failed remainder makes that arm/reference fail and cannot trigger a larger tail, copied endpoint, or relaxed predicate.

## Verified numerical direction

- The cap `0.5*(-H/Q)` is dimensionally a time and, combined with pre-optics interception, is a conservative way to keep accepted cold states physical without clamping a superheated stage.
- The endpoint equations `dt=-2Ha/(Qa+Qe)` and trapezoidal updates are algebraically consistent with `He=0` and a cold one-sided endpoint RHS at exact `Tf`. The `<=1e-7 s` tail makes this a bounded endpoint correction rather than a replacement trajectory integrator.
- Requiring finite positive `Qa,Qe`, no clock overrun, exact cold endpoint physics, full state/gross correction, and unchanged mass/energy/age/history/closure predicates preserves the scientific comparison boundary.
- Separate 10-s and 3-s carried arms, an independently closer endpoint repeat, and unchanged `1e-6 s`, `1e-9 kg m^-2`, and `1e-6 J m^-2` limits are appropriate. No tolerance relaxation or production-method coupling is needed.

## Verdict

**HOLD before reference authoring or result-bearing measurement.** The bounded trapezoidal endpoint direction is scientifically reasonable, but the protocol must first define the exact DOP853 discard/restart mechanism, full nonlinear residual acceptance, independent closer-state construction, and once-only remainder handoff. These are reference-integrity requirements, not requests to change production physics or tolerances.

## Same-review clarification verification

Static protocol verification only. I reviewed the appended package clarification; I did not author or run the reference, execute SciPy, or measure a trajectory.

The clarification closes all four R1 findings:

- It requires low-level `scipy.integrate.DOP853`, an immutable complete accepted-state/ledger snapshot before every attempt, destruction of the entire solver object and its `K`/work/dense-output state on only the named pre-optics boundary exception, reconstruction with an explicitly halved and physically bounded first step, a 64-consecutive-retry bound, representable progress, and propagation of every non-boundary error.
- Endpoint acceptance now requires component-wise iterate convergence and independently recomputed full trapezoidal residuals for H and every state/gross coordinate under the existing quantity predicates, in addition to the `dt` predicate and the retained 64-iteration bound.
- The closer repeat restarts from the original immutable accepted state and complete ledger, advances by the exact half-tail target through guarded DOP853, remains physically cold, and solves a fresh second endpoint; it cannot interpolate from or reuse the first corrected endpoint.
- Only the second qualified endpoint enters the arm's remainder once. The first is comparison evidence, and each 10-s/3-s arm retains independent prefix, endpoint, remainder, receipts and cover completion.

**PASS for prospective reference authoring under this clarified protocol.** This is not evidence that an implementation follows it and does not authorize a result-bearing run until the implementation, mutation/self-check evidence, and both required reviews are complete. It changes no production method, input, physical predicate or tolerance; phase authority and all production/full-B/default claims remain separate.
