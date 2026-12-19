# Independent cold-suspension contact audit protocol

Status: **FROZEN BEFORE MEASUREMENT** (2026-12-18 UTC).

## Scope and independence

This audit extends the frozen 2026-12-17 input-only two-day reference.  Both
10-s and 3-s arms start at the supplied two-day initial condition, reconstruct
their own day-one carry, and never deserialize or seed from a checkpoint,
production trajectory, Direct frame, CLI output, or published state.  The
previous reference's lower optical-support failure remains retained evidence;
this protocol does not widen its source support.

The result-bearing event is the first elapsed time `t` in a physical 1800-s
clock at which tile snow `S(t) = f_pre * 1 kg m^-2`, where `f_pre` is the
accepted carried cover geometry for that elapsed clock.  The crossing is
localized using one-sided, strictly-above-support exchange only, to an absolute
elapsed-time tolerance of `1e-6 s`.  Rejected solver trial points are not
events.  No positive-duration optical exchange is evaluated at or below the
suspension mass.

At the localized event, the audit reconstructs snow mass and signed enthalpy,
litter liquid/ice/total water, litter enthalpy and capacity, plus the paired
snow--litter contact heat.  It evaluates the complete common-node receiver
budget: first remove signed snow cold content, then compare remaining available
heat with latent heat for all surviving ice.  Heat and meltwater are paired
exactly once.  A surviving ice/cold store prohibits a bare remainder.  If no
source-qualified ordinary unresolved continuation is available, the reference
must fail closed and retain `HOLD`; it must not invent bare continuation.

`RightEndpoint` timing remains frozen: `f_pre` applies throughout the elapsed
interval; a sealed endpoint snowfall/enthalpy receipt is credited once only
after the elapsed event/remainder; cover history completes once from the
post-event state.  Current drainage reaches the cover map only on the next
clock.  A zero-duration event and an exact clock-boundary event each admit the
right endpoint once.

## Frozen lineage, units, and predicates

| Item | Frozen value / rule |
| --- | --- |
| working source | `510eb850d44e3694bed57118e6d108fea2239f74`, clean at freeze |
| supplied `case.run` | SHA-256 `77a92e57783fb6d44542d2c622d5bc1848eaccecd9ec7ee76afa22d603fa56a3` |
| supplied two-day input | SHA-256 `d8b9a3a554e513ba73308418f36c455d3ee9c6601af65e7865cc8e7f4b6d4012` |
| inherited protocol/reference/lineage | `82ceb6217ce947ed8e33bb05a54cf2c1c6f0cd832310c4a598209a465d0216a1`, `7727583c5b11e450ee61d30ee8673ddb01780cb2e39d55704333a334ed41f61f`, `6b06aef0faf60a3910816bb25482c9800f46d0a842627bfb5c5b7335d26f49d5` |
| frozen phase source | `native_b_phase_reference.py` SHA-256 `471d0a4335bb786e53a18196dfd1b95ee041ca552163f4baef8f182cf6996e14` |
| mass/energy basis | tile `kg m^-2` / tile `J m^-2`; `f` is dimensionless geometry; `S/f` is covered-area `kg m^-2` |
| numerical arms | independent 10-s and 3-s maximum supports; neither replaces the physical model |
| arm comparison | retain the inherited per-coordinate coarse/refined trajectory tolerances; event-time comparison is `1e-6 s` |
| absolute receiver closure | `1e-9 kg m^-2` water/mass and `1e-6 J m^-2` energy on their respective ledgers; these are not a universal trajectory tolerance |

The authoritative behavior consulted is SC-SNOWCOVER-001
`INV-SNOWCOVER-003/005/006/007` and `OBL-SNOWCOVER-C-003`, together with the
cold-suspension/common-node obligations in SC-NATIVEGROUND-001 and
SC-SNOWENERGY-001.  This artifact is evidence, not authority.

## Acceptance boundary

The audit may report a measured event and receiver ledger even when the
continuation is blocked.  It may claim a 96-clock reference only after both
arms independently reach clock 95, preserve every frozen tolerance and
closure, and retain complete input/source lineage.  No production comparison is
an input to this determination.
