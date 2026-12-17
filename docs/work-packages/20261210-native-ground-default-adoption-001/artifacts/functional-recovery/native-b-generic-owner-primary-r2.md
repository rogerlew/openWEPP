# Independent primary correctness review — generic cold public seal R2 (early HOLD)

Static: early continuation of owner R1 at the public
`DirectGenericColdDayInput`/executor seal and shared `DrySnowReceipt` admission
boundary. No Cargo, Python, trajectory, or supplied test command was run. The
writer remained active; this record is deliberately bound to the inspected
snapshot and is not fix verification.

Inspected source SHA-256 identities at review start:

- `direct_runtime/03_executor.rs` — `66cfece07c537d595ccc3af673a36fff57477e7e2707145c144dbce40c496da2`
- `supplied_native_contract.rs` — `8631088101bab5e40607ae62049231b0911bd3c19a9de1ebee4f4062ccf42139`
- runner `hillslope/supplied_native.rs` — `4e1961f65f08d311b05cc4502d149bc5c01fe7fb7e0ffc50348d63ff6d6b8556`
- `native_ground/resolved.rs` — `4af181b07e3f7b260c01ddc0a24f9b99e78f3dd0f3a1a7e736bcc433d29186ca`

The root had already assigned corrections for the wrong receipt ordinal,
incomplete zero-receipt provenance/source/units/lineage checks,
required-nullable omission, and incomplete first-clock/support/UTC/site/raw-basis
checks. Those remain blocking but are not rediscovered findings below.

## Additional findings

### HIGH — NP17's combined cold-ID namespace is not admitted before owner installation

Runner V2 preflight uses independent `thermal_ids` and `proposal_ids` sets and
never compares either set with all hourly request interval IDs. A thermal ID can
therefore equal a cover proposal ID, and either can alias a current or future
hourly request. The current synthetic V2 builder assigns the same value to both
cold ID fields, demonstrating that this invalid case is accepted by preflight.
The owner later rejects some aliases per hour, but that is late execution, not
the required all-days preflight.

Use one run-wide cold-ID set and one complete run-wide request-ID set. Require
every positive thermal/proposal ID to be unique in the combined cold namespace
and disjoint from every hourly request ID before frame/owner construction. Test
cross-family collision, same-clock collision, later-hour request collision, and
day-two collision.

### HIGH — the alternate public execution entry carries no proof of the required all-days preflight

`DirectGenericColdDayInput::try_new` and
`run_supplied_native_v2_daily_packet` are public and accept caller-constructible
binding, day identity, custody, cover, and clock values. Per-day validation
cannot prove run-wide endpoint receipt uniqueness or the combined ID registry,
so an external caller can bypass runner all-days preflight and submit individually
valid days with cross-day replay.

The exact authority is SC-NATIVEPARAM-001 revision 16, lines 516–523: each DayV2
has one globally unique 48-clock bijection and **before any V2 owner
installation** complete all-days preflight is required. The ordinary supplied-run
reader does call its run-level preflight before constructing the frame; this
finding does not require every component to revalidate all future days. The gap
is that the separate public Direct entry can also install/advance an owner while
carrying no evidence that the mandatory run-level operation occurred.

Construction must therefore consume an unforgeable run-level qualification/
registry seal, or the raw constructor and execution entry must be restricted so
only the all-days admission owner can call them. Carry that proof through the
daily transaction and publication result. A private-field struct is not a seal
when its raw public constructor is independently callable.

### HIGH — endpoint contextual admission remains duplicated and has already diverged

The shared `DrySnowReceipt` and meteorology-owned PC5 adapter correctly remove
the duplicate wire struct and caloric replay. However, run/day/clock/binding/
support/lineage admission is still implemented separately in runner V2
preflight and `DirectGenericColdDayInput::validate`, with a JSON
serialize/deserialize bridge between them. The two validators already disagree
on receipt clock ordinal and zero/source checks. This is substantial duplicated
contract logic with silent science/custody divergence risk.

Create one shared typed contextual endpoint constructor that consumes the
closed receipt plus containing run/day/clock identity and returns the sealed
`Null | Zero | Positive` endpoint together with lossless publication custody.
Runner and Direct must consume that seal rather than independently repeating
the predicates. Do not move PC5 residual/caloric arithmetic out of its existing
meteorology owner.

### HIGH — the per-day seal omits endpoint source-clock validation

At the inspected snapshot, Direct validation compares receipt fields with the
containing clock but never requires `endpoint.source.clock == clock.clock`.
Crossed source clocks can therefore pass `try_new`; the owner catches them only
when the per-clock proposal is attempted, after the public object has claimed to
be sealed.

The shared contextual seal must reject source-clock mismatch before mutation,
while the run-level preflight proves global input uniqueness. Use checked
ordinal/event arithmetic; `saturating_add` must not make `u64::MAX` appear
consecutive or a valid `event_id=ordinal+1`.

Correction to my initial message: current reviewed owner source already has
`generic_cold_endpoint_ids`, checks duplicate/replayed event and receipt keys in
`propose_generic_cold_hour`, and extends the set only on the cloned candidate.
It therefore does persist endpoint replay protection across successful in-memory
days. R1 predated that fix. This is separate from the reader's prospective
all-days uniqueness requirement and from the missing source-clock check at the
public seal. Generic checkpoint serialization remains fail-closed, so it does
not silently restore an empty replay set as a successful V2 restart.

### HIGH — the executable first-control cover support is broader than qualified evidence

V2 preflight accepts any finite `sigma_topo_m >= 0`. NP17 gives other sigma
values schema/static-law authority only and freezes sigma 25 m for the first
numerical trajectory. Unless the assigned site-support correction separately
adds this constraint, executing another sigma would exceed the qualified
control. Keep non-25 values admitted only to non-executing static/schema paths
until their numerical/trajectory obligation is satisfied; require exact frozen
sigma at this execution seal.

## Static positives

- There is now one shared `DrySnowReceipt` definition and one shared call into
  the accepted meteorology PC5 witness/H validator; the runner-local duplicate
  DTO/admission implementation has been removed.
- Direct input fields are private after construction, and execution compares
  the retained binding/day identity with the already qualified envelope.
- The result joins the daily result, detailed clocks, and publication custody in
  one private-field object; no standalone sink tuple is exposed at this point.

## Verdict

**HOLD (early snapshot).** In addition to the already assigned field-level
corrections, the combined ID namespace, run-level non-forgeable qualification,
single contextual receipt seal, source-clock/replay checks, and executable
sigma support must close before same-review fix verification. No implementation,
trajectory, full-B, sink, or default acceptance is claimed.
