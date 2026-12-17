# B authority draft — primary correctness fix verification r3

**Static review only.** Compared the frozen seven-contract/index diff with
`bdb97a2ff`, my r2 findings, the retained raw capture/reference sources, and the
original adviser response in `native-b-science-response-r3.md`. I did not run
Rust, a trajectory, or an independent spectral/time integration. The supplied
r3 logs report seven exposure checks, seven unit checks, and diff check PASS;
those structural checks do not exercise the semantic defects below.

## Findings

### Critical — V2 remains an unclosed wire/balance contract and also broadens V1

`SC-NATIVEGROUND-001.md:1876-1911` first says strict V1 bytes/consumers are
unchanged, then calls signed `HourlyDiagnostic.snow_contact_out_j_m2` “the only
V1 amendment.” V1 canonically defines that field as literal zero at line 1758.
Changing its domain and adding it to the V1 residual/scale changes the adopted
V1 schema and arithmetic. The signed contact must be a V2-only override/new
V2 ground-clock field; V1 parsing, bytes, residual and scale must remain exact.

The same section still does not enumerate the supposedly closed new objects.
`GroundClock publishes ...`, `SnowFlux publishes ...`, and
`RadiationCustody contains ...` are prose, not exact field grammars. In
particular, it omits the exact GroundClock field set and two-clock-to-hourly
chronology, the exact SnowFlux field names, and the exact RadiationCustody
types/cardinalities. Reusing V1 `HourlyLedger` does not by itself say that clock
2 thermal poststate precedes the one hourly hydraulic transaction or prevent
duplicating/splitting the 24 hourly edge/partition records across 48 clocks.

The closure definition is also incomplete relative to its claimed output:
`RsM`/`RsH` close snow, but no canonical equations close litter, each soil
layer, the daily snow liquid/ice aliases, `combined_residuals`, or their
uncancelled scales. “plus V1 ground/layer equations” is not an exact cross-
reference: V1 gives a daily ground equation, but does not define these new
per-clock litter/snow contact and combined balances. Consequently independent
consumers can serialize different keys and compute different results while
claiming conformance.

Required correction: preserve V1 byte/schema/arithmetic exactly; enumerate the
V2-only GroundClock, SnowFlux and RadiationCustody objects and types; state the
48-clock/24-hour hydraulic join; and incorporate the adviser’s explicit
snow/litter/layer/daily-combined equations and scales into canonical authority.
The adviser artifact is evidence, not a substitute for these canonical clauses.

### High — the SnowCover invariant still has no canonical guard/error mapping

`SC-SNOWCOVER-001.md:148-173` now defines the endpoint discriminator and a
coherent RightEndpoint sequence, but r2’s structural defect remains unchanged.
`INV-SNOWCOVER-006`/`SNOWCOVER-E-006` occur only in the scoped prose and BEI.
The branch table has no endpoint-timing/mismatch branch; the typed error list at
lines 238-240 still declares only E-001 through E-004; the invariant guard map
still ends at INV-005; and the producer/consumer obligations do not state the
new timing contract. This violates the contract rule that every invariant map
to an explicit guard and typed failure and leaves StartOfClock/RightEndpoint
mixups without a canonical taxonomy.

Required correction: add INV-006/E-006 to the branch table, typed-error list,
invariant guard map, producer/consumer obligations, aliases as applicable, and
the named endpoint/retry/restart vectors. Preserve all existing caller behavior
as StartOfClock.

### High — the candidate mass guard contradicts the valid endpoint receipts

`SC-NATIVEPARAM-001.md:381-386` correctly moves `[4,11] kg m^-2` covered-state
validation out of static admission and into per-clock candidate preparation.
But `INV-NATIVEPARAM-016` at lines 409-413 still says `ColdMassGap` rejects
“any mass below 4.” The prescribed endpoint receipt at lines 399-403 is
`0.0007199999999999999 kg m^-2`, so the invariant literally rejects every
continued control receipt it has just authorized. The support bound applies to
occupied candidate `S/f`, not to a discrete receipt increment P.

Required correction: bind `ColdMassGap` specifically to finite occupied covered
mass `S/f` before each positive-duration solve (and endpoint candidate before a
later occupied solve), while retaining the separately validated nonnegative
receipt mass. Do not clamp or aggregate small P into the support test.

### Medium — new numerical operators are referenced ambiguously rather than pinned in canonical authority

`SC-NATIVEPARAM-001.md:359-395` materially fixes the r2 physics: correct raw
asset length/digest/preimage, mass/wavelength-weight/angular/channel axes,
separate SNICAR solar properties, no midpoint or epsilon division, and one
adaptive 1800-s source clock. The declared byte length recomputes to 9,227,603,
and the retained `thermal.npz` matches its stated SHA-256.

However, the canonical text identifies the new generic solar and preparation
operators only as `sunrise/optics.py`, `dry_boundary.direction`,
`response/join/boundary_response`, and “capture.py defines.” Those names have no
exact paths/hashes/source-map entries here; multiple `response` functions exist,
and the referenced sunrise script hard-codes the historical site/calendar that
the prose says to replace. The NOAA elevation equation and the selected fixed
Taylor-64 operation are therefore not reproducible from the amendment alone.
The existing revision-23 Planck/slab equations are a valid canonical dependency,
but the amendment should cite them explicitly rather than say only “the stated
Planck equations.”

Required correction: give exact canonical section cross-references and include
the generic NOAA/site-time equation and fully selected preparation algorithm in
authority, or pin exact provenance paths and hashes while retaining the
canonical equations. Numerical qualification of the prospective 256-bit
nearest-even Taylor-64 realization remains mandatory before implementation
acceptance; no fallback is authorized.

## Verified r2 corrections

The raw-basis axis/channel errors, self-referential digest, unsupported midpoint/
epsilon projection, two-900-s cadence, incomplete first-cold state domain, LSE
fractional-cover suppression, opaque response ID, swapped receipt identities,
dual-store ambiguity and endpoint nullability have been substantively corrected.
The ordinary cold domain now states one dry resolved volume, fixed 100 kg m^-3 /
100 micrometre material, cover/mass/temperature/phase/soil/layer bounds and
bilateral LW/contact; the frozen control does not by itself qualify the newly
required reverse-exchange vectors. The empty SnowFreeze version bump remains
removed and its inherited binding remains unpromoted.

## Residual risk and missing evidence

No Rust implementation or trajectory exists, and the selected high-precision
slab preparation has not been numerically qualified. Required future evidence
includes independent raw solar/thermal reconstruction, both exchange directions,
sunrise classification, candidate-domain negatives, exact V2 serialization and
all per-clock/prefix/day receiver closures. Actual-May, phase/remap/refreeze,
drainage/disappearance, nonzero covered hydraulics, restart, performance, full B
and default adoption remain unqualified.

## Disposition

**HOLD.** R3 materially repairs the physical support and cadence, but the V2
wire/balance contract, SnowCover guard taxonomy, candidate-mass invariant, and
operator provenance must be corrected in canonical authority before
contract-derived Rust implementation begins.
