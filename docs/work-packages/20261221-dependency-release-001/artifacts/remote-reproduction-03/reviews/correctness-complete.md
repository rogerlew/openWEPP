# Independent correctness review — remote closure and package completion

Reviewer: `/root/correctness_review`, returning independent correctness reviewer.
Scope: publication, independent remote checkout, empty-target build, remote
workflow/comparison closure and overall disposition of the dependency package.
Wider release qualification and default activation are not in scope.

Evidence class: **Static:** published source/policy identity and retained primary
execution artifacts. **Ran:** lightweight `git` identity/status/config queries,
`find`, `cmp`, `jq`, `rg`, `sed`, `tail` and SHA-256 inspection over existing
evidence only. I did not rerun builds, tests, workflows, fetch, push or LFS
commands.

Reviewed source identity:

- published source: `b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`
- local reviewed checkout, local `origin/main`, `published-main.txt`, fresh
  remote checkout HEAD and fresh checkout `origin/main` all resolve to that
  exact commit
- the reviewed local checkout was clean at the frozen review cut and the remote
  checkout remains clean; subsequent local worktree additions observed while
  finalizing this review are confined to this package's finding disposition and
  copied qualification/reproduction/storage evidence, with no executable or
  build-input change
- dependency policy SHA-256 in both checkouts:
  `80c783a36ad8fbdaf9041d4c0dc7927e2dc9cfa064eb463a4a7d5216dd39a539`

## Findings

No correctness, authority, serialization, supply-chain-policy or reproduction
defect was found in the remote closure evidence.

The chrono chronology remains truthful: nine original findings were technically
resolved, while `RUSTSEC-2026-0543` is **owner-waived, not fixed**. The published
policy contains only that named ignore, and the remote cargo-deny run passes
advisories, bans, licenses and sources under that exact policy. Chrono remains an
accepted maintenance risk and must still be revisited on a qualified replacement
or graph change.

## Publication and independent checkout

The recorded publication command fetched `main`, verified the authorized base,
clean candidate and exact candidate HEAD, then pushed only
`HEAD:refs/heads/main`. `publication.exit` and `publication-push.exit` are zero;
the porcelain push records the fast-forward
`7e59ce7d4..b0e7cb817`, and the post-push remote query records exact published
main `b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`.

The closure checkout was created by an actual HTTPS shallow clone of published
`main`, not an alternate/worktree or local object reuse. Provenance and primary
receipts establish:

- exact remote HEAD and `origin/main` at the published commit;
- no `.git/objects/info/alternates`;
- checkout-owned LFS storage under its own `.git/lfs`;
- 111 materialized LFS entries and `Git LFS fsck OK`;
- clean detached source after materialization;
- remote clone outer exit 0.

The remote dependency check has exit 0 and reports `advisories ok, bans ok,
licenses ok, sources ok`. The MIT-0 unmatched-allowance warning is unchanged and
does not represent a failed license category.

## Empty-target build and binary/source binding

The remote build command requires the separate remote target not to exist,
requires no inherited Nix output library, changes into the HTTPS checkout,
checks exact source and clean status, and invokes the reviewed fresh-build
driver. Both outer build and release receipts are zero. Before/after source
identity records compare byte-for-byte equal and the final build record reports
the exact published commit with `source_stable: true`.

The fresh remote build reproduces all three candidate executables byte-for-byte:

- `openwepp-cli-hill`:
  `1fa9f56c141c4e6ab19848637eadc65c37ac3cbd4d0049d5a8409610c59f04bc`
- `open_wepp_runner`:
  `3ae1186cc052aaa03cafbcb796f465cf13307d55c5c7927703db9e43ea988a25`
- `openwepp-cli-watershed`:
  `a6ae6575f58c3f1b97c7b0db80258eb16ef15037cac592ab4bd91fd677caa935`

`remote-binary-identity.json` additionally asserts identical source/input/helper
maps and binds the exact dependency-policy hash. The cheap identity comparator
was rerun only after adding pre/post helper custody: its helper SHA-256 is stable
at `6c8f265d6350683ac9f157b68a67c0ffc4f800e3433302e00ba9b3763517f012`
and its initial/final JSON results compare byte-for-byte equal. The prior and
post-waiver executables are also byte-identical, consistent with the waiver being
policy-only.

