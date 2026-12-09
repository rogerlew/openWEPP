# Native ground work-budget numerical design

## Objective and authorization

Owner's "proceed" adopts the cost-first numerical design direction after
20261209-native-ground-cost-recovery-001. Entry clean main d7bebe31e in
/workdir/openWEPP-ecohydrology-reset. Deliver one concrete numerical architecture,
its authoritative changes needed, an operation-count/cost budget, and a bounded
next proof with explicit pass/fail conditions. No new trajectory solver,
production implementation, canonical authority adoption, default activation,
branch change or push. A scoped local commit is authorized. Do not repair the
failed prototype or revive its implementation-only optimization path.

Whole-OFE budgets remain500usCPU/550uswall representative,750usCPU frozen,
1500us mixed,2500us transition, including250usCPU ET. Ground therefore has at
most250us warm and500us frozen before other work. Whole-run182.625CPU s/210wall s
for10OFE-century, scaling12/2.2, RSS128MiB+16MiB/OFE are unchanged.
Required physical-output budgets remain0.1K,0.1kg/m2 phase stores,1kg/m2 daily
AND cumulative-prefix gross/signed phase/vapor; reference spread<=0.2B and
error+spread<=B. Internal solver tolerances are authority choices, not additional
owner measurement accuracy. Any proposed change must be explicit, justified
against conservation/output acceptance, and not silently activated.

## Evidence and design boundary

Predecessor measured ground CPU7218us/day wet and15138us frozen, with3033/3929RHS
and22469/29100inverse calls/day. Instrumented wall fractions overlap and contain
overhead; do not convert them into CPU lower bounds or speedup forecasts.
Existing primitive CPU evidence from20261209-native-ground-method-cost-feasibility
may support only the exact sampled old operators, never be mislabeled as a new
operator benchmark. One bounded operand-level cost witness is permitted if
needed for a specific design question; freeze its inputs/source/counting rules
before measurement. No parameter/method sweep or unbounded new solver work.

First scientific adviser proposes one architecture and explicit counts, with
exact reuse separated from changed numerical method. Parent integrates a cost
model and proof plan. Two independent complementary reviewers assess numerical
legitimacy/authority gaps and evidence/cost claims. Adviser cannot accept its own
design. Any unresolved essential method definition or unsupported budget remains
visible; design acceptance is not feasibility or scientific qualification.

Carry predecessor failures: sub-nanosecond interval remainder (strong static
inference, exact remainder unretained), dense-root ambiguity (observed subtype),
and floating-zero vapor admission discrepancy. New design must address all three
prospectively without hiding mass/energy or inventing physical events. Maintain
single-method-per-regime, typed failure, immutable-start retry and atomic commit.

## Validation and custody

Design-only work: source/evidence identity, explicit cost arithmetic, complete
count ledger, contract-dependency review, and dual independent review. No
production/canonical code changes: kernel/workspace gates are not triggered.
Any primitive diagnostic implementation requires applicable focused checks,
source freeze, paired expected-value verification and genuine timed workflow;
its execution/limits must be recorded separately. No tests merely for prose.

One maintained package record; raw source evidence/calculations may be artifacts.
At most2active children, no nested agents. Parent owns integration, exact terminal
diff, custody and local commit. Two failed cycles/60minutes triggers internal
reassessment, not owner permission renewal. No owner hard time/run limit.

## State

COMPLETE_DESIGN_PHASE. One architecture and its bounded next proof are specified
and independently reviewed. Cost remains UNESTABLISHED. No new physical
trajectories or scientific predicates have been executed/adopted.

## Selected architecture: proposed Radau in caloric coordinates

