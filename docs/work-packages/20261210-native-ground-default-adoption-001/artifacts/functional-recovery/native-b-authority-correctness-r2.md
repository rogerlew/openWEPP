# B authority draft — primary correctness fix verification r2

**Static review only.** Compared the frozen seven-contract r2 diff with
`bdb97a2ff` and the findings in `native-b-authority-correctness-r1.md`. I also
checked the claimed raw basis against the retained
`20261212-native-inputs-snow-composition-001/artifacts/resolved/capture.py`,
`resolved_transport.py`, and `table.py`. I did not run Rust, a trajectory, or an
independent spectral/time integration. The supplied r2 logs report all seven
exposure checks and all six applicable unit checks PASS; those structural checks
do not establish the physical definitions reviewed below.

## Findings

### Critical — the declared raw support is factually inconsistent with the retained artifact and cannot define the proposed projection

`SC-NATIVEPARAM-001.md:330-351,370-380` does not describe the retained
`thermal.npz` axes or a reconstructible preparation operator:

- `thermal_mass_kg_m2:[7.5,3.5*cos(i*pi/32); i=0..31]` omits the required
  addition, omits `i=32`, and conflicts with both the asserted 33-long axis and
  “32 listed nodes plus endpoints.” The retained vector is exactly
  `7.5 + 3.5*cos(i*pi/32), i=0..32` (33 descending nodes, 11 through 4).
- The second tensor axis is not `[direct,diffuse]`. `capture.py` stores two
  discrete-ordinates refinement levels produced by `resolved_transport.solve`.
  The `nodes` record has both wavelength and Gauss--Legendre quadrature weight;
  `wavelength_order_nm` drops the weights. The four stored channels are the four
  explicit transfer expressions constructed at `capture.py:20-21`, not the
  claimed generic `[reflectance,transmittance,absorption,boundary]` channels.
- `thermal.npz` is the 2.5--1000 micrometre Planck/thermal transfer basis. It is
  not a raw direct/diffuse solar basis. The separately retained `solar.npy` was
  generated from five-band optics at a fixed forcing/cosine and is correctly
  disallowed here as forcing-weighted support. The draft therefore has no raw
  solar artifact from which its proposed arbitrary-forcing SW response can be
  reconstructed.
- `sha256` is included in the record that the text says is hashed, making the
  digest preimage self-referential; slab dtype, byte order, array framing and
  digest-field exclusion are also unspecified.
- The new midpoint-angle rule and
  `beam_horizontal/max(cos_zenith,epsilon)` introduce an undefined clamp and
  abandon the already specified NOAA positive-cosine integration and group
  energy-preservation rules. No source authorizes that approximation, and a
  midpoint cannot represent the revision-33 sunrise clock.

Required correction: derive the authority from the actual captured arrays and
their equations, with exact axes/weights/channels/encoding/digest preimage;
provide a separately qualified raw solar basis or retain the canonical
five-band/angle integration; and specify the exact state-dependent preparation,
interpolation, refinement/tail/passivity tolerances and zero-sun branch. Do not
invent an epsilon, midpoint approximation, or prepared/scenario response.

### Critical — `NativeDailySinkV2` is not a closed, independently reconstructible balance

`SC-NATIVEGROUND-001.md:1867-1897` claims every V2 object is closed, but leaves
`identity`, `Hydraulic`, `Wb14`, `Wb19`, the three receiver objects, receipt
history entries, and the response-custody preimage undefined. Saying those
objects “retain” existing arrays is not a versioned wire grammar. More seriously,
the energy identity uses `frost_H`, `sublimation_H`, `SW`, `LW`, and `sensible`,
none of which are fields in `gross`; `gross` instead contains
`vapor_energy_j_m2` plus separately named snow/litter components. The identity
does not specify the native outward-vapor sign, cannot determine which component
terms are summed, and does not close litter, soil, receiver pairing, or the full
column. `response_id` is opaque: no canonical operand record/digest preimage
binds the support bytes, actual forcing/angle, carried state/cover and prepared
outputs.

Required correction: give complete versioned DTO definitions and exact per-clock
and daily identities using fields that actually exist, with explicit signs and
all snow/litter/soil/internal-transfer receivers. Define a canonical response
record or digest preimage and require independent reconstruction from the raw
support and forcing before comparing balances. Preserve V1 bytes and require
uncancelled component scales as before.

