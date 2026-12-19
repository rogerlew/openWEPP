# Continuation 2 — lint correction QA review

Reviewer: `/root/qa`, same independent QA reviewer. Scope: the mechanical
lint correction from prior final tree
`3a50330f93f54aef7ed330a0bf325e9da5ba3b34`, as retained in
`artifacts/continuation-2/lint-r1/source-from-prior-final.diff`. This review
does not revisit scientific design or change the package HOLD.

**Static:** inspected the complete retained incremental diff and current
affected Rust surfaces. **Ran evidence inspected:** retained `clippy-r6` exit
0, fmt exit 0, common-node focused exit 0 (23 tests), warm focused exit 0 and
reader focused exit 0. I did not run a new command.

## Findings

1. **High — open correction: the raw-basis admission refactor changed a
production identity predicate without authority.** In the retained diff,
`raw_optics.rs:235-237` replaced `support_min_kg_m2 == 0.` with
`support_min_kg_m2.to_bits() == 0_f64.to_bits()`. That rejects `-0.0`, whereas
the prior predicate admitted both zeros. The embedded asset happens to supply
`+0.0`, but that fact does not authorize a generic change to production
admission semantics solely to silence a lint. Restore the prior equality with
a narrow, documented `clippy::float_cmp` allowance (or supply explicit
authority and tests for the changed identity), then rerun the raw-basis
authentication and strict-Clippy evidence. This finding is the only reopened
portion of the bounded lint review.

- The semantic edits preserve the prior guards: `rain.is_none_or(...)` is the
  same none-or-zero-receipt predicate; `2..=4` is equivalent to the former
  explicit version set; inclusive support ranges retain the same endpoints;
  and the renamed common-node surface variables remain mapped to the same
  rates and integrals.
- Exact-custody comparisons need separate treatment by boundary. The
  localization endpoint and V3 identity use `to_bits()` for a stated canonical
  binary64 identity, while V4 *test-only* zeros now distinguish `+0.0` from
  `-0.0`; those do not justify changing raw-basis production admission.
- The new lint allowances are narrow and justified at the local function/type
  boundary. They retain cohesive fail-closed checkpoint, V4 grammar and RK
  transactions instead of obscuring them behind broad module-level waivers or
  control-flow rewrites. No test was disabled, filtered, or weakened in the
  retained diff.

## Non-blocking follow-up

- Preserve the localized allowance comments if these large custody functions
  are later decomposed; a successor can remove each allowance only alongside a
  behavior-preserving split and its corresponding tests.

## Bounded verdict

**HOLD pending fix verification of finding 1.** All other inspected mechanical
lint portions remain acceptable. The scientific HOLD, broader
terminal/regression requirements, and final package acceptance remain separate
and unchanged.

## Same-reviewer fix verification

**Static:** `raw_optics.rs:191-205,235-237` now restores the prior `== 0.` /
`== 1.` support identity predicate. The localized `clippy::float_cmp`
allowance documents that this is discrete asset classification; it does not
alter the admissible `-0.0` behavior. No other production comparison was
changed by this correction.

**Ran evidence inspected:** retained `lint-r1/clippy-r7.exit` is 0,
`fmt-r6.exit` is 0, and the raw-basis authentication test receipt
`raw-optics.exit` is 0.

**Verified — finding 1 fixed. Bounded verdict: PASS.** This restores the
original admission semantics while retaining the lint correction. The
scientific/package HOLD remains unchanged.
