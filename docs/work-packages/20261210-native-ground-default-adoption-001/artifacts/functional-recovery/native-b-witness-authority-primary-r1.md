Reviewer: native_recovery_correctness. Original primary authority response.

Evidence class: **Static**. I reviewed only the NativeParam revision-18 and
registry-index draft against PrecipCaloric revision 4 and the canonical Rust
bisection. I did not execute the producer or review implementation/default
adoption.

Verdict: **HOLD pending two bounded authority corrections.**

## Findings

1. **HIGH — The stated midpoint witness admission accepts impossible canonical
   bisection metadata and overstates what the unauthenticated wire proves.**

   NativeParam revision 18 permits `1..40` midpoint evaluations with
   `evaluations == 2 + midpoint_evaluations`, any finite positive half-width
   `<=5e-9 K`, and residual `<=1e-12 kg m^-3`. The canonical dry bracket is
   `[250,273.15] K`; its pre-update accepted half-width on midpoint `n` is the
   repeatedly bisected bracket width divided by four. It cannot reach `5e-9 K`
   at midpoint 1: absent floating roundoff, it is `23.15 / 2^(n+1)` and first
   crosses the threshold at `n=32`. The proposed grammar would therefore accept
   an impossible witness such as `{evaluations:3, midpoint_evaluations:1,
   half_width_k:1e-12, absolute_residual_kg_m3:0}`.

   More fundamentally, the PC4 result does not retain the producer's actual
   `T_a` or `e_a`; its provenance retains convention/method/reference/source/
   support/units, not those numerical operands. A receiver that is forbidden to
   invoke the producer cannot verify that an endpoint residual was exactly zero
   or that the supplied midpoint residual belongs to the supplied T. It can
   validate closed shape, branch/count consistency, plausible canonical width,
   thresholds, and bit-preservation of the supplied witness, but it cannot prove
   producer execution from those fields. No cryptographic authentication is
   required by this finding; the authority must simply match its claim to the
   deliberately supplied provenance model.

   Required correction: constrain the dry midpoint count/half-width relationship
   to values possible under the fixed PC4 bracket (including an explicit
   roundoff-safe rule), retain exact `evaluations=2+midpoints`, and choose one
   truthful custody posture:

   - call this a structurally validated, bit-preserved supplied witness and
     remove the assertion that guessed diagnostics cannot satisfy admission; or
   - carry the immutable numerical producer inputs needed for an independent
     residual check, without regenerating H or selecting another solver.

   Tests must include the impossible low-count/small-width combination and a
   count/width mismatch, not only count-total and threshold failures.

2. **HIGH — Zero-result custody is contradictory at the clock/sink boundary.**

   The revised `DrySnowReceipt` grammar admits a non-null mass-zero envelope with
   null temperature and witness, while the revision also says zero mass “creates
   no endpoint material event” and that the sink reproduces the same complete
   receipt grammar. `Clock.right_endpoint_dry_snow` and
   `Clock.endpoint_receipt` use presence to identify the endpoint receipt/event;
   the draft does not say whether a zero producer result remains present as a
   custody-only receipt or is represented by `null`. Those choices lead to
   different identity, replay, arrival, and sink-publication behavior.

   Required correction: define one exact mapping. Prefer either (a) zero result
   maps to null input/output endpoint receipt and cannot mint an endpoint receipt
   ID, or (b) a closed custody-only zero envelope remains present but is explicitly
   excluded from material-arrival/inventory semantics and is reproduced with a
   defined identity. Add positive-to-zero, zero-to-positive, omitted/extra sink
   envelope, and zero replay tests. Preserve the correct PC4 facts: H is exactly
   zero, temperature and witness are absent, and no positive inventory is
   created.

## Verified consistency and limits

- Positive dry-snow temperature domain `[250,273.15] K`, two endpoint
  evaluations, zero midpoint evaluations, zero endpoint residual, and initial
  half-width `(273.15-250)/2 K` match the canonical producer.
- Midpoint evaluation totals, maximum 40 midpoints, joint half-width/residual
  bounds, units, and zero-mass absence of temperature/convergence match PC4.
- The draft correctly preserves supplied P/H/T, forbids receiver-side H
  regeneration and producer invocation, retains complete caloric provenance,
  uses typed pre-mutation rejection, and keeps numerical/full-B/default
  qualification on HOLD.
- The registry correctly marks the revision pending dual review. No unrelated
  cold optics or accepted physics were reopened.

This review does not accept implementation, numerical behavior, a trajectory,
full B, or default adoption.