Static design advice /root/ground_work_budget_design (separate from acceptance
review), integrated by parent. Select one candidate for a bounded proof, not an
approved solver: two-stage Radau IIA. Its standard tableau is cross-checked with
[ETH numerical integration notes](https://people.inf.ethz.ch/fcellier/Lect/NSDS/Refs/nsds_19_large.pdf)
and its order/stage identities checked independently with exact rational
arithmetic in tools/check_design_algebra.py. Stability properties of an RK
formula do not establish nonlinear model admissibility or performance.

Physical conserved state remains y=(M_l,H_l,H_1,...,H_N), but each stage is solved
in z=(M_l,H_l,T_1,...,T_N). The litter inverse is the existing direct piecewise
caloric formula, so its latent plateau is not forced into an underdetermined
T-only representation. Soil uses existing forward H(T), W(T), I(T), k(T).
At each stage solve simultaneously:

```
y(z1) - y0 - h*(5*f(z1)/12 - f(z2)/12) = 0
y(z2) - y0 - h*(3*f(z1)/4  + f(z2)/4 ) = 0
```

Commit y(z2) with every separate atmospheric/directional/face receipt integrated
using the same positive final weights3/4,1/4. Preserve actual closure operands;
never repair a residual by changing stores or a ledger remainder. Nonlinear
residual admission must fit inside existing mass/energy closure limits with a
prospectively specified safety allocation, not merely satisfy0.1K temperature
accuracy. Internal inverse width1e-10K is a numerical inversion rule, not an
owner-observed physical-accuracy demand.

One safeguarded analytic block Newton method is proposed, with finite counted
iteration/line-search limits and domain-preserving trial coordinates. For3soil
layers there are10unknowns: litter block4 plus three soil blocks2, coupled by
nearest-neighbor conduction. A nonconverged support retries only this same
method on shorter support or fails typed. No alternative-solver fallback.
The exact globalization, kink derivatives, limits and residual allocation are
proof/authority deliverables below, not implementation latitude.

Eliminate nested soil inversions in stage residuals. Compute forward phase,
enthalpy, conductivity and derivatives together once, then reuse those values
for flux, Jacobian and admission. Cache exact geometry/fixed masses/dry heat
capacities/onset thresholds; cache atmospheric density/neutral conductance/
absorbed SW/donor-air enthalpy only across unchanged forcing. All-liquid soil
phase and conductivity can be reused exactly while that physical branch holds.
No provisional phase approximation or old rejected state may populate a cache.

Dropping the explicit conduction-CFL stability restriction and considering
supports up to the next forcing boundary (proposed cap3600s) are explicit new
numerical-method choices requiring authority. Domain/phase/event/error checks
remain mandatory. Forty-eight accepted supports/day is an unproved feasibility
hypothesis (average1800s), not a result, guaranteed count or runtime truncation.

### Dense trajectory and physical admission

Proposed accepted conserved/directional path:

```
Y(theta)=y0+h*((3*theta/2-3*theta^2/4)*f1
              +(-theta/2+3*theta^2/4)*f2), 0<=theta<=1.
```

This quadratic agrees with both implicit stages. Positive final weights do not
imply directional monotonicity: the derivative of every directional cumulative
receipt is linear and must be nonnegative at both ends. Failure retries the
support; no clipping or netting. Mass/thermal/capacity checks use all extrema.
The explicit-RK raw stage test `h*E_out<m_phase` is not inherited or silently
removed. Only solved-stage admissibility plus a prospectively specified dense
phase/directional ownership law may replace it. Prove nonnegative donor phase
support along the accepted dense path, conversion and separate in/out ledgers
without netting; violations retry this same method or fail typed. Derivation
and tests of that law are required before support implementation.

For litter, partition caloric boundaries and extrema of equilibrium liquid
minus integrated net liquid input; accumulate both conversion directions. For
soil, partition each H extremum and use monotone W(H). Endpoints reuse already
known stage/committed temperatures; interior extrema may still need the
canonical inverse. These exceptional inversions are counted, not hidden.

Quadratic events still require robust signs/discriminants, distinct return
roots, exact contacts, zero-start ownership and grouping. Proposed adaptive
exact-sign arithmetic on computed polynomial coefficients needs prospective
specification and adversarial verification; it is not permission to treat small
values as zero or discard uncertain events. Physical admission uncertainty
still fails typed. Event localization must reintegrate this same method from
immutable start, verify the complete earliest group and freshly admit the
endpoint. Every additional nonlinear evaluation is charged to the cost ledger.

Use an explicit target endpoint: select t_next first, derive h=t_next-t,
integrate that represented support, then commit t=t_next. Prove no support is
skipped, duplicated or extended beyond the forcing boundary. Any policy for
positive subminimum tails must be explicit authority; it may not silently snap
time or repair physical state. The predecessor tail diagnosis remains inference,
not an observed exact failing remainder.

### Error estimator: real blocker found before implementation

The initial proposal was a second-order embedded quadrature:

```
y_hat=y0+h*(f0/4+3*f1/8+3*f2/8)
e_raw=y_high-y_hat
```

Exact scalar algebra for z=h*lambda gives D=1-2*z/3+z^2/6 and
`e_raw/y0=-z^3/(24*D)`. It grows as -z/4 for stiff decay, despite the high Radau
solution tending to zero. The raw estimator is REJECTED as trajectory-ready.
One inverse filter leaves a nonzero stiff limit; it is not an established fix.

The retained proof candidate is `e_filtered=(I-h*J)^(-2)*e_raw`, with J the
endpoint physical-and-passive-ledger Jacobian. Two sequential solves share one
new physical-Jacobian factorization per completed proposal; every rejected
completed proposal also pays this cost. Passive receipt coupling must be
included through its lower-triangular augmented blocks; filtering only state
would leave directional error uncontrolled. Filter only the error estimate,
never accepted state/receipts. Charge reconstruction/derivative/solve work.

This candidate has scalar expression `-z^3/(24*D*(1-z)^2)`, which tends to zero,
but it is NOT an error bound: in stiff negative-real decay, true Radau local
error is about8times its magnitude asymptotically. No universal safety factor
is inferred from that scalar ratio. Coupled/nonnormal, phase-kink, forcing-jump,
and directional-receipt behavior remains an explicit blocking proof obligation.
The estimator may still force too many steps; that is failed feasibility,
not permission to weaken acceptance after measurement.

The raw embedded vector and filtered defect are algebraic estimator objects,
not physical stages or alternate states. Apply physical/domain guards to solved
Radau stages and the accepted dense/high path. Require all raw/filter operands
and results finite. Convert filtered conserved errors to temperature/phase
comparisons only through prospectively admitted branch-complete bounds or
projections; never invert/project y_hat, require its physical admissibility,
repair it or commit any of it.

For admitted conserved comparisons, a possible inverse-free error conversion uses
monotonic caloric bounds `|dT|<=|dH|/(Cd+ci*M)` and
`|dW|<=|dH|/[Lf+(cw-ci)*(250-Tf)]`. Establish the bounds over their claimed comparison domain independently,
including capped-liquid kinks; never substitute them for global output evidence.
Litter phase/error projection remains direct. Initially retain existing local
component scales. Any numerical-scale change needs explicit authority and
reference evidence, while the owner's protected-output budgets remain fixed.

## Conditional work and cost budget

All numbers below are engineering allocations, NOT measured primitive costs or
independent component acceptance limits. Component tradeoffs are allowed if the
complete measured inequality meets the unchanged aggregate budget.

| Work item | Target count/day | Warm allocation | Frozen allocation |
| --- | ---: | ---: | ---: |
| Single-stage forward caloric/flux + analytic derivative blocks |480|0.25us/call|0.60us/call|
| Coupled nonlinear block factor-and-solve |192|0.08us/call|0.12us/call|
| Accepted-support LTE/polynomial/domain/phase/closure work |48|1us/support|1us/support|
| Exceptional interior caloric inversion |48|0.10us/call|0.80us/call|
| Error filter: one extra factorization + two solves + passive receipt coupling |60completed proposals|0.30us/proposal|0.30us/proposal|
| Initialization, forcing-cache and consumer/receipt overhead |whole day|20us|20us|
| Additional event/root bookkeeping (evaluations charged above) |whole day|10us|30us|
| Conditional total | |236.16us/day|465.44us/day|
| Margin inside generous post-ET remainder, before other OFE work | |13.84us/day|34.56us/day|

These totals exceed prior engineering ground aims200/450us by36.16/15.44us,
while fitting only the generous250/500us post-ET remainders. This narrow margin
is a risk, not a qualified whole-OFE result. Mixed/transition limits and layer-
count/whole-run scaling are still independently binding and unmeasured here.

Count rationale:48supports x2stages x4residual evaluations(initial+3Newton
updates)=384stage evaluations; up to24fresh forcing-start flux/derivative
samples gives408, leaving72for extra work. Three Newton updates/support uses
144factor/solves, leaving48. Cap the *feasibility ledger*, not the physical run,
at480stage evaluations,192coupled solves,60completed proposals(filter calls)
and48exceptional extrema inversions/day. The maxima are independent accounting
limits; not every worst-case combination is simultaneously achievable. Count
all line searches, retries, stage endpoint validation and localization. Exceeding
them invalidates this cost case; never terminate or truncate a successful
physical trajectory to make the ledger fit. More than48interior extrema may be
physically required (up to one per layer/support); they cannot be omitted.

The mechanism is fewer full stages plus elimination of inner inverse loops,
not simply making an old inverse faster. Current3033/3929RHS and22469/29100soil
inverse calls/day would have to fall to this new workload. Derivative-bearing
implicit evaluations are more expensive than old RHS calls; count ratios alone
are not speedups. Existing old primitive timings do not measure these new
operators. No new CPU benchmark was run because no full new residual/Jacobian
primitive is yet implemented or verified. Cost feasibility is UNESTABLISHED.

## Bounded next proof and hard advancement criteria

The next implementable deliverable is an isolated primitive/residual proof,
not a full adaptive solver. It needs prospective experimental authority first.

1. Define and independently verify the forward caloric/flux derivative blocks,
   transformed residuals, one-sided kink policy, finite Newton/globalization
   limits, residual/closure allocation, and filtered augmented error equations.
   Check exact/rational scalar identities, independent derivatives, limiting
   branches, coupled/nonnormal modes, passive receipts and failure behavior.
   The estimator's reliability and work-count consequences are a named blocker.
2. Benchmark the complete derivative-bearing stage and actual block operations
   on prescribed warm/frozen/dry/kink inputs, with varying inputs and consumed
   outputs. Freeze source, inputs and work-count interpretation before timing.
   Measure CPU in sufficiently long repeated batches, record setup/cache costs
   and empty-loop observations without subtracting them. Include filter costs.
   Test the full additive measured inequality with conservative reserves for
   yet-unmeasured trajectory work; no guarantee follows from primitive speed.
3. Only if that cost case survives, solve prescribed single supports including
   smooth1800s warm/frozen, forcing jumps and phase transitions. Retain iteration,
   line-search, estimator, domain, closure and event work; compare against
   independently refined support references. Failed supports remain failures.
   Do not yet construct a full adaptive trajectory engine.
4. Advancement to a later four-case trajectory experiment requires both reviews,
   no unresolved estimator/authority blocker, and a measured credible workload.
   It must then prove seven-day completion, independent physical closure,
   protected0.1K/0.1kg/m2 endpoints and1kg/m2 separate daily/cumulative ledgers,
   U<=0.2B and E+U<=B, explicit events/rollback/lineage, and completed-day CPU.

A design can be ready for this bounded proof while production feasibility and
an adaptive solver remain unqualified. No broad method sweep or fallback chain
is authorized by this record.

### Review clarifications and remaining proof risks

/root/regime_correctness independently verified the architecture/algebra as a
conditional plan and requested the explicit implicit-donor and algebraic-estimator
distinctions above. Those are prerequisites, not implicitly approved new laws.
The quadratic continuous extension has continuous order2 even though the final
Radau endpoint is order3: interior event/gross-conversion convergence must be
measured independently. Endpoint order does not establish dense-path accuracy.
Directional vapor sign changes also need explicit proof: dense derivative
positivity retries near a zero can recreate tiny-step behavior. Include such
crossings in support/error/count tests, and charge any added localization rather
than presuming the48supports/day hypothesis survives.

/root/joint_evidence_qa ran the exact-algebra checker under-O and verified the
four committed source identities. Cost arithmetic and all extra estimator work
are correctly labeled conditional/unmeasured. QA PASS only for a conditional
next-proof plan, not performance, temporal, observational or production evidence.

## Final disposition and custody

Same-review /root/regime_correctness verified the donor/estimator clarifications,
continuous-order distinction and vapor-zero risks; full response retained in
artifacts/correctness-review.md. Verdict DESIGN-READY only for the isolated
primitive/residual/estimator proof after prospective authority. All estimator,
nonlinear/donor admission, refinement and measured-cost blockers remain binding
before any trajectory solver, tolerance change or scientific/runtime claim.
/root/joint_evidence_qa independently accepts the conditional next-proof plan
and arithmetic/source custody; neither reviewer served as design adviser.

Selected current-scope checks PASS: pinned historical source identity, exact
rational tableau/dense/estimator checks under Python-O, conditional cost
arithmetic, terminal whitespace and complementary independent reviews. No
physical model run, new primitive CPU measurement, canonical amendment, Rust
implementation or full-workspace regression was performed or claimed. Optional
primitive witness was not attempted: its new analytic residual/Jacobian and
estimator definitions first require the explicit authority/proof above.

Final diff is this design record, its mathematical-check script/results and
source/review evidence, plus active/history navigation. All durable artifacts
are ordinary local repository files; no binaries, temporary source dependencies
or Nix pin are needed. Scoped local commit on main, no push or remote custody
claim. Production behavior and the predecessor's failed qualification remain
unchanged. The next concrete deliverable is the bounded primitive/residual/
estimator proof, with no automatic advancement past its scientific/cost gates.
