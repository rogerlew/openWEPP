# Secondary QA — full-May input authority and preparation

**Evidence class: Static.** I inspected the frozen input, witness, draft-authority, helper, and supplied logs; I did not run Cargo, a model, or a trajectory.

## Findings

No blocking finding in this input-only scope.

- The final control SHA-256 `dd9eec64076eab72d961bf0286fd0984635974d167b7e223d9ac1a785f178e7f` and witness SHA-256 `b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd` match the supplied identities.  The input has exactly 24 requests, 24 receipt records, 48 clock identities, and unique receipt IDs.
- The selfcheck record ties all 24 weather rows to the declared May-point SHA, preserves original model/hydraulic projection identities, checks request chronology and 48-clock null/endpoint custody, and retains the external receipt-witness and H-bit/provenance checks.  It explicitly says input custody only and not executed.
- SC-NATIVEPARAM v20’s draft language remains bounded: the model is `ASSUMED_FOR_EXECUTION`; the packet is immutable and complete; no runtime date/fixture selector, alternate phase construction, C3 permission, phase qualification, calibration, or default activation is granted.  Existing historical INV-NATIVEPARAM obligations remain present.  The index describes this as draft/pending independent review rather than a promotion.
- The rejected stale-forcing r1 source remains retained, so this review relies on the corrected final artifact rather than rewriting that failure.

## Supplied execution evidence inspected

`input-selfcheck-venv-r3.log` records `PASS_ARTIFACT_INPUT_CUSTODY_ONLY_NOT_EXECUTED`, 24 weather rows, 48 clock custody, 12 positive dry points, 24 first-half nulls, and the stated source-hash assertions.  Authority A0 and unit checks report PASS.  I did not rerun them.

## Non-blocking / hard boundary

This review does not accept precipitation phase/timing science, model execution, numerical behavior, runtime admission, source qualification, C3 behavior, or default adoption.  Those remain separately required after draft-authority disposition.

## Bounded verdict

**PASS — adoption readiness for the draft input authority and one frozen first-handoff CLI only.**  It is not a runtime or scientific-phase acceptance.

## Same-review R2 verification

**Static:** checker SHA-256 `bb43596456f5bcf32201be977c5f7e19a617f72fb401a0f22c27732f2e341781`; NP20 draft SHA-256 `b34b7256a66e2590ab13fc0db813ba8c0b0ee7bf730fc36ac582ef415c996f21`.  The final control and witness hashes remain unchanged.

The checker now verifies complete per-hour receipt provenance and day/request producer identity, full day/interval bindings, enforced raw-rain/ground-snow/terminal-zero and liquid continuity, and independently reconstructs parsed MODEL7eb parameters, seed, projected layers, and ordered aggregates.  NP20’s revised DIRECT labels describe copied state/canonical-producer facts while retaining endpoint prescription as inference; its explicit draft and no-runtime/no-phase/no-default limitations remain intact.  `INV-NATIVEPARAM-019` is still DRAFT and the BEI row is still unpromoted/independent-review-required.

**Supplied evidence inspected:** `np20-draft-contract-checks-r2.log` reports A0, BEI exposure, and unit checks PASS.  I did not execute it.

**Disposition:** PASS for the R2 fixes.  The prior input-only verdict remains applicable; proposed metadata promotion needs its own terminal same-review and does not enlarge this acceptance.

## Terminal metadata-only adoption verification

**Static:** adopted NP20 SHA-256 `b3946b5dc6a11c0097c16a8ccc832c87d01c04f93ef9f6573c11695f1273d702`, index `073de05aef849be75a3a7cd1d477ce01f3cb26c9c0648e01c511d3cb05af7ce0`, and binding `2e70c15c97ee67f1e8f72807506f365369c2eac94114c06b18b28d5b62ec6932` match the supplied identities.  The reviewed draft patch is retained; input, witness, and checker identities are unchanged.

Revision 20 is now adopted only as static input authority.  The index and BEI consistently mark it active/unpromoted-binding/dual-review-complete.  The adopted text continues to prohibit runtime selection, solver/admission/publication expansion, phase-equation or C3 change, physical trajectory claims, and default activation.  The binding’s recorded admission/exposure/unit/diff commands all exited 0; I did not execute them.

**Disposition:** PASS — terminal metadata promotion.  This preserves the earlier narrow readiness for one frozen-input first-handoff CLI and grants no additional physical/runtime/default authority.

## Same-review E020 input-custody correction

**Static:** corrected input SHA-256 `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`; NP20 `72b554a91278af3e6d030a4f6dc7f17bd72f63d4f970683b31599f4785baf027`; binding `35832750f431f8d898a4446e5628e85d30c6d2bebbc3f306a35dbcc098f05b6b`.  The witness remains `b031454d…`; rejected dd9 source/checker/binding are retained under `rejected-r2-cli-e020-source-identity`.

The production admission predicate explicitly requires `receipt.provenance.source_identity == receipt.receipt_id`.  The correction meets that predicate, retains weather-row lineage in conversion method/reference/support fields, and does not weaken runtime validation.  The selfcheck now asserts this exact equality.  The retained numeric-continuity record limits the change to provenance identity/weather-lineage text and states bitwise preservation of numeric forcing plus all 12 P/H/T/witness records.

**Disposition:** PASS for the bounded admission-custody correction and one corrected-input admission CLI.  It is neither a physics result nor a trajectory/default acceptance.
