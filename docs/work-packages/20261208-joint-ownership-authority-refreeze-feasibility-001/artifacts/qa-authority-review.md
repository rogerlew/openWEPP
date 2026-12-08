# QA/evidence review — first joint authority draft

## Same-reviewer fix verification — final HOLD disposition

Reviewer: `/root/joint_qa`, independent of the contract author and scientific
adviser. Scope is the four prior QA findings, the final authority/test diff,
and retained gate evidence; physical-model validity remains assigned to the
correctness reviewer.

Evidence class: **Static** inspection of the final diff, contracts, focused
test source, and retained validation logs. **Ran (supplied, inspected):**
`finalhold-focused-nextest-retry2` exits zero and reports 54/54 tests across
nine binaries; its incremental lint log has six PASS lines, and the later
command/path/hash record covers all eleven affected contracts with exit zero.
I did not rerun either command. `git diff --check` is clean on this review
cut.

## Findings

### High — known acceptance blocker, correctly retained: zero-ground-snow model authority is unresolved

`SC-VEGETATION-001.md:1077-1078`,
`SC-LANDSURFACEENERGY-001.md:368-375,447,490`, and
`SC-SNOWENERGY-001.md:1068-1072,1142,1192` now consistently keep the native
packet equations draft/default-off/non-implemented and prohibit a
source-first, full-cover, epsilon-mass, or default/cutover construction.
That is the correct disposition, but it means the joint authority package is
**HOLD**, not complete: a continuous zero-snow creation/cover/thermal regime
must be selected and independently reviewed before native implementation or
activation. This review neither accepts nor designs that missing model.

## Prior finding verification

- **Resolved:** new bindings use stable `INV-*` / `OBL-*` IDs, with BEI and
  guard references; historical v5 material is retained as historical rather
  than used to preserve invalid live identifiers.
- **Resolved:** the focused contract test invokes both independent reviewer
  reconstructions and compares their outputs byte-for-byte to retained JSON.
  The old `native_enthalpy_reference_checks.py` is not relied upon for this
  acceptance evidence.
- **Resolved:** LSE now has an explicit native receipt/input map with units,
  identity semantics, and ownership for the cross-owner packet and floor
  state.
- **Resolved:** VEGETATION v6 lifecycle/BEI/gap language is draft,
  default-off, and bounded against legacy/outside-domain authority; its
  unique guard IDs and registry fields were updated. The clippy-motivated
  `gap == "004"` test refactor is assertion-equivalent, and the associated
  vegetation test formatting change is non-semantic.
- **Resolved:** `SC-CLIMATE-001` now orders v24 native amendment, BEI, Gap
  Register, and one explicit `## Revision History` section; the history table
  is again unambiguously owned by that heading.
- **Resolved:** package text distinguishes the historical 53/53 repair from
  the later 54/54 final-hold run. The latter is retained at
  `integration-repair/finalhold-focused-nextest-retry2.stderr`. A new
  command/path/source-hash record,
  `artifacts/validation/final-all-affected-unit-lint.json`, shows an exit-0
  canonical unit-lint invocation over all eleven affected contracts; its
  stdout reports no findings.

## Non-blocking debt/follow-ups

- A full exact-head regression, deny, and generated-assurance refresh are not
  evidenced by this review artifact. Workspace `cargo fmt --check` is
  parent-reported PASS. The workspace warnings-denied clippy attempt is
  parent-reported FAIL only on unchanged-byte-for-byte
  `frozen_startup_grid_contract.rs`; it remains a global failure, not a
  waiver. The retained changed-target warnings-denied clippy command covers
  all nine actual changed integration targets and exits 0
  (`artifacts/validation/affected-clippy.{exit,stderr,command.json}`).
- Preserve the earlier accepted bounded v3 cost result unchanged:
  `artifacts/qa-cost-review.md` remains the applicable QA disposition; it
  does not establish deployable native-model feasibility.

## Verdict

**HOLD.** The four original QA findings and the final CLIMATE/evidence-record
repairs are verified. The candidate packet text truthfully excludes
activation. The separate zero-snow authority gap remains the substantive
package-completion blocker; no further QA/profile defect blocks this bounded
review cut.

---

## Narrow generated-assurance and final-guard verification

Evidence class: **Static** receipt/diff inspection; **Ran (supplied,
inspected):** genesis-corrected generation verification exits 0 with 97
transitions, final guard retry is 8/8 PASS, and changed-target clippy exits 0.

### Findings

No new QA blocker. The three `adopt-report-source` check/apply receipts for
RESIDUE, SNOWENERGY, and SNOWFREEZE identify only their report/identity lock
effects, preserve the captured source hashes, and report
`invalidated_authority: []`. The initially retained base/genesis mismatch is
not hidden: its exit-4 receipt remains, while the corrected
`verify-generation-genesis` receipt locks genesis `15763d7...` and verifies
generation `0068b4...`.

