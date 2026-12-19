# Continuation-2 common-node owner/receipt review

Reviewer: `/root/correctness`  
Scope: whether the positive-duration V4 joint epoch may publish a residual-derived `snow_contact_out` compatibility receipt under SC-NATIVEGROUND-001 revisions 45–46.

Static: reviewed `SC-NATIVEGROUND-001.md` SHA-256 `c83b2cd0a4bc9d953e1983998fee6e0b2ba352539496a9f7891139bbf76879d9`, `native_ground/resolved.rs` SHA-256 `74579bdc1d10f63bf5d6a6bbef930b9211f58188c5c110baf190bc78015c0ea9`, `supplied_native_publication.rs` SHA-256 `3bffeeda37373273b9971f7fb5d5f53685359b495b3da4d71c84c5a4a31e0d29`, and `native_daily_sink.rs` SHA-256 `c6362df3aa213c9a54d79d72c4332d26a85d1bc04cb0a585c06c9d4d44c08e72`.

Ran: no execution; source/authority adjudication only.

## Finding

### High — a residual partition of the joint owner is published and counted as physical continuous contact heat

`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs:1203-1237` says endpoint stores are not used to reconstruct an exchange, but `generic_common_node_receipt` computes

```text
delta(2100*S*(T-Tf))
 - snow_SW - snow_LW - snow_sensible
 - (snow_vapor_H_in - snow_vapor_H_out)
 + Lf*melt
```

from the common-node start/end partition and stores it as `NativeGroundReceipt.snow_contact_out`. There is no independently integrated continuous snow-to-litter contact power in the common-node integrals: during this epoch the canonical energy owner is the single joint `H`, while snow/litter retain material labels only.

The V4 publication reader at `crates/openwepp-runner/src/hillslope/supplied_native_publication.rs:1057-1076` recomputes the same residual and requires the serialized common-ground contact field to match. This is duplicate algebra, not an independent operand. The independently valid joint raw check (`native_daily_sink.rs:931-1014`) closes joint snow+litter+soil from uncancelled radiation, sensible, vapor, and face operands without any contact term; passing it does not transform the derived partition residual into a physical receipt.

The residual then has authoritative consequences:

- `supplied_native_publication.rs:1138-1169` adds each segment's `snow_contact_out` plus the explicit zero-duration projection heat into the whole ground clock;
- V4 subsequently reuses V3 raw ground/day validation (`supplied_native_publication.rs:911-915`), whose ordinary litter closure subtracts `snow_contact_out` (`:2197-2215`);
- daily accumulation adds it to `Auth.snow_contact_j_m2` and the authoritative energy residual (`crates/openwepp-hillslope-output/src/native_daily_sink.rs:1980-2057`, `:2272-2349`).

Thus this is not a harmless compatibility diagnostic after an independently closed joint ledger. It is admitted as a continuous physical transfer and used to close a different owner decomposition. That conflicts directly with SC46 `SC-NATIVEGROUND-001.md:2923`, which requires exact separate→joint→ordinary-litter epoch handoffs and forbids inventing continuous snow–litter contact heat from a closure residual. It also conflicts with revision-45 retirement authority (`:2866-2872`): continuous melt and combined enthalpy are already carried once and must not create a second latent/cold transfer at retirement.

## Required acceptance correction

The positive-duration common-node segment must not expose or count this residual-derived value as an evidenced `snow_contact_out` receipt. Producer, V4 publication validation, whole-clock aggregation, and authoritative daily reconstruction must agree on the epoch-aware ownership model:

- preserve the separately evidenced zero-duration `contact_projection.litter_to_snow_heat_j_m2` and its exact handoff custody;
- preserve all uncancelled joint external/gross operands and the already implemented raw joint balance;
- do not require or accumulate a fabricated continuous contact term merely to make ordinary V3 litter-owner equations close across a joint epoch;
- keep V1/V2/V3 separate-owner behavior byte/math unchanged.

