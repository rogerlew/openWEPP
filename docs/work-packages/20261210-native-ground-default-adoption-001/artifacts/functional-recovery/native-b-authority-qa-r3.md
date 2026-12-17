# B authority draft — secondary QA fix verification r3

**Static review only.** Same-reviewer check of the frozen seven-contract diff
against `bdb97a2ff` and the r2 QA record.  I inspected the supplied r3 exposure,
unit, and diff evidence; I did not run Rust, a B trajectory, or independent raw
spectral/time integration.  The prospective 256-bit nearest-even/Taylor-64 slab
choice is explicitly future qualification work, not accepted numerical evidence.

## Fixes verified

- **B-QA-6 fixed:** r16 now identifies one engine-owned binary raw asset with
  SHA-256, byte length, deterministic no-padding preimage, scalar layout/axis
  order, source hashes, and correct quadrature/channel descriptions.  The
  unsupported inferred cosine/epsilon division and two-physical-half-clock model
  were removed; horizontal SW custody and one adaptive 1800-s source clock are
  explicit.
- **B-QA-7 materially fixed:** r36 now provides state/cover/clock identity,
  receipt, radiation custody, directional flux, contact orientation, V1 ground
  ledger reuse, per-clock/prefix/day reconstruction, and scale requirements.
  Candidate-state preparation is separated from static admission, and V2 records
  the raw basis identity and evolved forcing/state custody.
- The existing qualification limits remain correctly explicit: bilateral
  thermal/LW reverse vectors, raw independent reconstruction, actual-May,
  full-B transition physics, Rust implementation, security, and default adoption
  are not established by this static draft.
- Author-provided r3 evidence reports all seven exposure checks and all seven
  unit checks PASS, plus diff check PASS.

## Blocking finding

### B-QA-8 — Critical — `SC-NATIVEGROUND-001.md` r36 V1/V2 compatibility contradiction

The draft first requires strict `NativeDailySinkV1` bytes and consumers to be
unchanged, then states that the “only V1 amendment” changes
`HourlyDiagnostic.snow_contact_out_j_m2` from its existing literal `0` grammar
to a finite signed number and includes it in V1 residual/scale.  The adopted V1
grammar explicitly requires `snow_contact_out_j_m2:0`.  This changes the public
V1 schema/semantic acceptance surface and makes the claimed byte-compatible V1
dispatch false; a V1 consumer could receive a nonzero snow contact despite no
V2 header/body.

**Required correction:** retain the V1 literal-zero field and its existing
residual/scale semantics exactly.  Put the signed contact only in the new V2
`GroundClock`/cold body and its V2 combined reconstruction, with header-first
version dispatch that prohibits V1 carrying it.  Add an explicit V1 byte/schema
regression and V1-with-nonzero-contact negative test.  Do not resolve this by
weakening strict V1 consumer requirements.

## Disposition

**Verdict: HOLD.** B-QA-6 and B-QA-7 are closed for this static authority scope,
but B-QA-8 blocks r3 because V1 compatibility is a central public-schema
requirement.  No implementation, trajectory, full-B, security, or default claim
is accepted.
