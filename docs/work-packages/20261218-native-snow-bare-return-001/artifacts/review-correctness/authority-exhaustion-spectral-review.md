# Correctness review: ordinary exhaustion and spectral-order response

Reviewer: `/root/correctness` (same reviewer as the earlier authority reviews)

Scope: bounded static review of SC-NATIVEGROUND revision 45 ordinary common-node
snow exhaustion, the 65-node square-root-mass response, the prospective
order-32/order-64 spectral protocol, and the retained failed sampled result.
This is an authority/protocol readiness review only. It is not implementation,
asset, executed-qualification, or production acceptance.

## Findings

No blocking authority or protocol finding remains in the reviewed scope.

The two initially identified omissions are closed in the current cut:

- `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md`
  now makes the exhaustion join independently reconstructable. The required
  V4 clock contains `prefix_ground`, the full post-projection
  `event_ground:ColumnState`, `common_ground`, and an optional
  `bare_remainder` carrying its own `GroundClock`. It binds exact pre/post soil
  stores and litter joins, segment durations, gross `HourlyLedger` operands,
  top/internal face pairs, soil phase totals, contact operands, and the
  componentwise whole-clock aggregate. `ContactProjectionV4` separately
  retains the zero-duration snow-to-litter melt, litter freeze, heat, and
  meltwater-enthalpy operands. This supplies the previously missing custody
  needed to prove that the wet native bare continuation starts from the exact
  `S=0` column and neither omits nor double-counts phase, latent, soil-face,
  vapor, or capacity-sensitive work.
- `docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-common-node-spectral64-protocol-r2.json`
  now binds the complete r1 protocol, the unchanged order-32 and dense-77 raw
  assets, both source manifests, forcing, and the new qualifier by digest. The
  qualifier changes the spectral pair from 16/32 to 32/64 and writes distinct
  outputs while retaining the same complete support, component separation,
  angular checks, dense holdout, and limits. Its order-32/order-64 comparison
  remains `1e-6/1800 W m^-2`; neither the domain nor a receiver tolerance is
  narrowed or relaxed. The failed 16/32 result remains preserved as failed
  evidence.

## Static evidence

- SC-NATIVEGROUND revision 45 defines dimensionless
  `mu=m/(1 kg m^-2)`, `eta=2*sqrt(mu)-1`, all 65 mass nodes, all 17
  temperature nodes, full degree-64-by-degree-16 coefficients, exact endpoints,
  typed out-of-support rejection, axis-isolated 65x17/33x17 and 65x17/65x9
  checks, and the unchanged dense-77 holdout.
- Ordinary exhaustion is the first actual `S=0` event under the existing
  `1e-6 s` event predicate and ownerwise bounds. The text prohibits negative or
  small-positive trial exhaustion, net cancellation, and pre-timestamp endpoint
  deposition. It preserves signed combined enthalpy, live litter `B/W/I`, every
  soil store, and gross history.
- Retirement assigns the already-conserved combined enthalpy to litter and
  retains its stores without a second meltwater, latent-heat, or cold-content
  transfer. Only after that exact join does the sole canonical snow-free native
  solver advance the remainder. Zero remainder performs no bare integration;
  the endpoint receipt and cover/history transaction occur once after elapsed
  completion; the candidate commits atomically.
- `unresolved-sqrt65-sampled-qualification.json` correctly remains qualified as
  sampled evidence only. Its mass and temperature interpolation checks pass,
  while its order-16/order-32 spectral check fails
  (`4.0719996e-9 W m^-2 > 5.5555556e-10 W m^-2`). Nothing in r45 or r2 converts
  that failure into admission.
- The r2 qualifier compares the order-32 and order-64 receiver/component arrays
  directly before tensor fitting, retains both angular levels, evaluates the
  dense-77 off-grid holdout, checks face/integral identity and node readback,
  and fails unless every recorded check passes.

## Ran

- Ran `tools/agents/find-agents` for this review artifact and followed the
  returned root and work-package instruction chain.
