# Independent correctness review

Reviewer: `/root/release_correctness` (Sol), independent of package authors
and design advisers. Scope: obligation matrix, current supported domain,
NG45--49 refreeze authority, V2/V3/V4 protocol constraints, watershed zero-ice
restriction, and pre-run refreeze input/protocol. Reviewed source:
`819d90cea291a38659eff50022deb0d0ca3eed24` plus the untracked package artifacts
present on 2026-12-23. Evidence class: **Static only**. No workflow or model run
was performed by this reviewer.

## Findings

### HIGH — stale canonical lifecycle text contradicts delivered NG45--49 implementation

`docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md` defines
the bounded common-node response and expressly requires snow-first melting,
litter-first freezing, cooling/refreezing as litter ice, no fabricated snow
history, and retained directional/owner operands (revision 45, especially lines
2565--2635). The same contract's Binding Exposure Index and gap register still
label the common-node implementation, trajectory, V4/restart and publication as
missing or awaiting prospective review (lines 3689--3698). That status was
superseded in fact by the independently accepted and published 96-clock
common-node/V4/restart delivery in
`docs/work-packages/20261218-native-snow-bare-return-001/package.md` at source
`2814d137098eb2bd513d458f475261aa1177b90e`.

This contradiction blocks a release qualification claim until the canonical
lifecycle/readiness text is reconciled to the delivered bounded evidence. The
fix must be lifecycle-only: it must not erase the still-missing surviving-snow
refreeze and broader-domain evidence or invent a physics gap from stale status.
Same-reviewer verification is pending.

### HIGH — watershed PASS is warm/zero-ice only

`crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:6808` rejects
nonzero `ifrost`, ground snow, litter ice, a missing warm-zero-ice witness, and
any soil ice at every retained hour before the native V4 watershed erosion
handoff. The qualified watershed package covers one bounded two-day liquid crop
event/control, not frozen or snow-covered PASS production.

The current matrix must keep three claims separate:

1. liquid V4 event/control through actual PASS, supervisor, routing and public
   outlet;
2. required dry/rainy/frozen/snow-covered/disappearance conditions through the
   standalone CLI and supervised hillslope worker; and
3. explicitly unsupported watershed snow/frost PASS breadth.

Original adoption F requires the condition matrix through both ordinary runners,
but does not establish an arbitrary Cartesian requirement that every condition
also produce watershed PASS. Guard rejection is valid unsupported-domain
behavior, never positive all-weather watershed qualification. If the package
chooses to claim frozen/snow PASS support, the current guard is an open
implementation/authority defect rather than existing coverage.

### MEDIUM — protocol labels alone overstate V2/V3/V4 breadth

`crates/openwepp-runner/src/hillslope/supplied_native.rs` statically constrains:

- V2 to lane 0, plant-free cold support and ten thermal/hydraulic layers
  (`SuppliedNativeGroundRunV2`, `validate_v2_header`);
- V3 to the closed managed annual vegetated route, singleton on its public wire,
  with no plant-free declaration or caller-owned root/LAI state; and
- V4 to exactly two lanes with one `0 -> 1` edge, per-lane V3 projections,
  matched day chronology, and bit-identical biological weather/PMET source
  across lanes (`validate_v4_header`).

Historical qualification is correspondingly bounded to modeled plant-free snow,
two snow-free wheat cases with externally supplied canopy and no C3 physiology,
and one frozen unequal-area two-OFE snow-free crop job. Wider dates/forcing,
snowy vegetation, `OPENWEPP_C3_WOODY_V1`, arbitrary topology, and unequal lane
weather are unsupported. They cannot be inferred from the version numbers.

### MEDIUM — every binding snow/remapping item needs ordinary-consumer evidence

`docs/work-packages/20261210-native-ground-default-adoption-001/package.md:181`
requires one/two-volume remapping, exact zero, small-positive storage,
accumulation, persistent/changing cover, unequal caloric laws, nonzero
unallocated heat at zero liquid, and actual snow-covered hydraulic transfers.
Component tests count only when mapped to the ordinary consumer with the
required operand ownership and reconstruction. Each unmapped item remains an
open qualification obligation. Full cover is not independently required by
that text and should not be demanded absent a separate applicability predicate.

