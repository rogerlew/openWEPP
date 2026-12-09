Static: design advice only, based on HEAD `faa1e51513c0440aea3b4171d7dc565616c3895a`, SC-NATIVEGROUND-001, both package records, and the retained primitive/residual/filter APIs. I ran no numerical experiment. I cannot provide independent acceptance review of this proposal.

Recommend a narrowly scoped amendment to `NG-RADAU-EXP-002` permitting the following fixed-support experiment. Preserve the failed primitive-cost result: the measured hypothetical subtotals remain **484.697 μs warm / 504.790 μs frozen**, before admission work, against generous ground remainders **250 / 500 μs**. Support experiments may establish lower actual work counts; they do not erase that result.

1. **Bounded nonlinear solve**

   Solve the existing ten-equation Radau system using its existing block factorization.

   - Initialize both stages at the immutable start coordinate. No extrapolation or alternate initial-guess search.
   - Freeze residual scales at entry:
     \[
     \tau_M=(10^{-9}+10^{-8}|M_{l,0}|)/64,\qquad
     \tau_{H_i}=(10^{-6}+10^{-8}|H_{i,0}|)/64.
     \]
     Use the same scales for both stages.
   - Convergence requires every `abs(R_j)/tau_j <= 1`. This is a proposed internal allocation under existing closure tolerances, not a new owner-output requirement.
   - Use at most **eight Newton corrections**, with the existing analytic Jacobian and canonical block solve.
   - For each correction try exactly the ordered candidates `λ={1,1/2,…,1/128}`; stop at the first admitted candidate satisfying either convergence or
     \[
     \Phi_{\rm trial}\le(1-10^{-4}\lambda)\Phi,\qquad
     \Phi=\sum_j(R_j/\tau_j)^2.
     \]
   - Before evaluating a trial, reject trial coordinates outside the physical mass, capacity and thermal domain. This is a specifically authorized line-search rejection, not reinterpretation of arbitrary `InvalidInput` errors. Invalid immutable inputs, nonfinite arithmetic, pivot failure and failed constitutive inversion remain typed failures.
   - Evaluate branch derivatives at each trial’s actual coordinates using the existing selected-side policy. A branch-tag change is recorded and invalidates state-dependent reuse; it does not choose another solver.
   - Exhausted damping or corrections returns `NonlinearSupportFailure`. **No support halving or adaptive retry in this experiment.**

   Maximum per attempted support: **130 stage evaluations**, **65 residual assemblies**, **eight nonlinear factorizations/solves**, plus one start evaluation for the defect if not exactly reused, and one filter factorization with two solves. Count actual work, including rejected trials. These are finite diagnostic limits, not a credible daily workload.

2. **Finite residuals, accepted endpoint and dense path**

   Retain the intended endpoint `y₂=y(z₂)` and original positive-weight receipt quadrature. Do not demand bit-exact continuous conservation or introduce mandatory endpoint inversions.

   Define the physical dense conserved path as the quadratic interpolant through the actual start and solved stages:
   \[
   Y(\theta)=L_0y_0+L_1y_1+L_2y_2,
   \]
   \[
   L_0=1-4\theta+3\theta^2,\quad
   L_1=\tfrac92\theta(1-\theta),\quad
   L_2=\tfrac32\theta^2-\tfrac12\theta.
   \]

   Each receipt retains the original integrated stage-rate polynomial:
   \[
   A(\theta)=h[(\tfrac32\theta-\tfrac34\theta^2)a_1+
                  (-\tfrac12\theta+\tfrac34\theta^2)a_2].
   \]

   The discrepancy from the flux-integrated conserved path is explicitly
   \[
   D(\theta)=L_1R_1+L_2R_2,\qquad
   |D|\le\tfrac98|R_1|+|R_2|.
   \]
   Retain this discrepancy as numerical residual evidence. Neither stores nor receipts are adjusted to remove it. Endpoint closure is reconstructed independently using the unchanged contract thresholds and uncancelled operands.

