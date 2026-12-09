# Independent numerical design review

Reviewer: `/root/regime_correctness`

Scope: numerical legitimacy and authority/evidence limits of the proposed
two-stage Radau IIA caloric-coordinate architecture. This is a design review,
not solver implementation, scientific qualification, or production admission.

## Evidence class

Static: independently checked the tableau/order identities, stage residuals,
dense extension, scalar embedded-defect/filter limits, caloric-bound direction,
work-count arithmetic, physical-admission obligations, and proposed proof gates.
Inspected `tools/check_design_algebra.py`, its retained output, and source
identities. Ran no physical trajectory, primitive timing, or solver workflow.

## Findings

1. **No blocker to a bounded primitive/residual proof only.** The standard
   two-stage Radau IIA tableau is consistent, stiffly accurate, and third order.
   Solving stage litter `(M,H)` and soil `T` coordinates while forming residuals
   in conserved `y` preserves the existing physical equations and avoids nested
   soil inversions; it does not introduce new physics. The proposed same-method
   shorter-support retry and typed failure preserve the single-method rule.

2. **High: estimator reliability remains an explicit advancement blocker.**
   The rejected raw embedded defect is correctly derived as
   `-z^3/[24*(1-2z/3+z^2/6)]` and grows like `-z/4` for stiff decay. Applying
   `(I-hJ)^-2` makes the scalar defect tend to zero, but the true scalar Radau
   local error is asymptotically eight times larger. Nothing here proves a bound
   for coupled/nonnormal blocks, phase kinks, forcing changes, or passive receipt
   components. The filter is therefore a proof candidate only; it cannot yet
   control acceptance, justify a safety factor, or authorize a tolerance change.
   Its augmented lower-triangular receipt coupling, one factorization, and two
   solves are algebraically coherent and correctly charged, but still require
   independent residual/derivative verification.

3. **High: nonlinear and phase admission remain intentionally incomplete.**
   Exact globalization, one-sided derivatives at caloric/conductivity kinks,
   finite iteration/line-search limits, domain-preserving trials, and a residual
   allocation strictly inside existing closure limits remain prospective
   authority. The explicit-RK `h*E_out<m_phase` rule is now correctly declared
   neither inherited nor silently removed. A new dense donor-phase/directional
   ownership law must prove nonnegative donor support, conversion, and separate
   in/out ledgers without netting before any support implementation.

4. **The algebraic estimator boundary is now correct.** `y_hat`, `e_raw`, and the
   filtered defect are explicitly nonphysical estimator objects. Only solved
   Radau stages and the accepted dense/high path receive physical/domain guards.
   Estimator operands/results must be finite, and temperature/phase comparisons
   require admitted branch-complete bounds or projections. No part of `y_hat`
   may be physically projected, repaired, admitted, or committed.

5. **Medium: endpoint order does not transfer to the dense path.** The displayed
   quadratic satisfies both stages, the endpoint quadrature, and the continuous
   order-two moment, but fails the order-three continuous moment. This is now
   stated and checked exactly. Event time, phase extrema, gross-conversion, and
   directional-vapor zero-crossing behavior require independent refinement
   evidence. Exact-sign uncertainty, repeated tiny support, grouping, and added
   localization work cannot be hidden by the third-order endpoint result.

6. **Medium: caloric error bounds remain proof obligations.** The proposed
   denominators are plausible positive lower bounds under the stated `250 K`
   domain, monotone phase curve, and canonical heat capacities. Their use still
   requires a branch-complete proof across onset and capped-liquid kinks and
   independent checks of temperature and liquid-store bounds. They cannot
   replace litter projection, closure, events, or protected-output evidence.

7. **No covert accuracy relaxation is present.** Owner endpoint and separate
   daily/cumulative phase/vapor budgets remain unchanged; existing local scales
   are initially retained. Dropping the conduction CFL, support to the forcing
   boundary, filtered error, and any positive subminimum-tail rule are correctly
   identified as new authority choices, not consequences of Radau stability.

8. **Cost feasibility remains unestablished.** The conditional arithmetic is
   correct: `236.16 us/day` warm and `465.44 us/day` frozen, including 60 filter
   factorizations/composite calls and 120 filter solves. Margins of `13.84` and
   `34.56 us/day` are narrow; the 48-support/480-stage/192-Newton-solve counts are
   hypotheses; and the derivative-bearing operators are unmeasured. Accounting
   maxima may invalidate feasibility but may never truncate physical work. Old
   operator timings and count ratios do not establish speedup.

## Residual risk and bounded verdict

Principal risks are estimator failure or excessive rejection, globalization at
kinks, lower-order dense event/phase behavior, exceptional inverse/event work
exceeding the ledger, and primitive costs exhausting the narrow margin. None may
be deferred into a full adaptive solver.

**Verdict: DESIGN-READY only for the stated isolated primitive/residual and
estimator proof after its prospective experimental authority is complete. Cost
is UNESTABLISHED. Do not implement a trajectory solver, alter tolerances, drop
admission checks, or claim scientific/runtime feasibility until the estimator,
nonlinear and donor-phase admission, dense-path behavior, and measured complete
cost inequality all pass the package's hard advancement criteria.**
