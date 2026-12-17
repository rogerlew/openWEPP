# V2 supplied-native publication — primary correctness review R1

Static plus supplied execution evidence: bounded review of the new V2 additions
in the runner publication and runfile transaction only. I reused the previously
accepted V1 create-only day/final-manifest mechanism and did not reopen owner,
solver, sink arithmetic, or physics. I inspected source and retained logs; I did
not run Cargo.

Reviewed source SHA-256 identities:

- `hillslope/supplied_native_publication.rs` — `0cc4192f0c1ba7e20f1340d37b4160027e307f488468fb35c1482ff32b3d77d6`
- `hillslope/supplied_native_runfile.rs` — `41156e122d1fefa5d5df46e319e6c1c1758572ca88ac81c3b5eb62905a30972f`

Retained evidence inspected:

- `native-b-v2-runfile-qa-r6.log` — `573c20f1501e44d582f9123428a3268e45fbc461a9276fd97d9ebe9c29e4d14f`, reports one four-case V2 mutation/retry test PASS.
- `native-b-v2-publisher-negatives-r1.log` — `5231aab4370208d99fae9f5f473804f92b8566ad57c59855ca2335a245e05ff2`, reports one V2 grammar-negative test PASS.
- `native-b-v2-publisher-regression-r3.log` — `1c883a064f82f85036212c9c31e6eb484ad2dde195281292b6b11452a7b30ee1`, reports 13 publisher tests PASS.

## Findings

### MEDIUM — V2 publication failures are mislabeled as V1 and duplicated transaction logic has already drifted

The V2 branch maps renderer and `publish_native_day` failures through the same
`sink_commit` helper as V1. That helper hardcodes
`supplied_native_v1.sink_commit`; `write_final_manifest` also hardcodes the V1
field for timestamp failure, and runfile parsing reports the V1 parse surface.
Consequently a V2 sink or final-manifest failure is exposed under V1 taxonomy
even though V2 snapshot failures correctly use
`supplied_native_v2.binding_snapshot`.

This is observable typed-boundary drift, not a physics change. Parameterize the
wire surface/version through the existing parse, sink-commit, and final-manifest
helpers while preserving the existing closed error class. The new V2 branch
substantially duplicates V1's snapshot, candidate, publication, final-manifest,
and report assembly transaction, and the hardcoded taxonomy is concrete evidence
of divergence. The narrow correction need not refactor the entire transaction,
but the retained duplication requires an explicit bounded justification and the
shared error/publication helpers must not keep wire-specific literals.

### LOW — “closed V2 grammar” overstates a private header/key-set guard, and one inner-key negative is missing

`ColdSnowHeader` declares all nine values as `serde_json::Value`. The subsequent
check proves only that the top-level and `cold_snow` objects have exactly the
expected field names. It does not validate the raw-basis digest grammar/value,
48 ordered clock identities, endpoint receipt identities, initial/final snow or
cover shapes, or residual operand shapes. The test's accepted V2 header uses
`"raw_basis_sha256":"x"`, an empty clock array, and empty state/residual objects.

The current production call graph is protected: this runner-private module's
only V2 caller immediately passes bytes returned by the typed V2 renderer from
an opaque executor result. That renderer owns the raw-basis, 48-clock, endpoint,
and residual joins, and immutable publication/retry compares the exact sink bytes
and digests. I found no present corrupt-byte entrance and no authority clause
requiring this private publisher to duplicate the output module's complete body
science validation. Adding a second runner schema would itself create drift.

Therefore this is not a material source blocker. Rename/document the check as a
strict V2 header and cold key-set guard, and retain the missing-inner-key negative.
If a future caller can supply arbitrary sink bytes, the API must first become an
output-owned opaque validated artifact or receive centralized validator metadata;
that hypothetical expansion is not required for the current private call graph.

## Verified source behavior

- The runfile selector preserves legacy behavior when neither pointer exists,
  accepts exactly one V1/V2 pointer, and rejects both before owner construction.
- V2 performs required-nullable, schema/header, full ordinary projection,
  request/receipt, cold-run, and all-days qualification before frame execution.
- Every V2 committed day is rendered only through the V2 renderer and passed to
  the create-only publisher; V1 still uses only the V1 renderer. The publisher
  rejects version 1 with `cold_snow`, version 2 without it, unsupported versions,
  wrong run/lane/day/date, duplicate top/cold keys, and missing/unknown top/cold
  key sets before filesystem mutation.
- Snapshot digests cover both runfile and supplied JSON before each candidate,
  after candidate execution and before publication, and before the final
  manifest. The four supplied tests mutate each source after the final candidate
  and before final manifest, preserve prior immutable day pairs, withhold the
  final manifest, and permit exact restored retry.
- Existing day and final-manifest files continue through the accepted create-only
  identity/digest validation. The input digests make V1/V2 runfile crossover
  unable to reuse a conflicting manifest silently.
- No solver arithmetic, forcing, threshold, or physical owner behavior changes
  occur in this bounded source diff.

## Residual risk and missing tests

- The executed negative matrix removes the whole `cold_snow` object but does not
  remove each required inner cold key. `serde(deny_unknown_fields)` plus required
  struct fields statically rejects an omitted inner member; retain at least one
  executed missing-inner-key case in the final bounded packet.
- The duplicate-key strings should assert that mutation actually changed the
  bytes, although accidental no-op replacement would currently make the positive
  sink publish and fail the negative assertion rather than create a false PASS.
- Strict lint, full runfile error-precedence regression, sink arithmetic/independent
  reconstruction, actual cold execution, full regression, performance, full B,
  and default adoption are outside this review.

## Verdict

**HOLD for the MEDIUM V2 error-taxonomy/shared-helper drift.** The private
publisher's body validation is not a second source blocker; correct its closed-
grammar overclaim and add the missing-inner-key negative. The V2 snapshot/retry
transaction and high-level sink identity, date, version, crossover, duplicate,
missing, and unknown-key guards are otherwise sound in the reviewed source. This
is not physical trajectory, full-B, or default-adoption approval.
