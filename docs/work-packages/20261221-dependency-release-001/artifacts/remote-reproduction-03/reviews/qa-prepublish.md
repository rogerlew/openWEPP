# Independent pre-publication QA review — `b0e7cb817`

Reviewer: `/root/qa_review`, independent of the package author and
implementation writer. Scope: exact frozen source qualification, candidate
workflow evidence, and suitability for the owner's authorized fast-forward
publication. The separate remote-checkout reproduction remains a closure
obligation and is not claimed complete here.

**Static:** inspected qualification-03 commands/exits, JUnit summary, source
freeze records, cargo-deny result, selected consumer/root/authority logs, and
qualified workflow identity/check results under the durable waiver-03 root.
**Ran:** no build, test, workflow, fetch, or push by this reviewer; retained
records are producer evidence.

## Findings

No publication-blocking QA defect found for the reviewed frozen source.

The owner-approved exception remains scoped to `RUSTSEC-2026-0543`; fresh
qualification cargo-deny now reports advisories, bans, licenses, and sources
passing. It does not establish a maintained chrono replacement, broaden the
waiver, or imply default activation.

## Evidence verified

- Exact source is `b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`, clean at the
  review cut. All 28 qualification-03 exits are zero, including cargo-deny.
  Source identity before/after is byte-identical; HEAD, source, index,
  untracked-input, and driver freeze checks pass.
- Full regression reports 3,226 tests, zero failures/errors, 42 unchanged
  skips, in 1602.415 seconds. Strict workspace Clippy/format/doctests,
  admission, anti-evasion, auth11, assurance, release builds, and selected
  authority checks pass. Affected dependency consumers pass 611/611 (four
  documented skips); root compatibility passes 8/8; integration consumers
  pass 78/78.
- The durable candidate workflow binds the same source commit, reports stable
  source/three-binary identity and 31 verified inputs, and passes all 14
  top-level checks. Its scientific mutation report is PASS; its signed outlet
  response is PASS with delta `0.23568598088577514 m³`.

## Publication suitability verdict

**SUITABLE FOR THE AUTHORIZED FAST-FORWARD/PUSH**, conditional on refreshing
`origin/main` immediately before publication and confirming it remains
`7e59ce7d4b24d8911acd7490fbdf3e148e129166` (or an ancestor of the exact
candidate) with no remote divergence. Do not amend the reviewed source during
publication.

Overall package completion remains **PENDING** until the named new remote clone
with its own LFS store, empty target, and full workflow/comparison reproduction
passes and is bound to the published commit. Wider release qualification and
default activation remain separate.