The exact replacement mapping for legacy-shaped whole-clock/daily fields requires principal/adviser authority because removing the residual without replacing the V4 epoch telescope would simply make the reused V3 closure fail. At minimum, V4 acceptance must reconstruct separate pre-contact, zero-duration projection, positive-duration joint, exact `S=0` handoff, and ordinary bare epochs directly, rather than treating the common segment as ordinary litter plus an inferred contact edge.

Required evidence is a poisoned-residual test: retain identical joint states and every uncancelled physical operand while perturbing only the serialized/common compatibility `snow_contact_out`; raw joint closure and canonical epoch telescope must remain governed by physical operands, while any noncanonical nonzero common contact publication is rejected. Also demonstrate exact period/day and two-day telescoping with projection heat counted once, continuous melt/latent/cold transfer counted once, and no V1/V2/V3 byte change.

## Verdict

**HOLD V4 owner/publication acceptance.** Explicit joint raw validation is necessary but does not authorize the residual-derived compatibility receipt. The producer/publication/daily path must remove its physical continuous-contact semantics under SC46 before V4 can qualify.

## Replacement-proposal review — 2026-12-18

Static: reviewed principal-adopted `artifacts/continuation-2/v4-energy-ownership-proposal.md`, SHA-256 `53a195ce475ae885553ef51d758170499055df0533a3aa78cfc11bce62d10a6c`. No production or canonical-authority edit existed in this check.

Ran: no execution; prospective authority review only.

### Findings

No blocking scientific or schema defect was found in the closed replacement proposal.

The replacement resolves the finding above without concealing energy admission:

- Positive-duration common `snow_contact_out` is exactly zero. Resolved separate-owner contact and the genuine zero-duration projection remain distinct evidenced operands; `Lf*melt` during joint evolution is explicitly internal and cannot re-enter energy as an external receipt.
- The zero-duration projector checks the separate snow and litter changes with opposite heat/meltwater signs, then the merge checks `event.H_joint` against both projected donors. Projection precedes merge at the same timestamp; neither operation adds elapsed time or a second transfer.
- Joint closure uses one `H_joint` difference and every uncancelled snow/litter radiation, signed sensible, three vapor-energy directions, and the top-soil face exactly once. It contains no contact, melt, drainage, or diagnostic constituent partition. Each soil remains a separate owner with paired face reconstruction.
- Retirement requires exact `S=0`, exact `H_litter:=H_joint`, unchanged labels/soil, and the bare segment's exact state join. It cannot repeat meltwater, latent, cold-content, or heat transfer.
- Clock/day/two-day folds operate from raw boundary stores and original operands rather than adding prior residuals. Raw scales sum absolute endpoints and each original face/flux side before directional netting, so opposite segment/owner errors cannot reduce the admission scale or cancel into a pass.

### Schema, presence, and propagation disposition

`EnergyAccountingV4` is closed and deterministic: 48 identity-bound clock balances; exactly two ordered, uniquely kinded transfers per common clock; fixed ten-soil cardinality; a fixed scope discriminator; and owner-null semantics derived from raw interval/instantaneous custody. A null means the owner had no in-scope interval or transaction, never “unchecked.” An active zero-energy owner therefore retains a finite balance. With V4 requiring at least one common clock and every admitted common clock exhausting internally, the stated transfer cardinality `2..96` is coherent and no joint owner may survive a clock or day boundary.

Replacing V4 energy-bearing residual objects with `MaterialResidualsV4` avoids two competing energy authorities while preserving all mass/liquid/ice meanings. The existing bounded common-node continuation summary may remain only as an independently recomputed assertion; it does not replace per-segment, transfer, owner, soil, system, or daily checks. Hourly `energy_scope` prevents a composite hour from being interpreted with ordinary litter closure.

The required propagation is fail-closed and complete in scope: typed internal receipts retain ordered custody; Direct/hourly admission validates every constituent before aggregate commit; writer emits fixed V4 objects; reader reconstructs raw joint/epoch equations and rejects nonzero common contact; restart binds immutable identity/order/scope and cannot carry a live joint owner across midnight. The proposal correctly requires producer→Direct→writer→reader to land together and forbids a boolean energy-check suppression. V1/V2/V3 schema, bytes, arithmetic, and genuine separate-owner contact remain untouched.

