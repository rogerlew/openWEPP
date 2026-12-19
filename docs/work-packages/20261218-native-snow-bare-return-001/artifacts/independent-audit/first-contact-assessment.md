# First-contact assessment

Status: **Static: RAN inherited-evidence extraction; event measurement BLOCKED.**

The frozen inherited 10-s and 3-s input-only arms independently carried the
same state through clock 51.  Their clock-52 prestate is
`S=0.02035088571133243 kg m^-2`,
`f=0.019367890952278866`, and
`H_snow=-85.06466249097059 J m^-2` (10-s; 3-s differs only in the last
represented mass digits).  Thus `S/f=1.0507538358965152 kg m^-2`, strictly
above the suspension threshold.  The first rejected trial is strictly below
one (`0.9999892404239288` covered kg m^-2 in the 10-s arm); it is a rejected
numerical point, not an event.  Together with the accepted prestate it only
suggests a candidate crossing in clock 52; accepted-path localization is
required to establish whether a physical event exists and where it occurs.

Consequently this evidence does **not** meet the required `1e-6 s` event-time
precision.  No elapsed time is assigned by interpolation or by a rejected
trial.  The retained failure is preserved rather than repaired by relaxing its
`1 < S/f` raw-optical support.

Source inspection identifies a usable physical common-node equation but not a
drop-in interior-clock continuation.  `snow_litter_contact_equilibrium` in
`crates/openwepp-hillslope-orchestrator/src/native_ground.rs:655` uses
`joint_h = H_litter + H_snow` and, in order, handles: negative joint enthalpy
with surviving cold ice; partial melt at `0 <= joint_h < LF*(litter_liquid +
snow_ice)`; and exhaustion otherwise.  `consume_snow_contact`
(`native_ground.rs:1550`) reconstructs signed snow cold content, checks litter
capacity before the exhausted branch, pairs contact energy as
`LF*snow - snow_h`, and rejects surviving ice without state mutation.  This is
the correct receiver accounting target; it also proves that a bare remainder
is permitted only after the exhausted outcome.

However, that entry point accepts an unopened, fresh **full 1800-s** cover
clock and then runs a full bare request.  It cannot be substituted at an
interior elapsed event without duplicating/skipping elapsed support or changing
right-endpoint receipt timing.  The separate resolved collapse solver is
explicitly inapplicable: `resolved/solver.rs:1471` rejects nonzero initial snow
enthalpy.  The minimum continuation therefore needs a source-backed
one-sided-at-threshold localization plus an interior remainder handoff; neither
raw-optics support nor the existing collapsed path may be extended as a
shortcut.

Remaining independent obligation: implement the frozen locator against the
input-derived 10-s and 3-s carries, reconstruct event litter `M/W/I/H/T` and
capacity from those carries, then evaluate the above common-node equation and
continue only if its physically selected result permits it.  Until that work
is complete, clock 52--95 and two-day reconstruction remain **HOLD**.

Evidence inputs:

- `docs/work-packages/20261217-native-snow-restart-001/artifacts/independent-audit/two-day-carried-reference-domain.json`
- frozen protocol and field lineage in this directory
- current source identity `510eb850d44e3694bed57118e6d108fea2239f74`