3. **Smallest complete dense-admission certificate**

   Admit only supports whose physical dense path stays in one litter caloric branch and one soil caloric/conductivity branch per layer. This restriction applies **after the nonlinear solution and diagnostic estimates are retained**.

   Every quadratic scalar domain condition is checked at its endpoints and its derivative vertex when the vertex lies in `(0,1)`. Use sign-certified polynomial comparisons; uncertain signs return `DenseAdmissionUnresolved`. Exact dyadic/rational comparisons of the represented quadratic coefficients suffice here: no general quadratic-root enumeration is necessary.

   Check throughout the support:

   - `0 <= M_l <= B_l`;
   - litter thermal bounds, expressed through its caloric branch;
   - nonnegative projected liquid and ice;
   - each soil’s thermal range and pore-volume capacity;
   - every outward/inward **mass** receipt derivative is nonnegative.

   Receipt derivatives are linear, so their nonnegativity requires only both endpoint values. Signed energy receipts must remain finite but must not be subjected to mass-sign tests.

   Own-phase donor admission is:

   - projected donor phase is nonnegative everywhere;
   - wherever that phase is zero, its outward mass-receipt derivative is zero;
   - no netting of opposing directions and no borrowing from the other phase.

   A quadratic phase mass has at most one interior minimum. An isolated interior zero with a nonnegative linear outward-rate polynomial requires that outward polynomial to be identically zero. Boundary zeros require the corresponding endpoint rate to be zero. This gives a finite donor certificate without inheriting the explicit-Euler `hE < m` rule.

   The physical meaning is simultaneous phase conversion and vapor transfer along an admitted trajectory. It is not an advance withdrawal from the start store.

4. **Gross phase accounting**

   For branch-fixed pure-liquid or pure-ice litter, set both conversion receipts to **zero**. A finite mass-equation residual remains a closure residual; it must not become fictitious melt/freeze.

   For branch-fixed mixed litter, define
   \[
   C(\theta)=H_l(\theta)/L_f-W_{l,0}
             -[A_{l,\rm in}(\theta)-A_{l,\rm out}(\theta)].
   \]
   Split this quadratic at its interior derivative vertex, if any. Sum its positive increments as melt and negative increments as freeze. Independently reconstruct both phase closures; any remaining mass residual stays visible.

   For each soil layer, split at its conserved-enthalpy vertex. Since `W(H)` is monotone, each segment’s phase conversion is its endpoint liquid displacement. Sum positive/negative changes separately. Stage/start/end phase values are already available; at most **one exceptional canonical inverse per soil layer** is needed for an interior extremum. Charge all such inversions.

   Do not infer gross conversion from endpoint net change.

5. **Branch transitions and discontinuities**

   - Litter crossings of `H=0` or `H-Lf M=0` return `InteriorPhaseTransitionUnsupported` for physical admission. Retain the converged stages, endpoint, defect, residuals and independently refined reference comparison.
   - Soil capped-water onset is distinct from `T_f`. Check both. Because `H(T)` is monotone, enthalpy extrema bound every intervening temperature. Use existing canonical inverse brackets where needed; if a bracket cannot establish branch membership, return unresolved.
   - Crossing **soil `T_f` must reject**, even if liquid mass remains capped: the printed cold and warm conductivity formulas can differ there. Do not treat it as merely a derivative kink or silently average it.
   - Also certify the conductivity `Sr=10^-7` and warm `Sr=.1` branches or reject a crossing.
   - Exact endpoint/start equality follows the declared equality branch and outgoing direction. Ambiguous departure is a typed negative result, not epsilon displacement.
   - Vapor-zero tests must execute the nonlinear solve. Changed direction/deadband branches, or negative dense directional-rate derivatives, produce a diagnostic rejection with reference evidence. No tiny-step localization is introduced.

   For forcing jumps, freeze a known boundary, for example `t=900 s` within an 1800 s diagnostic interval. Run two fixed supports. The first support, including its endpoint stage, uses the **left forcing**; the next support starts from the same state with **right forcing** and freshly prepared caches. Forcing changes do not instantaneously change stores. No support may straddle the jump.

   Choose represented target endpoints first and compute `h=t_next-t`; commit the target only after admission. No minimum-tail snapping.