### Evidence required after transcription/implementation

The listed mutation set is sufficient and must remain binding: nonzero common contact; changed projection operands; missing/duplicate/reordered merge or retirement; altered joint H; dropped directional vapor; joint melt counted externally; bad owner/hour scope; and opposite owner/segment errors that cancel globally. Add exact schema cardinality/null mutations (wrong soil count, null active owner, nonnull absent owner, transfer timestamp outside its clock, wrong identity/kind/order) and prove rejection before mutation/publication. Retain independent day and two-day raw telescopes, V4 restart equality, unchanged R5 physical states/forcing, and V1–V3 byte/math evidence.

**Proposal verdict: authority-ready within unreleased V4 accounting scope.** Canonical transcription and same-review verification are required before implementation. This does not accept production code, publication, restart, trajectory, or scientific qualification.

## Canonical revision-47 transcription check — 2026-12-18

Static: reviewed actual `SC-NATIVEGROUND-001.md` revision 47, SHA-256 `1e94386cd00eaa9a8dabb9a8ec215c5b80f7d147bf524bf49bbd215502d83945`, against the accepted closed proposal SHA-256 `53a195ce475ae885553ef51d758170499055df0533a3aa78cfc11bce62d10a6c`.

Ran: no gates or production commands; canonical-text verification only. Root's separately running targeted gates are not evidence claimed by this review.

### Medium — merge transfer serialized time is not exactly bound

The accepted proposal requires `merge_surface.elapsed_s=prefix_elapsed_s`. Revision 47 states that projection and merge occur at the same timestamp (`SC-NATIVEGROUND-001.md:2996-3003`) and requires merge-before-retire order (`:2884-2886`), but never binds the serialized merge transfer's `elapsed_s` to `prefix_elapsed_s`. Retirement is correctly and explicitly bound to `prefix_elapsed_s+common_elapsed_s` at `:3010-3012`.

Without the merge equality, a finite shifted merge timestamp could satisfy schema, identity, kind and order while misrepresenting the owner epoch. Add the exact merge elapsed equality; retain the same clock identity, projection-before-merge at that timestamp, merge-before-retire order, and existing rejection of missing/duplicate/reordered transfers.

### Low — revision 47 lacks a named invariant/binding identifier

Revision 47 introduces a new authoritative admission schema but has no `INV-NATIVEGROUND-047`; the common-node Binding Exposure entry at `:3056` lists only `INV-NATIVEGROUND-045`, `INV-NATIVEGROUND-046`, and `INV-SNOWENERGY-026`. Add a revision-47 invariant and bind it in the exposure entry so implementation/review gates cannot reference the accounting amendment only by prose revision. This is traceability/governance, not a defect in the energy equations.

### Accepted transcription

All other reviewed portions match the accepted proposal:

- the closed schemas have required finite fields, nonnegative scales, ten-soil/48-clock cardinality, deny-unknown posture, exactly two transfers per common clock, and fixed owner/scope discriminators;
- null means no interval or instantaneous transaction, while active zero-energy stores remain nonnull; existing zero-H snow and positive right-endpoint arrival are active, and structural zero/null receipt creates no store;
- the projector, projected donor merge, joint, soil, system, retirement and raw-scale rules preserve one owner per epoch and forbid diagnostic partition of joint H;
- common contact is exactly zero, `Lf*melt` remains internal, the actual instantaneous projection stays separate, and ordinary litter energy cannot span a joint epoch;
- raw clock/day/two-day reconstruction precedes aggregate acceptance; opposite errors cannot cancel; serialized residuals remain assertions rather than inputs;
- typed producer/Direct/writer/reader/restart propagation is fail-closed, with no live joint owner across clock/day and no boolean energy-check suppression implied;
- V1–V3 schemas, bytes, arithmetic, contact semantics and numerical order remain unchanged.

