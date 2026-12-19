# Continuation-2 SC47 implementation review — bounded core cut

Reviewer: `/root/correctness`, independent of the implementation author.

Scope: the shared SC47 raw owner reducer and typed Direct adapter, receipt
ownership propagation, producer/Direct pre-commit admission, and V4 output
wrapper at the bounded source cut below. The runner reader/restart work was still
in progress and is not accepted by this review.

**Static:** reviewed canonical SC-NATIVEGROUND-001 revision 47 SHA-256
`9d1e7c617ac0a42f03ca3a695d0acd5a55e35bd4b5c96153ee0a8749fb86533e`
and these source identities:

- `native_energy_v4.rs` `5354e44ad8319480ba74accfb1e8daf038dd00685a474d5a4f949f734a10595e`
- `native_energy_v4_typed.rs` `772e82f897a6fa7d018a88ce7ce63f2d413d42528ee3d91a0a98383e2d587816`
- `native_ground.rs` `a6d886bab4cfdc9966f4f79fea224db90f451f305402a571d707c4383ed15b41`
- `native_ground/resolved.rs` `ec34d4eb3c55d1a7b7feb844a86f16531c0577e123f05abf08e03e6476431c25`
- `direct_runtime/00_core_frames.rs` `efc795a31981929848c2ab93218f48351c0bcb4d272aba827e3cee1a915e6f30`
- `native_daily_sink.rs` `e4e88fa1a42f56e2deb31673b02b0e489978ee1b11f461b35d5fa4bf4a5060eb`

**Ran:** no Cargo, source mutation, trajectory, or audit. Inspected the supplied
`artifacts/continuation-2/sc47-conservation-impl/check-5.log`; it is a successful
three-crate `cargo check`, not behavior evidence. The parent-reported focused
tests were not independently run or accepted here.

## Findings

### High — projection and retirement omit binding material/state identities

`native_energy_v4.rs:451-569` reconstructs the projection snow/litter energies
from `contact_snow.H`, `Q`, and `D`; checks only projected litter H against
`event_ground`; closes merge H; and at retirement checks only `post.snow_ice=0`
and `common_ground.post_state.litter.H == post.H_joint`. It does not check:

- projected `event.snow_ice` against contact snow mass minus
  `snow_to_litter_melt`;
- event litter `B/W/I` against prefix litter plus projection melt/freeze;
- event report material labels against `event_ground.litter`;
- joint post litter `B/W/I` against `common_ground.post_state.litter`;
- exact material/soil preservation across the zero-duration retirement.

The typed pre-commit path does not close the gap. `resolved.rs:274-321`
validates joint H, `S=0`, faces, and soil energy only; the Direct checks at
`00_core_frames.rs:1097-1129` verify receipt scope/contact and bare/terminal
joins, not these projection/retirement material identities. The typed adapter
also serializes only ground H for the shared reducer.

Consequently a co-mutated event material record can satisfy the derived H donor
equations while violating SC47's canonical projector and exact retirement
custody (`SC-NATIVEGROUND-001.md:2996-3016`). Add raw-wire and typed Direct
checks before mutation. Required poisons independently alter event snow ice,
litter total/liquid/ice, projection melt/freeze, common post litter labels,
retirement soil, and combinations that preserve H or total mass.

### High — duplicated joint/soil arithmetic has already diverged in tolerance

`resolved.rs::validate_common_node_owner_epoch` duplicates the full joint-energy
sign table and ten-layer soil divergence that the shared reducer also evaluates.
It is called in both producer and Direct admission in addition to
`native_energy_v4_typed::validate_thermal`, which calls the shared reducer. This
is substantial duplicated conservation logic on a contract-sensitive path.

The copies are not equivalent: shared `checked` uses the canonical
`1e-6 + 1e-8*scale` energy bound, while `resolved.rs:312-318` admits each soil
only under absolute `1e-6`, with no raw endpoint/face scale. Thus a state may
pass the canonical reducer and fail the earlier duplicate check. Centralize the
joint/soil equation and tolerance primitive, or restrict the resolved check to
exact structural/source identities and delegate arithmetic to the shared typed
reducer. If intentionally retained, exact parity tests must cover signs, gross
scale, and boundary residuals; two independently maintained sign tables are not
acceptable.

### Medium — positive zero-H endpoint owner presence is not self-bound in the raw reducer

