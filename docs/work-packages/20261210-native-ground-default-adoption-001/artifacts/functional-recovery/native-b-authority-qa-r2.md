# B authority draft — secondary QA fix verification r2

**Static review only.** Compared the frozen seven-contract r2 diff with base
`bdb97a2ff` and B-QA-1..5 in `native-b-authority-qa-r1.md`.  No Rust,
trajectory, or independent raw spectral/time integration was run.

## Fixed findings verified

- **B-QA-1 fixed:** `DrySnowReceipt` now uses
  `producer_profile:"EXTERNAL_HP_CALORIC_V1"` and
  `caloric_model_id:"EXTERNAL_DRY_SNOW_V1"`, with an explicit swapped-pair
  rejection.  This agrees with SC-PRECIPCALORIC.
- **B-QA-2 fixed:** V2 permits the bounded `initial_snow:null ->
  final_snow:present` endpoint arrival while keeping present-to-null/full-B
  transition out of success scope.  The positive-duration exchange uses carried
  cover and receipt P credits material once at endpoint.
- **B-QA-4 fixed:** `control` is literal `ASSUMED_FOR_EXECUTION`; the DTO no
  longer permits caller-declared `observed_qualified`.
- **B-QA-5 materially fixed:** revision narrative is outside BEI parsing,
  required new NativeGround/NativeParam/SnowCover/SnowEnergy/LSE mappings use
  active `unpromoted-binding` with explicit HOLD notes, and prior SnowFreeze/LSE/
  SnowEnergy rows were repaired without claiming runtime/default promotion.
  Author-provided r2 exposure evidence reports all seven contracts PASS; unit
  evidence reports six applicable contracts PASS.

## Blocking findings

### B-QA-6 — Critical — `SC-NATIVEPARAM-001.md` r16 raw-basis and projection grammar

The purported immutable closed raw basis is still not an exact reconstructible
DTO.  `thermal_mass_kg_m2:[7.5,3.5*cos(i*pi/32); i=0..31]` is mathematical
prose rather than a JSON value, does not list the asserted `[4,11]` endpoints,
and in fact its cosine terms are all below 4.  It conflicts with the following
claim that the raw slab uses “32 listed nodes plus endpoints” on a 33-node axis.
Consequently neither the node count/order nor the available support for a 4--11
kg m^-2 response can be independently decoded.  The beam expression also uses
undefined `epsilon`, producing an unbounded, non-reproducible branch near zero
cosine.

**Required correction:** specify one canonical raw artifact/encoding whose exact
mass-node vector includes its endpoints and matches `thermal_tensor_shape`, or
give the complete ordered numeric vector and a matching axis count.  State the
within-support interpolation/evaluation rule separately from the prohibited
below-4/gap extrapolation.  Replace `epsilon` with a literal canonical guard or
an exact zero-beam branch at nonpositive cosine.  Preserve source SHA custody;
do not substitute a scenario selector or prepared response.

### B-QA-7 — High — `SC-NATIVEGROUND-001.md` r36 V2 response custody

The new V2 grammar improves fields but `SnowClock.response_id` merely says it
“binds actual support, forcing, angle and carried state.”  It provides neither a
closed response object nor a canonical digest preimage/encoding that names those
operands, their units, the half-clock values, and the raw-basis identity.  Thus a
consumer cannot distinguish a response recomputed from the required raw support
from an arbitrary opaque ID, despite the claimed independent raw reconstruction.

**Required correction:** define the exact response-custody record (or a digest
with canonical serialized preimage) per clock, including support SHA/ID,
request/clock identity, solar-angle inputs, carried material/cover state,
component response outputs and half-clock ordering.  Require V2 reconstruction
to recompute and compare it before closure.  Keep it distinct from the raw
support record and retain no opaque prepared-power authority.

## Disposition

**Verdict: HOLD.** r2 closes B-QA-1, B-QA-2, B-QA-4, and B-QA-5, but B-QA-6 and
B-QA-7 prevent acceptance of a claimed closed/reconstructible B authority DTO.
Full B, actual-May, implementation, security, and default adoption remain
unaccepted.
