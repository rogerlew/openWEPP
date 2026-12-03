# Independent correctness/authority review — initial lifecycle cut

Reviewer: `lifecycle_correctness` (independent correctness/authority reviewer).

Reviewed identity: starting HEAD
`7f3d7879322cb0d95edf32e269e95966190a0aca` plus the current documentation-only
contract/package diff. The accepted physical execution source remains
`30de449e0f037a91b90ba9cd70baf77d4c57491d`.

Evidence class: **Static plus inspection of retained Ran evidence.** I ran no
model, simulator, Nix job, Rust build, or test workflow. Read-only commands used
the explicit workdir `/workdir/openWEPP-ecohydrology-reset` and inspected the
canonical contracts, current diff, package record, originating package reviews,
dispositions/verifications, and retained R0 review/evidence records.

## Findings

### MEDIUM — amendment histories do not yet describe the complete current cut

- `SC-PERC-001.md` version 36 and `SC-SUBHYD-001.md` version 37 change gap
  authority but have no corresponding 2026-12-02 revision-history row.
- `SC-EVAP-001.md` version 40 also changes GAP-EVAP-005/006/008/009/010, while
  its new history row describes only GAP-EVAP-013.
- `SC-WATBAL-001.md` version 187 changes GAP-WATBAL-002 as well as -007, while
  its new history row describes only -007.

These are attributable authority amendments, not merely formatting. Their
history entries must name the stale implementation/authorship corrections and
retain the no-runtime/no-lifecycle-promotion boundary before final acceptance.

### MEDIUM — the repaired INFILE alias map omits the concrete typed lateral field

`SC-INFILE-SOIL-001.md` section 12 maps `ksat, anisotropy` to
`TypedSoilWb11LayerRuntimeProjection.ssc_m_s` and the legacy symbol
`wb19_lateral_ssh_####`, but omits the actual concrete typed boundary field
`TypedSoilWb11LayerRuntimeProjection.lateral_ssh_m_s` present in
`crates/openwepp-hillslope-orchestrator/src/runtime_inputs/02_soil_slope.rs`.
The production projection separately computes vertical `ssc_m_s` and lateral
`lateral_ssh_m_s`, each converting `mm/h` to `m/s`. Add the existing lateral
field to the boundary/API cell; do not rename the field, change conversion,
or imply the two conductivity surfaces are aliases.

### LOW — one gap-table phrase should state C30's evidentiary limit inline

The EVAP GAP003 row says C30 “supplies bounded full-trajectory closure.” C30 is
valid aggregate p313 closure evidence but does not independently reconstruct
the ET→cap→WB19→SWU phase sequence. The disposition later states aggregate
closure cannot substitute, but the evidence cell should say “bounded aggregate
full-trajectory closure” to prevent reuse as mechanism-conformance proof.

## Flagged-binding conservation verdict

All requested active flagged rows conserve their retained clauses in named
canonical identifiers and are accepted for **bounded binding exposure only**.
This review does not establish runtime conformance, lifecycle admission,
qualification, empirical validity, suite promotion, or production cutover.

### EVAP — 2/2 accepted

1. `HPHYS0321-HOURLY-FIN-CAP-CADENCE-ADDENDUM` is completely exposed by
   `INV-EVAP-026`: final-hour-only ET, every-hour lower-layer cap scan, strict
   signed selector, exact-vector equivalence/no-IRS bounded alternatives,
   typed unknown/malformed failure, and no selector-producer inference remain.
2. `BASELINE-IDAT-DAILY-ZERO-K-NO-IRS` is completely exposed by
   `INV-EVAP-026` plus its canonical Daily branch: K/P/M/L, f64/f32 cutoff,
   residue/runoff bounds, sealed PMET custody, rollback/commit vectors, and the
   inactive-only/no-`fin` limitation remain.

Supported row disposition: `maps-to-existing-INV` / review gate `none`, with
notes retaining all producer and broader qualification holds.

### WATBAL — 20/20 accepted

- `HPHYS0321-HOURLY-CUSTODY` and
  `BASELINE-IDAT-DAILY-ZERO-K-CUSTODY` map completely to `INV-WATBAL-106`.