## Pre-run refreeze case review

The retained qualified R9 96-clock output does not exercise common-node
refreeze. Its only common-node clock (ordinal 52, request interval 27) has zero
projection freeze, zero positive-duration common-node freeze, melts
`0.010287334257653328 kg m^-2`, exhausts snow, and ends with all-liquid litter.
It later freezes `0.1633847701748146 kg m^-2` of bare litter at ordinals 54 and
58, after snow is absent. That proves ordinary litter freezing but not the
ROADMAP-required surviving-common-node-ice/reverse-transfer branch.

Static inspection of
`artifacts/prepare-refreeze-v1.py`,
`inputs/refreeze-v1/input.json` (SHA-256
`685663645a80f6441a2d3c3b5422ef0da32109d1d3d4eea24bb192b6814d6959`),
`inputs/refreeze-v1/generation-manifest.json`, and `inputs/refreeze-v1/case.run`
found no input or provenance blocker. The generator binds the exact protected
source SHA-256, request interval 27, start/duration and clock 52, changes only
boundary temperature, longwave and the four shortwave components, preserves
humidity/rain/snow/terminal values, and records truthful modeled,
non-observational derived provenance. The 269 K material temperature is inside
revision 45's 265--320 K response domain. The run must still demonstrate actual
common-node entry; changing the complete interval may alter the resolved prefix,
and failure to enter is retained evidence rather than permission to retune.

### Corrected pre-run HOLD — freeze canonical owner-epoch reconstruction

The review initially demanded separate snow and litter energy balances during
the positive-duration common-node segment. That demand is **withdrawn as
contrary to revision 47**. The common-node segment has one canonical joint
surface-energy owner `H`; snow and litter retain material labels but do not own
separately partitioned enthalpy. Inferring a partition or continuous contact
term would create a second energy authority. `docs/ROADMAP.md:170`'s separate
cold two-volume remapping requirement is a distinct original-B spatial
remapping obligation, not the common-node's two material labels.

The corrected prospective refreeze audit must freeze exact output paths, signs,
identities, formulas and thresholds for the canonical epoch order:

- resolved prefix with separate snow, litter and ten soil energy owners;
- zero-duration contact projection with both exact energy identities, material
  checks and unchanged soil;
- exact merge into joint `H` at the projection timestamp;
- positive-duration joint energy closure from raw snow/litter SW, LW and
  sensible terms, directional vapor enthalpies and the paired top-soil face,
  with no common-contact, latent, melt, drainage or correction energy term;
- joint material-label closure with positive litter freeze, positive surviving
  snow and no phase-freeze credit to snow; freeze/melt remain internal to joint
  energy rather than external enthalpy receipts;
- canonical end-of-epoch owner transfer/retirement, soil joins, and optional
  bare owner only if snow actually reaches zero; and
- the applicable piecewise mass/energy/time limits plus existing scale-aware
  daily/trajectory predicates.

The independent audit implementation may follow a run, but the corrected
formulas, field roles and thresholds must precede the required qualification
reproduction. The already-dispatched first run began before this review HOLD
was read and is therefore diagnostic/nonqualifying; it may localize behavior
but cannot be retroactively promoted to formal independent acceptance. An
unchanged-input reproduction after the corrected protocol is frozen does not
constitute post-result forcing retuning.

## Residual risk and missing evidence

- No current-source CLI, worker, restart, rollback/retry, protected workflow,
  refreeze case, independent reconstruction, or remote reproduction result was
  reviewed here; all remain execution evidence obligations.
- The new refreeze positive case must run through both CLI and supervised worker
  and receive the added-case restart/failure/retry coverage declared in
  `package.md`.
- The old 2026-12-08 proposed C3/1-,10-,19-OFE/branching-watershed matrix is not
  current acceptance authority. Later owner recovery direction binds the crop
  V2/V3/V4 path and preserves C3 exclusions. It is background gap provenance,
  not a basis for arbitrary Cartesian expansion.

## Interim verdict

