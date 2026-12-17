# Full-May ordinary V2 input primary review R1

Static artifact review. I did not run Cargo, the native runtime, or a trajectory. I reviewed the initially supplied input SHA-256 `a5fae6dcafb2dd49c629a908a65ec2b256204b6675b5cdb4aec4871f68f88dba`, witness SHA-256 `b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd`, preparation/export/selfcheck sources, retained `may_point.txt` SHA-256 `17f7711f39fb9fe9c41d1a2c0d654a19b96c97bfa070bb26d78aecd9070f051c`, modeled-input export SHA-256 `7ebbbb54f70d98271dc3a33bdb6be4b519c43e2187eca140f555c4651e235512`, and accepted V2 hydraulic projection SHA-256 `a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22`. The initial input is now retained as the rejected stale-provenance draft.

## Findings

1. **HIGH — the sealed input carries false forcing provenance.** `days[0].forcing_source.method` still says `retained May hours1–5; prescribed hour6 repeat for hours6–24`, even though the actual request values map all 24 distinct May rows. Every request also retains generic `synthetic://native-a` provenance rather than the immutable May-row source mapping. This contradicts the prepared no-repeat control and makes an otherwise correct value projection falsely sourced. Correct both provenance layers to the exact all-24 `may_point.txt` mapping while keeping timing and dry-phase classification explicitly `ASSUMED_FOR_EXECUTION`; do not relabel those assumptions as observations.

2. **MEDIUM — the selfcheck overstates its custody coverage.** It reports `all24_weather_rows_exact`, `no_hour6_repeat`, and canonical receipt production but does not assert wind magnitude, the day/request provenance above, request chronology, all 48 clock identities and support, thermal/cover ID uniqueness, complete null/present endpoint placement, complete receipt binding/profile/model/lineage/provenance, exact witness-record equality, or supplied-H bit consistency. It also checks initial/hydraulic state only against the intermediate seed rather than independently binding the modeled-input export and the accepted ordered hydraulic aggregate correction. Add these exact assertions and repin the generated artifacts. The selfcheck need not duplicate the canonical bisection solver; it should prove that every sealed field is exactly the canonical exporter record selected for the corresponding immutable source row, while runtime admission remains responsible for canonical witness replay.

## Verified portions

- All 24 request temperature, specific humidity, pressure, `hypot(u,v)` wind, longwave, and four shortwave values in the rejected draft match their corresponding `may_point.txt` rows. The draft does not repeat hour 6, impose a shortwave plateau, or reinitialize at hour 16 in its numerical fields.
- Positive precipitation occurs at zero-based hours 4, 5, 12 through 20, and 23. Exactly 12 dry receipts are present, only at each hour's second-half right endpoint; all first halves and all zero-rate endpoints are null. Each mass equals the source rate times 3600 seconds.
- All 48 clock ordinals and `[start,end]` supports form consecutive 1800-second partitions. Thermal and cover proposal IDs are unique and interleaved from 1000 through 1095.
- Every positive receipt's supplied P/H/T and six witness fields exactly join the corresponding exporter record. Actual vapor pressure equals `P*q/(0.622+0.378*q)` from the matching row, and supplied-H bits equal the canonical `mass * (2106.0 * (T - 273.15))` operation order. Temperatures, counts, half-widths, and residuals are within the NP18/PC5 admitted domains. The artifact-only Rust exporter calls the canonical meteorology `produce` owner; it does not implement a second root solver.
- Initial native parameters and mass/temperature seed match the modeled-input export; the ten hydraulic layers match that same export. The accepted V2 r3 seed preserves the prospective ordered initial-water and soil-depth aggregate correction. No phase behavior or numerical result follows from these static input checks.

## Residual risk and R1 verdict

The dry timing and phase remain explicit execution assumptions. This input preparation does not admit phase-transition physics, qualify an external observation, run the ordinary owner, publish output, activate a default, or close full B.

