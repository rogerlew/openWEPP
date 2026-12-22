# Independent QA: HBP authority fix verification 02

Evidence class: **Static**, with authority lints run on the stable cut. The
previous bridge-stable hashes were `5c85c410…` (SC) and `220d7a0f…` (spec).
The reviewed amended hashes are `6bd8e904…` and `f497a877…`, respectively.
`hbp-authority-lint-before.sha256` equals `hbp-authority-lint-after.sha256`;
there was no drift during the lint commands.

## Verified prior fixes

- `Binding` and `DayIdentity` now name ordered fields and concrete types.
- Management is no longer ambiguous: the fixed per-lane JSON pointer, required
  JSON-string value, post-token-decoding UTF-8 byte domain, and no
  newline/normalization rule are explicit.
- Receiver custody is acyclic and resolvable: context names the exact
  `native_watershed_receiver_profile` runfile key, source URI resolution base,
  and exact-file-byte SHA-256 comparison before staging.
- Event-kind mapping is explicit and uniform native bodies retain sediment and
  snapshots for all kinds.
- `G-HBP-014..018` allocate E-016..022 across parser, run-level custody,
  physical closure, registry, history, and legacy-consumer refusal. The native
  history/disabled-groundwater/legacy-latest refusal semantics are now an
  actionable implementation contract.

## Blockers

1. **HIGH — strict binding-exposure gate fails.**
   `check_sc_binding_exposure.py --strict SC-INFILE-HBP-001.md` exits 1 because
   the contract has no `## Binding Exposure Index`. This is a canonical
   authority/documentation gate failure, not a runtime result.
2. **HIGH — unit-compliance gate fails.**
   `check_sc_unit_compliance.py --path SC-INFILE-HBP-001.md` exits 1:
   `SCUNIT-E-001` missing `Variables and Units`, and `SCUNIT-E-005` missing
   `Symbol Alias Map`. The profile's inline unit/alias material does not satisfy
   the repository lint's required section form.

## Oracle disposition

`native-hbp-independent-oracle.py` is a QA-only, standard-library independent
decoder scaffold. Its prefix/context path compiles, and it refuses to make an
acceptance claim without emitted HBP bytes. It adds no science predicate or
modifies historical scalar/water closure audits. Full payload/footer traversal
will be exercised only against an emitted byte fixture and its external
descriptor/V4/runfile/receiver/native-day custody set.