**HOLD.** The initial matrix is directionally sound and the refreeze input is
statically suitable, but formal refreeze qualification requires a prospectively
frozen canonical owner-epoch audit and unchanged-input reproduction. Separate
cold two-volume spatial remapping remains its own original-B obligation. Final
approval also requires canonical NG45--49 lifecycle reconciliation and the
missing executed/reconstructed evidence above. No production or science defect
is inferred solely from the stale lifecycle prose.

## Same-reviewer fix verification — H1 lifecycle reconciliation

Evidence class: **Static only**. Reviewed the exact current diff in
`SC-NATIVEGROUND-001.md` against the published snow/bare-return, vegetated,
connected and watershed records. No command below is a workflow execution.

**H1 resolved.** The revised Binding Exposure Index and gap register now state
the bounded fact proved by source
`2814d137098eb2bd513d458f475261aa1177b90e`: the modeled 96-clock common-node
trajectory, V4 publication and committed-day restart were implemented,
qualified by both independent reviewers, requalified at exact commit with
3,105/3,105 tests passing, and published. The correction retains general
refreeze, cold spatial two-volume remapping, wider forcing/cover, C3,
calibration, deployment proof and default activation as unqualified. It does
not alter an equation, guard, tolerance, receipt grammar, physical domain or
default. `SC-NATIVEPARAM-001` revision 28 independently confirms that the cited
watershed handoff is bounded to snow/ice-free days with a retained warm/zero-ice
witness, so the new prose does not overstate frozen/snow watershed support.

The historical BEI identifier still contains `UNRESOLVED`, but changing a
stable identifier is neither necessary nor desirable for this lifecycle-only
correction. The dated inline evidence reconciliation provides adequate
provenance without a physics/version amendment. No blocker remains on H1.

## HIGH — frozen refreeze acceptance contradicts current V4 owner retirement

The newly frozen protocol in `package.md` requires, on one serialized
`common_node_v4` clock, `G.freeze > 0`, `p.I > 0`, and `p.S > 0`
(`package.md:301-307`). This cannot be admitted by the current revision-47 V4
schema. `SC-NATIVEGROUND-001.md:2899-2901` requires exactly two ownership
transfers for every common-node clock, merge before retirement, and states that
no joint owner may survive a clock or day. Lines 2917-2927 require exact snow
exhaustion at the admitted retirement event. The production validator at
`crates/openwepp-hillslope-orchestrator/src/native_energy_v4.rs:627-635`
likewise checks `post.snow_ice_kg_m2 == 0` before emitting `retire_joint`.

`docs/ROADMAP.md:171-174` requires surviving common-node **ice** and reverse
transfer; it does not require snow to survive the clock boundary. Revision 45
does describe refreezing while snow survives during the common-node evolution,
but revision 47's current publication representation requires that the
serialized positive-duration segment subsequently reach `S=0` and retire
within that same clock. Event-entry snow can prove that freezing occurred under
snow; `post.S > 0` instead asks for a persistent joint owner that current
authority expressly forbids.

Therefore the unchanged 269 K case cannot qualify under the frozen predicate
and current V4 publication contract. Treating its `NG-E-003 resolved litter
phase` failure as a bounded solver defect and merely extending the solver until
the cold clock completes would silently widen owner lifetime, checkpoint and
publication semantics. That is not authorized by this package's no-new-physics,
no-new-binding scope. Either an independently authorized schema/owner-lifetime
change or a separately prospectively justified case within current retirement
authority would be required. This review does not authorize or design either.

The first diagnostic failure remains valid retained evidence. The frozen input
must remain immutable; it is not eligible for formal unchanged-input
qualification merely because a source correction makes the solver run.

## Updated interim verdict

**HOLD.** H1 is verified fixed. The refreeze qualification is now blocked
earlier by an explicit predicate/schema contradiction, independently of the
diagnostic `NG-E-003` failure. No corrected-candidate refreeze execution can
clear this hold without prospective authority consistent with revision 47 or a
separately authorized acceptance case. All previously listed worker, restart,
rollback, reconstruction and broader-domain evidence remains pending.
