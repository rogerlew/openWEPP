# Correctness review: common-node fractional numerical budgets

Reviewer: `/root/correctness`. Scope is SC-NATIVEGROUND-001 revision 45's common-node RK4 fractional budgets and the frozen implementation in `native_ground/common_node.rs`; no source or authority was edited.

Static: reviewed SC lines 2694-2730 and the inherited explicit fraction definition at lines 4946-4965, `native_ground/resolved/solver.rs:626-654,1367-1394,1647-1704`, `native_ground/common_node.rs:153-189,240-402,405-590,760-957`, and the common-node ground reconstruction at `native_ground/resolved/solver.rs:11-35`.

## High — full absolute budgets are applied independently to every accepted piece

`CommonNodeIntegrals::agrees` applies the complete `1e-9 kg m^-2` and `1e-6 J m^-2` allowances on every call (`common_node.rs:153-189`). `states_agree` does the same for every owner state at lines 760-767. The ordinary time controller calls both unscaled at lines 380-385; the phase chart calls them for coarse/fine and asymmetric replay at lines 569-575; the mass/exhaustion chart repeats that at lines 919-925 and likewise applies a full `1e-6 s` time discrepancy per accepted chart piece.

With N accepted pieces, same-sign local discrepancies may therefore accumulate toward N times the contract allowance. This violates revision 45's “fractional budgets” and the inherited canonical implementation in `resolved/solver.rs`, where `Ledger::agrees(other,fraction)` scales every mass, energy, receipt and time allowance by the accepted coordinate fraction.

Required canonical correction:

- change common-node state and integral comparisons to accept a finite fraction `w` in `(0,1]` and use `w*1e-9`, `w*1e-6`, and `w*1e-6 s` without changing the base tolerances;
- for an ordinary physical-time segment use `w=accepted_step_s / fixed_segment_bound_s`, so accepted fractions sum to at most one over that segment;
- for the normalized phase and snow-mass charts use `w=dx`, because each chart coordinate spans exactly `[0,1]`; use that same `dx` for coarse/fine, fine/asymmetric replay and elapsed-time comparisons;
- retain minimum progress, CFL, rejection limits, exact coordinate endpoints and the final absolute conservation closures unchanged.

The authority inherited at SC lines 4959-4961 defines `w` as a coordinate fraction **of its segment**. It does not define an allocation of one numerical-error budget across multiple sequential chart/time segments after a normalized coordinate resets. The implementation must at least enforce the explicit per-segment fractions above. If a stronger single whole-clock error budget is intended, principal authority must first define how each sequential segment receives that budget; it should not be improvised in source after observing a comparison delta.

## High — comparing individual face receipts does not bound each soil owner's stored-enthalpy discrepancy

`CommonNodeIntegrals::agrees` checks each integrated interface face independently (`common_node.rs:186-189`), but the actual soil update is the divergence `face[i]-face[i+1]`, with insulated bottom (`resolved/solver.rs:25-32`). Two face errors of opposite sign can each satisfy `w*1e-6 J m^-2` while their owner divergence differs by almost `2w*1e-6 J m^-2`. Common-node state comparison does not contain soil states, so no later `states_agree` check catches that ownerwise discrepancy.

SC lines 2726-2729 require every soil store and separate receipt to meet the fractional budgets; the inherited authority at lines 4800-4807 explicitly applies the fractional energy budget to each soil face divergence before adding stored enthalpy. Required correction: retain the separate gross-interface comparisons and additionally compare each coarse/fine (and fine/replay) divergence delta
`(face_i-face_{i+1})`, taking the bottom outgoing face as zero, against `w*1e-6 J m^-2`. Cover all soil layers and both comparison pairs with an opposite-sign adjacent-face test that would pass the individual checks but fail the owner divergence check.

## Verdict

**HOLD common-node numerical method activation.** The constitutive projector is not rejected by this review, but the adaptive admission tests do not enforce the canonical fractional state/receipt/time budgets or ownerwise soil divergence. Correct and test these checks without relaxing the base predicates, then return the same frozen method for fix verification.

## Static prepared-fix check

Reviewed the frozen prepared copy `artifacts/validation/freeze-common-node/common_node.rs` SHA-256 `9f9b5a14c33e7474ceeb005cf048587888845089c789c4f4265d07453e79a961`. This copy statically resolves both findings:

- `states_agree` and `CommonNodeIntegrals::agrees` accept a weight and multiply the unchanged mass/energy bounds by it;
- ordinary time uses `step_s/duration_s`; normalized phase and mass charts use `dx` for state, receipt and elapsed-time comparisons;
- separate gross face comparisons remain, and each soil-owner divergence `face_i-face_{i+1}` (insulated bottom) receives the same weighted energy check;
- focused tests exercise state/integral fraction boundaries and an opposite-sign adjacent-face case that passes individual face magnitudes but fails the divergence criterion.

The helper accepts `weight==0`; all inspected production callers supply positive `step_s/duration_s` or positive `dx`, so this is not a current behavior blocker, though `(0,1]` would express the contracted domain more exactly.

