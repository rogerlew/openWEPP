# Secondary QA — phase-reference endpoint adapter r1

**Evidence class: Static.** Reviewed
`native_b_phase_oracle.py` SHA-256
`df889713e3238340937c2fe8e06e28337e98bc20a69f11fdffd10ef8ff5c16f5`,
its selfcheck SHA-256
`4852cb18f972338360693b1442328d934b901325b420d9e0f303808baf59d362`,
the frozen prospective protocol in `package.md` lines 2642–2719, and supplied
`endpoint-selfcheck-r1{,-rerun}.log`. I did not run a trajectory or inspect an
implemented physical RHS.

## Findings

1. **HIGH — `native_b_phase_oracle.py:39-41`, H residual has been replaced by a
   time fixed-point residual.** The first assignment correctly forms the full
   trapezoidal vector residual, including H. The next assignment overwrites
   `residual[H_INDEX]` with `next_dt + 2*Ha/(Qa+Qe)`, whose units are seconds,
   then admits it with the generic `1e-6` energy predicate. The accepted
   protocol requires the H trapezoidal residual to remain independently checked
   under its energy predicate; `H=0` and fixed-point convergence must not
   replace it. Retain both residuals with named units and check each against its
   applicable bound.

2. **HIGH — `native_b_phase_oracle.py:21,40-42`, predicate semantics are not
   bound to the actual phase state/gross schema.** `_predicate` hard-codes
   indices `(0, 13, 14)` as mass and every other slot as `1e-6`; the adapter has
   no 35-state schema, units/type mapping, or independent gross-ledger mapping.
   Its five-coordinate selfcheck cannot establish the protocol requirement to
   correct and compare every non-H state and gross ledger component under the
   existing predicates. Pass a closed typed/vector predicate table (including
   H, mass, energy, age/history and gross receipts) from the reference schema;
   reject arity/schema mismatch.

3. **HIGH — `native_b_phase_oracle.py:65-77`, the closer repeat is not
   independent enough and its evidence is discarded.** It only checks endpoint
   time, not every state/gross component under the same predicates; returns only
   the second `Endpoint`; and `Endpoint` retains neither tail states, residual
   vectors, rejection classifications, half-target nor first endpoint. This
   contradicts the frozen protocol’s required first-versus-second all-component
   comparison and retained diagnostics. Return/serialize a record containing
   both candidates and complete retry/residual evidence; use only the qualified
   second candidate for once-only posting.

4. **HIGH — `native_b_phase_oracle.py:73-91`, the half-tail path does not use
   the specified guarded retry protocol.** `guarded_advance` converts a named
   `ColdBoundary` directly to failure rather than snapshot/discard/restart with
   halved support and the shared 64 retry/progress rules. It also lacks the
   post-cap/retry representable-progress check. Both the main path and
   half-tail path must share the same low-level accepted-state guard so the
   claimed independent physical prefix has the stated failure semantics.

5. **HIGH — `native_b_phase_oracle.py:26-50,55-77`, clock containment and
   accepted-solver custody are incomplete.** `endpoint_corrector` receives no
   clock end and therefore cannot reject an endpoint whose corrected `t` exceeds
   it. Also, `guarded_endpoint` creates a new `DOP853` instance after every
   accepted step, rather than retaining the accepted solver and discarding it
   only on the designated boundary retry. That does not faithfully implement
   the documented solver-buffer/dense-output custody rule and changes accepted
   stepping behavior. Keep the accepted solver through normal steps, rebuild it
   only after the named rejection, and make endpoint clock containment explicit.

6. **MEDIUM — `native_b_phase_oracle_selfcheck.py:6-23`, the supplied focused
   check is not discriminating for the required safeguards.** It proves a
   five-element linear toy reaches an endpoint and that an unrelated exception
   propagates, but not boundary retry/discard/restart, cap/no-progress failure,
   endpoint clock overrun, full H residual, typed 35-state predicates, retained
   dual-tail diagnostics, or an all-component disagreement rejection. Add
   targeted negative controls for each before calling the adapter protocol
   conforming. The first supplied log is a retained failure and rerun log shows
   a pass; neither demonstrates the omitted cases.

## Non-blocking scope limits

No actual physical RHS, May input, trajectory, production solver, or phase
authority implementation was provided or accepted. Those are correctly outside
this artifact-only review.

## Bounded verdict

**HOLD — endpoint adapter is not yet a faithful implementation of the frozen
reference protocol.** Resolve the five HIGH findings and return the changed
adapter plus discriminating selfcheck evidence for same-review verification.

## Same-review R2 verification

**Evidence class: Static.** I inspected revised adapter SHA-256
`75f4dbfa3ae945ee382b5de2dbb8f8537da3481be182fe22cba27e5d743a03b0`,
selfcheck `1d76f898108b42478a2945ee298b4fa9713f64ba7c886bc3b4300e909e1a9754`,
and supplied executed evidence `endpoint-selfcheck-r2-current.log` (exit 0,
35-state focused check, 10/3 s arms, nine negative controls). I did not rerun
the check, connect a physical RHS, or execute a trajectory.

### Findings

None in the bounded adapter scope. The five HIGH findings are closed:

1. `EndpointCandidate.residual` retains the full H trapezoidal residual in
   energy units; fixed-point seconds are a separately named criterion.
2. The closed 35-coordinate schema supplies names and per-coordinate
   tolerances, rejects schema/finite mismatch, and carries the gross ledgers
   in the same typed vector.
3. `EndpointRecord` retains original/closer state, both candidates, tail
   target, residual/closure vectors and main/half rejection diagnostics; the
   two candidates must agree in time and every schema component before only the
   second is eligible for handoff.
4. Main and half-tail advances share `guarded_advance`, including immutable
   snapshot, designated-boundary discard/restart, half of actual attempted
   DOP853 support, 64 retries, and representable-progress checks.
5. Corrected endpoint time is explicitly bounded by the clock end, while an
   accepted DOP853 instance and its work history are retained across normal
   steps and recreated only after the named rejected trial.

The focused selfcheck now contains meaningful controls for actual retry support
(`0.025` to `0.0125` s), unrepresentable progress, schema arity, containment,
missing/corrupt independent closure, all-component disagreement, and
non-boundary error propagation. It is adequate component evidence rather than
a physical reference result.

### Non-blocking scope limits

No physical phase RHS, immutable May input, result-bearing reference run,
production phase implementation, V3 serializer/publisher, full-B behavior, or
default activation was run or accepted here.

### Bounded disposition

**PASS — endpoint-adapter protocol component.** The original adapter HOLD is
closed on the inspected revision; all implementation and numerical/trajectory
qualification remains separately NOT RUN.
