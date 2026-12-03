# QA binding review: RESIDUE v25 and SUBHYD alias units

**Reviewer:** secondary QA  
**Evidence class:** Static  
**Scope:** documentation binding correction only; no simulation, reconstruction, build, lint, schema, or gate command was run.

## Findings

### HIGH — `ksatrec` is mislabeled as days in the SUBHYD canonical/alias tables

- `docs/specifications/science-contracts/contracts/SC-SUBHYD-001.md:92,356` labels the triplet `ksatfac`, `ksatrec`, `lkeff` as `dimensionless`, `d`, `mm h^-1`.
- The governing soil-input authority explicitly classifies `ksatrec` as a dimensionless recovery-shape coefficient and says the historical `_per_day` implementation suffix performs no conversion: `SC-INFILE-SOIL-001.md:26,118,155,202,264`.
- The pinned baseline source uses `ksatrec` only as the denominator of `exp(1/ksatrec)` and `exp(sat_frac/ksatrec)` (`/workdir/wepp-forest_260430_baseline/src/infpar.for:615-647`, commit `dac3c950d8b16cc73774bf5ce2e7e11f80baac70`).  Since `sat_frac` and exponential arguments are dimensionless, this independently confirms the governing classification.
- Required disposition: correct only the two SUBHYD unit labels to dimensionless (preferably “dimensionless recovery-shape coefficient”); retain the symbol spelling, values, legacy suffixes, and all conversion behavior.  A day-valued reading is not supported.  This is a contract/alias repair, not authorization for numerical behavior change.

### PASS-WITH-NOTES — RESIDUE v25 repairs the previously insufficient generic binding mapping

- Reviewed source SHA-256: `75e12148c5b21298142ee8705ffad7e3061338cababb1013d05d9ceb54298354` for `SC-RESIDUE-001.md`.
- `OBL-RESIDUE-P-006` explicitly binds the PL17 selector/driver/modifier, decay, pool, annual-event, perennial-grazing, and typed-validation clauses; `INV-RESIDUE-009`/`019` are scoped rather than broadly waiving them (`SC-RESIDUE-001.md:320,374`).  Vector 20 supplies the matching retained-clause coverage (`:532-535`).
- `OBL-RESIDUE-P-007` explicitly requires `HillslopeProductionStateSymbol`/`HillslopeProductionFluxSymbol`, prohibits applicable raw `&str` accessors, and requires nominal plus failure vectors (`:321,375,536-562`).
- `OBL-RESIDUE-P-008` explicitly binds the `L/N/W` parallel recurrences and independent reconstruction of pre-state, loss, post-state, weighted `G`, cover, depth, frost, and erosion (`:322,376,539-592`).  Its BEI row retains `INV-RESIDUE-020` and correctly remains flagged (`:605`).
- The three BEI entries remain `unpromoted-binding` / `flagged-binding-addition`, with no unsupported implementation or lifecycle claim (`:603-605`).  This correctly replaces the earlier generic-ID acceptance; that earlier acceptance is superseded by this review.

## Non-blocking debt / follow-ups

- No evidence was supplied or executed here for contract schema/lint, reviewer adoption, A0, tests, or lifecycle/promotion gates.  Those remain separate final-cut conditions; this review neither clears them nor requests a simulator rerun.

## Verdict

**RESIDUE v25 bounded binding correction: GO** for the three repaired flagged exposure rows, limited to documentation-level binding exposure.  **Overall final reconciliation: HOLD** until the SUBHYD `ksatrec` unit repair is present and the owner records final applicable schema/adoption/gate dispositions.

## Terminal fix verification (2026-12-02)

**Evidence class:** Static + Ran (reused terminal record; QA did not execute commands).

- The SUBHYD correction is present at `SC-SUBHYD-001.md:92,356` and version 38: both `ksatfac` and `ksatrec` are dimensionless and `lkeff` remains `mm h^-1`.  This closes the HIGH finding above without a numerical, naming, suffix, conversion, runtime, or lifecycle change.  Current file SHA-256 is `cc9f1f519f4e16f7944531753e983f6afac52f780567b97430f787f2d172f642`.
- RESIDUE has retained the explicit P-006/P-007/P-008 obligations and mapped its three BEI rows to `maps-to-existing-INV` with review gate `none` (`SC-RESIDUE-001.md:320-322,374-376,603-605`).  Current file SHA-256 is `f8c776bb3593bfff2b0a1c9f33b4e6dfafa9a507828437e2e06fc53d318ab73f`.
- `terminal-checks.json` records an unchanged terminal source set, unit lint PASS, six applicable strict-BEI passes, anti-evasion PASS, whitespace PASS, assurance validation/inspection PASS, and the complete seven-target focused nextest run PASS (`44/44`, exit 0).  Its A0 exit 1 is accurately a retained EVAP `in_review`/`draft` admission HOLD.  Its INFILE strict-BEI exit 1 is the already adjudicated not-applicable/out-of-domain checker result, not a BEI failure or PASS claim.

### Remaining QA evidence limitation

The terminal record does not include final-source `cargo fmt --check` or `clippy -D warnings` results, although five Rust integration-test files changed.  It also does not independently record a final-source `cargo deny` disposition.  Do not claim those gates passed without their own evidence; dependency policy may be reused only with an explicit unchanged-dependency/source-identity disposition.

### Final bounded verdict

**PASS-WITH-NOTES:** the two assigned corrective findings and the 35-row bounded binding-exposure reconciliation are accepted at the recorded terminal source.  This does not promote contracts, clear the A0/campaign/release holds, or establish the absent formatting, Clippy, or deny gate results.

## Supplemental terminal verification (2026-12-02)

**Evidence class:** Ran (receipt inspection) + Static.

- `terminal-rust-quality.json` records successful `rustfmt --check --edition 2024` for all five changed integration-test files and warnings-denied Clippy for those same five exact integration targets (both exit 0).  This closes the earlier formatting/Clippy evidence limitation; it does not claim a whole-workspace lint result.
- `terminal-infile-fix.json` identifies the current `SC-INFILE-SOIL-001.md` SHA-256 as `f04e78a4de2690e9e377c56f7696e71687371e05d7739146f82c9e7737617858` and records unit lint plus whitespace PASS.  The reviewed alias cell now names both `TypedSoilWb11LayerRuntimeProjection.ssc_m_s` and the distinct `TypedSoilWb11LayerRuntimeProjection.lateral_ssh_m_s` (`SC-INFILE-SOIL-001.md:263`), preserving the separately named horizontal projection and no-conversion semantics.
- No dependency, license/policy, toolchain, or resolution input changed.  Therefore no new `cargo deny` result is claimed; retained advisory/dependency holds remain explicit.

**Supplemental verdict: PASS-WITH-NOTES confirmed.** The bounded reconciliation remains accepted; A0, lifecycle, campaign, release, and broader lint/dependency holds remain outside this acceptance.
