# Final independent correctness review — lower-litter Revision 57

**Evidence class: Static + Ran (independent primary-evidence review).**

## Findings

### HIGH — Original release acceptance remains HOLD

The frozen source correctly retains an unconditional typed public-custody hold
for the new private two-event litter phase result. Both unchanged ordinary
`refreeze-v1` executions fail on day 2, lane 1 with
`NG-E-003 resolved litter phase publication custody`: the standalone CLI exits
1 after 19.624895555 s wall / 19.586978 s user, and the supervised worker exits
1 after 19.616388074 s wall / 19.599322 s user. Input, binary, worker and
execution identities are unchanged. Both retain the same committed day-1 JSON
SHA-256 `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.

This is the required fail-closed publication seam, not ordinary refreeze
success. The failure alone does not establish an accepted exact-1800 endpoint,
common-node freezing/persistence, public dual-event history, restart custody,
or a complete day-2 result. It cannot be relabeled as release qualification.

### HIGH — Material B and F obligations remain unsupported

The terminal regression and protected evidence do not close:

- the original 1800-second physical exact-event witness;
- accepted common-node refreeze with required persistence/ownership evidence;
- public and restart representation of the upper/lower litter events;
- cold spatial two-volume remapping, general cover/remapping, and the remaining
  snow-covered hydraulic qualification; or
- frozen, snow-covered, and disappearance watershed PASS production and
  consumption. Current watershed evidence remains liquid/zero-ice only.

These are explicit `QUALIFICATION_MISSING, NON_PROMOTABLE` obligations in
`SC-NATIVEGROUND-001`; they are not arbitrary Cartesian-product demands and are
not covered by the private Revision-57 component reference.

### MEDIUM — Release-domain breadth remains bounded

Current evidence requalifies the established dry, modeled-snow, bounded wheat,
connected, and liquid-watershed controls. It does not establish wider altered
forcing/cover support or snowy vegetation. Existing C3 exclusions remain
binding and are not a defect. Legacy Direct must remain the default.

### Nonblocking — Runtime targets remain unestablished

The recorded 19.6-second refreeze executions are whole-run CLI/worker costs,
not completed-OFE-day kernel measurements. The carried 500/750/1500/2500
microsecond targets therefore remain unestablished. Owner direction makes
runtime nonblocking for this qualification cut, so this is a retained release
limit rather than a reason to weaken correctness or broaden the present fix.

## Source and reviewed scope

- Frozen commit: `7c3e8f398a093997d49b6a0e991973d93459a165`.
- Solver SHA-256:
  `d35cf9cb66c12a3e1459c826555ca74ac1cd7ebc639729cd3268f57b2d88cd7b`.
- The terminal source identity is byte-identical before/after qualification;
  HEAD is unchanged and the isolated worktree is clean.
- Revision 57 adds only the bounded private lower-litter plateau-to-cold
  continuation and its tests/lifecycle record. It uses the existing `Clock`,
  RK4 tableau, controller, rejection allocation and physical rates. No second
  production solver, fallback chain, public schema, default change, or
  substantial duplicated numerical implementation was introduced.
- `integrate_outcome` still calls `reject_publication()` before any public
  outcome, receipt, owner, cursor, restart or output mutation whenever the
  private phase chart is entered.

## Fixed findings verified

Same-reviewer source and focused-evidence review verified the prior fixes:

- lower-boundary detection uses caloric litter enthalpy, including the retained
  upper offset;
- the lower cold continuation owns the fixed `-Hphys_lower` offset without
  resetting or double-counting physical energy;
- warm, plateau and cold ledgers are disjoint and their complete sum, separate
  shortwave operands, ten soil owners, litter/snow mass and independent energy
  closures are validated;
- lower endpoint phase, one-sided rates, gross directions, age/frost identity,
  exact-end zero continuation and publication custody are checked;
- mutation negatives require the exact typed conservation failures rather than
  accepting any pre-existing error;
- the frozen independent reference bytes are SHA-256 checked before parsing;
  and
- lower-path snow/suspension/common/capacity/soil/clock guards preserve the
  immutable accepted prefix and existing shared rejection budget.

No new numerical, ownership, typed-error, serialization, or duplication defect
was found in the frozen increment.

## Primary terminal evidence

- `qualification-lower-phase-05`: all 30 selected commands exit 0. Full
  workspace nextest ran 3,238 tests, all passed, with 42 skipped in 1610.528
  test seconds. Strict lint, formatting, documentation, authority binding,
  units, anti-evasion, Auth11, constitutive, consumer, dependency, release-build
  and source/index/HEAD/untracked freeze checks pass. Before/after source
  identity JSON is byte-identical and both HEAD receipts name `7c3e8f398`.
- `protected-lower-phase-05`: all 14 commands exit 0. The independently checked
  execution record verifies 31 materialized inputs and all archived binary
  checksums. Connected CLI/worker/restart, protected bytes, liquid watershed
  event/control and outlet readback, receiver/parser/inventory negatives,
  scientific mutations, late failure and source/build stability pass within
  their recorded scopes.
- `runner-pairs-05`: PASS for dry, modeled snow, wheat-limited and
  wheat-sufficient cases. CLI/worker daily bytes and fresh-process restart bytes
  match; completed replay is rejected without mutation. The evidence binds
  release binaries `54c49e44...` and `d3f76ef5...` to commit `7c3e8f398`.
- `refreeze-v1-lower-cli` and `refreeze-v1-lower-worker`: both preserve frozen
  input SHA-256 `685663645a80f6441a2d3c3b5422ef0da32109d1d3d4eea24bb192b6814d6959`
  and fail only at the intended public-custody seam described above.

The retrospective behavioral RED remains truthfully retrospective. It is not a
numerical correctness blocker because canonical authority, the independently
executed two-arm reference, and the original actual-input failure predated the
implementation; it must not be rewritten as chronological test-first evidence.

## Original A–F disposition

- **A — bounded PASS, broader HOLD:** established V2 snow, V3 annual-crop and
  V4 connected ordinary paths and their negatives are current-source tested;
  wider forcing/cover qualification remains open.
- **B — HOLD:** the modeled accumulation/persistence/melt/bare-return cohort is
  protected, but ordinary refreeze, exact-1800/common-node proof, cold
  two-volume/remapping, general cover and remaining covered hydraulics are open.
- **C — bounded PASS, new history HOLD:** established restart/replay/rollback
  paths pass; public/restart custody for the new dual-event litter history is
  intentionally absent.
- **D — bounded PASS:** limited/sufficient annual-crop and plant-free controls
  pass. Snowy vegetation breadth is not established; explicit C3 exclusions
  remain preserved.
- **E — bounded PASS:** current connected CLI/worker/restart and rollback
  controls pass. This does not absorb missing B physics.
- **F — HOLD:** actual liquid/zero-ice PASS production, consumption, public
  outlet readback and failure controls pass. Frozen/snow/disappearance
  watershed cases remain unsupported, and native default activation is withheld.

## Residual risk, missing evidence, and feasible next action

The immediate feasible disposition is a recoverable HOLD, not another correction
inside this qualification ceiling. A successor package should first define and
review the public/restart dual-event phase-history representation, implement it
without replay or fallback, and rerun the unchanged ordinary refreeze case with
independent mass/energy/owner reconstruction and the original exact-1800 witness.
Cold two-volume/remapping and frozen watershed qualification remain separate
required work and must not be inferred from that successor.

There is no responsible path to complete those authority, schema,
implementation, independent-review and full-regression obligations within the
unchanged 05:57 UTC ceiling. Preserve the evidence, keep Legacy Direct as
default, do not publish, and do not narrow A–F to manufacture acceptance.

## Disposition

**The bounded private Revision-57 implementation and its current-source
regression/protected evidence are accepted with no new correctness blocker. The
original release-domain qualification is HOLD; publication and default
activation are not approved.**
