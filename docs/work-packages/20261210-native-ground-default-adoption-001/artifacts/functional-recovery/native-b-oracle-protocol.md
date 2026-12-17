# Native B independent raw/time-domain oracle protocol

**Status: NOT RUN — fixture/source freeze required.**  This protocol is an
independent reconstruction plan for the bounded first ordinary cold-day control.
It is not a production acceptance result, a claim about a completed trajectory,
or a substitute for the full-B transition/disappearance work.

## Scope and independence

The oracle will use Python/NumPy/SciPy `DOP853`, direct raw spectral quadrature
over all 4,336 wavelength nodes, and 25-temperature barycentric interpolation.
It does not import or execute the historical reference chains and it does not
call, import, or restate the Rust owner's response formula.  Runtime uses the
17-temperature/truncated-Chebyshev preparation; the oracle instead evaluates
the raw wavelength/mass/temperature representation.  Its two integrations use
maximum steps of 10 s and 3 s.  The latter is the reported result only after
their prescribed refinement comparison passes.

Authority read: `SC-NATIVEGROUND-001` rev.37 (especially the V2 clock/sink
contract and the generic candidate domain), `SC-NATIVEPARAM-001` rev.18,
`SC-PRECIPCALORIC-001` rev.5, and `SC-SNOWCOVER-001` rev.2.  The retained
`native-b-science-response-r3.md` supplies implementation-design detail only;
it is not authority.  The local-guide discovery command named an artifact
`AGENTS.md`, but that file was absent when read; no additional local instruction
could be recovered.

## Frozen measurement protocol

1. Before producer execution, root freezes a control manifest naming the exact
   production commit/diff, the V2 input byte file and SHA-256, raw-support asset
   paths/digests, and the May initial-state/hours-1--5 source bytes.  This is
   the fixture/control freeze.  After the producer has made its one result, a
   second immutable comparison binding adds the resulting V2 sink path and
   SHA-256; the output cannot be required before it exists.
2. The oracle independently verifies identities before numerical comparison:
   V2/run/day/site identities; ordered unique 48 `ClockIdentity` values; source
   and endpoint receipt IDs; `NATIVEGROUND-COLD-CONTROL-V2`; complete caloric
   provenance; raw-basis digest; and exact `RightEndpoint` custody.  Byte/
   identity failures are reported separately from numerical residuals.
3. The cold ODE starts at the first actual published snow-arrival poststate,
   treated as a frozen initial condition after the already-qualified bare
   prefix, then carries its own state continuously through every occupied
   1800-s clock without producer-terminal resets.  Existing V1 bare gates and
   their NativeGroundNumericalProfile practical tolerances are reused unchanged;
   this oracle neither requalifies the full 24-hour bare integration nor
   silently applies cold RK4 state-difference limits to the bare solver.  The
   frozen full-day operand reconstruction remains mandatory.  Before execution,
   extract and freeze the exact NG comparison/refinement tolerances separately
   for the cold ODE, unchanged bare owner, and whole-day closure.
4. For clocks with pre-state snow it uses one dry resolved volume, density
   100 kg m^-3, radius 100 um, `0 < f <= .04`, `4 <= S/f <= 11`,
   `265 <= Ts < Tf`, dry litter `265 <= Tl <= 320`, and thawed ten-layer soil.
   It permits `Tl < Ts`, `Tl == Ts`, and `Tl > Ts`.  A state outside this
   domain is an explicit unsupported/failed reconstruction, never clipped.
5. For each raw wavelength quadrature node it evaluates Planck exitance and
   the signed raw thermal exchange:

   `Q_s,LW = f sum w[a(Bsky-Bs) + c(Bl-Bs)]`

   `Q_l,LW = .96(LW-sigma*Tl^4) + f sum w[(b-.96)(Bsky-Bl)-c(Bl-Bs)]`.

   `Tsky=(LW/sigma)^(1/4)`.  This exposes both directions of litter/snow
   exchange rather than imposing an ordinal, forcing-sign, or temperature-order
   assertion. The executable caches all 4,336 raw nodes, uses all 33 mass
   nodes in barycentric interpolation, and prepares Planck exitance at 25
   nodes over 265--320 K, independently of runtime's 17-node/truncated-
   Chebyshev response. This oracle rejects nonzero SW before integration,
   rather than silently omitting solar energy; a geometric daylight mask with
   zero supplied SW is valid for this prescribed dark control.
   A separately frozen solar control must reconstruct the required 4/s and
   16/s daylight vectors; no midpoint/date selector is admissible.