Ran: **NOT RUN**. The prepared copy was reviewed while the parent-owned source freeze/full run remained active. Updated bounded verdict: **static fix is implementation-ready; activation remains HOLD until the prepared copy is applied, focused fraction/divergence tests pass, and affected common-node regressions/qualification are rerun.**

## Same-reviewer applied-fix verification: fractional budgets and terminal mass stage

Static: reviewed the applied production source
`crates/openwepp-hillslope-orchestrator/src/native_ground/common_node.rs` SHA-256
`c11c96b870c7942d3b0ebe222fa4626c150c18f0383a4084e4568866ad7a249b`,
the common-node surface adapter in
`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs:38-147`,
the shared litter inverse in
`crates/openwepp-hillslope-orchestrator/src/native_ground.rs:3739-3759`, and
SC-NATIVEGROUND-001 revision 45 lines 2694-2734.

Ran (retained author execution, not independently rerun):
`artifacts/validation/common-node-one-sided-endpoint-r1.log` SHA-256
`2e033ad75b5ba5d6b2564920ffbb111228d9059d30696b115ebe97a0b032ebd5`
reports 22/22 focused tests passing, including the actual cold-suspension
integration and the new terminal one-sided melt-receipt regression. The prior
diagnostic is retained at
`artifacts/validation/common-node-mass-diagnosis-r9-integral-members.log`
SHA-256
`9c4cd2ba92d754a1b14a89f1cd59ce1408dee19ca9fb90bcf128bd456a710072`.
I did not rerun tests while the parent-owned release capture held the source and
heavy execution lock.

### High - the endpoint plateau exception also admits genuinely warm bare states

The endpoint-only receipt correction is scientifically necessary: revision 45
requires the exact `x=1` k4 stage to use the `S=0+` plateau law, and using the
same positive physical `M=P/Lf-q_lw` that defines `vS=q_si-M` restores the gross
snow balance. The override at `common_node.rs:1105-1112` is downstream of
finite/positive `scale`, `M>0`, and `vS<0` checks and is not applied by the
ordinary time integrator.

However, its phase-domain guard is too broad. At lines 1084-1092 the applied
source replaced the prepared endpoint bound `H<=Lf*B` with
`endpoint && S==0 && litter_ice==0`. The canonical litter inverse returns
`litter_ice=0` for **every warm all-liquid state** with `H>Lf*B`
(`native_ground.rs:3751-3755`). Therefore a mass-chart d-stage that has crossed
the upper plateau boundary can pass this exception whenever the evaluated rates
still give `M>0` and `vS<0`; line 1111 then mints a one-sided plateau melt
receipt from a genuinely warm `S=0` state. This is not excluded by the claimed
"strict plateau" guard and bypasses revision 45's competing phase/domain
boundary.

Required correction: retain the exact-coordinate and one-sided melt override,
but make the endpoint exception prove the exact freezing/full-liquid phase
boundary (`T=Tf`, `S=0`, `I=0`, and the canonical endpoint enthalpy identity),
not merely `I=0`. Preserve the existing projector agreement and fail/retry
semantics; do not introduce an epsilon clamp or normalize a warm state onto the
boundary. Add a negative endpoint test with `H>Lf*B`, `I=0`, `T>Tf`, `M>0`, and
`vS<0` that cannot be admitted as the terminal plateau derivative. The existing
positive regression at lines 1892-1925 starts exactly at `H=Lf*B` and therefore
does not cover this domain distinction.

### Accepted portions

The prior fractional-budget findings are fixed as adjudicated:

- state and gross-integral comparisons scale the unchanged bounds by
  `step_s/duration_s` for ordinary time and by `dx` for normalized phase/mass
  charts;
- time comparisons in both charts use the same `dx` allocation;
- every gross soil face remains checked, and each owner divergence
  `face[i]-face[i+1]` (insulated bottom) is additionally checked against the
  same fractional energy allowance;
- focused tests cover fraction scaling and the opposite-sign adjacent-face
  case.

Residual risk: the retained 22-test run establishes the corrected real
integration path but not exclusion of a warm terminal d-stage. Exact endpoint
phase-boundary and just-above-boundary cases remain missing.

Verdict: **HOLD activation on the endpoint phase-domain blocker above.** The
fractional state/integral/time and soil-owner-divergence corrections are
accepted; the one-sided physical melt receipt is accepted in principle, but its
terminal admission predicate must be narrowed to the canonical phase boundary
and returned for same-reviewer verification.

## Same-reviewer endpoint-boundary fix verification

Static: reviewed `common_node.rs` SHA-256
`a4198f026c6dc502650da631c50cb707b898458b6b4f831b7191a4e92a762e56`.
The applied predicate at lines 1092-1100 now requires exact `S=0`, `I=0`,
`W=B`, `T=Tf`, and `H=Lf*B` before the terminal k4 one-sided plateau exception
is available. A genuinely warm full-liquid state can no longer enter through
the former `I==0` shortcut. The positive one-sided melt override remains after
the strict `M>0`, `vS<0`, plateau and positive finite coordinate-scale checks.