**HOLD.** The numerical input and canonical witness values show no additional defect in this bounded review, but the false forcing provenance and incomplete custody selfcheck must be corrected before the artifact is adopted or bound by the prospective authority amendment. Same-review verification should use the corrected hashes and exact negative/continuity evidence.

## Same-review fix and authority-draft verification R2

Static inspection only. Corrected input SHA-256 is `dd9eec64076eab72d961bf0286fd0984635974d167b7e223d9ac1a785f178e7f`; witness SHA-256 remains `b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd`. Reviewed NP20 draft SHA-256 is `0007b454391d45c97d50a6877d66b3afeb11b66cb474d15f8f607420537fb4ea` with index SHA-256 `d99a42a6556c57823af0f75dc63659c354319c7224b4a10c129a7a49d65c307f`. I did not execute the selfcheck, contract gates, or a trajectory.

### Findings

1. **MEDIUM — R1 complete provenance/source-continuity evidence is still incomplete.** The corrected selfcheck now covers numerical weather values, wind, request intervals, 48 clocks, ID uniqueness, null/present chronology, receipt binding, P/H/T/witness equality, and supplied-H bits. It still checks receipt provenance only for `humidity_convention` and `units`; it does not assert the exact conversion method/reference, May-row source identity, or clock/end support string. It likewise omits request/forcing `producer_id`, complete day identity, and the required zero `ground_snow_kg_m2` and liquid-receipt/terminal semantics. Finally, it loads the model export only for hashing: native parameters, mass/temperature seed, and hydraulic layers are compared to the intermediate V2 source rather than independently to the parsed model-export content. Add exact expected per-hour/per-clock provenance and support checks, zero-liquid/ground-snow checks, and direct model-export comparisons. This is an evidence/source-custody defect, not a defect in the reviewed numerical values.

2. **MEDIUM — NP20's claim classes and final adoption state need correction.** The all-24 weather copy is correctly `[DIRECT][Static]`, while conversion of positive hourly rate to one second-half dry endpoint is correctly `[INFERENCE][Static]`. The subsequent modeled-state copy and canonical producer P/H/T/witness paragraph currently inherits the inference block because it has no new label; those hash-pinned copy/producer facts must begin a new `[DIRECT][Static]` block. Once both independent reviews accept the correction, remove `DRAFT`, `pending review`, and `governance HOLD` wording from the section, INV-019, index, change log, and binding record. The BEI should retain `active` / `unpromoted-binding` but change its review state to `dual-review-complete`. This promotes only the artifact input prescription; every stated physical, runtime, C3, security, and default HOLD remains.

### Verified corrections and authority boundary

- The false repeat provenance is corrected in the input: day provenance now names all 24 May rows and every request names its exact zero-based source row. The stale a5 input is retained as rejected history.
- Corrected numerical request, chronology, receipt, and witness values are unchanged from the R1-verified values. No post-result retuning is present.
- NP20 keeps INV-NATIVEPARAM-012 through 016 and the RME prefix's no-later-deposit limit unchanged. It creates a separate ordinary V2 artifact-input prescription, not a scenario/hash runtime selector.
- The amendment explicitly retains existing typed generic physical guards and excludes phase equations, melt/refreeze/drainage/disappearance, C3, runtime qualification, production/default activation, and result claims. Missing dry roots remain an input-preparation failure rather than authority to alter weather or forcing.

### R2 verdict

**HOLD.** The corrected input values and provenance content are substantively ready, and the NP20 semantic boundary is appropriately narrow, but the remaining exact custody assertions, DIRECT classification, and final adopted review-state text must be corrected before authority promotion or the first frozen-input CLI.

## Same-review R2-fix verification R3

Static verification only; no selfcheck, contract gate, Cargo command, or trajectory was run by this reviewer. Frozen identities are input `dd9eec64076eab72d961bf0286fd0984635974d167b7e223d9ac1a785f178e7f`, witnesses `b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd`, selfcheck source `bb43596456f5bcf32201be977c5f7e19a617f72fb401a0f22c27732f2e341781`, and NP20 draft `b34b7256a66e2590ab13fc0db813ba8c0b0ee7bf730fc36ac582ef415c996f21`.

