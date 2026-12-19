# Correctness fix review: frozen wet-bare R6 independent reference

Reviewer: `/root/correctness` (same reviewer as
`wet-bare-r5-reference-review.md`)

Reviewed identities:

- `independent-audit/wet-bare-r6.source.py` SHA-256
  `12a04bb042d96c37bbcfd6ffc6a43dc9bf2f2b8541b37a1d9a779d12840b829c`
- `independent-audit/compare-wet-bare-r6.source.py` SHA-256
  `f3e2f2cb3f67f77c60d9d529b9f1d440f94cbc969dda241bc4cf19a1a533756d`

Scope: same-reviewer verification of the concrete R5 reference/controller and
comparator findings. No production source or authority was reviewed or edited.

## Clarification against the canonical Rust controller

The initial version of this review incorrectly required exact projection to H=0
or H=LfB after outer Euler localization. That finding is withdrawn. Production
`localize_boundary_with_trace` bisects until `hi-lo<=1e-6 s`, then deliberately
replays and commits the admissible **crossed** fine endpoint at `hi`
(`native_ground.rs:5102-5114`, `:5200-5209`). It does not overwrite H with an
exact root. R6's `current=raw` is therefore parity with the canonical Euler
operation. A small constitutively inverted post-cross phase is physical elapsed
support, not a clamped epsilon store. Exact algebraic root ownership applies to
the separate common-node coordinate localizer, not this native bare Euler
localizer.

The initial review also overstated the independent-face requirement. For this
reference, one retained gross face plus independently retained pre/post stores
is sufficient when every adjacent owner residual is checked: poisoning a face
against fixed states changes the litter/top-soil or both neighboring-soil
residuals. The reference need not calculate a second numerically redundant copy
of the same physical face. Separate debit/credit fields remain required for
production/publication custody, but their absence is not by itself a blocker to
this bounded independent numerical comparison.

## Findings

### High: capacity is detected but neither continued canonically nor failed closed

R6 adds `capacity-B` to the fine candidates (`wet-bare-r6.source.py:293-327`),
but after committing the raw boundary it simply resumes the free Euler loop.
At the next start the capacity gap is zero, so the strict `a>0` crossing test is
inactive; inward mass can then advance to `B>capacity` without another event.
There is no `CapacityActive` map or receiverless-overflow failure. This does not
close the R5 capacity finding. The captured actual R6 trajectory does not reach
capacity, so the bounded reference does **not** need to implement the general
capacity-active algorithm: it may fail closed immediately on any capacity
candidate and bind/assert that neither actual arm reached it. It may not commit
and continue the current unsupported free state.

### High: per-half phase closure is checked but not published under a coherent schema

R6 now checks W and I residuals for each accepted fine half and invokes aggregate
`cn.closure` (`wet-bare-r6.source.py:256-269`). Together with its per-layer
pre/post soil H versus incident gross faces, this is sufficient bounded
reference reconstruction; a duplicated face calculation is not required.

There is also a producer/comparator schema contradiction. Ordinary half closures
are discarded at `:382-383`; clock-level `bare_closure`/`closure` is still made
by `cn.closure` and contains no `liquid_phase_residual_kg_m2` or
`ice_phase_residual_kg_m2` (`:468-482`). The comparator requires those fields
only for row 0 `bare_closure`, not later bare `closure` rows
(`compare-wet-bare-r6.source.py:25-30`, `:46-48`). Thus it both necessarily
fails the current producer and fails to require phase evidence for clocks
53--95. Preserve the failure; publish real reconstructed operands/residuals,
never empty or substituted zero fields.

### Medium: localization support failures bypass the canonical adaptive retry

Initial coarse/fine `CFLSupportLimited` and `WithdrawalSupportLimited` are caught
and halved (`wet-bare-r6.source.py:342-348`), as are final shortened replays
(`:356-362`). But `event_candidates` performs additional `fine_trial` calls
during bisection at `:310-323` outside either catch. A fresh second-half CFL or
own-phase support limit during one of those localization probes propagates as a
hard failure instead of rejecting/halving the proposal under the shared budget.

### Medium: the CFL check adds an unauthorized absolute tolerance

`checked_step` accepts `dt <= cfl(state) + 1e-12 s`
(`wet-bare-r6.source.py:249-253`). Authority requires each chosen Euler piece
to be at or below fresh CFL and the task retained no new tolerance. Remove this
relaxation; an above-CFL piece is `CFLSupportLimited` regardless of a small
absolute gap.