The negative regression at lines 1983-2017 supplies `H=Lf*B+1`, `T>Tf`,
`M>0`, and `vS<0` at exact `S=0/I=0/W=B` and verifies that `mass_stage` returns
no admissible endpoint. This directly covers the prior finding without a
tolerance, clamp, or normalization.

Ran (retained author execution, not independently rerun):
`artifacts/validation/common-node-endpoint-boundary-r1.log` SHA-256
`000c7ce201223ffb242b74173a3a337237244198e03226035eed4f18c84b78ba`
reports 23/23 focused tests passing. **The prior endpoint blocker is closed; the
bounded common-node fractional/one-sided method has no remaining finding in
this review.** This does not claim package, asset, trajectory, V4, or publication
qualification.

## R16 clock-54 independent-reference method check

Static: reviewed the geometry/capture wrappers
`r16_low_geometry.source.py` SHA-256
`73ecafb4e171d347fe5ffebc3100c8eebd82035ad019cb0a50391a0cb7dc6e99`,
`contact-event-r45-r16-owner-vectors.source.py` SHA-256
`4c16c38d3702174b3cfa9681a7644583898a952acb0cf19a46e3b38d8c6379fa`,
and `wet-bare-r16-capture.source.py` SHA-256
`f5d05aeac6f45743a1df601fa44f80864c32ef473cf5aff605ec22eed7223912`.
The geometry router now selects the retained day-122/day-123 capture from the
executing V2 clock's absolute day/hour and independently checks the supplied
beam cosine against that capture. I found no remaining static reuse of the
day-122 direct table for day 123 in this wrapper.

Ran (retained parent/author executions, not independently rerun): both R16
arms exited zero. Arm-10 output SHA-256 is
`d4c8629bf64586ed885d888831c84ba1c3607e50f38b9b52910619be80379845`;
arm-3 output SHA-256 is
`5d43fc0951dcc60802ec7e03c00c4411f78b91deb1b09e4054c487d89b6cab29`.
The bounded production comparison now agrees at clocks 52 and 53 and first
differs at clock 54; the arm-10 comparison artifact SHA-256 is
`ac636c219f95ead90d13582858f10d571af567051b3658f1a4f8abacfd1843ad`.

### High - R16 applies a noncanonical internal-face LTE predicate, so its clock-54 mesh is not yet an equivalent-method comparator

R16 loads the R15 carrier, whose `receipt_vector` at lines 307-317 delegates to
`common_node_reference._ledger_vector`. That vector includes derived gross
melt/freeze/drain receipts and **every internal soil-face receipt**
(`common_node_reference.py:170-177`); `lte_ok` then applies the practical energy
scale to every vector element (`wet-bare-r15-capture.source.py:421-428`).

Production `native_ground.rs` SHA-256
`6983d0a0f4044b4092eb2bf3691139e30b5af4031a0c404c1e556c8629d73a54`
uses `lte` at lines 5625-5701. It compares litter `W/I/H`, every soil
`M/W/I/H`, directional external vapor/rain/drain components, SW, LW, sensible,
and top conduction. It does not make each internal face or derived phase
conversion a separate LTE coordinate.

That production field set matches the Euler authority in SC-NATIVEGROUND-001
revision 45 lines 252-255: every owner's `W/I/H`, every soil `M/H`, and each
separate **external** mass/energy component. The same authority requires every
internal face as an independently reconstructed per-fine-half closure operand
at lines 471-500 and explicitly states that LTE is distinct from these closure
guards. Thus R16's face comparison is not a missing production predicate; it is
an extra adaptive admission predicate in the purported same-method reference.
It can force a smaller accepted mesh once clock 54 creates the warm-to-plateau
and liquid-to-ice transitions and stronger soil gradients, while still passing
all mandatory independent face closures.

Required correction: map R16 LTE to the exact canonical production/SC field
set and tolerances. Retain, without weakening, every-face independent closure
on both committed fine halves and the strict endpoint/period comparisons. Do
not add internal-face LTE to production merely to fit this reference and do not
relax any existing tolerance. Rerun both arms from the corrected independent
geometry/seeds before interpreting clock 54's current `-0.0509286832 J m^-2`
litter and roughly `63 J m^-2` first-soil delta as a production physics error.

Residual evidence gap: the public production result records clock-54 endpoint
stores/receipts but not accepted step sizes, event times, or the limiting LTE
field; R16 records only aggregate accepted count, event times and maximum owner
LTE. If an equivalent-field R16 still differs, the minimal next diagnostic is
the production and R16 accepted-`dt` sequence, the two event times, and the
per-proposal limiting canonical LTE field through clock 54. That will identify
the first divergence without changing physics or tolerances.

Verdict: **common-node endpoint fix accepted; R16 clock-54 strict comparison
remains HOLD pending correction of the reference-only internal-face LTE
predicate and rerun.** No production numerical defect is established by the
current clock-54 endpoint delta.
