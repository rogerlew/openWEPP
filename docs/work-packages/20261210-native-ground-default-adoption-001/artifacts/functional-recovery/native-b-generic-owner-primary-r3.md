# Independent primary correctness review — generic cold owner R3

Static: same-review verification of the previously recorded generic-owner R1/R2
admission, chronology, and custody findings only. I inspected the frozen source
and retained logs; I did not run Cargo, Python, a cold trajectory, or the full
regression. The generic solver R1, evolving sink, accepted oracle/PC5/raw/radiation
components, and default/full-B qualification are outside this verdict.

Reviewed source SHA-256 identities:

- `direct_runtime/03_executor.rs` — `325f017fc472534a4f8e8f33cbeb44e19cccb18ce289009639ecaad7ada1d837`
- `native_ground.rs` — `c1848dc8a4b0ad8268cc3617c3129da3044cc94c22282a3533eaf3d7c921f9a2`
- `native_ground/resolved.rs` — `c8e9f7f3758116ceee3ae5227432d792543cec1074ef188684e71eabd37ffd77`
- `snow_cover.rs` — `4efff47b35374e7dd1db07109de9c7f1a86708a4a11b0052f6a401202ef3c792`
- `supplied_native_contract.rs` — `ce639763f86a0c7d147aeddb4719763ef9acf8657a7097e5b49adf5237ca3732`
- runner `hillslope/supplied_native.rs` — `684318c0b85588fffaae82c18abdcfc6ce570ed10ef449e19c6d9abf256538a1`
- runner `hillslope/supplied_native_runfile.rs` — `37bc447e4a20581b283c7e621f717ee68d7f6923779654bb8679f9b1b43847ea`

Retained evidence inspected:

- `native-b-owner-fix-10.log` — SHA-256 `39e61b744c9330562fc993e3d747636aeeef93fb5f4fb06a1e5faebae151dc20`, reports 11 `generic_` tests PASS.
- `native-b-source-recovery-test-r1.log` — SHA-256 `c52393503f4c53b0280a787984bccb855b93818782796fd0a24ce74b23c4e01a`, reports 4 runner tests PASS after reconstructed-source recovery.
- `native-b-executor-profile-r4.log` — SHA-256 `dca13c06bd881c1ee1606ef4a805ab10a9e29fb3f28df7584aaa5bcb0b7a9665`, reports 1 executor test PASS.

Authority used: SC-NATIVEGROUND-001 revisions 36–37,
SC-NATIVEPARAM-001 revisions 17–18, SC-PRECIPCALORIC-001 revision 5, and
SC-SNOWCOVER-001 revision 2.

## Findings

### HIGH — individually sealed days can still be substituted across qualified runs

`DirectGenericColdRunInput::try_new` correctly performs one complete all-days
qualification and constructs private-field `DirectGenericColdDayInput` values.
However, each day retains only `binding`, `day_identity`, and
`qualified_day_count` as evidence of that qualification
(`direct_runtime/03_executor.rs:135–143`). The public daily executor checks only
those values against the current envelope and range
(`direct_runtime/03_executor.rs:1682–1700`). It does not retain or compare one
immutable batch identity, cold-support identity/site/raw-basis seal, or the
qualified run-wide auxiliary/receipt registries.

Consequently a caller can qualify run A and run B with the same full `Binding`,
day count, and day identities, execute A day 0, then pass B day 1. B may use a
different `support_id`, latitude/longitude/elevation, cover provenance, endpoint
registry, and otherwise-disjoint thermal/cover IDs. The persistent owner catches
IDs that were actually consumed by A, but it cannot prove that B day 1 belonged
to A's prospective all-days registry. The daily checks pass, and B's publication
latitude/longitude then controls physical radiation geometry. This defeats the
NP17 immutable-support and before-installation all-days qualification, despite
both individual batches having been valid when constructed.

Bind every private day to one non-forgeable/opaque complete-run seal and persist
that seal through the frame/owner transaction, or expose execution only as an
ordered operation on `DirectGenericColdRunInput` itself. A regression must build
two qualified multi-day runs with identical binding/day count but different
site/support and disjoint auxiliary IDs, then prove A-day0/B-day1 rejects before
cover/owner/frame mutation. Also cover cross-batch endpoint/auxiliary registry
substitution with otherwise valid chronological day identities.

This is the remaining substance of R2's run-level qualification finding. Merely
making the raw day constructor private closed direct field forgery, but did not
close cross-batch composition of legitimately constructed day proofs.

### MEDIUM — retained evidence does not prove the corrected pre-ground phase snapshot