## Remote workflows and scientific closure

The remote original-workflow run has outer exit 0 and all 14 top-level checks
pass: build/source stability, two connected days, inventory build/runtime, late
failure, parser build/runtime, protected controls, receiver, restart, scientific
mutations and supervisor. Before/after source records compare equal.

Its verified execution record binds the published commit, 31 materialized
inputs, 9,846 source files, 123 additional source files, 63 workflow files, the
same three binary hashes and the reviewed driver SHA-256
`3b504293e1674d353dc8e99a441f4d0ab077b1a7593b7492fc5845ca720f8224`.
The candidate and remote execution source/input/helper maps compare equal.

Primary remote scientific/runtime evidence establishes:

- 6/6 independent scientific mutations detect their named violations; the
  authentic source case passes independent reconstruction and originals remain
  unchanged;
- receiver admission passes 39/39, inventory negatives 16/16 and parser cases
  25/25;
- restart preserves raw scientific bytes, decoded HBP scientific bits,
  committed prefix and creation custody, including missing-manifest retry and
  partial terminal-publication repair;
- protected connected CLI/worker, fresh-process restart, reconstruction and
  retained controls pass;
- independent receiver reconstruction reports conservation `PASS` for both
  dates and the unchanged signed event-minus-control outlet response
  `0.23568598088577514 m3`;
- public sediment readback matches receipt egress to floating precision and
  preserves the zero control result.

The qualified and remote common-pair runs both report `PASS` with no errors;
their before/after source, output-hash and driver records compare equal.

## Independent comparison closure

All seven comparison receipts are zero and comparison inputs compare
byte-for-byte equal before/after.

- The retained old and fresh remote public comparisons each report `PASS`, no
  errors and 26 Parquet tables. Every table passes schema/metadata, ordered
  values/nulls, physical schema and compression checks. Both reconstruct the
  same signed outlet response `0.23568598088577514 m3`.
- The protected comparison reports `PASS` for all 20 enumerated daily artifacts.
  Both builds preserve whole-run reconstruction and lower-response behavior,
  and their build-input maps are equal.
- `same-path-check-v3` reports `PASS` with no errors. Four HBP artifacts each
  preserve two days, both candidate/remote event and control normalized hashes
  match, and every producer digest binds to the reproduced hill executable. The
  protocol masks only the previously authorized UTC/context/CRC-dependent bytes
  after independent header/context/footer validation.
- All nine negative structural challenges reject: different real producer,
  record count, whole-file CRC, payload, header CRC, missing manifest, manifest
  digest mismatch, path escape and unexpected absolute path.

These records close the post-publication obligation identified in the
pre-publication reviews; they do not merely reuse the earlier local fresh
checkout.

## Reused qualification and residual scope

The accepted exact-head `qualification-03` remains applicable: all 28 receipts
are zero, including cargo-deny under the owner waiver; full regression is
3,226/3,226 with zero failures/errors and 42 skips; dependency consumers are
611/611, root contracts 8/8 and affected integration consumers 78/78. All
source/HEAD/index/untracked/driver freezes passed. The remote source and binary
maps now independently bind that qualified source to published `main`.

Residual scope is explicit:

- chrono is still unmaintained and owner-waived, not repaired;
- the inherited workspace-wide Rust 1.85 inconsistency remains separate and was
  not created or resolved by this package;
- this package does not claim broader release qualification, deployment/default
  activation or scientific scope beyond the reused qualified workflows;
- the planned final evidence/package/roadmap/active-locator binding must remain
  documentation/evidence-only. It must preserve build-input/source maps and must
  publish without amending the reviewed executable source. Any executable,
  manifest, lock, policy, test, workflow-input or scientific-predicate change
  invalidates this completion verdict and requires renewed review.

## Verdict

**OVERALL DEPENDENCY PACKAGE COMPLETE, subject only to the final
documentation/evidence binding above.** The nine technical findings are closed,
the tenth risk is within the owner's exact named waiver, exact-head qualification
passes, the reviewed source is published, and an independent HTTPS/LFS checkout
with an empty target reproduces the binaries, workflows and scientific/public
comparisons. No correctness blocker remains within this package's amended
acceptance. This verdict does not authorize or claim wider release qualification
or default activation.
