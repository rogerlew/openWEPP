# QA promotion-condition audit — 2026-12-02

Reviewer: `lifecycle_qa` (independent QA/evidence reviewer).

Evidence class: **Static.** This audit ran no model, test, reconstruction,
Nix-shell, or mutable build command and makes no canonical/source change.

## Finding 1 — HIGH — active BEI flagged bindings require row disposition

`docs/specifications/science-contract-spec.md:212-285` requires an
`unpromoted-binding` entry to receive review, disposition, and verification;
`PASS-DEFERRED`/default exit zero is binding-safe but is not completion.
Accordingly, a gap-register label or generic strict-BEI success cannot by itself
dispose of active flagged rows.

`SC-EVAP-001.md:526-548` contains two active
`unpromoted-binding`/`flagged-binding-addition` rows:

1. `HPHYS0321-HOURLY-FIN-CAP-CADENCE-ADDENDUM`;
2. `BASELINE-IDAT-DAILY-ZERO-K-NO-IRS`.

`SC-WATBAL-001.md:718+` contains further active flagged rows (including
HPHYS0321, baseline-IDAT custody, WB12, CLIM06 and subsequent OBL-WATBAL
families). The reconciliation table must distinguish, for every in-scope row,
accepted owning evidence and verification from an unresolved hold with owner,
next evidence gate and promotion consequence. The previously accepted six
WB14/WB15 rows are not reopened by this finding.

## Finding 2 — HIGH — companion lifecycle needs individual claim limits

Promotion Gate condition 6 in
`docs/specifications/science-contract-authoring-procedure.md:243-265` allows
remaining gaps only when expressly listed and non-promotable. It does not
activate companion contracts. The lifecycle registry
`docs/specifications/science-contracts/index.md:50,59,63,66,68,71` records
EVAP, PERC, RUNOFFPART, SNOWFREEZE, SUBHYD and WATBAL as `in_review`/`draft`;
RESIDUE is `approved`/`active` at line 61. Each companion claim must be
separately dispositioned: PERC/SUBHYD for EVAP GAP003, RUNOFFPART for GAP013,
and RESIDUE's management/harvest/standing-identity limitation for GAP012.

## Finding 3 — MEDIUM — legacy grandfathering is narrowly scoped

`science-contract-spec.md:32-34` preserves existing contracts from automatic
target-field backfill. It does not waive BEI when addenda/provenance sidecars
exist, nor review, guard, provenance, or verification requirements after a
material amendment. The settled INFILE BEI result remains NOT_APPLICABLE because
there is no qualifying addendum/sidecar; this is neither a waiver nor a missing
BEI defect. Applicable INFILE variables/aliases/lifecycle amendments remain
subject to their ordinary changed-contract gates.

## Finding 4 — MEDIUM — current-cut amendment history is incomplete

The current reconciliation cut materially changes `GAP-PERC-003` in
`SC-PERC-001.md`, `GAP-RESIDUE-002/003` in `SC-RESIDUE-001.md`, and
`GAP-SUBHYD-003` in `SC-SUBHYD-001.md`: each corrects an absent-authoring claim
to an authored-but-draft lifecycle/conformance limitation. Unlike the concurrent
SC-EVAP and SC-WATBAL amendments, these three diffs did not yet add a 2026-12-02
revision-history entry or equivalent amendment provenance. The owning contracts
need a concise history record before final disposition so their lifecycle-claim
change is attributable. This does not change the settled fact that SC-RESIDUE is
approved/active.

## Verdict

**HOLD** until the final reconciliation table supplies supported disposition for
the relevant flagged bindings and companion lifecycle claim limits, and current
contract amendments retain attributable history. This finding does not prescribe
a repair, reopen accepted WB14/WB15 evidence, or alter the overall qualification
HOLD.
