# Lifecycle reconciliation QA custody audit — 2026-12-02

Reviewer: `lifecycle_qa` (independent QA/evidence scope).

Evidence class: **Static plus inspection of retained Ran evidence.** No simulator,
test workflow, output reconstruction, Nix shell, or mutable build command was
executed by this reviewer.

## Read-only commands actually run

All commands used `workdir=/workdir/openWEPP-ecohydrology-reset`.

```text
git rev-parse HEAD
git diff --name-status 30de449e0f037a91b90ba9cd70baf77d4c57491d 7f3d7879322cb0d95edf32e269e95966190a0aca
sha256sum /workdir/.cache/openwepp/retained/frozen-compat-full-30de449e0f03/3b971039cdd27721d4d082c1fdd5e88768e69e5a136eef357953d15eb65bce1a-libtest
sha256sum /workdir/.cache/openwepp/retained/frozen-compat-final-prefix-30de449e0f03/956581eb91d9e1731a1ca210075a2bcdf57a40d6ad7222f3e071617ef262a5fd-libtest
```

Results:

- Head was `7f3d7879322cb0d95edf32e269e95966190a0aca` at inspection start.
- The exact `30de..7f3d` comparison contains 54 paths, all beneath this package's
  `artifacts/completion/` or `package.md`; it contains no production, contract,
  test, Cargo, or fixture path.
- Debug full-run libtest SHA-256 matched retained custody:
  `3b971039cdd27721d4d082c1fdd5e88768e69e5a136eef357953d15eb65bce1a`.
- Release-prefix libtest SHA-256 matched retained custody:
  `956581eb91d9e1731a1ca210075a2bcdf57a40d6ad7222f3e071617ef262a5fd`.

## Reusable evidence and limits

The full-workspace envelope/log identify source `30de449e0f037a91b90ba9cd70baf77d4c57491d`, the reset checkout, exit 0, and `2525 passed / 37 skipped`.
`frozen-startup-qa/compat-full-30de449e0-v1.json` retains independent raw-output
audit results for two separate 2,191-row one-OFE runs: custody and fixture hashes
match, closure maxima are `1.4210854715202004e-13` mm (compatibility) and
`1.3145040611561853e-13` mm (selected), and aggregate frozen storage is zero.
Its explicit limits exclude per-layer inference, mode parity, comparator evidence,
rerun evidence, and performance measurement.

`frozen-startup-qa/compat-final-prefix-cost-v1.json` retains an independent
prefix audit tied to the matching release binary and source. It supports only the
selected one-OFE 83-day prefix: 415 measured completed OFE-days after one warmup,
identical six output sets, CPU `176.49397590361446` us/day, wall
`245.786720819502..247.5471673421113` us/day, and RSS `35.78125` MiB. It excludes
full trajectory, campaign, cold, scaling, and release qualification.

Consequently, this evidence may be reused for unchanged `30de` physical execution
claims after source-equivalence review. It does not prove any later reconciliation
head was full-tested, nor does it clear lifecycle admission, dependency/lint, or
unqualified performance holds.