**Canonical verdict: HOLD only for the exact merge timestamp binding; add the revision-47 invariant/binding for durable traceability.** After those narrow text corrections, the canonical method is ready for production implementation, not qualification.

## Canonical revision-47 final correction check — 2026-12-18

Static: reviewed actual `SC-NATIVEGROUND-001.md` SHA-256 `9d1e7c617ac0a42f03ca3a695d0acd5a55e35bd4b5c96153ee0a8749fb86533e` and the retained targeted authority evidence under `artifacts/continuation-2/authority-r2`.

Ran: no command locally. Inspected root-run evidence: science-contract admission, strict binding exposure, and unit-compliance commands are retained with exact arguments, each exit `0`, empty stderr, and `contract.sha256` matching `9d1e7c...`.

Both requested corrections are exact:

- `SC-NATIVEGROUND-001.md:2999-3005` now binds `merge_surface.elapsed_s=prefix_elapsed_s`, the same clock identity, projection-before-merge at that exact timestamp, and no added elapsed time. Existing `merge_surface` before `retire_joint` order remains at `:2884-2886`; retirement remains exactly `prefix_elapsed_s+common_elapsed_s` at `:3012-3014`.
- `INV-NATIVEGROUND-047` at `:3028-3030` states raw segment/transfer/soil/system reconstruction, no inferred common contact, and typed failure before commit/publication/restart mutation. The common-node Binding Exposure entry at `:3062` now binds revisions 45–47 to `INV-NATIVEGROUND-045`, `046`, `047`, and `INV-SNOWENERGY-026`.

No other equation or schema change was introduced in this narrow check.

**Final canonical verdict: revision 47 at SHA `9d1e7c...` is ready for bounded production implementation.** Implementation correctness, mutation controls, V4 writer/reader/restart evidence, trajectories, performance, full regression, and scientific qualification remain pending.

## SC47 reducer implementation-map review — 2026-12-18

Static: reviewed
`artifacts/continuation-2/sc47-reducer-implementation-map.md` against canonical
revision 47 SHA `9d1e7c...`, the accepted closed proposal, and the existing V3
snow/ground/transport mappings in `native_daily_sink.rs` and
`supplied_native_publication.rs`. The production implementation was concurrently
changing and was not reviewed as a stable cut here.

Ran: no Cargo or production command; architecture and equation review only.

### High — the map omits the canonical Direct pre-commit energy proof

The proposed public reducer lives in `openwepp-hillslope-output` and is invoked
by the writer and runner reader. The map's Integration section consequently
covers renderer and reader admission but has no Direct-runtime invocation or
equivalent Direct-local reconstruction before hourly/day commit. Its statement
that no new producer all-clock API is required does not resolve this boundary.

SC47 explicitly requires Direct to validate every segment, projector,
transformation, soil owner and system balance before hourly/day commit
(`SC-NATIVEGROUND-001.md:3018-3026`), and the accepted proposal specifically
names `direct_runtime/00_core_frames.rs::validate_v2_custody` and
`reconstruct_daily_closure`. Existing Direct commits a reconstructed native
inventory before the later output renderer (`00_core_frames.rs:4075-4197`). A
writer-only failure can therefore occur after Direct has accepted mutable daily
custody, violating the required atomic failure boundary.

Required correction: bind a complete SC47 owner/soil/system proof into Direct's
pre-commit path, using retained typed segment custody and the same canonical raw
mapping. Because the output crate depends on the orchestrator, simply calling
the output reducer from Direct would invert the dependency. Centralize the
owner-reduction primitive in a dependency-safe shared/orchestrator surface, or
provide a justified typed Direct proof with explicit parity tests against the
public reducer. Do not maintain two unconstrained copies of the sign table.

### Medium — structural non-null zero endpoint receipts have no defined owner-presence branch