### High — the solve cadence and first-cold physical domain are not implementable without changing canonical numerics

`SC-NATIVEGROUND-001.md:1823-1843` and `SC-NATIVEPARAM-001.md:373-379` prescribe
two fixed 900-s halves and “half-clock” gross custody, while naming the existing
adaptive RK4 step-doubling solve. The canonical solver compares one adaptive step
with two half steps, accepts the latter, limits proposals to 60 s, and preserves
accepted-step quadrature; that is not a pair of fixed 900-s physical solves.
The new sink has only one `gross` record per 1800-s `SnowClock`, so the purported
half-clock order is absent from the schema as well.

The text also substitutes “existing guards remain unchanged” for a closed
ordinary-cold support. It does not state whether the admitted pack is exactly one
resolved dry volume, the snow/litter temperature ordering and bounds, zero
liquid/drainage/refreeze/soil-freezing conditions, or the precise material and
vapor-sign domains inherited from revision 30. A mass interval alone is not the
physical support of the response or solver.

Required correction: retain the canonical 1800-s cover clock and adaptive
accepted-step integration/ledger, or explicitly authorize and validate a changed
integrator. Enumerate every first-cold state/phase/material/soil/forcing bound and
typed failure; lower-mass and transition domains remain explicit HOLDs.

### High — fractional-cover ownership is internally contradictory

`SC-NATIVEGROUND-001.md:1815-1821` and
`SC-LANDSURFACEENERGY-001.md:451-456` correctly require covered snow exchange and
uncovered bare/shared-litter exchange to coexist. But
`SC-LANDSURFACEENERGY-001.md:510-524` then says that while the snow owner is
present this contract “neither evaluates nor mutates the exposed litter/soil
surface-energy branch.” That suppresses the exact bare fraction the new invariant
requires, and it does not identify another canonical owner that evaluates it.

Required correction: state one unambiguous ownership/evaluation sequence for
covered and uncovered fractions, including shared litter radiation/contact and
their independently paired receipts. Snow presence must not erase exposed-area
physics; zero, partial and full-cover vectors must exercise that exact sequence.

### High — the SnowCover endpoint exception is not integrated into its error and guard authority

The endpoint direction at `SC-SNOWCOVER-001.md:148-162` is materially improved:
carried `f` weights the elapsed interval, P is credited once at the right
endpoint, and `f_pre_flux` is post-endpoint geometry. However, it creates
`SNOWCOVER-E-006` and `INV-SNOWCOVER-006` without adding either to the branch/
guard table, typed error list, invariant guard map, or producer/consumer
obligations (`:210-252`). The typed list still declares only E-001 through E-004.
The same amendment also needs an exact start-observation/endpoint representation
rule so the normal start-P API and the scoped future-endpoint P cannot be
silently interchanged by other callers.

Required correction: integrate INV-006/E-006 throughout the canonical guard,
typed-error, alias/obligation and required-vector structures, with an explicit
scoped API discriminator and atomic retry/restart chronology.

## Verified r1 corrections

The r2 draft does correct several prior defects: it establishes one snow
inventory with donor evidence non-material; restores the canonical producer
profile/model ordering; separates static admission from evolved-state
preparation; makes V2 initial/final nullability independent for the bounded
arrival; fixes material to 100 kg m^-3 and 100 micrometres; rejects the 3--4 and
below-4 gap; retains later phase/disappearance/hydraulic work as HOLD; and
removes the empty SnowFreeze version bump. Those corrections do not resolve the
blocking definitions above.

## Residual risk and missing evidence

No closed raw-support decoder, independent optical/thermal projection, sunrise
angle comparison, state-domain boundary matrix, V2 independent receiver closure,
or adaptive-step ledger test exists at this authority-only stage. The retained
hour-6 through hour-24 assumed cold control is neither actual-May nor full-B
qualification. Phase transition, disappearance, nonzero covered hydraulics,
restart, implementation, performance and default adoption remain unqualified.

## Disposition

**HOLD.** The r2 exposure/unit logs are structurally green, but the authority is
not physically or numerically implementable as written. It must not authorize
Rust implementation, full B, or default adoption.