### Medium: simultaneous constraints are recorded but not applied atomically

Candidates within `1e-6 s` are grouped only for the trace. R6 selects one event
by `(time,name)` and validates/commits only that event's scalar function
(`wet-bare-r6.source.py:353-376`). SC lines 239-243 require equilibrium priority
without discarding a simultaneous capacity or other constraint. Every grouped
constraint must be satisfied at the committed endpoint; alphabetical selection
is not physical priority or atomic composition.

### Medium: comparator assigns an energy tolerance to dimensionless/controller diagnostics

`compare-wet-bare-r6.source.py:53` sends the entire trace through the generic
tree comparator. Consequently `max_scaled_lte` (dimensionless) and accepted or
rejected step counts are classified by the fallback `1e-6` energy tolerance at
`:21-23`. These are diagnostic/controller-path observations, not physical
owner/receipt energy fields, and different adaptive work counts need not be a
physical two-arm failure. Compare only binding event identity, chronology,
simultaneous membership and event time with their declared identity/time rules;
retain diagnostics without applying mass/energy tolerances to them. This does
not weaken any state, receipt, closure or event-time predicate.

## Verified R5 corrections

- Whole-tile ordinary bare sensible exchange now switches to fraction 1 at
  exact snow absence (`wet-bare-r6.source.py:164-166`).
- Both chronological fine-half endpoints are inspected. Downward H-LfB,
  upward H-LfB, both H=0 directions and capacity are candidates
  (`:290-327`). Retained R6 output now records the previously missed
  warm-to-plateau events before H=0 in clocks 54 and 58.
- Each fine half receives a fresh current-state CFL check (`:249-253`,
  `:278-281`). The no-tolerance defect above remains.
- Coarse versus fine LTE now includes the complete state and gross directional
  receipt vector, conversions, radiation/sensible/vapor energies and all soil
  faces (`:236-246`, `:330-337`).
- Raw W/I are formed before inversion; reaching/exceeding an outward positive
  starting phase returns support limitation, and melt/freeze is reconstructed
  from post W versus raw W (`:204-217`). Phase shares, availability and donor
  energy remain consistent with authority.
- The controller rejection counter is reset after accepted steps and the
  64-rejection/minimum support checks cover ordinary and shortened LTE retry
  paths (`:283-288`, `:363-385`). The emitted `rejected_steps` is now only the
  final consecutive value (normally zero), so total rejection evidence is lost;
  use separate consecutive-control and cumulative-diagnostic counters if the
  trace is intended to report total rejections.
- Comparator cardinality, cap, distinct contact arms, shared identity fields,
  event trace and next-clock witness are now present
  (`compare-wet-bare-r6.source.py:33-61`), subject to the dimensional trace and
  per-row phase-schema findings above. History remains a hard-coded
  `history_replayed=false` witness rather than evidence of a performed history
  transaction; it can prove no replay only within this input-only reference,
  not production history custody.

## Static/Ran evidence

- **Static:** inspected both frozen R6 sources, their R5 diff, applicable
  SC-NATIVEGROUND controller/closure authority, and the retained R6 outputs.
- **Ran by implementer:** syntax and focused synthetic self-test reported PASS;
  this reviewer did not rerun them.
- **Ran by parent/reference processes; inspected, not rerun by this reviewer:**
  both arms exit 0 and contain 44 rows. Arm-10 SHA-256 is
  `1ef9667fe25a2a928e6ae0c4872d328aba101110b7c5f799a030019c54d1d106`;
  arm-3 is `27df9ece6fc9f6d2e75047c5eb59ab2f04008519cd1c31f0f9e8a04f95a9b228`.
  Comparator exits 1 with 43 failures; its first failure is the missing row-0
  liquid phase residual. Comparison JSON SHA-256 is
  `9f4f3d98040cd214a76abe9160612971acf974455d8136895eb837bcdf9fd616`.

## Verdict

**PARTIAL FIX ACCEPTANCE; R6 remains HOLD as canonical-reference evidence.**
The active sensible-area and both-half warm/plateau chronology defects, gross
receipt LTE, fresh per-half CFL structure, raw-phase support/conversion and core
rejection reset are corrected. Fail-closed capacity scope, localization retry
routing, strict CFL, simultaneous constraints, dimensionally scoped trace
comparison and coherent producer/comparator phase evidence remain blocking. The
current FAIL43 is a valid retained schema failure, not a physical arm result.
