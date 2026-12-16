Static/Ran — bounded checker-only review
Reviewer: `/root/a_science_review`
UTC: `2026-12-16T01:11:40Z`–`2026-12-16T01:13:25Z`
Source HEAD: `e4418297529203a1ac7443085ef63ce5b4c5830f`

Findings: none.

Fix verification:

- [reconstruct.py](</workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/reconstruct.py>) lines 362–396 binds versioned evidence to the expected 40-character source commit, exact raw sink SHA-256, complete sink identity, 24 ordered hours, and exact interval IDs.
- Positive rain without usable evidence raises `AuditUnavailable`; the CLI maps that condition to exit 2 at lines 407–420. Zero rain remains exact.
- The `8*n+32` allowance at lines 121–134 is conservative for the inspected source path: per accepted leaf it covers rate division and support multiplication, receipt-tree accumulation, event-tail support subtraction, and outer elapsed/remaining bookkeeping. `accepted_steps` counts committed elementary receipt leaves and excludes rejected proposal work. The gamma denominator is finite-guarded. I found no omitted arithmetic operation requiring a larger coefficient.
- The vapor diagnostic uses the exact `<= 1e-6 J/m²` guard present in `native_ground.rs:4808–4811`.
- Ran `.venv/bin/python .../reconstruct_selfcheck.py`: exit 0. It exercised the requested coherent rain mismatch, roundoff acceptance, missing evidence, source/hash/interval binding failures, and vapor values inside/outside the source bound.

Residual risk and missing evidence:

- Evidence remains manufactured. No actual native daily sink or accepted-piece sidecar exists yet, so this is not simulation/model acceptance.
- Future runtime evidence must establish that the sidecar producer records the final committed hourly `accepted_steps` and the exact published sink bytes/source commit.
- The self-check validates `AuditUnavailable` directly; a future CLI integration test should also assert process exit code 2.

Bounded static verdict: **PASS — no checker-scope blocker.**
