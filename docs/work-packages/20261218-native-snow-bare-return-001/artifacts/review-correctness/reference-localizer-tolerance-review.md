# Correctness adjudication: independent event-localizer tolerances

Reviewer: `/root/correctness`. Scope is the frozen R9 independent-reference event localizer versus the canonical Rust native-ground localizer and SC-NATIVEGROUND-001 revision 45. No source or authority was edited.

Static: reviewed SC-NATIVEGROUND-001 lines 217-265 and 267-345, Rust `native_ground.rs:5226-5343`, and `artifacts/independent-audit/wet-bare-r9.source.py:381-485`.

## High — the reference adds an unauthorized event-coordinate energy predicate

The canonical contract localizes the immutable replay bracket to `hi-lo<=1e-6 s`, commits the admissible crossed endpoint on the adjacent phase, and explicitly states that `1e-6 s` permits **time uncertainty only**. It separately requires physical domain and owner/receipt closure. It does not require the committed event function `H` or `H-Lf*M` to have magnitude at most `1e-6 J m^-2`, and revision 45 expressly forbids exact-H projection.

R9 instead bisects to `1e-12 s` at `wet-bare-r9.source.py:401-417`, then uses `ETOL=1e-6` as an absolute event-function predicate for each grouped equilibrium constraint at lines 471-479. That latter check conflates the owner energy-closure tolerance with the phase-coordinate residual. It can reject a physically admissible one-sided event endpoint even when its time bracket, adjacent-phase state, chronology, LTE and independent owner closures satisfy the canonical contract.

The `1e-12 s` refinement is permissible only as an explicitly tightened reference/sensitivity parameter under SC line 263. It is not canonical method parity. Coupling that tighter endpoint to a frozen `1e-6 J` state-difference comparison can manufacture disagreement with Rust's authorized `1e-6 s` endpoint whenever the local H rate exceeds about 1 W m^-2; the contract provides no implication from the time bound to a `1e-6 J m^-2` phase-coordinate bound.

Required correction: for canonical method comparison, reproduce the Rust/SC `1e-6 s` stop and same high-side adjacent-phase endpoint operation. Remove the absolute phase-coordinate-as-energy admission predicate. Retain simultaneous event identity, priority and `<=1e-6 s` grouping; every actual domain guard, nonnegative/capacity constraint, full/two-half LTE, gross receipt comparison and owner mass/energy closure remains binding with unchanged tolerances. A `1e-12 s` result may remain as separately labeled sensitivity evidence, not as the admission oracle. Freeze the corrected reference/protocol prospectively before rerunning; do not tune it to an observed production delta.

Verdict: **HOLD the current R9/R11 event-endpoint comparison as canonical-equivalence evidence until this protocol mismatch is corrected and frozen.** This finding does not invalidate the already-reviewed R9 warm-controller equations or authorize any production tolerance change.

## Same-reviewer R12 fix verification

Static source reviewed: `artifacts/independent-audit/wet-bare-r12.source.py` SHA-256 `9a5fc3f0ec820c971b404bca96a9c01ae54b72ac3fc97c5b8492ae048396574c`.

R12 resolves the finding:

- event bisection stops when the immutable high/low time bracket is `<=1e-6 s` and retains the high-side adjacent-phase fine endpoint;
- the absolute `H`/`H-Lf*M` event-coordinate predicate was removed while the diagnostic residual remains reported;
- simultaneous identity/time grouping, capacity fail-closed behavior, full/two-half LTE, per-half closure and all physical state/receipt guards remain unchanged;
- the actual outer-stage rate and warm ceiling are refreshed before proposal, and the post-event proposal doubles from the accepted localized support, matching the canonical controller.

Ran: independently reran unchanged comparator SHA-256 `041b9f6fdd0116a747d9046dd60da6675904c5a66d50740df30ad875afc47264` against the retained R12 arms. It exited 0 with zero physical or protocol failures. Both arms have 44 rows, `cap_s=900`, distinct contact arms 10 and 3, and bind the R12 source hash. Retained arm/result hashes are:

- arm 10: `b4ece5f9c3dad2a18bb3c87b7ed7f9eca96009ac116a57de90fb6d8214eddfc8`;
- arm 3: `55c3cb4dcfa1c3cf0f7aa37ee09b3d1e0726223f57dba80fad6567b0f17d517c`;
- comparison: `a804ab5663a5e29a18d659d7ad6f26a491fed0ad27f9b3536ef14c0ed34103fd`.

Updated verdict: **R12 reference-localizer correction accepted.** R10/R11 wrong-cap runs remain invalid diagnostics. R12 arm agreement is independent-reference evidence only; the reported production R2 clock-52 delta remains a real FAIL to investigate, not authority for tolerance relaxation.
