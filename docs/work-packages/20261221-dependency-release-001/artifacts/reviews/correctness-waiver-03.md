# Independent correctness review — owner waiver 03

Reviewer: `/root/correctness_review`, returning independent correctness reviewer.
Scope: the owner-authorized `RUSTSEC-2026-0543` policy amendment and its focused
pre-freeze evidence only. Full qualification, integration and remote-checkout
reproduction remain future evidence and are not accepted by this record.

Evidence class: **Static:** exact policy/package delta, prior ten-finding
disposition and retained focused logs. **Ran:** lightweight `git diff`,
`git diff --check`, `rg`, `find`, `jq`, `sha256sum` and text inspection only. I
did not rerun cargo-deny, builds, tests or workflows.

Reviewed identity:

- source base/HEAD: `c7903a692bcd4f1d1c2b19a61fde853ae3d9634e`
- `deny.toml` worktree patch SHA-256:
  `f81711c58e02d1e4751107c43246042aecb053e7756dbbd3c1e15c23d76bb57f`
- tracked worktree delta: `deny.toml` and this package's `package.md` only;
  package-local waiver evidence is untracked pending the clean freeze
- no delta from the reviewed HEAD in `Cargo.lock`, any Cargo manifest,
  production/test Rust, tools, fixtures, science contracts or workflow inputs

## Findings

No blocker or additional correctness defect was found in the scoped amendment.

The prior chrono finding is **WAIVED BY OWNER, NOT FIXED**. `chrono 0.4.44`
remains unmaintained and remains in the Arrow/Parquet graph. This review accepts
the owner's authority to supersede the original no-waiver package condition for
this one named advisory; it does not recategorize the underlying dependency or
erase the retained failed evidence.

## Policy and authority verification

The exact `deny.toml` change adds only:

```toml
# Owner-approved 2026-12-23: chrono is unmaintained and retained by Arrow/Parquet.
# Revisit on a qualified replacement or graph change; rationale and authority:
# docs/work-packages/20261221-dependency-release-001/package.md
ignore = ["RUSTSEC-2026-0543"]
```

It is located under `[advisories]`. `yanked = "deny"`, the license allow list,
wildcard ban, source restrictions, registry restriction and empty Git allow list
are unchanged. There is exactly one advisory ignore and no wildcard, crate-wide,
severity-wide or other blanket advisory exception. The obsolete paste exception
remains absent.

The amended package records the owner's exact direction, limits the waiver to
`RUSTSEC-2026-0543`, and explicitly preserves every other advisory, yanked,
license, source, science, review, workflow and reproduction requirement. It says
that chrono remains unmaintained, assigns removal/revisit custody when a
qualified replacement appears or the graph changes, and forbids rewriting the
prior blocked evidence as a pass. This is a legitimate scoped amendment of the
owner-controlled acceptance condition.

The retained finding disposition independently contains ten original findings:
nine `resolved-in-candidate-graph` and one chrono `BLOCKED`. Therefore the
amended statement “nine resolved, one owner-accepted” does not claim a tenth
technical correction and is consistent with the earlier evidence.

## Focused evidence verification

`artifacts/waiver-03` records:

- fresh advisory fetch exit 0;
- cargo-deny check exit 0;
- cargo-deny 0.19.6 under Rust/Cargo 1.95.0;
- advisory database commit
  `6c06395c4661f1b5e775137d274fe4a5b7bab578`;
- `advisories ok, bans ok, licenses ok, sources ok` under the single ignore.

The MIT-0 “license not encountered” message is a warning about an unmatched
allowance, not a new license finding; the license category passes. The focused
logs do not prove a clean committed source or terminal qualification and are not
represented as doing so.

## Residual risk and required terminal evidence

- Chrono's maintenance risk persists. The waiver transfers acceptance of that
  known supply-chain risk to the owner; it supplies no technical remediation.
- The exception must be reconsidered on any Arrow/Parquet/chrono graph change or
  when a qualified maintained replacement becomes available.
- The focused evidence does not include the future clean commit, full
  qualification, integration or remote-checkout workflow reproduction. Those
  results must return to the reviewers and must bind their exact source, policy,
  binaries and commands. A passing cargo-deny result must continue to be
  described as “passing under the owner-approved ignore,” not as chrono fixed.
- The inherited workspace-wide Rust 1.85 inconsistency remains separate and is
  unaffected by this waiver.

## Verdict

**ACCEPTED FOR CLEAN FREEZE.** The exception is exact, owner-authorized,
truthfully documented and non-blanket. It converts the one known chrono finding
from an unmet package condition to an explicitly accepted risk while leaving the
nine technical resolutions and every other policy gate intact. This verdict does
not yet approve merge or completion; those require the declared exact-head full
qualification and authorized remote-checkout reproduction.
