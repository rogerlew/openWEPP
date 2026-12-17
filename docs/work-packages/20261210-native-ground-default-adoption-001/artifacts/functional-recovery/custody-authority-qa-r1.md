# NP17 / NG37 custody authority — secondary QA review r1

**Static review.** Reviewed only the new Revision 17/37 text against the
existing V2 wire/cover grammar and unchanged holds. No source edit, build, or
trajectory was run.

## Findings

No blocking authority or QA finding in this bounded prospective scope.

- NP17 makes `cover.sigma_topo_m` and its closed provenance required,
  finite, immutable run support; the prescribed 25 m control remains
  `ASSUMED_FOR_EXECUTION`, not an observation or calibration. It supplies a
  precise bare initialization and prohibits later reseeding.
- The `tile=0,provider=0` numeric slots are correctly run-local rather than
  parsed external identifiers: comparisons first bind the full immutable
  external `Binding`, preventing another run with equal slots from replaying.
- `48*d+k`, checked arithmetic, epoch-relative supports, UTC reconciliation,
  unique thermal/proposal IDs, and their disjointness from hourly request IDs
  close the identity/custody join across input, receipt, output, and cursor.
- NG37 imports those constraints without changing process equations or
  tolerances. Its daily fold states the right accounting boundary: global day
  endpoints once, detailed uncancelled operands once each, and no extra
  combined-contact scale.

## Non-blocking follow-up

Implementation evidence must cover the required NP17 negatives named in the
authority (nonnumeric external IDs, foreign equal slots, day-1 ordinal 48,
invalid/missing cover provenance, and wrong epoch geometry) before any V2
consumer qualification. That is a stated future requirement, not evidence now.

## Verdict

**Bounded prospective-authority QA PASS.** This preserves the unpromoted V2
status and all numerical/implementation, full-B, and default HOLDs.

## Same-review correction verification

**Static review.** The subsequent exact-text correction closes the primary
reviewer's identified ambiguities without expanding scope:

- NG37 now says combined residuals/scales are the independently reconstructed
  ground plus snow values: signed contact cancels in residuals, while both
  receiver-side absolute contact operands remain in the scale. It prohibits
  only a third synthetic contact term.
- NP17 now expressly limits non-25 m sigma values to schema/static-law
  authority and retains numerical/trajectory HOLD; the frozen first control is
  exactly 25 m.
- NP/NG review dates, NP's BEI description, and the revision-17 change-log
  entry agree with the prospective unpromoted scope.

Author-provided format and authority-suite anti-evasion logs report PASS. No
new blocking finding in this same-review correction scope; the bounded PASS
above remains unchanged.