6. The ODE carries snow mass/enthalpy, litter/ten-soil enthalpies, cumulative
   frost/sublimation and directional vapor heat, all radiative/sensible/contact
   integrals, and the extensive snow age moment.  It uses signed vapor and
   donor-specific latent heat; a vapor-zero crossing is localized by the
   independent integrator rather than assumed from a clock ordinal.  Endpoint
   dry deposition is applied once only after the elapsed clock, preserving
   carried cover during the clock.  Cover is then completed once with the same
   receipt.  No donor receipt becomes material storage.
7. At each clock, every snow/litter/soil receiver is independently balanced.
   Snow uses `S1-S0-P-F+L` and
   `H1-H0-Hp-Vin+Vout-Qsw-Qlw-Qsens-C`; contact checks identical signed
   `snow.contact_in == ground.snow_contact_out`, with the litter credit its
   negative.  Each soil interface is checked as an equal-and-opposite pair.
   Prefix and per-clock limits are 1e-9 kg m^-2 and 1e-6 J m^-2, using
   uncancelled operand scales.  Day-prefix mass, liquid, ice and energy closure
   are retained. The 48-to-24 fold puts signed contact into its hourly residual
   once, adds both detailed absolute contacts to its scale, reconstructs layer
   debit/credit pairs, and retains hydraulic receipt/custody once per hour.
8. Before any producer result, the frozen manifest must name exactly these
quantity-specific limits: mass/state/gross `1e-9 kg m^-2`, energy/state/gross
`1e-6 J m^-2`, extensive age moment `1e-9 kg day m^-2`, cover fraction
`1e-12`, history/prior drainage `1e-9 kg m^-2`; the 10 s/3 s refinement uses
the same mass, energy, and age-moment limits. Sigma and the prescribed cover
shape are exact immutable identities, not toleranced quantities. State deltas
are hard predicates against them; the existing V1 relative daily predicate is
additional to the absolute prefix limits. `COMPARISON_COMPLETE` is never PASS.
   Strict parsing rejects duplicate JSON
   keys, nonfinite values and booleans used as numbers.
9. Report only frozen outputs: raw spectral components, V2 field comparison,
   10 s/3 s discrepancy (all extensive-state/energy terms <=1e-6 and mass/
   frost/sublimation terms <=1e-9), all receiver/prefix residuals and scales,
   and a list
   of failed predicates.  The result is PASS only if all identity and numerical
   predicates pass.  Do not change forcing, phase, timing, cover, tolerance or
   fixture after observing a result.

## Required input/output freeze from root

The following material is missing, so the scaffold intentionally cannot run a
trajectory:

- absolute path and SHA-256 for the exact supplied V2 input before execution,
  then the resulting `NativeDailySinkV2` only as a post-execution comparison
  binding;
- exact source identity (commit plus clean/diff identity) of the ordinary-cold
  owner and its caller;
- the byte-identifiable May initial state and hours 1--5/first endpoint receipt
  used by that input, plus every actual May-prefix and h6--24 endpoint receipt
  identity and complete caloric provenance.  The protocol does not assume a
  count of 24 newly minted receipts;
- frozen operands for each prescribed reverse/equal/forward `Tl/Ts` and
  colder/warmer-sky pure-optics/contact control.  These controls must not be
  derived by changing the first-control fixture post hoc.

The executable focused self-check is not a producer trajectory. It covers the
frozen bilateral raw-optics combinations (`Ts=270 K`, `Tl=265/270/280 K`,
`Tsky=250/300 K`, covered mass 7.5, `f=.0125`, density 100, radius 100) and
proves detection of corrupted endpoint double-credit, reciprocal-contact sign,
and the `Cdry+cw*M` soil-temperature inverse. Its retained command log is
`native-b-oracle-selfcheck.log`.

The first control, once frozen, is constrained to the admitted May prefix and
to hours 6--24 of `Ta=271.8 K`, `q=.0027769600010000006`, `(u,v)=(4.41,-.27)`
`m s^-1`, `p=81973.203125 Pa`, `LW=213.7 W m^-2`, zero SW/rain, with a fresh
right-endpoint dry receipt per hour of `P=.0007199999999999999 kg m^-2`,
`T=269.83492690887067 K`, and `H=-5.0267116295411896 J m^-2`.

## Explicit limitations

This initial control is `ASSUMED_FOR_EXECUTION`, not an observation.  It does
not establish actual May phase, first zero cold-content/melt timing,
disappearance, remapping, refreeze, drainage, or covered hydraulics.  Those
remain full-B work.  The existing raw-basis byte check is deliberately not
duplicated here; its independent PASS is separately retained as
`native-b-raw-basis-independent-check.log`.
