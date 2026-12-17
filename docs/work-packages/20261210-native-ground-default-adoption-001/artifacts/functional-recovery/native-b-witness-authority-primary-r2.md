Reviewer: native_recovery_correctness. Original same-reviewer fix verification.

Evidence class: **Static**. I reviewed the revised NativeParam revision-18 draft,
the canonical PC4 producer source, and the retained exporter source/JSON/log. I
did not run the exporter or review an implementation.

Verdict: **HOLD for one remaining sealed-result integrity correction.**

## Finding

1. **HIGH — The witness proves supplied T against Ta/e_a, but admission still
   does not bind supplied positive H to that same PC4 result.**

   The revised algorithm correctly replays the canonical dry bracket using the
   supplied T, detects earlier termination, and compares the exact final
   midpoint, width, residual, and counts. A caller can nevertheless pair a valid
   P/T/witness with altered or crossed `enthalpy_j_m2`; the draft only says to
   preserve H and not regenerate it. That would admit a payload that could not
   have been the sealed PC4 result whose witness was just verified.

   Add an explicit validation-only equality using the producer's exact binary64
   operation order:

   `sensible = 2106.0 * (temperature_k - 273.15)`

   `expected_h = mass_kg_m2 * sensible`

   Require supplied H to be bitwise equal to `expected_h`. Reject mismatch as
   `ExternalDryReceiptAdmission`; retain the original supplied H bits on success.
   State explicitly that the computed value is discarded after comparison and
   never replaces, regenerates, normalizes, or becomes the stored/credited H.
   Include a valid-witness/crossed-H negative and operation-order regression.

   This is consistent with PC4's “do not recreate H” receiver rule: validating a
   complete supplied sealed result is not inferring a missing H or replacing it.
   The later implementation should expose one meteorology-owned validation seam
   sharing PC4's canonical residual, dyadic-step, and enthalpy primitives; copying
   these equations into the runner would create a high-risk parallel algorithm.

## Same-reviewer fix verification

- **R1 count/width and evidence-overstatement finding: closed.** The witness now
  carries actual producer Ta/e_a. Admission evaluates both endpoints in canonical
  order, follows only the supplied-T dyadic path, rejects an earlier successful
  stop and stagnation, and requires exact terminal T/width/residual/counts. It
  neither searches for another root nor calls `produce`/`solve`. The draft now
  truthfully says numerical consistency does not authenticate an observation or
  source.
- **R1 zero-result custody finding: closed.** A present zero-mass receipt is a
  defined custody-only envelope, distinct from null, reproduced in the sink,
  excluded from positive-material/inventory/age behavior, and constrained to
  exact zero H with null T/witness. The required crossover/custody tests are named.
- Endpoint ordering, initial half-width, joint midpoint thresholds, units,
  positive/zero branch domains, complete caloric provenance, typed pre-mutation
  failure, and numerical/full-B/default HOLD posture remain consistent with PC4.

## Evidence limits

The exporter JSON contains 20 unique receipts, all marked P/H/T bit-identical;
their midpoint counts are 32 or 33 and `evaluations=midpoints+2`. Reviewed
artifact identities:

- exporter source:
  `d7824e6edc2005dfd9a3878c19305463a1ecd0c8f5757a1d36e77c416f6ca96d`
- exporter JSON:
  `ef8e24e23c2e091c9d14857d5777f0ad45982e185242978fac750bcafeec594c`
- retained log:
  `75eb709b01cee3bb69c41ce0aabc385b747f90ae2dcf79376788aac272b6d10c`

The retained log contains only the pinned-shell banner, not the command or JSON
output, so I make no independent execution claim. The JSON/source are useful
static recovery evidence, not implementation, trajectory, or qualification.