### Findings

No remaining scientific or input-custody blocker was found in the corrected pre-adoption cut.

### Closed findings

- The checker now binds the complete 24-row weather projection, `hypot(u,v)` wind, request producer/row provenance, exact day identity, hourly request and liquid-receipt chronology, zero liquid/ground-snow/terminal semantics, all 48 half-clock supports, unique thermal/cover/receipt identities, exact positive/null pattern, dry profile/model/lineage, and exact conversion method/reference/source/support provenance.
- Each sealed P/H/T and witness object is joined to its canonical exporter record, and the supplied-H bits are checked in canonical producer operation order. The checker does not introduce a second root solver.
- The modeled initial parameters and mass/temperature seed are now compared directly with the parsed model export. Expected hydraulic layers are independently projected with the NP15 residual-water relation, and ordered initial-water and depth aggregates are checked. This closes the prior intermediate-seed-only evidence gap.
- NP20 now starts separate `[DIRECT][Static]` blocks for the hash-pinned modeled-state copy and canonical caloric-producer outputs. The authenticated 24-row copy remains DIRECT; the dry-phase/right-endpoint prescription remains INFERENCE. No physical claim was reclassified.
- Supplied A0, exposure, unit, and diff logs report PASS on this draft. I inspected those retained results rather than rerunning them.

### Remaining mechanical adoption step

The current text intentionally still says `DRAFT`, `independent-review-required`, and governance HOLD. Those markers must be removed only after the complementary reviewer also accepts this exact cut. Final metadata should identify INV-NATIVEPARAM-019 as adopted input authority and the BEI as `active` / `unpromoted-binding` / `dual-review-complete`; index, change log, and binding record must agree. This is not permission to remove any runtime, receiver, phase, C3, security, result, or default HOLD.

### R3 verdict

**PASS — ready for the bounded metadata-only NP20 adoption step.** The frozen full-May artifact and its source/canonical-witness custody satisfy this review's input-preparation requirements. This PASS does not accept a trajectory or predict the first typed physical handoff; execution remains prohibited until the dual-review adoption metadata is applied and same-review verified.

## Terminal metadata-only adoption verification R4

Static verification only; no execution was performed. Reviewed adopted NP20 SHA-256 `b3946b5dc6a11c0097c16a8ccc832c87d01c04f93ef9f6573c11695f1273d702`, index SHA-256 `073de05aef849be75a3a7cd1d477ce01f3cb26c9c0648e01c511d3cb05af7ce0`, and authority-binding SHA-256 `2e70c15c97ee67f1e8f72807506f365369c2eac94114c06b18b28d5b62ec6932`. Input `dd9eec64076eab72d961bf0286fd0984635974d167b7e223d9ac1a785f178e7f`, witnesses `b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd`, and checker `bb43596456f5bcf32201be977c5f7e19a617f72fb401a0f22c27732f2e341781` are unchanged.

### Findings

No blocker was found in the metadata-only promotion.

### Verified promotion

- Revision 20 and INV-NATIVEPARAM-019 now identify adopted static input authority, and the contract/index change log consistently describes dual-reviewed full-May input custody.
- The Binding Exposure Index is exactly `active` / `unpromoted-binding` / `dual-review-complete`. It does not claim a promoted runtime implementation or physical regime.
- The binding record is `ADOPTED_STATIC_INPUT_AUTHORITY_DUAL_REVIEW_COMPLETE` and pins the accepted input, witnesses, weather, model export, hydraulic projection, chronology, and explicit limits.
- The adopted text still says the artifact is not observed forcing, source qualification, calibration, runtime selector, physical result, or default activation. It retains existing generic guards, C3 exclusions, RME diagnostic limits, typed expected failure at unsupported physical state, and separate receiver/runtime/result qualification.
- Supplied adopted admission, exposure, unit, and diff records all have exit code zero. I inspected those records rather than rerunning them.