`snow()` correctly maps null and exact-zero receipts to absence and positive
mass/zero-H to `Some(0)`. Common-node endpoint handling explicitly opens the
instantaneous snow leaf. In `separate`, however, endpoint presence contributes
only `hp`; snow-owner presence is inferred from `pre_snow/post_snow`. A malformed
raw clock with positive endpoint mass, zero H, and null `post_snow` therefore
has a zero endpoint term and can leave the energy owner null inside
`reduce_native_daily_energy_v4`.

The separate snow-material validator should reject that document when the full
writer/reader sequence is obeyed, and typed Direct custody should not construct
it. Nevertheless the public energy reducer does not enforce its own SC47 owner
presence rule. Bind positive endpoint presence to the post snow store in the
reducer (and exact-zero receipt to no new store), or make the prerequisite
material admission unskippable in a single public entry point. Add null,
structural non-null zero, positive mass/zero-H, and inconsistent endpoint/post
poisons.

## Accepted portions of this cut

- Ordinary, cold, phase, projection, joint, soil-face, endpoint, and hydraulic
  energy signs match the approved map. Joint energy excludes contact, melt,
  drainage and projection corrections; phase retains four distinct vapor-energy
  directions.
- `Book` validates every leaf before epoch aggregation. Disjoint litter/snow/
  joint epochs are closed and reopened in canonical order, and daily folds use
  original terms rather than previous residuals.
- `SystemBook` uses the list of original owner endpoints, external operands and
  both sides of physical internal pairs for scale. Merge/retirement H appears
  only in transfer scales, not as system heat.
- Ten soil/nine-face cardinality and paired signs are checked. Hydraulic ingress,
  egress and internal edges use the correct owner/system signs; transport is
  excluded from clock balances and included in hour/day folds.
- Structural non-null zero snow maps to absence, positive mass at zero H maps to
  active presence, common clocks generate exactly ordered merge/retire records,
  and daily clock identity is bound to `day_ordinal*48 + k`.
- The typed adapter invokes the same shared reducer for Direct daily proof, and
  `reconstruct_daily_closure` runs it before the committed inventory is installed.
  Producer clocks are speculative when the per-clock proof runs.
- Internal receipt ownership becomes composite only when separate and joint
  segments are aggregated. Ordinary closure rejects non-separate ownership;
  the V4 output path removes energy from material residual objects and inserts
  accounting computed from raw fields.

## Residual risk and missing execution

- Fix and same-review verification of the findings above are required before
  R6 evidence is admissible.
- Reader typed-schema denial, raw recomputation/advertised-object comparison,
  restart binding, and all reader mutations remain outside this cut.
- V1–V3 paths appear deliberately routed through the unchanged separate-energy
  scope, but byte/math preservation is not established by static inspection.
  Exact V1–V3 byte goldens and focused/full regression remain required.
- Required executed evidence still includes raw and typed poisons, proof-before-
  mutation rollback, writer/reader parity, daily/two-day comparison, restart
  equality, and the independent SC47 audit. The supplied `cargo check` proves
  compilation only.

## Bounded verdict

**HOLD the SC47 implementation core.** The owner books, physical sign mapping,
system scaling, transport bridge and pre-commit placement are coherent, but the
missing projection/retirement material custody and divergent duplicated
conservation arithmetic are production blockers. This is not a disposition of
the unfinished reader/restart implementation or the package.

---

## Same-review fix verification — producer/Direct/output/reader cut

Reviewer: `/root/correctness`. This is a bounded verification of the three
findings above plus the newly wired reader seam; it is not R6, trajectory,
restart, or package acceptance.

**Static:** inspected SC-NATIVEGROUND-001 revision 47 and the following source
cut (the implementation author remained active, so these hashes define this
verdict):

- `native_energy_v4.rs` `c7cf33c0b82d0070cb015dc246c2a95aa72f66ff25e79093be2c8eea2243eeac`
- `native_energy_v4_typed.rs` `7190d071201361d4b7de1fe5032b396111bee2f7c95bea8140585731105b10f0`
- `native_ground.rs` `485d00bc0a742a9628c327e05ef2c46668c876d4c60c12edd8baa75d6e224968`
- `native_ground/resolved.rs` `b3f5092c7f28a370dbbab097a8580290dae3cf3d88727aac35dcb0e03b42ffbb`
- `direct_runtime/00_core_frames.rs` `e855b93759590d874c58ef5395246ea23fdab1f7c9d7cc058e93659b282a4de2`
- `native_daily_sink.rs` `34b9cd43cbc7882911e291260a8f77e10fd0022c3bab7bd8cb92a0c25a2af2a8`
- `supplied_native_publication.rs` `6a9d7df09c8a681f043f0dc744be418dcfa6b07943ec71b859e9f9722fc3f11e`