6. **Estimator conversion and comparison**

   Retain the already authorized factor-eight augmented double filter, including passive coupling. It remains a candidate estimator.

   Because its algebraic high state is `u₃`, while the committed endpoint is `y₂=u₃+R₂`, use
   \[
   \epsilon_{y,j}=|e_{y,j}|+|R_{2,j}|
   \]
   when forming endpoint error indicators. Passive indicators use `|e_a|`.

   Do not project or invert an artificial embedded state. Convert conserved indicator magnitudes using branch-complete conservative sensitivities:

   - Soil:
     \[
     \epsilon_T\le\epsilon_H/(C_d+c_iM),\qquad
     \epsilon_W=\epsilon_I\le\epsilon_H/L_*,
     \]
     where `L*=Lf+(cw-ci)(250-Tf)>0`.
   - Litter:
     \[
     \epsilon_W,\epsilon_I\le\epsilon_M+\epsilon_H/L_f,
     \]
     \[
     \epsilon_T\le(\epsilon_H+h_*\epsilon_M)/C_d,
     \]
     with `h*` the maximum absolute liquid/ice specific enthalpy over `[250,320]`.

   These are conversion bounds for admissible physical comparisons, **not proof that the filtered defect bounds actual error**.

   Report two separate assessments:

   - Local estimator classification using existing component scales `1e-3 kg/m²` or `1 J/m²`, plus `0.01` relative, applied consistently to estimate and actual reference error.
   - Protected-output accuracy using unchanged `0.1 K`, `0.1 kg/m²` stores and `1 kg/m²` separate gross/signed receipts.

   Report actual admissions, false admissions, false rejections and unresolved classifications. Rejecting every witness is not estimator success. Smooth warm and frozen witnesses must produce actual admitted supports for a positive support-proof result.

   The endpoint filter does **not** estimate interior gross phase variation. Compare gross conversion directly with references and state that controller qualification for those outputs remains unestablished.

7. **Independent references and fixed experiment matrix**

   Freeze inputs before result-bearing runs. Use independent conserved-coordinate RK4 reconstruction at **4, 2 and 1 seconds**, with canonical physical inversion and all separate receipts. For an 1800 s interval this is exactly **450 + 900 + 1800 = 3150 RK4 steps**, or **12,600 RHS evaluations** before diagnostic endpoint/inversion work. Splitting at 900 s preserves those totals. No unbounded reference refinement.

   Use the finest result as reference and the full range across the three results as the empirical spread `U`; no Richardson extrapolation or assumed order near kinks. Require `U<=0.2B` and `E+U<=B` for each protected quantity. Report reference conservation independently. This spread is refinement evidence, not a rigorous mathematical enclosure.

   Minimum matrix:

   - smooth warm, 1800 s;
   - smooth frozen, 1800 s;
   - forcing jump, two prescribed 900 s supports;
   - litter phase crossing;
   - soil capped-water-onset crossing;
   - soil `T_f` conductivity crossing;
   - vapor-zero/deadband crossing.

   Transition witnesses may end in typed physical inadmissibility, but must retain any converged nonlinear endpoint and its reference/error evidence. Failed nonlinear solves remain failures, with the last valid residual and work ledger.

This proposal resolves the support experiment’s immediate numerical definitions without implementing a daily controller or general event machinery. Remaining science decisions are explicit: reliable transition localization, gross-conversion error control, nonlinear estimator reliability beyond the finite witnesses, and whether observed complete-support work can meet the unchanged daily budget. A positive fixed-support result alone does not authorize completed-day implementation or production promotion.
