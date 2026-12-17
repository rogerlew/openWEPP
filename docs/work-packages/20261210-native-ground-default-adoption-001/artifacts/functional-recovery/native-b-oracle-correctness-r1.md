Reviewer: native_recovery_correctness. Original final response below.

Static review complete. Verdict: HOLD before the first result-bearing V2 measurement.

Findings:

1. HIGH — Input/output custody is incomplete. The oracle positionally zips input and sink clocks without fully joining run/day/site, clock/request IDs, endpoint-receipt provenance, support, radiation, and initial/final owner continuity.

2. HIGH — Most independent ODE operands are never verified. Refinement omits vapor-energy, radiation, sensible, contact, face, and age-moment integrals, and none of those oracle-integrated increments is compared to published clock operands.

3. HIGH — Snow and cover chronology is underchecked. Cross-clock continuity, derived temperature/enthalpy consistency, cover identity, absent-clock zeros, and bare endpoint-arrival reconstruction are missing.

4. HIGH — Daily snow scales incorrectly sum all per-clock endpoint magnitudes. Authority requires global day endpoints once plus every clock’s uncancelled operands. Prefix reconstruction is absent, and combined closure uses absolute limits rather than authorized daily scale-dependent limits.

5. MEDIUM — Dark/support guarding is incomplete: daylight masks and radiation/request equality are not fully checked, RHS domains are only partially preflighted, and mass tolerance is reused for dimensionless cover quantities.

6. MEDIUM — The tail artifact only bounds an isothermal `Bsky−Blitter` special case. It does not bound the actual bilateral snow/litter terms at `Ts=270 K` or actual `LW=213.7 W m^-2`.

Verified: raw signed LW equations, vapor donor convention, endpoint timing, carried-cover timing, and the adapted V1 ground/contact posting signs are consistent within this static scope.

Reviewed hashes:

- Oracle: `3ef83a32ddc07822590a48bfc2f9f6f9ae46c18da8e5be95817e6dee4254f0f2`
- Protocol: `9dcb96e7b1b0139b06d8cda9710595e734e1f3291dafefc782761ff22a63c143`
- Tail script: `deef1e42fbd452002faf283553659e14727ef25c5368e588c07163873cc7588d`
- Tail JSON: `76169bf1c93148ed7e3cefcfc89deae691a0f403ade5ea34f95abe8dcb303594`

No Python self-check or trajectory was run. No actual V2 fixture/output exists, so this is not trajectory, full-B, or default qualification.

---

Original same-reviewer correction after principal clarified geometric daylight:

Confirmed. Finding 5 is corrected narrowly:

Geometric daylight is permitted when the actual prescribed SW forcing is exactly zero. The oracle must reconstruct and bind the daylight mask/effective cosine to site, calendar, and clock, then require request/hourly/clock SW custody to agree at zero. Any nonzero SW remains rejected pending the separate solar oracle.

This is not a forcing retune or acceptance weakening. All other HOLD findings remain unchanged.
