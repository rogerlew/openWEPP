# Independent primary correctness review — generic cold owner R1

Static: reviewed the generic cold owner transaction and immutable state/custody
surfaces only. I did not run Cargo, Python, a cold trajectory, or the supplied
test commands. The generic solver, evolving sink, and mutable whole-caller V2
validation are outside this verdict.

Reviewed source identities:

- `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs` — SHA-256 `217f4d9c469cb6b6e53896a69b83179caaaa524d0773c2bc8ecceec550901ac7`
- `crates/openwepp-hillslope-orchestrator/src/native_ground.rs` — SHA-256 `a27ae246c0841158aba14b3f910ac63e6ca5d135bcaf5ead0d23980089e2f486`
- `crates/openwepp-hillslope-orchestrator/src/snow_cover.rs` — SHA-256 `4efff47b35374e7dd1db07109de9c7f1a86708a4a11b0052f6a401202ef3c792`
- `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs` — SHA-256 `0ac051feecf01edabb2a418b6a73968940254f02194eadb1153c16b71d7cc1c8`
- inspected author log `native-b-generic-owner-09.log` — SHA-256 `03eab28a1764ab3b85978126ac565fe5a380bcebbdf5c3251887c22d41a361f4`; it reports 6 focused tests and 1 additional test passing, but does not identify the tests in the retained output.

Authority used: SC-NATIVEGROUND-001 revisions 36–37,
SC-NATIVEPARAM-001 revisions 17–18, SC-PRECIPCALORIC-001 revision 5, and
SC-SNOWCOVER-001 revision 2.

## Findings

### HIGH — the first ordinary V2 hour cannot enter the generic owner

`NativeGroundConsumer::new_with_profile` initializes the private native binding
to `None` (`native_ground.rs`, constructor near lines 1726–1740). Supplied-frame
sealing installs the complete binding only in the enclosing
`DirectNativeGroundOwner`; it does not initialize the consumer's private
provider/area binding. Nevertheless `propose_generic_cold_hour` unconditionally
requires `self.binding.as_ref()` at `resolved.rs:698`, before evaluating its
`fresh_bare` allowance. The positive bare-owner unit fixture manually inserts a
private binding, so it does not exercise production initialization.

The first V2 proposal therefore fails before clock zero. Establish the checked
request provider/area binding on the cloned fresh candidate, equivalently to the
existing first `consume_staged`, or provide an explicit sealed installation
operation. Do not mutate the live owner before both clocks and the hourly
hydraulic transaction succeed. Required regressions are an actually unbound
first-hour success and foreign request/boundary failures with byte-equivalent
owner rollback.

### HIGH — the first positive endpoint uses the wrong lineage grammar, while occupied endpoints bypass dry-receipt admission

The bare branch routes a generic endpoint through the legacy
`dry_snow_arrival_store` (`resolved.rs:879–892`). That helper requires support
`tile:<tile>:provider:<provider>:clock:<ordinal>:end:<end>:event:<event>:kg_m2_tile`
(`native_ground.rs:714–725`). The frozen NP18 receipt instead retains its
canonical run-bound support, for example
`run:20240501:tile-slot:0:provider-slot:0:clock:9:end:18000:kg_m2_tile;ASSUMED_FOR_EXECUTION`.
Because meteorology admission preserves provenance verbatim, the first positive
ordinary endpoint fails the legacy support comparison.

Conversely, once occupied, `generic_endpoint_mix` (`resolved.rs:1113–1145`)
checks only resulting mass, heat, and covered-mass support. The preceding branch
checks only source-clock equality. It does not require DrySnow phase,
EXTERNAL_HP/EXTERNAL_DRY identities, nonblank matching receipt/source identity,
or the NP18 run/day/support provenance. A sealed Rain receipt or crossed source
can therefore replace snow provenance and enter the material store.

Implement one shared physical dry-donor validator for both bare and occupied
paths, with distinct explicit lineage policies for the legacy arrival and the
NP18 ordinary receipt. Do not copy the producer or rewrite supplied provenance.
Test the frozen positive receipt plus phase, model, profile, source, support,
event, and late-clock corruptions, each with full rollback.

### HIGH — published pre-ground phase custody is computed from post-ground state

Both clock branches snapshot `pre_ground` before work but compute
`pre_ground_phase` from mutated `self.state`:

- bare: `consume_staged` has already advanced `self.state` before
  `resolved.rs:932` projects it;
- occupied: `self.state = state.clone()` at line 1051 precedes the projection at
  line 1056.

The occupied record therefore publishes identical pre/post phase projections,
and the bare record's pre projection is also post-thermal. This breaks the
canonical clock-2-post to hourly-hydraulic bridge and independent transport
reconstruction. Project from the immutable `pre_ground` in both branches.
Require a nonzero phase-change vector and a nonzero hydraulic transport vector
that prove clock-1 post equals clock-2 pre, clock-2 post equals transport pre,
and transport post equals the next clock-1 pre.

### HIGH — present zero endpoint custody is split from the owner transaction and becomes indistinguishable from null

