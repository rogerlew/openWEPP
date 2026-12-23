# Independent correctness review — pre-publication rebind

Reviewer: `/root/correctness_review`, returning independent correctness reviewer.
Scope: exact frozen source qualification, candidate original-workflow execution,
and suitability for the owner's authorized fast-forward publication. This is not
a package-completion or remote-reproduction verdict.

Evidence class: **Static:** source/policy diff and retained primary execution
artifacts. **Ran:** lightweight `git` identity/history/diff queries, `find`,
`cmp`, `jq`, `rg`, `sed`, `tail` and SHA-256 calculation over existing evidence.
I did not run builds, tests, workflows, fetch or push.

Reviewed identity:

- candidate: `b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`
- candidate is clean and detached at the review cut
- current local `origin/main` and retained fresh-fetch record:
  `7e59ce7d4b24d8911acd7490fbdf3e148e129166`
- `origin/main` is an ancestor of the exact candidate; the four-commit chain has
  no merge commits
- base-to-candidate binary patch SHA-256:
  `b6e2ce25d2354f4d233ea8c01f4bf6a2eb23a4eb6a1212c591036403f2e9db7e`

## Findings

No publication-blocking correctness, authority, serialization or workflow
defect was found at the frozen candidate.

The chrono condition remains **owner-waived, not technically fixed**. The exact
source retains the single `RUSTSEC-2026-0543` ignore reviewed in waiver 03, with
no broader exception. Publication must not be described as removing chrono's
maintenance risk.

## Qualification evidence

`qualification-03` contains exactly 28 top-level gate receipts and every receipt
is zero, including cargo-deny. The dependency log reports `advisories ok, bans
ok, licenses ok, sources ok` under the owner-authorized single ignore.

The retained full-workspace run reports 3,226/3,226 passing across 225 binaries,
zero failures/errors, and 42 skips in 1602.415 seconds. The selected dependency
consumers report 611/611 passing with four skips; root dependency contracts
report 8/8; affected integration consumers report 78/78. Admission,
anti-evasion, auth11, assurance, constitutive/phase witnesses, strict lint,
format, doctests/docs, release-feature/default release builds and the remaining
declared checks all have zero receipts.

Before/after source identity, HEAD, index diff, source diff, untracked-input map
and qualification-driver SHA compare byte-for-byte equal. Both HEAD receipts and
the final build record bind
`b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`; the build record reports
`source_stable: true`.

The qualification build binds the same unchanged executable hashes previously
accepted for the maintenance candidate:

- `openwepp-cli-hill`:
  `1fa9f56c141c4e6ab19848637eadc65c37ac3cbd4d0049d5a8409610c59f04bc`
- `open_wepp_runner`:
  `3ae1186cc052aaa03cafbcb796f465cf13307d55c5c7927703db9e43ea988a25`
- `openwepp-cli-watershed`:
  `a6ae6575f58c3f1b97c7b0db80258eb16ef15037cac592ab4bd91fd677caa935`

## Candidate workflow and scientific evidence

The original qualified workflow driver ran against the frozen candidate. The
outer receipt is zero and all 14 top-level checks are zero: build/source
stability, two connected days, inventory build/runtime, late-failure behavior,
parser build/runtime, protected controls, receiver, restart, scientific
mutations and supervisor. Before/after source records compare equal.

The verified execution record binds the same candidate commit, the three binary
hashes above, 31 verified materialized inputs, 9,846 source files, 123 additional
source files, 63 workflow files and the previously reviewed driver SHA-256
`3b504293e1674d353dc8e99a441f4d0ab077b1a7593b7492fc5845ca720f8224`.

Primary scientific/runtime records show:

- six independent scientific mutation cases pass their expected detection
  predicates, with the authentic source case passing reconstruction and original
  inputs unchanged;
- receiver admission passes 39/39 cases, inventory negatives pass 16/16 and
  parser cases pass 25/25;
- restart preserves raw scientific bytes, decoded HBP scientific bits,
  committed prefix and creation custody, including missing-manifest and partial
  terminal-publication repair;
- protected evidence reports connected CLI/worker, fresh-process restart,
  reconstruction and retained controls passing;
- independent receiver reconstruction reports conservation `PASS` for both
  dates and the unchanged signed event-minus-control outlet delta
  `0.23568598088577514 m3`;
- public sediment readback matches event receipt egress to floating precision
  and preserves zero control sediment.

No production code, manifest, lockfile, test, science contract, fixture,
workflow input or scientific predicate changed between the previously accepted
candidate source and this waiver-only freeze. The new exact-head execution is
therefore consistent with, and does not relabel, the earlier local
candidate/fresh scientific reproduction.

## Publication and residual obligations

The retained pre-publication fetch records `origin/main` at
`7e59ce7d4b24d8911acd7490fbdf3e148e129166`, and that commit is an ancestor of
the exact candidate. Publication is suitable only as the authorized
fast-forward of `origin/main` to exact
`b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`; no amendment, merge commit,
different ref or additional source change is covered by this review. The remote
must be refreshed/rechecked immediately before the push and publication must
stop on divergence.

After publication, the required new remote checkout with independent LFS store,
empty target, matched Nix path, full original workflows and comparisons remains
a closure obligation. That run must bind the published remote commit and return
for terminal review. Until then, package completion remains pending; wider
release qualification and default activation are also outside this verdict.

## Verdict

**SUITABLE FOR THE AUTHORIZED EXACT FAST-FORWARD/PUSH**, conditional on the
immediate remote ancestry/identity recheck above. The frozen candidate has
campaign-strength passing qualification and authentic candidate workflow
evidence, and the sole former blocker is now within the owner's exact scoped
waiver. This verdict authorizes publication suitability only; it makes no
overall completion claim before remote-checkout reproduction and terminal
review.
