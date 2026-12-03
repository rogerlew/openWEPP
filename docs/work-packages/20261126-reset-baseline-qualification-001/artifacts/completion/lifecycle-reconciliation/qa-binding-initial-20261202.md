# Independent QA binding review — initial — 2026-12-02

Reviewer: `lifecycle_qa`, independent QA/evidence scope. This review did not
consult the correctness-review finding set before reaching its verdict.

Evidence class: **Static**. No simulator, test workflow, output reconstruction,
Nix shell, or mutable build command was run for this review.

## Scope and verdict

**PASS-WITH-NOTES for bounded Binding Exposure Index (BEI) acceptance only.**
The named active flagged rows have exact canonical core bindings and retained
addendum text; they may be changed from `unpromoted-binding`/
`flagged-binding-addition` to `maps-to-existing-INV`/`none` only after the
writer's exact row edits, required schema checks, and this reviewer's fix
verification. This is not runtime acceptance, lifecycle promotion, full
consolidation of unrelated BEI rows, campaign admission, or qualification.

## Accepted mapping groups

| Group | Rows | Core mapping found | Bounded decision |
| --- | ---: | --- | --- |
| EVAP | 2 | Both `HPHYS0321-HOURLY-FIN-CAP-CADENCE-ADDENDUM` and `BASELINE-IDAT-DAILY-ZERO-K-NO-IRS` map to `INV-EVAP-026` (`SC-EVAP-001.md:262,351`). The invariant retains hourly/daily ordering, unknown-selector failure, no-IRS proof custody, and does not construct `fin`. | Accept exposure mapping only. GAP-EVAP-013 and all positive frozen/outside-water, producer, and qualification holds remain. |
| WATBAL | 20 | `HPHYS0321` and daily-zero-K custody map to `INV-WATBAL-106` (`SC-WATBAL-001.md:438`); both WB12 rows map to `INV-WATBAL-105` (`:440`). CLIM06, IRRIG10, HPHYS0207/0203/0208, HPHYS0224–0227, HPHYS0209, MOFE04, ARCH22, and EROD13 map to explicit `OBL-WATBAL-P-032..041` clauses (`:444-618`) and the corresponding detailed retained addenda. | Accept exposure mapping only. Each mapped obligation preserves its named typed guards, suites/vectors, cross-contract dependencies, and implementation/lifecycle limits. The six already accepted WB14/WB15 rows are out of this review and unchanged. |
| PERC | 4 | `WB13-DAILY-OUTPUT`, `HPHYS0208`, `HPHYS0232`, and `HPHYS0233` map to `OBL-PERC-P-008..011` and `INV-PERC-012` (`SC-PERC-001.md:523-527`, core obligation/addendum text). | Accept exposure mapping only. Per-layer evidence, companion lifecycle, and any runtime conformance gaps remain as already registered. |
| SNOWFREEZE | 6 | Stage-3 operator reconciliation, predecessor bridge, evolving carrier, wind source, persistent accumulation, and terminal enthalpy event map respectively to `INV-SNOWFREEZE-096..101` and their named P/C obligations (`SC-SNOWFREEZE-001.md:1290-1450,1488-1508,3985-3990`). Revision history retains the admitted scope and limits. | Accept exposure mapping only. The specific authority gaps in GAP-SNOWFREEZE-006/008/009, default-off/evaluation limits, physical efficacy, production ownership, persistence, terminal, and cutover holds remain binding. |

## Exact non-closures preserved by this acceptance

- WATBAL mapping does not discharge required constitutive suites, implementation
  gates, cross-contract SUBHYD/SED obligations, or general WATBAL draft status.
- SNOWFREEZE `INV-099` remains explicitly `AUTHORITY_MISSING` for deployed
  request/server and forcing-to-target exposure custody; `INV-098` retains
  unresolved physical-envelope/geometry/exposure authority. These are claim
  limits, not missing core mappings.
- The accepted p313 source/evidence does not supply runtime or scientific proof
  for any of the above rows.
- RESIDUE is excluded from this review while its applicable BEI repair is in
  progress. INFILE remains settled BEI NOT_APPLICABLE.

## Required fix-verification inputs

1. Exact final diff for every named row, retaining source/addendum anchors,
   canonical IDs, and claim-limit notes.
2. Current schema/strict-BEI result for every modified contract, with no checker
   change or deletion of retained binding prose.
3. Current package table that distinguishes this bounded exposure acceptance
   from lifecycle, runtime, campaign, and qualification status.
4. Assurance adoption/currency evidence for any affected bound source.

## Addendum — RESIDUE three-row BEI candidate

**PASS-WITH-NOTES for bounded exposure acceptance.** The candidate at
`SC-RESIDUE-001.md:578-589` is applicable (unlike settled INFILE
NOT_APPLICABLE) and conserves its retained binding material:

| Entry | Core binding conservation verified | Decision |
| --- | --- | --- |
| `PL17-DECOMPOSITION-RUNTIME-UPDATE` | `INV-RESIDUE-016/017/018` retain coupled order, equation update, and required-symbol failure; `INV-RESIDUE-019` plus `OBL-RESIDUE-P-005` retain current mass-to-depth/senescence/dynamic-depth custody (`:283-286,312-317,370`). | Accept BEI mapping only. PL17 execution/vector breadth and unrelated residue gaps remain unchanged. |
| `ARCH22-TYPED-PRODUCTION-SURFACE` | The addendum's typed-symbol and typed-failure clauses are conserved by `INV-RESIDUE-016/017/018` plus their guard-map entries (`:527-546`, `:283-285,312-314`). | Accept BEI mapping only. It neither proves an implementation migration nor expands typed-symbol authority. |
| `AUTHENTICATED-EXTERNAL-FOREST-LITTER-BOUNDARY` | Exact-once `L/N/W`, parallel `S/I/R` recurrences, open-system labeling, depth/frost and erosion consumers are expressly retained by `INV-RESIDUE-019/021/022`, `OBL-RESIDUE-P-005`, and consumer obligations C-002/C-004/C-005 (`:286,288-289,315-317,370,375,377-378,548-576`). | Accept BEI mapping only. Current approved/active metadata is not a general lifecycle or implementation promotion; companion and gap holds persist. |

The v24 history records both the BEI and preceding lifecycle-wording changes.
Final verification must still inspect exact final text, schema result, current
package disposition, and applicable assurance currency.