### R4 verdict

**PASS — NP20 metadata adoption is internally consistent and the exact frozen input is ready for one first-handoff CLI on the unchanged runtime.** This authorizes observation of the first accepted result or typed physical boundary only. It does not predict success, qualify a trajectory, broaden the physical domain, or activate a default.

## First-admission failure diagnosis R5

Static diagnosis only. The authorized CLI on input `dd9eec64076eab72d961bf0286fd0984635974d167b7e223d9ac1a785f178e7f` exited 1 in 0.002577 seconds with `CLIHILL-E-020 ... supplied_native_v2.cold_run`, before owner physics and with no published files.

The diagnosis is confirmed: the frozen input uses weather-row text such as `may_point.txt:hour:4` for `DrySnowReceipt.provenance.source_identity`, while the existing production admission rule in `supplied_native_contract.rs::validate_cold_receipt` requires exact equality with `receipt.receipt_id`. The previously accepted V2 r3 input follows that equality. Therefore this is an input-custody mismatch missed by the artifact selfcheck, not a physical failure and not evidence to weaken the runtime guard.

The bounded correction is to set each positive receipt's provenance source identity to its exact receipt ID, retain May-row lineage in request provenance and the unchanged conversion/support fields, bind that equality in the selfcheck and NP20, and prove all numerical forcing, P/H/T/witness, state, chronology, and other provenance bytes are unchanged. The failed dd9 input and first execution remain rejected evidence. No phase, solver, tolerance, forcing, or runtime change is authorized.

**R5 verdict: HOLD pending same-review of the corrected input/authority hashes.** One corrected admission attempt is scientifically a custody retry, not result retuning, only after both original reviewers accept the exact correction.

## Same-review E020 custody correction R6

Static verification only; no CLI, Cargo command, or trajectory was run. Corrected input SHA-256 is `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`; canonical witness output remains `b031454dacdb8b9b09020f80d681297df41907c3a988cc04f6c86676a87765fd`. Reviewed NP20 SHA-256 is `72b554a91278af3e6d030a4f6dc7f17bd72f63d4f970683b31599f4785baf027` and authority-binding SHA-256 is `35832750f431f8d898a4446e5628e85d30c6d2bebbc3f306a35dbcc098f05b6b`.

### Findings

No blocker remains in the bounded E020 correction.

### Verified correction

- The only input differences from rejected dd9 are the three provenance strings on each of the 12 positive dry receipts. `source_identity` now equals the receipt's unique `receipt_id`, exactly matching the existing fail-closed production admission rule. `conversion_method` retains the exact zero-based May hour and P/q conversion, while `conversion_reference` now names both the NOAA conversion reference and immutable May-point path. Clock/end support is unchanged.
- Request-level provenance still identifies each exact May source row. Thus receipt identity and weather lineage are both retained without overloading the production receipt-identity field.
- The retained diff and continuity evidence show that stripping provenance makes old and corrected inputs identical. Receipt IDs, all forcing/state/chronology, and all 12 P/H/T/witness objects are unchanged. The witness artifact was canonically replayed but remained byte-identical; no producer result was selected or retuned.
- The selfcheck now asserts `receipt.provenance.source_identity == receipt.receipt_id` together with the exact hour-specific conversion method, immutable conversion reference, and support. NP20 pins the new input hash and explicitly defines this existing V2 field semantic without changing DTO grammar or the runtime guard.
- The dd9 input and its E020/no-output execution remain preserved as rejected evidence. Supplied selfcheck, A0, exposure, unit, and diff records report PASS; I inspected rather than reran them.

### Scope and R6 verdict

**PASS — ready for one corrected admission CLI on the unchanged runtime.** This is a custody-only retry of an execution that never reached physics. It authorizes no physical, forcing, phase, solver, tolerance, result, C3, security, or default change, and it does not predict where the corrected run will next stop.