The final guard test uses whitespace/case-normalized matching and passed 8/8;
the LSE `GAP-LANDSURFACEENERGY-005` text now explicitly remains a bounded
draft with all current paths censored. Neither change claims approval,
publication, default activation, or a scientific redesign. The assurance
reports remain draft lifecycle artifacts.

## Verdict

**QA PASS for this narrow generated-assurance/guard correction.** It does not
alter the package disposition: accepted cost evidence remains unchanged and
the joint authority package remains **HOLD** for the unresolved zero-snow
model-selection boundary.

---

## Narrow full-profile failure repair verification

Evidence class: **Static** inspection of the retained full-profile failures
and the two-line repair diff. The retained 2,538-test run has three failures:
one OS Unix-domain-socket path-length failure and two stale CLIMATE contract
version assertions. The latter failures exactly report the missing
`contract_version: 22` token after the contract advanced to v24.

### Findings

No new QA blocker in the repair diff. Each affected HPHYS contract test changes
only its exact version token from `22` to `24`; its owned invariant/reference
assertions are unchanged. The short external `TMPDIR` used for the socket
case is test-environment plumbing, not a test or production weakening. The
initial full profile remains a recorded failure until the parent’s focused
repair and follow-up full-profile logs complete; this review does not claim
those pending runs passed.

## Verdict

**QA PASS for the two-line stale-version repair; package HOLD unchanged.**

---

## Final frozen-probe custody and dependency verification

Evidence class: **Static** inspection of the committed measured object, custody
map, manifest-only diff, and retained deny/full-profile logs. **Ran (supplied,
inspected):** the corrected full profile passed 2,538/2,538 selected tests;
the probe and workspace `cargo deny` commands failed as recorded below.

### High — dependency validation remains failed, separately from the scientific HOLD

`artifacts/validation/probe-cargo-deny-retry.stderr` still reports
`RUSTSEC-2024-0449` for inherited `unsafe-libyaml`; the root workspace deny
log reports 12 advisory errors against the unchanged root `Cargo.lock`.
Neither failure was ignored, waived, or hidden by a dependency/lock update.
This is a dependency-security gate failure, not evidence against the retained
negative cost measurement and not a resolution of the zero-snow scientific
HOLD. It must remain visible to any release/campaign disposition.

## Fix verification

- **Custody preserved:** the v3 frozen source manifest at commit
  `7fa78e1c81ca06cc437cb13f3535b726f0c2b1ca` records the measured probe
  manifest SHA-256 `77e4e205...`, which matches the recovered Git object.
  `custody-map.json` explicitly distinguishes that measured manifest/lock
  from current post-measurement metadata and requires restoration of the
  retained object to reproduce the frozen experiment. No timing result was
  rerun or relabeled as having used the revised manifest.
- **Metadata fix bounded:** the live probe `Cargo.toml` adds only
  `license = "Apache-2.0"` and `version = "=0.1.0"` for the pre-existing
  path dependency. Probe Rust, lockfile, binary, harness, and measured source
  remain unchanged. Initial deny licensing/wildcard findings therefore do not
  persist; the retry’s sole error is the inherited unmaintained dependency.
- **Regression evidence:** `workspace-full-retry.stderr` reports 2,538/2,538
  passed under the unchanged full profile and externally shortened `TMPDIR`.
  This follows, rather than erases, the retained initial full-run failures.

## Verdict

**QA PASS for custody preservation and the bounded metadata repair; dependency
gate FAIL remains open.** Cost acceptance remains unchanged. The joint
authority package remains **HOLD** for the unresolved zero-snow
model-selection boundary, independently of the dependency failure.

---

# Historical first-draft review (superseded by the fix verification above)

Reviewer: `/root/joint_qa`, independent of the contract author and scientific adviser.

Scope: profile/schema conformance, lifecycle/readiness claims, unit/guard/provenance ergonomics, and test evidence for the first eight-contract authority draft. Physical equation validity is assigned to the independent correctness reviewer and is not accepted here.

Evidence class: **Static**. Inspected the terminal diff; all eight amended contracts; registry; both focused integration tests; and `artifacts/native_enthalpy_reference_checks.py`. The stated focused 20-test PASS and full-regression-pending status are supplied execution evidence, not rerun by this reviewer.

## Findings

### High — noncanonical `NATIVE-*` binding IDs leave the new authority outside the required invariant/guard/BEI framework