The map defines only `null` (no owner) and `positive receipt` (instantaneous snow
owner). SC47 also states that a structural zero/null receipt does not create a
store (`SC-NATIVEGROUND-001.md:2879-2883`). A present receipt whose mass and H
are structurally zero must therefore be validated as zero and remain owner-null;
it must not open a zero-H snow epoch merely because the JSON object is nonnull.
Conversely, positive mass with zero H is an active snow owner. Add this explicit
three-way presence rule to ordinary and post-common endpoint handling and cover
null, structural-zero, positive-zero-H, and foreign/inconsistent mass/H cases.

### Medium — clarify external-egress custody to match the existing tagged edge grammar

The bridge table correctly gives external egress only a donor `+debit_H` and the
same positive system-external term. The following prose says an “outside
receiver credit on external egress is custody,” but the actual V3 edge grammar
requires external-egress `receiver_credit_*` to be absent and validates only the
in-domain donor debit (`native_daily_sink.rs:2330-2374`;
`supplied_native_publication.rs:5020-5055`). The outside sink is identified by
tag/lineage; it is not a second numeric receiver operand that may be introduced
or canceled against the export. State this literally in the map and retain the
existing null receiver-field/lineage checks. Plant is the same external-egress
case; its authoritative plant debit is a cross-label assertion, not an extra
energy term.

### Accepted equation portions

Subject to those corrections, the map's physical signs are coherent with SC47:

- ordinary litter, cold snow, phase snow, rain/drainage/contact and soil-face
  signs match the existing raw conventions; phase keeps all four vapor-energy
  directions and treats phase heat and `Lf*melt` as internal;
- projection uses opposite heat/meltwater signs for snow and litter, merge and
  retirement have the exact canonical timestamps and endpoint equations, and
  the joint equation contains no contact/melt/drainage correction;
- soil transport uses `-receiver_credit_H` for ingress, `+donor_debit_H` for
  egress, and paired donor/receiver terms for internal edges; clock energy ends
  before transport while hour/day books include the bridge;
- owner scales use each disjoint epoch endpoint and every original operand,
  with internal pair magnitudes retained before system cancellation; no prior
  residual or advertised accounting field is an input;
- one shared pure writer/reader reducer is preferable to mirrored sign logic,
  and comparison to the typed advertised object is fail-closed, while V5 remains
  the separate scientific reconstruction.

**Reducer-map verdict: HOLD for the missing Direct pre-commit proof and the two
mapping clarifications above.** The arithmetic plan is otherwise coherent and
does not require new physics, schema, or tolerance authority.

## Reducer-map same-review correction check — 2026-12-18

Static: checked only the three accepted corrections in
`artifacts/continuation-2/sc47-reducer-implementation-map.md`, SHA-256
`4e396aff7af8dffe78ab4a6b4b0a82a7bc45c78f8fae57a38edf1e0321864230`.
No concurrently changing production source was reviewed. Ran: no Cargo or other
execution.

All three findings are resolved in the map:

- The new Direct-admission section requires the complete owner/soil/system and
  transfer proof before clock/hour/day mutation, independently of writer
  invocation. It correctly offers either dependency-safe shared/orchestrator
  primitives with an output wrapper or a complete typed Direct proof with
  explicit parity tests, and forbids unconstrained duplicate sign tables.
- Owner presence now distinguishes null and validated structural non-null
  exact-zero receipts (both absent) from positive-mass receipts (active even at
  zero H). It requires zero material/enthalpy validation before treating a
  present receipt as structural zero and applies the rule after common-node
  chronology as well as in the general owner book.
- External egress now explicitly requires absent receiver-credit fields. The
  in-domain donor debit is the sole numeric owner/system export term; Plant
  labels are assertions only, and a present receiver credit is rejected rather
  than netted.

The earlier accepted projection, joint, phase, face, transport-sign and scale
mapping is unchanged. The duplicated sentence fragment in the hydraulic bridge
paragraph is editorial only and does not alter the rule.

**Corrected-map verdict: implementation-ready within SC47 accounting scope.**
This accepts the corrected blueprint, not any production implementation,
execution, restart/publication behavior, or scientific qualification.