- The two WB12 rows map completely to `INV-WATBAL-105`, including required
  surfaces, same-pass precedence, coupled/uncoupled equations, bounded negative
  runoff normalization, lane-scoped closure, typed no-writeback guards, and all
  four vector classes.
- CLIM06's three rows map completely to `OBL-WATBAL-P-040`; IRRIG10's two rows
  to P-035; HPHYS0207 to P-038; HPHYS0203 to P-037; HPHYS0208 to P-033;
  HPHYS0209 to P-036; MOFE04 to P-039; ARCH22 to P-034; and EROD13 to P-041.
  Each obligation retains its surfaces, units/equations, guards, vectors,
  supersessions, and no-implementation/no-lifecycle claim limits.
- HPHYS0224–0227 map completely to `OBL-WATBAL-P-032`, which preserves all four
  laws, the `solwpv < 2006` regime restriction, `SC-SUBHYD-001#INV-SUBHYD-016..019`,
  and all four required Level-4 suites without changing suite posture.

Supported row disposition: `maps-to-existing-INV` / review gate `none`, with
the existing scoped notes and all runtime/lifecycle holds retained. The six
already accepted WB14/WB15 rows were not reopened.

### PERC — 4/4 accepted

- `WB13-DAILY-OUTPUT` maps completely to `OBL-PERC-P-008` (all ten clauses).
- `HPHYS0208` maps completely to `OBL-PERC-P-009`, including initialization
  equations, source inputs, producer-floor precedence, and typed failures.
- `HPHYS0232` maps completely to `OBL-PERC-P-010` plus `INV-PERC-012`, including
  divisor domain and 24 recomputed/interleaved hourly passes.
- `HPHYS0233` maps completely to `OBL-PERC-P-011` plus P-008, including the
  daily restrictive zero/harmonic branches and flux-over-state D publication.

Supported row disposition: `maps-to-existing-INV` / review gate `none`. This
does not close PERC lifecycle, per-layer validation breadth, or SUBHYD handoff.

### SNOWFREEZE — 6/6 accepted

The six rows already classify as `maps-to-existing-INV`; only their stale
`flagged-binding-addition` review gate remains. Binding conservation is complete:

- operator reconciliation: `INV-SNOWFREEZE-096`, P-069, C-011, TOL-018/019;
- predecessor bridge: INV-097, P-070, C-012, TOL-020;
- evolving carrier plausibility: INV-098, P-071, C-013;
- wind-source custody: INV-099 plus its explicit
  `SC-SNOWENERGY-001#INV-SNOWENERGY-033` dependency;
- persistent accumulation shadow: INV-100, P-072, C-014, TOL-021; and
- terminal enthalpy event: INV-101, P-073, C-015, TOL-022 and the explicit
  SNOWENERGY dependency.

Each originating package retains independent reviews, complete finding
disposition, fix verification, terminal verification, and the exact scientific
HOLD/claim limits reflected in the current core. Supported row disposition:
retain `maps-to-existing-INV`, change review gate to `none`, and retain every
physical-efficacy, receiving-surface, production, ownership, seasonal, terminal,
and cutover limitation.

## Residual risk and missing tests

- Current A0 remains an actual FAIL because changed draft/in-review contracts
  are not admitted; clearing a BEI review flag cannot change that result.
- C30 supports only its exact p313 source/input/mode scope. It is not current
  H1/H7/H39 comparator proof, other-regime ET/PERC/SUBHYD conformance, frost
  skill, or campaign/release evidence.
- INFILE BEI remains `NOT_APPLICABLE` under the accepted direct-core MOFE07
  inventory; its unconditional checker failure remains out-of-domain, not PASS.
- The newly discovered RESIDUE BEI applicability/repair was not stable for this
  initial cut and requires review on the final repair.
- Final deterministic checks, typed-assurance currency, exact terminal diff,
  and same-reviewer verification remain pending.

## Initial verdict

