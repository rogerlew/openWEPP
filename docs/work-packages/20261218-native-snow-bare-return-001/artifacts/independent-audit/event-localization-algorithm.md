# Frozen independent suspension-event locator

Status: **FROZEN BEFORE EVENT MEASUREMENT; mass-coordinate r45 revision.**

For each independent arm, replay the supplied initial state through accepted
clocks 0--51 using the inherited input-only carry.  At clock 52 retain the
accepted pre-clock cover fraction `f_pre` and define the event residual

`g(t) = S(t) - f_pre kg m^-2`.

The cold RHS is evaluated only while `g > 0`, hence all ordinary optical calls
retain the inherited strict `S/f_pre > 1` domain.  From the immutable accepted
clock-52 left state, the localizer uses r45's coordinate
`x=(S0-S)/(S0-f_pre)` and integrates `dt/dx=(S0-f_pre)/(-dS/dt)` together with
every state and ledger derivative multiplied by that same factor.  Classical
RK4 compares one full proposal with two half proposals.  Interior stages
remain strictly at `x<1`; a fourth stage landing exactly on `x=1` uses the
admitted low-V2 response polynomial's analytic lower limit (`m=1+`) without a
raw-optics call, without an `m<=1` elapsed evaluation, and without elapsed
duration attached to that endpoint stage.  The accepted one-sided RK4 state,
not a linear tail or an epsilon sample, is the event state.

Both a full-versus-two-half reconstruction and a separately replayed
midpoint reconstruction must agree in elapsed event time within `1e-6 s`.
The localizer also reports the pre-event signs and rejects a zero/reverse
mass rate, nonmonotone mass coordinate, H=0, capacity, drainage, receipt, or
clock boundary that precedes the contact.  Mass, energy, and receiver
coordinates are compared under their already frozen coordinate-specific arm
tolerances.

This is a physical locator only if the accepted prefix supplies the required
opposite signs.  Otherwise it reports `NO_ADMITTED_SUSPENSION_EVENT`; it does
not infer an event from a rejected trial.  The locator records the accepted
support and discarded boundary proposal separately.

At the event it reconstructs `H_joint=H_snow+H_litter`, litter `M/W/I/H/T`,
dry capacity `C_d`, and total joint capacities: cold ice uses
`C_d+2100*S+2106*I+4218*W`; warming allocates latent heat to snow before
litter ice; cooling freezes only litter liquid.  The finite-slab 0--1 optical
continuation is deliberately excluded from this locator and is required only
after the event for a continuation claim.

## First execution disposition

The first execution used the retained input, resolved thermal basis, and
`may-bare-prefix-r2.json` to regenerate the inherited carry.  It stopped in
the 10-s arm at clock 34 with `ValueError: endpoint corrector nonconvergence`;
no clock-52 state or event was emitted.  This is retained as the first
numerical failure.  The reused bare-prefix handoff has not been established as
the exact predecessor of the saved two-day result, so this run is not an event
measurement.

The retained linear-tail locator is a failed, preserved experiment and is not
acceptance evidence.  This r45 mass-coordinate revision is frozen before its
first event measurement.
