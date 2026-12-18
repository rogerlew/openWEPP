# Final independent bounded correctness disposition

Reviewer: `/root/correctness`

Date: 2026-12-17

Static and Ran evidence are distinguished below. This disposition is limited to
the unchanged-May supplied job and the authority-declared actual-forcing,
`0<f<=0.1`, V1/V2 material-support rectangle.

## Findings

No blocking correctness or science-contract finding remains for the bounded
unchanged-May qualification.

## Static verification

- Final r2 source manifest SHA-256 is
  `1bc174fbe47c4ad7631b30a55aae263fc0752bf4372bf5de899ed36df0c91ce0`;
  source patch SHA-256 is
  `f572ffae826c790cb14faae3aec44b587ad528bef6f96ef23e1a0531f0818589`.
  It binds base `a38384255d825295a3778b6e24a69c7f882cd520`, index SHA-256
  `e46354b4ab4db47fb75a57f31694bb324eef5aab79fd12bd2befb430674c5d40`,
  and the authenticated V2 asset.
- Independently rehashed all changed production/authority paths represented in
  the r2 patch plus the V2 asset against the r2 manifest: zero mismatches.
- `terminal-test-fix/r9-r2-source-equivalence.json` SHA-256
  `4989bde58cbd4b6e425cce684a4106d410a1a2fd826a53bb0e53fbf8ff692661`
  shows the sole common-file change from release r9 is the independently
  reviewed `cfg(test)` terminal-clock arm correction. Production and authority
  bytes are unchanged, so the release-r9 May, retry, functional and compatibility
  executions apply to the r2 production source.
- Prior reviewer-owned dispositions close the canonical-Euler full48 reference
  custody, bare-half operands, signed receiver/scales, intensive age, NG43
  authoritative owner carry, V1/V2 actual-forcing numerical predicates,
  spectral refinement, publication arithmetic and raw-daily/phase validation.
  Earlier invalid or incomplete references remain diagnostic and are not used
  as acceptance evidence.
- The terminal public May day remains SHA-256
  `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`:
  V3, 48 clocks (34 cold, 14 phase), final snow
  `0.029421908169882743 kg m^-2` at
  `-1.465084826560739 J m^-2`, with combined residuals
  `-1.5928230956419043e-14 kg m^-2` and
  `5.496936239524075e-11 J m^-2`.
- The post-full `.gitattributes` delta is accepted. It adds only package-local
  `-whitespace` treatment for hash-bound `artifacts/**/*.patch`,
  `artifacts/**/*.log`, and the exact pre-edit
  `root-lint-fixes/ground-validators.before.rs`, following existing repository
  evidence conventions. It does not add a filter, transform production bytes,
  alter runtime/science behavior, or exempt source code generally. Its reviewed
  SHA-256 is
  `bb8b63361e1bf9fddaa77bb96ad4a349f2880fcb29d6634c344ed0c212501f06`.

## Ran evidence inspected

- `full-terminal-r2` executed exact argv
  `cargo nextest run --locked --workspace --profile full --status-level fail`
  through the pinned environment/heavy wrapper: **3,012 passed, zero failed,
  41 skipped**; 1,261.545 s test time and 1,298.475 s command wall time. Result
  SHA-256 is
  `f54b56f03beba977e82a1d357266d64ad7abaaaeb2febb122b9038d1d322339e`;
  log SHA-256 is
  `dafd727b2d9e8ece43a1212fe310b3458beaf62f3b9e5d62b694e5f9e6e36654`.
- JUnit SHA-256
  `85c3ccc0f148fcf2762ee90d2a165837ba236183f53ddee90c1d510af4749e02`
  reports 3,012 tests, zero failures/errors. The corrected frozen-May
  Direct/render/read/retry test passes in 439.176 s; the NG43 owner
  candidate/commit/retry witness passes in 0.477 s.
- Full r2 post-run verification reports no changed frozen source and unchanged
  HEAD/index.
- `quality-terminal-r2` passes workspace format, exact-argv strict
  workspace/all-target Clippy (`-D warnings`), and locked workspace doctests.
  Its result SHA-256 is
  `adad6491e7b377a89dfd2a367a578338eaa5198b963dd5fed1ba52d9d9a7d98d`.
- `metadata-terminal-r2` passes all nine diff/admission/anti-evasion/exposure/unit
  checks. Its result SHA-256 is
  `3630d044ceaa74d4c90734f06f9d971c6bd5f33e261b6a51032b68b75f1196f6`.
  Quality and metadata post-run receipts also report unchanged source/HEAD/index.
- Release r9 May, identical retry, R3/two-phase/recooling/supported-late
  controls, authentic exterior late-cover rollback control, and V1/dark-V2/
  daylight-V2 byte-identical goldens all pass on production bytes equivalent to
  r2.

## Residual risk and explicit holds

- This job retains snow at day end. It does not demonstrate disappearance and
  makes no generic depletion/exhaustion-handler claim.
- The independent V1 full-cover experiment remains FAIL. Qualification is only
  the declared `0<f<=0.1` actual-May forcing rectangle; no generic forcing,
  `f=1`, full-B, campaign/default-activation, watershed, or release claim follows.
- Ten inherited dependency/advisory failures remain visible and unwaived as
  adoption/release holds. They are not relabeled PASS by this bounded feature
  disposition.
- The superseded full-terminal-r1 result remains a retained failure
  (3,011 pass/one fail/41 skip); r2, not r1, supplies terminal correctness.

## Approval

**PASS — bounded unchanged-May qualification.** The reviewed increment is
eligible for the authorized scoped commit and push, provided the staged
production, authority, asset and test bytes match the r2 manifest plus the
reviewed `.gitattributes` and final package/roadmap disposition. This is not a
release or default-activation approval.