**Ran:** no Cargo or source mutation. Inspected supplied `test-6.log` SHA-256
`dd1d2ea7bf2b1e282411dfc9b74da98eff4e28d7ed29fe830299d40598bdf068`:
43/43 focused tests passed, but that run predates the latest material/presence
poisons. Inspected supplied `clippy-6.log` SHA-256
`71fd87d3db0e0f0cfd62148afb4e3859e0b3a67ca8cd677ffead670b51f73569`:
the runner lint invocation completed successfully on its recorded cut. These
are author-supplied logs, not commands run by this reviewer.

### High — reader incompletely binds the joint receipt aliases to the canonical integrals

`crates/openwepp-runner/src/hillslope/supplied_native_publication.rs:1079-1102`
binds only common-ledger `liquid_in_kg_m2` and `ice_out_kg_m2`, plus the top
soil pair, to the joint `integrals`. It does not bind:

- litter liquid-out and ice-in masses;
- litter shortwave, longwave, and sensible receipt aliases;
- the four directional liquid/ice vapor-energy aliases and their aggregate
  vapor-energy identities;
- the remaining receipt fields whose canonical zero or integral value is fixed
  for the positive-duration joint segment.

The shared SC47 reducer correctly consumes `integrals` at
`native_energy_v4.rs:540-563`, while the reader's segment sum at
`supplied_native_publication.rs:1193-1220` only proves that the whole-clock
ledger equals its segment ledgers. It does not establish that a common-segment
ledger is the receipt produced by those integrals. A coordinated mutation of a
common receipt alias and its whole-clock/hour aggregate can therefore preserve
the segment sums and owner accounting while publishing contradictory literal
authoritative totals. This is precisely the mismatched-raw-operand condition
revision 47 requires readers to reject.

This is also a substantial, already incomplete second mapping beside the typed
producer map. Centralize a complete typed common-receipt/integral alias
validator and reuse it for producer/Direct and reader admission, or otherwise
prove exact parity for every field; do not add another partial sign table.
Required reader poisons independently and jointly alter every mass, energy,
radiative/sensible, face, phase/drainage, and required-zero alias while updating
the aggregate copies that would otherwise mask the mismatch.

### Verified corrections to the original findings

- **Projection/material/retirement:** the public parameter-bound contact
  validator replays the actual canonical projector; producer and reader invoke
  it. The shared raw reducer now reconstructs prefix snow material, projection
  melt/freeze and event `S/B/W/I`, joint vapor/phase material and post
  `S/B/W/I`, and binds event/post litter material, H and T to ground custody.
  Exact state joins carry unchanged soil through projection and retirement.
- **Duplicated resolved arithmetic:** `validate_common_node_owner_epoch` is now
  limited to projector replay and exact structural/material/face custody. The
  divergent second joint/soil residual table and its absolute-only energy
  tolerance are removed; shared `native_energy_v4` owns the energy equations.
- **Positive zero-H presence:** `separate` rejects a nonzero endpoint receipt
  when `post_snow` is absent. Structural zero remains no owner, while positive
  mass at zero H creates an active snow balance. The added poison covers those
  three cases statically.

### Residual risk and missing tests

- The reader alias blocker above requires correction and same-review
  verification before this cut is implementation-ready.
- The 43-test result does not cover the latest material/presence edits. A fresh
  focused run must include raw and typed event/post material poisons, every
  reader alias poison, producer/reader parity, and proof-before-mutation
  rollback.
- R6 actual production evidence, restart equality, two-day owner folds,
  independent audit comparison, V1--V3 exact byte/math preservation, and full
  correctness regression remain pending and are not waived by this review.

### Bounded verdict

**The three original findings are corrected, but HOLD the expanded SC47 cut on
the incomplete reader alias admission above.** The shared owner math and typed
pre-commit path are otherwise coherent in this source cut. No production or
package acceptance is claimed.

---

## Same-review Revision 48 alias-fix verification

Reviewer: `/root/correctness`. Scope is only the complete common-receipt alias
fix and retained signed sensible components. Prior accepted SC47 owner math is
not reopened. This is implementation readiness, not R6 or package acceptance.

**Static:** reviewed SC-NATIVEGROUND-001 Revision 48 at contract SHA-256
`7a8e507deb0d12f9ab581a310a05d302561c0e703efaa66e7b58e3c82b6b815b`
and these affected source identities:

