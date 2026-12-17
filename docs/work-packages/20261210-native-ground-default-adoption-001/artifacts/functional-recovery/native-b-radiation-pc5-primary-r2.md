# Native B radiation and PC5 adapter — primary correctness review r2

Reviewer: `/root/native_recovery_correctness`

Role: same independent primary reviewer, affected-fix verification

Evidence class: **Static plus supplied execution evidence.** I inspected only
the three corrections accepted from r1: shared canonical bisection mechanics,
production-adapter endpoint/corruption coverage, and the dark-hour lazy cosine
guard. I did not run Cargo, review the evolving V2 caller, or review the
separate oracle-domain repair.

## Findings

No remaining blocking finding in this bounded component scope.

## Fix verification

- `precipitation_caloric.rs:529-750` now centralizes endpoint residual order,
  exact endpoint selection/metadata, strict bracketing, representable midpoint
  plus pre-update quarter-width, the joint convergence predicate, and bracket
  selection. Both `solve_canonical_bisector` and the external witness verifier
  call those primitives. The verifier retains its necessary distinct behavior:
  it follows the supplied-T-selected half with the canonical sign check,
  rejects equality or an earlier joint stop, and never calls `solve`/`produce`
  or searches for a substitute root. The producer's selected phase, residual,
  limits, operation order, and failure posture are unchanged.
- `precipitation_caloric.rs:1178-1345` sends positive dry receipts at both exact
  endpoints through the production adapter, rejects malformed endpoint
  metadata, and explicitly rejects negative-zero H at the positive-mass
  freezing endpoint. Its independent non-endpoint matrix targets count, width,
  residual, wrong T with consistent H, in-domain Ta, in-domain vapor pressure,
  and H-bit corruption. The pre-existing impossible-one-midpoint,
  earliest-stop/late-stop, missing witness, and zero/null controls remain.
- `radiation.rs:218-224` replaces eager `then_some(0/0)` with an explicit lazy
  branch. A wholly dark hour now returns `None` without evaluating the cosine
  ratio; illuminated arithmetic and the 4/s versus 16/s behavior are unchanged.

The supplied `native-b-pc5-refactor-nextest-r6.log` reports all 44 meteorology
tests PASS, and `native-b-pc5-refactor-clippy-r6.log` reports a clean strict
check. Earlier failed endpoint-test iterations are retained and superseded by
the corrected r6 evidence. I inspected these logs; they are not reviewer-run
commands.

Reviewed frozen SHA-256 values:

- `precipitation_caloric.rs`: `f8ae04991654778d87dd9eda4806dca80cf4e4617febcda1132f01435050817f`
- `radiation.rs`: `53067589894dbba469b204c8247802b45c65914fcfec49ed32bff6459865871f`

## Residual risk and verdict

**Bounded primary correctness PASS for the PC5 adapter and pure radiation
helper.** The r1 duplication/evidence HOLD and LOW dark-domain finding are
closed. Caller identity/chronology, V2 schema/sink integration, oracle repair,
physical trajectory, numerical qualification, full B, runtime budget, and
default adoption remain outside this review and are not accepted here.
