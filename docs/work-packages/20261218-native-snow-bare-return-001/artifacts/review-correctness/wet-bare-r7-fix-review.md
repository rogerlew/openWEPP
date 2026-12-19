# Correctness fix review: frozen wet-bare R7 independent reference

Reviewer: `/root/correctness` (same reviewer as the R5/R6 reference reviews)

Reviewed identities:

- `independent-audit/wet-bare-r7.source.py` SHA-256
  `0aab788e91132f1c3b5410476752b174b538f02ce1a164f8cb52a91f2e68db0e`
- `independent-audit/compare-wet-bare-r7.source.py` SHA-256
  `041b9f6fdd0116a747d9046dd60da6675904c5a66d50740df30ad875afc47264`

Scope: same-reviewer verification of only the remaining R6 findings: strict
CFL, localization support routing, fail-closed capacity, simultaneous
constraints, W/I phase evidence on every bare row, event-only trace comparison,
and the derived S0/no-replay witness. The previously withdrawn exact-root and
duplicated-face findings remain withdrawn.

## Findings

No remaining blocker was found in the bounded R7 reference/controller or
comparator implementation for this assigned scope.

The strict comparator result itself remains a physical **FAIL**, so this method
acceptance is not arm equivalence, production qualification or tolerance
relaxation.

## Verified corrections

- `checked_step` now rejects every `dt>fresh CFL` without the prior `1e-12 s`
  allowance (`wet-bare-r7.source.py:249-253`). Both fine halves and localization
  replays use that same check.
- CFL or own-phase support failure raised by a bisection replay is caught by the
  outer controller and routed through the shared halve/rejection/minimum-support
  path (`:359-365`). It is no longer reclassified as a hard generic failure.
- Because this actual-trajectory reference has no capacity-active regime, it
  fails closed on either a capacity start/contact or any capacity candidate
  (`:348-350`, `:368-373`). Both retained actual arms contain no capacity event,
  so the bounded exclusion is exercised as an unreachable guard rather than a
  hidden fallback.
- Any unsupported capacity candidate fails closed before commit. For supported
  equilibrium candidates within the event-time group, every grouped constraint
  is validated at the one committed crossed endpoint (`:368-398`). Both actual
  arms have neither a capacity event nor a multi-event simultaneous group.
- Each clock-level bare closure now independently reconstructs liquid and ice
  from gross directional vapor plus melt/freeze (`:272-280`, `:500-517`). Every
  one of the 44 rows in each retained arm has both phase residual fields; the
  maximum absolute residual is `5.551115123125783e-17 kg m^-2`.
- The comparator requires W/I phase closure for row-0 `bare_closure` and every
  later bare `closure` (`compare-wet-bare-r7.source.py:56-59`). It retains the
  unchanged `1e-9 kg m^-2` absolute phase bound.
- Trace comparison is now limited to binding localized-event cardinality,
  identity, simultaneous membership and `1e-6 s` event time (`:31-41`, `:64`).
  Dimensionless LTE and work-count diagnostics are retained in the raw results
  but are not misclassified as energy fields. State, receipt and closure
  mass/energy predicates remain unchanged.
- The next-clock witness is derived from an exact committed S0 state, exact
  absence in every later row and full 44-row completion, rather than a literal
  `history_replayed=false` assignment (`wet-bare-r7.source.py:518-529`). Both
  arms record `s0_committed=true`, `no_later_snow=true`, exact zero snow and
  `history_replayed=false`; comparator binds those witness objects.

## Static/Ran evidence and residual risk

- **Static:** inspected the exact frozen R7 sources and their R6 diffs, plus all
  44 rows in both retained outputs.
- **Ran by author:** syntax and focused synthetic tests were reported PASS; not
  rerun by this reviewer.
- **Ran by parent:** both arm processes exit 0 and complete clocks 52--95.
  Arm-10 output SHA-256 is
  `ab164bff82243bcd876e2a8b5ccf52672e095d14b2a4ccfad208cc05662fcbb8`;
  arm-3 is `d886c8c90c1e02542cbada22775c1b66acf551624f1aabb53fb22fc04f601c3b`.
- **Ran by this reviewer and independently retained by parent:** the frozen R7
  comparator exits 1. Retained comparison SHA-256 is
  `c36fc87bde58857e8dd0ad7a086c4d7240644031a6af2866a6f1273c77da8fed`.
  It reports 36 physical deltas and zero protocol failures. The first is clock
  89 (`rows[37]`) top-soil H delta `1.681540161371231e-4 J m^-2` against the
  unchanged `1e-6 J m^-2` bound.
- The failed physical comparison must be preserved and investigated; no R7
  source defect identified in this bounded review explains or waives it.
  Production carrier/V4, optical admission, restart and final dual review remain
  outside this acceptance.

## Verdict

**R7 bounded reference/controller and comparator implementation: ACCEPTED for
use as failed independent evidence. Arm equivalence: FAIL.** All assigned R6
implementation findings are closed without relaxing mass, energy or time
predicates. The R7 result cannot support production activation until the 36
physical differences are resolved under the unchanged protocol.