- Recomputed SHA-256 for every existing object listed in r2 `frozen_inputs`;
  each digest matches the protocol.
- Ran `git diff --check` on the reviewed SC and JSON artifacts; it passed.
- Did not run the order-64 capture or qualifier. The order-64 raw result does
  not yet exist in the reviewed evidence, and the active capture is owned by
  the parent session.

## Residual risk and required later evidence

- The prospective protocol is ready to judge a result, but no order-64 result
  or resulting binary digest/manifest has been reviewed. The capture,
  all-pass qualifier result, independent asset authentication, and production
  evaluator comparison remain mandatory before asset or production admission.
- No Rust implementation was reviewed here. The implementation must retain the
  canonical classical-RK4 step-doubling/event behavior stated in r45; a
  midpoint-step-doubling substitute or fallback would be nonconforming. Exact
  segment serialization, rollback, restart-byte parity, conservation and
  duplicate-transfer tests remain implementation-review obligations.
- Continuous sign/outside-band claims, actual-trajectory coverage, deployed
  Rust parity, full validation gates, and independent final QA remain pending.

## Verdict

Implementation-ready for the bounded revision-45 authority and frozen
order-32/order-64 qualification protocol reviewed here. This verdict does not
admit the response asset, the unfinished implementation, or production use.

## Addendum: monotone event-coordinate RK4 amendment

### Findings

No blocking finding in the new block beginning “Within this same canonical
RK4 controller.” The bounded authority remains implementation-ready.

### Static evidence

- The melting chart uses physical snow mass as its coordinate:
  `x=(Sa-S)/Sa`, `S=Sa*(1-x)`, and `dt/dx=Sa/(-vS)` with
  `vS=q_si-(P/Lf-q_lw)<0`. This transformation is dimensionally and
  algebraically consistent, owns exact `S=0` at `x=1`, and avoids accepting a
  clipped/truncated time-tableau mass.
- On the plateau, `W=H/Lf`, `I=Ia+integral(q_li dt)`, and `B=W+I` are the
  differential consequences of the already binding finite projector. The text
  requires comparison against raw-label/melt identities and an independent
  total-water balance; it does not replace or weaken the projector.
- Every physical derivative, including elapsed time, combined enthalpy, gross
  mass/energy/phase receipts, and soil-face receipts, receives the same RK4
  coordinate weight and is reevaluated at every stage. Full versus two-half
  admission covers elapsed time, inventories, every soil store, and separate
  receipts under the existing owner budgets, with subdivision/midpoint replay.
- The terminal `k4` is explicitly the `S=0+` one-sided common-node law under
  pre-event cover. It cannot invoke bare-remainder physics or mutate/withdraw
  material merely by evaluation; exact coordinate snow mass and the integrated
  gross snow balance must close before retirement.
- Clock end remains a competing boundary from immutable accepted state. A
  later snow event is discarded and only the ordinary time-coordinate clock is
  completed. Phase, capacity, donor, CFL, duration-cap, minimum-progress, and
  rejection checks remain active through both halves; rejected-path receipts
  cannot be reused.
- The generic monotone phase chart correctly gives `dt/dx=-ga/gdot`. It binds
  cold `H=0`, coincident plateau `W=0/H=0`, donor/support margins, and competing
  unresolved boundaries to the same controller. Zero/reversed derivatives,
  invalid charts, and failed refinement are typed failures, not fallback paths.
  The stated analytic vector for `dS/dt=-(a+bS)` has the correct event time
  `ln(1+b*Sa/a)/b`.

### Ran

- Performed static inspection of only the added event-coordinate block and its
  immediately governing projector/controller paragraphs.
- Ran `git diff --check` after appending this addendum; no execution or
  production implementation review was performed.

### Residual obligation

Implementation review must prove the chart is only selected under its stated
monotonicity predicates, never evaluates or admits a competing boundary out of
order, uses classical RK4 weights for all owner and receipt channels, and has
the required analytic, clock-first, phase-competition, donor/capacity,
one-sided-endpoint, and gross-closure vectors. This addendum is not production
acceptance.