- `native_ground/common_node.rs` `94708c14c8a19314acad736ba923728d1b738b791c40ff8dc278136b7202da10`
- `native_ground/resolved/solver.rs` `6cab2d3b3522b08d4a2fd4a0603bb1dcb6fb2c17f6646804ee6e50b5940fd7a2`
- `native_ground/resolved.rs` `a675ba6a7b3dfdb575756ab7cf36fdf553dd4c37289d86c517510a2293ce6883`
- `native_energy_v4.rs` `f418ecf02a050313f921813d09fbc805c61d10b55ee7fd47011a52f20e6e9d07`
- `native_energy_v4_typed.rs` `2e61a77bffe6c1f660c3a91a60d723a6229e678c039f6491ffe65d8081193ee0`
- `native_daily_sink.rs` `39a18681914e235bc927b963ef4fb7b2326b576ab2a32dce7c55b7c757354f30`
- `supplied_native_publication.rs` `37246026b0fe9088452e9c36cc08f4a65a9dc8de6f4bf2070a2a6f00c7eeaeb4`

**Ran:** no Cargo or production mutation. Inspected author-supplied evidence:

- `alias-red-1.log` SHA-256
  `3501b5365a42e1214302a2f9718c33a57d17de5e2825311835a5dd57c873949b`
  is a meaningful one-test RED on the identities in `alias-red-source.json`
  SHA-256 `08b01c89de66b99045254dbb138bb6a4be3651b2b83b284ef74aaec8164eedc6`:
  the positive reader fixture passed, then coordinated common/whole/hour/root
  shortwave alias mutation was incorrectly accepted.
- `sc48-test-5.log` SHA-256
  `11e30e70573dedea29906cd583132d49e01cc466e7527164f456ddac2fd80767`
  reports 48/48 focused tests passed, 1360 skipped.
- `sc48-clippy-all-3.log` SHA-256
  `9ee718f8841c8bbf0a1b135a35e0c7960bf18acdedf01f48ce5f60dc0a96057e`
  reports strict three-crate all-target lint success; `sc48-fmt-4.log`
  SHA-256 `840ff8f669bbfc739999e5091d47879b6e37984d5bc2ecc31e6bc703f7b507b0`
  reports formatting success.

### Findings

No blocker in this bounded Revision 48 fix.

### Verified correction

- The canonical `CommonNodeIntegrals` already integrates snow sensible,
  litter sensible and their total from the same accepted quadrature. V4 now
  publishes both signed finite components rather than reconstructing a split
  from closure. The typed adapter and writer carry them only in the V4 common
  grammar.
- `validate_sensible_components` checks
  `total-snow-litter` with the canonical energy absolute-plus-relative bound
  and a scale containing the total and both components. The joint residual
  still contains the total exactly once.
- The joint owner and system clock books replace `abs(total)` with
  `abs(snow)+abs(litter)` only in their scale terms. Those uncancelled scale
  terms are retained by epoch accumulation into the daily joint and system
  balances. The opposing-components test holds the residual fixed and verifies
  the exact gross-scale increment at clock and day scope.
- `common_node_receipt_from_integrals` is the single typed literal mapping.
  Producer validation compares the actual receipt to it. The raw reducer
  reconstructs the same typed receipt and exactly checks all 19 ledger fields,
  top/paired internal faces, zero common contact, ten zero soil melt/freeze
  entries, drainage mass/enthalpy, and the literal drainage object. This covers
  the former missing radiation, sensible, vapor mass/energy and required-zero
  aliases without a second reader sign table.
- Reader admission invokes the shared reducer and compares its result to the
  advertised `EnergyAccountingV4`. Therefore changing common, whole-clock,
  hourly and root aggregate copies cannot hide a primary common/integral
  mismatch. The preserved RED poison now exercises that exact masking attempt.
- The added closed-schema fields and checks are confined to `common_node_v4`.
  Static routing shows no V1/V2/V3 equation or schema change; exact byte/runtime
  preservation remains an execution obligation below.

### Residual evidence obligations

- R6 must show that actual production publishes the two retained quadrature
  components; the corrected-R5 test fixture's algebraic enrichment is properly
  labeled diagnostic and is not production evidence.
- Exact V1--V3 byte/math goldens, R6 writer/reader and restart parity,
  independent comparison/poisons, full correctness regression and release
  evidence remain pending. The focused tests and lint do not establish those
  outcomes.

### Bounded verdict

**Revision 48 and the coordinated common-alias fix are implementation-ready in
this source cut.** The prior reader blocker is closed. This does not authorize
production acceptance or claim the pending R6/full-campaign evidence.
