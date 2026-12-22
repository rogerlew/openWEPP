# Independent QA review: bridge-stable HBP authority

Evidence class: **Static**. Reviewed frozen `bridge-stable-01/source.json` and
`source.patch`, SC-INFILE-HBP-001 v0.2.6, `hbp-file.spec.md` v0.2.1, the
pre-native HBP parser public types/error surface, and
`native-hbp-contract-detail-advice.txt`. No HBP writer/parser/profile code or
native HBP bytes exist; this is not execution or activation approval.

## Findings

1. **BLOCKER — `SC-INFILE-HBP-001.md:169-193`; `hbp-file.spec.md:52-60` —
   native context is still not an atomic wire schema.** `Binding` and
   `DayIdentity` are named but their fields/types/order are delegated to
   “actual supplied-native fields”; the advisory lists them, but advisory is
   not authority. More critically, `management:Source` overloads a file URI
   with a “fixed JSON pointer” without specifying pointer grammar, fixed
   pointer value, selected JSON value type, or the exact UTF-8 byte domain
   called “decoded management text”. Two conforming implementations can hash a
   JSON string token, decoded string, or reserialized object differently.
   Define these in SC and mirror them in the spec before wire authoring.

2. **BLOCKER — `SC-INFILE-HBP-001.md:178,192-193`; `hbp-file.spec.md:54-60`
   — receiver custody is acyclic but not resolvable.** A receiver SHA-256 plus
   element/channel IDs does not name the independent runfile input, its key,
   path-resolution base, or the run-level rule that binds that input's exact
   bytes to the digest. “Independent runfile input” is a requirement, not a
   grammar. Add an explicit runfile field/lookup key and resolver ownership;
   keep it outside the descriptor to preserve the intended acyclic digest
   topology.

3. **HIGH — `SC-INFILE-HBP-001.md:323-329,376-387,400+` — native error and
   guard/consumer allocation is incomplete.** E-016..E-022 are named, but
   only G-HBP-001..013 are mapped and the boundary table has no native
   history/terminal-lateral/disabled-groundwater row. The existing parser has
   only Schema1x/Schema2x, legacy latest-event types, and HBP-E-002..015
   (`crates/openwepp-input-contract/src/parsers/hbp/types.rs:8-171`,
   `error.rs:6-74`). This is expected before implementation, but the contract
   must allocate each new error to parser, run-level validator, or consumer and
   identify the fail-closed API before implementation tests can be meaningful.

4. **HIGH — `SC-INFILE-HBP-001.md:225-232` — typed disabled groundwater is
   described, not yet interface-specified.** The text requires
   `GroundwaterReservoir::Disabled`, but does not define the native day-history
   variant, its boundary field, or the legacy-consumer refusal point. Current
   `HbpLatestEventPayload` has numeric baseflow/deep-seepage fields only.
   Freeze the native public history type and consumer gate; this is a future
   implementation obligation, not evidence that current code provides it.

5. **HIGH evidence gap — r12 bridge JSON cannot prove all mandatory
   SC-SED-001 INV-SED-016(b,c) per-hour fraction/coefficient custody.** It
   publishes upper/lower end coefficients and exit fractions, but does not
   publish the lower lane's received per-hour class fractions/coefficient seed.
   Thus the independent r12 audit can prove total width-scaled sediment
   transfer and TOL-SED-007-style scalar closure, not receiver-side
   fraction/coefficient propagation. This remains required evidence for the
   actual chained erosion implementation.

## Confirmed closures / future obligations

- The profile triple, unchanged minor-0/1 behavior, explicit lane IDs 0/1,
  terminal lower lane, expected ordered upper/lower pair concept, exact unit
  tags/registry IDs, terminal water lineage, and the conditional zero-volume
  class rule now address the corresponding design findings in authority.
- The HBP class closure is correctly conditional: positive surface applies
  concentration/fraction reconstruction; zero surface retains actual S, D/P,
  and fractions under INV-SED-016(g). No new physical acceptance was added.
- A full *per-class mass-chain* reconstruction from r12 JSON is **not** a
  separate current acceptance invariant: INV-SED-016(e) makes scalar EXIT
  mass and chain D/P telescoping authoritative, while INV-SED-017 preserves
  composition without permitting it to alter total mass. It remains a useful
  diagnostic only if class-resolved mass operands are emitted. This does not
  waive mandatory per-hour fraction/coefficient handoff custody.
- Registry and typed-history requirements are future execution obligations;
  no existing HBP code may be credited for them until native bytes, parser,
  consumer, mutation tests, and independent reconstruction exist.

## QA disposition

Do not activate or implement against the present authority until Findings 1–4
are resolved. This review makes no claim about production HBP behavior.
