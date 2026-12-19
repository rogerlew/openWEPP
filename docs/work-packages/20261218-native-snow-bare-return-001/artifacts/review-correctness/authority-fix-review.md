# Same-reviewer authority fix verification

Reviewer: `/root/correctness`, rechecking the findings in
`authority-review.md` against the current stable revision-45 cut at base
`510eb850d44e3694bed57118e6d108fea2239f74` plus working diff.

**Static:** reread current SC-NATIVEGROUND-001 revision 45, revisions 19,
36--44 where referenced, `SC-SNOWENERGY-001#INV-SNOWENERGY-026`, the actual
V4 text, expected-red source, frozen response protocol, corrected primitive
capture source, order-16/order-32 comparator and available source manifests.
**Ran:** read-only diff/source inspection only. I did not run Rust tests,
captures, the comparator, or a model workflow. The parent-owned primitive
capture was still running, so no numerical asset result is accepted here.

## Findings

1. **High — V4 still cannot truthfully represent the transition prestate.**
   `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:2619-2628`
   types `CommonNodeClockV4.pre`, `event` and `post` all as
   `CommonNodeStateV4`, then requires that type to be exactly the revision-19
   equilibrium inverse. The positive-duration `pre`/prefix state before
   contact is resolved snow plus litter with distinct temperatures and signed
   enthalpies; coercing it to the equilibrium inverse would apply the
   projection before the event and destroy the independent snow/litter heat
   operands that must prove contact conservation. Define the pre-contact
   member as the exact resolved snow state plus its matching ground/litter
   prestate (or an equally explicit nonprojected transition type); reserve
   `CommonNodeStateV4` for the projected event and common-node poststate. Bind
   the prefix/event/common elapsed times and GroundClock endpoints to those
   states without duplicating or skipping the projection.

2. **Medium — revision 45 retains a dimensional contradiction in its
   common-node labels.** SC-NATIVEGROUND-001 `:2513-2517` still calls
   `Lf*(S+B)` a plateau “capacity,” while `:2542-2548` correctly specifies it
   as the all-liquid latent-energy threshold and identifies the actual cold
   and warm heat capacities. Remove the earlier three-“capacities” wording or
   label the three objects as cold capacity, latent interval/threshold and warm
   capacity. Canonical authority cannot give the same `J m^-2` quantity a
   `J m^-2 K^-1` role even though the later finite projector is correct.

3. **Medium — the new binding is absent from the Binding Exposure Index and
   conflicts with the unqualified gap label.** Revision 45 defines
   `INV-NATIVEGROUND-045`, a new owner, V4 public semantics and restart fields,
   but no corresponding Binding Exposure Index row appears before
   `SC-NATIVEGROUND-001.md:2711`; that line still labels all thin-snow
   optics/vapor/history/geometry `AUTHORITY_MISSING`. Add an unpromoted
   revision-45 binding row and distinguish this bounded, prospectively defined
   ordinary common-node authority from the still-missing broader thin-snow
   regimes and from `IMPLEMENTATION/QUALIFICATION_MISSING`. This does not make
   the new asset or production path qualified.

## Prior-finding verification

- **Endpoint/localizer algorithm — corrected subject to the findings above.**
  SC-NATIVEGROUND-001 `:2480-2511` now defines an analytic V2 left-limit `k4`,
  forbids an `m<=1` raw-optics call, applies the same endpoint construction to
  coarse and half proposals, requires state/ledger agreement and independent
  time replay, and deterministically orders certified competing boundaries.
  This resolves the former classical-RK4 endpoint contradiction. Static review
  found no new fallback solver or positive-duration V1/V2 support extension.

- **Common-node equations and regime ownership — corrected for bounded method
  authorization.** SC-NATIVEGROUND-001 `:2542-2600` now makes the raw finite
  projector binding, retains `Sraw/Braw/Wraw/Htrial`, uses the correct plateau
  consequence `M=P/Lf-q_lw`, separates freezing, snow melt and owner labels,
  localizes branch/support events, defines the complete signed power sum and
  paired soil faces, and makes native V4 mutually exclusive with suspended
  Stage 3. The existing native phase-vapor constitutive equations remain the
  centralized law rather than being duplicated. This is sufficient static
  authority to implement the bounded event/common-node method once findings
  1--3 are fixed. It does **not** yet authorize a successful bare remainder:
  `:2658-2663` correctly retains that for later authority.

- **Primitive/order-32 capture — source defect corrected, qualification still
  pending.** `artifacts/capture_unresolved_common_node_support_order32.py`
  retains primitive and residual arrays, writes recoverable raw evidence before
  qualification assertions, records source/version manifests, and can capture
  orders 16 and 32. `compare_unresolved_common_node_orders.py` correctly
  integrates unlike spectral grids into like-for-like receiver powers and is
  valid for its declared samples. It is not whole-cohort qualification: its
  current sample set uses one downward-LW value and a few common temperatures
  and covers, and it does not independently solve dense mass points or establish
  the inherited warm-sky, angular, interpolation, coefficient-tail/omission and
  complete actual-trajectory envelope. The factor writer also checks
  finiteness, while the earlier derived-factor range checks still need retained
  evidence. These are explicit asset/executed-qualification obligations, not a
  reason to reject the bounded equations before implementation. The original
  order-16-only result remains diagnostic.

- **V4/restart custody — substantially corrected but finding 1 remains.** The
  revision now supplies header-first V4 dispatch, basis/source/factor digests,
  gross mass/energy integrals, elapsed chronology, denial of unknown fields,
  checkpoint additions, poison conditions and resumed/uninterrupted byte
  equality. Exact asset ID/digests necessarily remain unqualified until the
  capture is accepted. Correct the pre-contact state type and then freeze those
  identities before publication/restart qualification.

- **Expected-red evidence — intentionally still incomplete.** The current
  single error-label test remains a legitimate red-before-implementation guard,
  not numerical event evidence. Revision 45 now enumerates the necessary
  above/equal/below, no-crossing, endpoint/interior, competing-boundary,
  rollback and conservation vectors. They and the independent locator must be
  executed after implementation; there is no accepted event time yet.

## Residual risk and missing tests

No executed evidence currently establishes the event, endpoint state,
common-node trajectory, accepted optical asset, V4 bytes or restart. Required
later evidence includes endpoint-safe coarse/two-half and independent event
reconstruction, all competing-boundary poison vectors, independent raw-to-
prepared optical reconstruction over the actual forcing/temperature envelope,
ownerwise uncancelled mass/energy closure, V1/V2/V3 byte regression, V4 schema
poison tests, and fresh-process interruption/retry equality. The common-node
controller must retain the contract's distinction between LTE/fractional
budgets and closure tolerances/scales when implemented.

## Verdict

**BLOCKED on three bounded authority/custody corrections above.** Apart from
those concrete inconsistencies, the revised one-sided localizer, finite
common-node projector, vapor/phase accounting and exclusive regime ownership
are statically suitable for bounded implementation. This is not asset
qualification, trajectory acceptance, publication approval, restart approval,
or package completion; dual independent final review and executed evidence
remain required.