The source correction is correct in both branches: the bare branch projects
`pre_ground_phase` from the immutable `pre_ground` at
`native_ground/resolved.rs:998–1001`, and the occupied branch does the same at
lines 1138–1139. The focused owner test verifies ground-state clock chaining,
but no inspected test asserts that the published pre-phase vector equals the
projection of `pre_ground`, differs from a nontrivial post-phase vector, and
feeds the clock-2-post-to-hydraulic bridge without substitution.

Retain a focused nonzero phase/transport regression that reconstructs both phase
views from the stored states and proves clock 0 post = clock 1 pre, clock 1 post
= hydraulic pre, and hydraulic post = the next clock 0 pre. Until that evidence
exists, R1's source defect is statically closed but its comparator-sensitive
acceptance evidence remains open.

### MEDIUM — present-zero physical invariance is implemented but untested at the owner boundary

The typed `Null | Zero | Positive` seal now preserves a present zero receipt's
event/source identity; zero advances canonical cover completion without creating
a snow store, mixing material, or changing occupied survivor age
(`native_ground/resolved.rs:901–961` and `1038–1099`). Original JSON custody is
retained separately in the opaque daily result. This statically closes R1's
ordinary zero/null conflation.

No owner/executor test in the inspected source constructs a `Zero` endpoint.
The runner test only establishes qualifier admission, and the retained logs list
aggregate counts rather than a zero physical-invariance case. Add bare and
occupied Null-versus-Zero comparisons proving identical physical ground/snow
mass, H, age, and phase evolution, while proving distinct receipt/source custody,
cursor advancement, publication retention, rollback, and retry. This is required
meaningful negative/identity evidence, not a request to alter zero physics.

## Same-review dispositions closed in source

- **First fresh-owner binding:** closed. The requested provider/area binding is
  installed only on the cloned candidate after preflight; the live owner remains
  unchanged on failure. The focused test now starts from an actually unbound owner.
- **NP18 first-arrival and occupied donor admission:** closed. Both use the shared
  physical dry-snow donor validation; ordinary V2 retains supplied provenance and
  no longer applies the legacy diagnostic support grammar.
- **Pre-ground phase source:** source correction closed as described above;
  executed nonzero bridge evidence remains open.
- **Zero/null custody:** source correction closed as described above; physical
  invariance evidence remains open.
- **Numeric slots/full external binding:** closed within one qualified run. The
  qualifier requires local `0/0`, exact external binding/site equality, fixed raw
  basis and first-control sigma; executor rechecks the retained binding/day before
  mutation. Cross-batch support substitution remains the HIGH finding above.
- **Endpoint replay:** closed for in-memory execution. The run qualifier proves
  receipt uniqueness, and the owner persistently rejects/records event and receipt
  keys only on the candidate. Checkpoint behavior remains fail-closed.
- **Combined thermal/proposal/request namespace:** closed. One run-wide auxiliary
  set is pairwise unique and disjoint from all hourly request IDs before owner
  construction; owner also checks current and consumed IDs.
- **Duplicated contextual receipt admission/source clock/checked arithmetic:**
  closed. Shared typed qualification owns binding/day/clock/source/PC5 admission,
  required-nullable DTO fields reject omission, global ordinals and relative
  supports use checked arithmetic, and runner consumes the shared seal.
- **Executable support:** closed for the frozen first control: exact 100 kg m^-3,
  100 micrometre, raw-basis hash/length, UTC site, and sigma 25 m are required.
- **Public raw-day construction and output pairing:** raw construction is now
  crate-private and result fields are opaque, closing direct field/publisher
  pairing forgery. Cross-batch composition through the still-public daily executor
  remains open.
- **Ten-layer pre-mutation guard:** statically present before cold installation and
  the retained focused test reports PASS with unchanged frame on profile/binding/
  day rejection.

## Residual risk and evidence limits

- The runner file was reconstructed after an author overwrite. The package
  truthfully records that it is an inspected additions-only reconstruction, not
  byte-exact recovery of the lost whole file. Four focused tests passed on the
  recovered source, but no full regression has yet bound that recovery.
- The three retained logs report aggregate counts and do not print individual
  test names. Source inspection supports the dispositions above; it cannot turn
  absent cross-batch, phase-vector, or zero-physical tests into executed evidence.
- No ordinary cold trajectory, independent V2 sink reconstruction, V1 connected
  regression, critical full-workspace regression, or performance measurement has
  run on this freeze. Solver/output reviews and the authentic cold control remain
  separate prerequisites.

## Verdict

**HOLD for generic-owner/public-seal acceptance.** The original owner arithmetic,
chronology, rollback, receipt admission, and local replay defects are corrected
in source. Cross-batch day substitution remains a HIGH custody/science blocker,
and the corrected pre-phase and zero-receipt behavior still lack the focused
meaningful evidence required before the first physical cold trajectory. This is
not implementation, full-B, default, or qualified-adoption approval.