**GO-WITH-AMENDMENTS** for the bounded lifecycle/evidence reconciliation cut.
The requested 2 EVAP, 20 WATBAL, 4 PERC, and 6 SNOWFREEZE flagged rows have no
remaining binding-conservation defect and may clear only their review gates as
described. Final acceptance remains pending the findings above, RESIDUE BEI
repair review, terminal checks, and exact-source/diff verification. Overall R0
qualification and authentic campaign admission remain **HOLD**.

## RESIDUE BEI finding and same-reviewer fix verification

Evidence class: **Static.** Reviewed `SC-RESIDUE-001.md` version 25 at working
HEAD `7f3d7879322cb0d95edf32e269e95966190a0aca`. No model, simulator, Nix job,
build, or test workflow was run.

The version-24 candidate did not conserve all three retained addenda: its PL17
IDs omitted the exact selector/modifier/decay/pool/event/grazing clauses; its
ARCH22 IDs omitted the concrete typed symbol families and raw-`&str`
prohibition; and its external forest-litter IDs omitted `INV-RESIDUE-020`'s
weighted-ground equation and operand-level independent reconstruction. That
candidate's three review gates were therefore correctly held.

Version 25 resolves those findings:

- `OBL-RESIDUE-P-006`, its guard row, and vector 20 bind every named PL17
  clause while explicitly retaining the `INV-RESIDUE-009` standing-cut and
  `INV-RESIDUE-019` native-depth supersessions.
- `OBL-RESIDUE-P-007`, its `static/test + runtime` guard row, and vector 21 bind
  `HillslopeProductionStateSymbol`/`HillslopeProductionFluxSymbol`, the raw
  `&str` accessor prohibition, nominal publication, and malformed-payload
  behavior. The guard correctly separates source/compile migration failure from
  existing runtime typed payload failure.
- `OBL-RESIDUE-P-008`, its guard row, vector 22, and the restored
  `INV-RESIDUE-020` mapping bind the exact parallel recurrence operands,
  `G=w*I+(1-w)*R`, every reconstruction operand, consumer lineage, and the
  `INV-RESIDUE-019` native-depth supersession.

These three rows are accepted for bounded binding exposure and may change from
`unpromoted-binding` / `flagged-binding-addition` to
`maps-to-existing-INV` / `none`, with the review acceptance recorded. This
acceptance establishes clause conservation only; it does not establish runtime
implementation, broader contract conformance, lifecycle admission, campaign
evidence, or qualification.

## SUBHYD `ksatrec` unit-label verification

Evidence class: **Static.** `SC-SUBHYD-001.md` version 38 correctly changes only
the two `ksatrec` unit labels at lines 92 and 356 from `d` to `dimensionless`
(along with descriptive “recovery-shape” wording, version, and history). This
matches `SC-INFILE-SOIL-001.md` lines 26, 118, 155, 202, and 264 and pinned
baseline `/workdir/wepp-forest_260430_baseline/src/infpar.for:636-638`: both
`1/ksatrec` and `sat_frac/ksatrec` are exponential arguments, and `sat_frac` is
dimensionless. The diff changes no value, equation, suffix, conversion, runtime
behavior, or lifecycle disposition.

Bounded verdict: **GO** for this documentation-only unit-label correction.
At verification time, the exact file SHA-256 values were:

- `SC-RESIDUE-001.md`: `972af6bd6866b33ab2870398a88381a26e68b43e4bfc35ec966674597298af62`
- `SC-SUBHYD-001.md`: `cc9f1f519f4e16f7944531753e983f6afac52f780567b97430f787f2d172f642`

## Post-clear table inspection

The canonical RESIDUE rows at lines 603-605 now correctly read
`maps-to-existing-INV` / `none` and record bounded dual-review acceptance. The
post-clear `SC-RESIDUE-001.md` SHA-256 is
`f8c776bb3593bfff2b0a1c9f33b4e6dfafa9a507828437e2e06fc53d318ab73f`.
The supported substantive holds in the package gap/dependency tables remain
appropriately separate: contract admission/A0, regime and process-trace breadth,
route/companion closure, and campaign/release execution. Historical H249/H251/
H263/H264/H265 residuals are not misclassified as proved current defects.

