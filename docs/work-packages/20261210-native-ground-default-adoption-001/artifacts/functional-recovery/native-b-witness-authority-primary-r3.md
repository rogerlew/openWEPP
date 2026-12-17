Reviewer: native_recovery_correctness. Original same-reviewer final authority
fix verification.

Evidence class: **Static**. I reviewed only the final NativeParam revision-18,
PrecipCaloric revision-5, and registry-index drafts. I did not review or run a
production adapter, exporter replay, trajectory, or default adoption.

## Findings

No blocking findings in this bounded authority scope.

## Same-reviewer fix verification

- **R2 positive-H integrity finding: closed.** NativeParam 18 now requires the
  exact producer operation order
  `sensible=2106.0*(T-273.15); comparison_H=P*sensible`, bitwise comparison
  against supplied H, typed mismatch rejection, disposal of the comparison
  value, and preservation of the original supplied H bits in the receiver and
  every transfer. PrecipCaloric 5 explicitly makes this a validation-only
  exception to the no-recomputation rule. It neither infers a missing H nor
  replaces, normalizes, credits, or stores the comparison value.
- The producer/native material distinction remains explicit: supplied source H
  uses PC5's unchanged 2106 J kg^-1 K^-1 law and is credited once; native snow's
  separate 2100 J kg^-1 K^-1 inverse remains downstream and unchanged.
- Witness checking remains a bounded verification of supplied T/Ta/e_a and
  metadata: canonical endpoint order, strict bracket signs, supplied-T-selected
  dyadic path, earliest-stop rejection, stagnation rejection, exact terminal
  midpoint/count/width/residual, and joint thresholds. It does not search for a
  candidate or invoke `produce`/`solve`.
- The verifier is assigned to the meteorology owner with shared canonical scalar
  operations. This closes the prospective duplicated-runner-physics risk at the
  authority level; implementation review must still confirm that the shared seam
  is actually used.
- Zero remains an exact custody-only envelope, distinct from null, reproduced in
  output, and excluded from positive material/store/age behavior.
- Required tests now include altered H with an otherwise valid witness and exact
  supplied-H bit preservation, in addition to witness, zero/null, replay, and
  crossover cases.
- PC5 changes receiver validation/custody only. It does not change producer
  residuals, bisection, caloric physics, thresholds, native conversion, or
  activation. Both contracts and the registry retain pending review and explicit
  numerical/full-B/default exclusions.

Reviewed identities:

- NativeParam 18:
  `a6a237dde3410c3e795744ee86784450096137728d31920a0cb6b733506089bb`
- PrecipCaloric 5:
  `e39e5cbd3055547a632c76533cbfd099ffad43daa566a3a9b09917f01395ea7d`
- science-contract index:
  `ac066429e6e05fc894c1ea103b97574f06a0bb069978b886214a77e290688c2e`

## Bounded verdict and residual risk

**PASS for the NP18/PC5 authority correction only.** Authority adoption still
depends on the required complementary review and A0 disposition. The forthcoming
implementation must demonstrate shared meteorology-owned validation, closed wire
parsing, typed failure/rollback, exact witness/H tests, and custody-preserving
publication. This PASS is not implementation, numerical, trajectory, full-B, or
default qualification. The separately corrected exporter/replay evidence was
still being regenerated and is not evidence for this verdict.
