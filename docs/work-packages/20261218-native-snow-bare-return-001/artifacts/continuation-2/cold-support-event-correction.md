# Soil-event correction to the fixed-mass support proposal

Author: `/root/cold_support_design`; root persists the proposed correction and
explicit warm-branch adaptation. Static only: no trajectory or tests run.
The original proposal remains unchanged. Canonical amendment and same-reviewer
verification are required before implementation.

## Applicability and exact-boundary direction

The new frozen-litter support requires its existing free-capacity, fixed-mass,
zero-vapor predicates and fixed-water warm/all-liquid soil. Starts with any cold
or ice-bearing **soil layer** are outside this new support; frozen litter itself
is its intended domain. Preserve the existing active-cold route and make no new
stability claim for it. Preserve the warm active-vapor hard guard unchanged.

Evaluate canonical physical rates before selection. Soil strictly above Tf and
without ice satisfies warm-soil applicability. At exactly Tf, use canonical
outgoing direction from the right-hand trial and physical face divergence:
negative soil enthalpy tendency selects departure into cold soil; positive
selects warm; zero leaves the boundary inactive for that elementary piece.
No modified conductivity or inferred derivative is introduced.

For frozen litter, a soil Tf start with outgoing cooling excludes the new
support and follows the existing canonical cold-soil method/responses. Do not
repeatedly localize a zero-time event or reject the new warm-soil certificate.
For selected warm litter, preserve its existing selected-envelope response:
NumericalSupportLimited under shared rejection/minimum-progress rules, with
atomic NG-E-004 if no admissible support exists. No zero-time event loop,
conduction-only fallthrough or new hard guard. This supplies no positive-duration
warm-litter/cold-soil permission. Refresh selection at every elementary start.

## Shared complete-piece and event-prefix certificate

This correction explicitly applies to BOTH selected wet thermal branches.
Complete pieces remain in their selected litter/soil branches throughout the
support. Fixed-mass Euler enthalpy is affine in elapsed time; selected fixed-phase
caloric maps are affine too. Use the existing complete-piece endpoint humidity,
temperature and soil-phase certificates.

A frozen-litter crossing has H_l,start<0 and H_l,end>=0. A warm-litter crossing
has g_l,start>0 and g_l,end<=0, where g_l=H_l-Lf*M_l. A warm-soil Tf crossing
has T_i,start>Tf and T_i,end<=Tf, for every layer. Equality retains canonical
boundary/event direction. Invalid/nonfinite arithmetic keeps its hard response.
Either kind is provisional physical event evidence, not ordinary completion and
not automatic support rejection. Preserve all competing crossings.

For CERTIFICATION ONLY write H_a(t)=H_a,start+t*F_a using the canonical
immutable elementary-start enthalpy rate. Frozen litter reaches its boundary at
H_l=0; warm litter at H_l=Lf*M_l; warm soil at H_i=Lf*M_i. Let tau be the
earliest positive intersection on this elementary affine path, or the full
support if none exists. These intersections delimit the certificate only: they
never replace fine-trajectory localization or establish a committed event time.

Evaluate the selected litter caloric map at the start and tau. Its temperature
extrema supply Tmin/Tmax. Frozen support requires 250 K<=Tmin<=Tmax<=Tf and

    a*qs_i(Tmax,P) <= q_air <= qs_i(Tmin,P).

Warm support requires Tf<=Tmin<=Tmax<=320 K and

    a*qs_l(Tmax,P) <= q_air <= qs_l(Tmin,P).

Check every soil layer's warm/all-liquid bounds over that same prefix. Its
affine enthalpy/temperature makes prefix endpoints sufficient. If soil crosses
first, use the litter's actual prefix temperature, not an artificial Tf. If
litter crosses first, certify soil only through that boundary. Simultaneous
candidates retain all constraints. This truncates the CERTIFICATION DOMAIN,
never the trajectory, candidate state or receipts; no clipping, projection or
partial-step admission is introduced.

## Fine-event ownership, replay and subsequent branches

Apply the support ceiling and complete/prefix certificate to every coarse piece,
each sequential fine half and localization replay. A coarse crossing establishes
only estimator feasibility; fine trajectories alone own physical event identities
and times, including either half. Localize their earliest competing crossings
under existing bracket, iteration, grouping and priority rules. Recompute coarse
and both fine paths from the immutable start before LTE and closure; recompute
certificates rather than reuse candidate prefixes.

A genuinely crossed soil endpoint may survive as provisional evidence and,
after canonical localization/full admission, as the actual adjacent-phase fine
endpoint within the existing time bracket. Never project T_i to Tf or H_i to
Lf*M_i, clip phase, omit receipts or add time allowance. The fixed-branch
monotonicity proof covers the certified prefix, not the adjacent-phase bridge.

After the admitted event, select from the actual committed state. For frozen
litter, soil below Tf or at Tf with outgoing cooling excludes new support and
uses its existing canonical physical-state method. For warm litter, departure
outside its supported soil envelope retains the selected-envelope failure
response above. No new frozen-soil completion permission. Do not mint another
zero-time event; rearm after strict interior as already contracted.

Finite failed humidity or NON-EVENT envelope certificates remain shared
halve/replay support rejections. A genuine soil Tf crossing is not itself such
a failure. A failed certificate on a selected prefix must never deselect support
or admit weaker support. Existing hard arithmetic, inversion, conservation,
capacity, ownership and minimum-progress responses remain binding.

## Owner-handoff correction

At exact S=0 retire the JOINT owner INTO ordinary litter, initializing/continuing
H_litter := H_joint, with canonical material labels and unchanged soil. This
zero-duration ownership handoff is not external energy or repeated latent/cold
transfer. Telescope exact joins and explicit ownership transformations across
pre-contact, joint and ordinary-litter epochs against uncancelled external and
paired-face operands. Never infer continuous snow–litter contact heat from a
closure residual.

## Additional vectors required

- Top and deeper soil Tf crossings retain event evidence and localize without
  halving indefinitely toward the boundary.
- Soil-first prefix with litter strictly in its branch: full-duration envelope
  fails while the actual event prefix passes; a failing prefix still halves,
  without fallback. Include cold and warm counterparts where physically reachable.
- Litter first, soil first, distinct soil times and simultaneous litter/soil or
  soil/soil events; both fine halves; coarse never owns committed event time.
- Soil Tf starts with negative/positive/zero tendency; frozen-litter cooling
  excludes new support, warming selects, zero is inactive, next start refreshes.
  Warm-litter cooling keeps bounded selected-envelope failure with no zero-time
  loop or weaker admission. Use appropriate controller seams for boundary logic.
- Actual adjacent endpoint/receipts, no projection/skipped remainder, subsequent
  physical regime selection with unchanged guards and no frozen-soil claim.
- Joint-to-litter handoff direction, exact joins, zero duration, no repeated
  energy transfer and independent epoch telescoping.

Adviser assessment: there is no scientific objection to sharing the prefix
certificate; both branches have fixed mass, affine caloric maps and constant
conductivities before their first physical boundary. This warm adaptation is an
explicit additional amendment for independent review, not implicit inheritance.