One documentation reconciliation remains before terminal acceptance:
`package.md` still labels the gap-table review as pending, its binding inventory
still says QA/fix verification is pending and RESIDUE is being repaired, and its
tail still says correctness verification and the SUBHYD correction are pending.
Those status statements must be updated to the completed review/correction state
or explicitly identified as historical pre-verification narrative. No additional
science-authority or runtime change is required for this finding.

## Final same-reviewer verification

Evidence class: **Static plus inspection of Ran receipts.** I ran no model,
simulator, Nix job, Rust build, or test workflow. I independently re-read the
final diff and exact terminal receipts at working HEAD
`7f3d7879322cb0d95edf32e269e95966190a0aca`; the accepted physical execution
source remains `30de449e0f037a91b90ba9cd70baf77d4c57491d` and was not rerun here.

All review findings are closed:

- amendment histories describe the complete current gap/status changes;
- `SC-INFILE-SOIL-001.md:263` now names both distinct concrete fields,
  `TypedSoilWb11LayerRuntimeProjection.ssc_m_s` and
  `TypedSoilWb11LayerRuntimeProjection.lateral_ssh_m_s`, plus the retained
  legacy lateral symbol, without changing units, conversion, or parser behavior;
- the package explicitly calls C30 bounded aggregate full-trajectory closure,
  not phase/mechanism conformance;
- all 32 originally reviewed rows and the three repaired RESIDUE rows retain
  their exact clauses, guards, vectors, supersessions, and claim limits while
  clearing review gates only; and
- SUBHYD version 38 consistently labels `ksatrec` dimensionless.

Receipt inspection confirms:

- exact hashes match all terminal assurance locks, six non-INFILE contracts,
  five changed SNOW assertion tests, and the supplemental final INFILE hash;
- unit compliance passed for all seven touched contracts;
- strict BEI passed EVAP 12, WATBAL 83, PERC 11, SUBHYD 23, RESIDUE 3, and
  SNOWFREEZE 16 rows; INFILE returned the recorded missing-index FAIL that is
  correctly dispositioned `NOT_APPLICABLE` because its MOFE07 material is direct
  core authority rather than an addendum/sidecar;
- the seven named focused targets ran 44 tests: 44 passed, 0 skipped;
- `rustfmt --check --edition 2024` passed all five changed Rust assertion files,
  and warnings-denied Clippy passed those five exact integration targets; this
  is touched-target quality evidence, not a whole-workspace lint claim;
- authority anti-evasion, diff check, assurance validation, and final report
  inspection passed; typed adoption receipts report no invalidated authority;
  the SNOW lock's pre-existing invalidated-event list is unchanged; and
- A0 returned its expected actual FAIL on draft/in-review EVAP. It was not
  waived or relabeled as PASS.

Final reviewed contract SHA-256 values:

- EVAP: `aa26b5c6c9cce1278586ca6823d1d77a6bee90c81d7d7b0708c8ea91c0aff3a5`
- INFILE: `f04e78a4de2690e9e377c56f7696e71687371e05d7739146f82c9e7737617858`
- PERC: `b7b8f5d0be72b6d993d9f98b8a5e71f2dfdb60019978badfeb0735e345ffa714`
- RESIDUE: `f8c776bb3593bfff2b0a1c9f33b4e6dfafa9a507828437e2e06fc53d318ab73f`
- SNOWFREEZE: `f2e489e126d8c638851f36517354baba489170ba3e3b1c649615afefde1ce930`
- SUBHYD: `cc9f1f519f4e16f7944531753e983f6afac52f780567b97430f787f2d172f642`
- WATBAL: `2b482d1417bea3375b406c60864a3cdb3a0140facdcd6ef8f0ffc3cd281548a8`

### Final verdict

**GO** for the bounded lifecycle/evidence reconciliation and review-gate
conversion at the exact hashes above. No correctness blocker remains in this
scope. This verdict does not promote any whole contract, establish broader
runtime/process conformance, turn historical comparator residuals into current
defects, qualify the unrun p61/p102 campaign, or approve release. Overall R0
qualification remains **HOLD** under the recorded A0, companion/regime,
campaign, performance-envelope, advisory, and inherited-lint obligations.