Affected new amendment rows use `NATIVE-VEGETATION-*`, `NATIVE-RESIDUE-*`, `NATIVE-EVAP-*`, `NATIVE-WATBAL-*`, and `NATIVE-SNOWFREEZE-*` (and the in-scope `NATIVE-SED-*` pattern) instead of the artifact schema’s required `INV-<DOMAIN>-<NNN>` / `OBL-<DOMAIN>-<NNN>` identifiers. The new rows consequently lack conforming invariant-guard-map entries and Binding Exposure Index mappings; the existing focused test even asserts the noncanonical vegetation string. `science-contract-spec.md` requires stable `INV`/`OBL` IDs, a guard-map reference for each invariant, and BEI canonical bindings that exist in the core.

This blocks first-draft acceptance. Replace the new IDs with domain-numbered `INV-*`/`OBL-*` rows, add each to the relevant guard map and a new amendment BEI entry, preserve the v5 hash/history as explicitly historical, and restrict old test parsing/hashes to the pre-v6 section rather than preserving invalid live IDs.

### High — required independent-reconstruction evidence is not yet credible or wired into the test gate

`artifacts/native_enthalpy_reference_checks.py` is neither invoked by either amended focused integration test nor referenced by a contract-derived executable obligation. Several of its nine claimed checks are tautological or do not exercise the claimed law: equal-and-opposite conduction sums an expression with its negation; enthalpy-offset “invariance” subtracts an expression from itself; isothermal longwave subtracts identical operands; moist-air uses the same vapor enthalpy for every transfer; and the terminal witness only asserts `material != q`. `wet_inverse(0, 0)` additionally returns `T_f`, though the new contract says zero wet mass has *no wet node*.

Thus “9 passed” cannot satisfy the package’s independent reconstruction / contract-derived-check acceptance. Replace it with deterministic checks of nontrivial expected operands and poison cases: distinct donor/receiver mass and enthalpy deltas, different phase temperatures and heat capacities, unequal-emissivity/multistratum radiation interface closure/telescoping, terminal material versus unallocated-energy receivers, and wrong-alias rejection. Represent an empty wet store as absent (`None`), not a temperature. Wire the check into an applicable focused test or an explicitly recorded contract-derived command.

### High — the touched unit-governance maps do not cover the new cross-owner packet and LSE state surfaces

`SC-LANDSURFACEENERGY-001` revision 3 introduces `W`, `I`, `H_l`, `T_l`, `Cdry`, `B`, `k_l`, `G_l_to_soil`, `D`, `F_inf`, `F_runoff`, the cross-owner `(m, phase, H, caloric_model_id, T_donor, lineage)` packet, and `Q_unallocated`. Its existing Variables/Units and Unit-Governance tables stop at the pre-revision generic surface fields and do not declare registry/typed-boundary or scalar-exception dispositions for these new interfaces. Parallel amendments in VEGETATION/SNOWENERGY/WATBAL name the same packet but likewise do not provide an explicit authoritative cross-contract unit-governance mapping.

This fails the kernel profile requirement to complete the unit-governance map for touched dimensional surfaces. Add one shared named packet convention with per-field units/basis/identity semantics and owner, plus each contract’s API/registry/typed-wrapper-or-scalar-exception, conversion direction, and no-publication disposition. Cross-reference it from each of the eight contracts rather than repeating divergent prose.

### High — lifecycle and authority/readiness statements conflict for the materially amended vegetation contract

`SC-VEGETATION-001` front matter and the registry declare `status: in_review`, `maturity: draft`, while the same document body declares `Status: approved` and `Maturity: active`. Its v6 text is deliberately default-off/not implemented, but its BEI and gap register stop at v5 and do not disposition the v6 replacement against the legacy/outside-domain authority. This makes the production/readiness boundary ambiguous and violates the schema’s stable lifecycle metadata requirement.

Resolve the contract/registry/body status to one lifecycle statement and add a bounded v6 BEI/gap/supersession disposition: exactly which v5 clauses are historical for the native domain, which remain active for legacy/current paths, and which native/outside-domain fields remain `AUTHORITY_MISSING` / `IMPLEMENTATION_MISSING` / non-promotable. Apply the corresponding bounded disposition consistently to the cross-owner satellite contracts.

## Non-blocking debt/follow-ups

- The package’s current workspace evidence is `cargo nextest list --workspace` compilation/listing only. Full regression and the applicable `fmt`, `clippy -D warnings`, test, deny, authority, and profile checks remain required after the corrective authority/test diff.
- Preserve both prior cost-review evidence and the current untracked package artifacts through durable commit/publication before package closure.

## Verdict

**HOLD.** The first authority draft is usefully bounded and does not claim activation, but the four issues above prevent QA/evidence acceptance. Re-review the concrete correction diff, including the corrected mathematical checks and their focused gate evidence.