The ordinary runner currently admits a canonical zero receipt, maps it to
`None` for the physical endpoint, and separately retains the original JSON for
publication. Thus the ordinary physical path does avoid creating material, but
the owner sees the same `None` as a null endpoint and uses a synthetic
`cold:<ordinal>:zero` SnowCover identity. The public `DirectGenericColdDayInput`
can consequently pair arbitrary retained zero-receipt JSON with a null physical
proposal; the owner cannot bind or verify the supplied zero receipt's unique
identity, support, and provenance.

NP18/PC5 require present P=H=0 to remain distinct from null, create no snow or
positive-material event, leave material age/source unchanged, and still advance
the canonical cover cursor. Carry a typed null/zero/positive endpoint seal (or
equivalent unforgeable custody token) through owner proposal and completion.
Test bare and occupied present-zero versus null, crossed zero JSON/identity,
omission, retry, and no material/age/provenance mutation.

### HIGH — NG37 numeric slots and complete binding are not enforced at owner installation

`install_generic_cold_cover` validates only the initial ordinal/time
(`resolved.rs:670–675`), and hourly preflight merely requires both clock slots
to equal each other (`resolved.rs:734–741`). Neither requires the bounded V2
slots `tile=0,provider=0`. The installed cover also contains no seal tying those
local slots to the enclosing immutable run/source/external tile/provider/area/
area binding. Therefore an arbitrary numeric-slot cover is accepted, and this
owner API alone cannot reject identical `0/0` slots from a foreign external
binding as NG37 requires.

Reject non-`0/0` slots at the owning boundary and bind the cover/proposal to the
already sealed complete external binding before installation. Required tests
include arbitrary nonnumeric external IDs, nonzero local slots, and a foreign
run with identical `0/0` slots, all before owner mutation.

### HIGH — endpoint replay identities are absent from owner freshness tracking

The hour preflight correctly rejects zero, duplicate, request-aliasing, and
previously consumed thermal/cover IDs (`resolved.rs:699–729`). It does not
include endpoint `event_id` or `source.receipt_id`. Neither branch records those
endpoint identities in persistent replay custody. Two endpoints in the same
hour can repeat an event/receipt identity, and a later endpoint can reuse one
after material provenance has been replaced.

All-days admission is required to establish globally unique endpoint receipt
identity, but the public Direct cold input and crate-local owner proposal remain
forgeable and do not carry an unforgeable proof of that registry. Reject
same-pair duplicates here and bind later calls to persistent/all-days replay
custody. Test same-hour and later-hour duplicate event/receipt IDs, including
duplicate IDs with otherwise distinct clocks and full rollback.

## Verified static properties

- `propose_generic_cold_hour` advances both clocks on a cloned candidate. A
  clock-two failure cannot mutate the live consumer, cover, snow, replay set, or
  ground state.
- Thermal and cover proposal IDs are checked for nonzero, pairwise uniqueness,
  hourly-request disjointness, and historical replay; bare thermal consumption
  and occupied explicit insertion both retain them.
- The RightEndpoint cover API is pure, seals timing/identity/amount at begin,
  requires the same timing/identity/amount at completion, and leaves existing
  callers on StartOfClock compatibility wrappers.
- Positive endpoint P/H is added once to the material store; the cover update is
  geometry/history rather than a second material store. The occupied age moment
  formula dilutes the evolved survivor by zero-age positive input. These
  properties remain conditional on correcting endpoint admission above.
- The same non-cloneable pending hourly carrier proceeds from the two thermal
  clocks through one Direct hydraulic plan/seal/finish. Clock-two thermal post
  is the pending thermal poststate, and the transport then updates the candidate
  once. No second hourly hydraulic execution was found in this bounded path.
- Adding `generic_cold_cover` and `occupied_snow_event` to the derived Clone and
  PartialEq owner preserves in-memory day-candidate rollback. Existing checkpoint
  serialization fails closed rather than silently dropping these fields.

## Residual risk and missing evidence

- The retained 6+1 focused log does not name tests and cannot demonstrate the
  required first-unbound-hour, frozen NP18 first arrival, phase bridge, zero/null,
  slot/cross-binding, duplicate endpoint, or nonzero hydraulic-join negatives.
- V2 checkpoint serialization currently rejects any installed generic cover.
  This is safely fail-closed, but multi-day restart qualification remains open;
  no claim of V2 restart/default readiness is supported by this review.
- Mutable full-day input/publication validation and sink closure were expressly
  outside scope. They must bind the original endpoint JSON, all-days uniqueness,
  complete external binding, 48-clock records, and final owner before output.
- No actual physical trajectory or independent conservation reconstruction was
  run. Solver, sink, full B, and default adoption remain unqualified.

## Verdict

**HOLD.** The cloned two-clock/one-hydraulic transaction architecture is
appropriate, but the first-hour binding failure, canonical first-arrival
lineage mismatch, phase-custody corruption, zero/null custody split, missing
NG37 slot/binding guard, and endpoint replay gap block generic-owner acceptance
and any first trajectory measurement.
