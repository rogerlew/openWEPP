# Primary correctness and science review

Reviewer: `/root/correctness_review` (independent of the implementation and
science-reference authors). Scope: SC-NATIVEGROUND-001 revision 44,
SC-NATIVEPARAM-001 revision 23, restart trust/schema/state and transaction
semantics, the independent d8 scenario evidence, and the eventual substantive
Rust implementation diff. This record is preliminary until the implementation
cut and required evidence are stable.

Evidence class: **Static + Ran**. Static inspection used base
`24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d`, the dirty authority cut, the
runtime owner/frame fields, SC-SNOWCOVER-001 restart obligations, and the
retained independent-audit sources/results. Ran independently:

```text
.venv/bin/python .../two_day_input_preflight.py .../inputs/two-day-modeled-v2.json
sha256sum .../inputs/two-day-modeled-v2.json .../two-day-carried-reference-domain.json
jq -e <clock-52/domain predicate> .../two-day-carried-reference-domain.json
```

The preflight reported PASS, 96 physical clocks / 48 hourly requests and input
SHA-256 `d8b9a3a554e513ba73308418f36c455d3ee9c6601af65e7865cc8e7f4b6d4012`.
The retained reference SHA-256 is
`297ea2a852ea99a29f1e1eadaf26e863c4ea286b3c1f516676a58f7e7d17ecef`;
both 10 s and 3 s arms first reject clock 52, and the checked rejection records
show only covered mass outside support.

## Findings

1. **HIGH — fixed, verified statically:** `SC-NATIVEGROUND-001.md`, revision 44 transaction text.
   Separate atomic checkpoint, sink, day-manifest and final-manifest boundaries
   do not by themselves define a recoverable commit order. A process loss after
   the create-only day manifest becomes visible but before checkpoint visibility
   leaves committed output without restart state; replay is forbidden. The
   converse order can expose a checkpoint whose required prefix is absent.
   Authority now requires immutable staged objects plus one create-only marker
   written last, defines pre/post-marker recovery, and retains fault injection
   at each staging/marker boundary. Runtime proof remains pending.

2. **MEDIUM — fixed, verified statically:** `SC-NATIVEGROUND-001.md`, `INV-NATIVEGROUND-044`.
   The invariant requires byte-identical day-one publication and terminal
   custody but does not require equivalence of the resumed day-two sink/day
   manifest or the final manifest's semantics. Add all committed daily
   publication bytes (or an exact list of permitted differences) and final
   manifest semantic comparison. The revised invariant now explicitly requires
   resumed day-two sink/day-manifest and final-manifest equivalence, and the d8
   typed clock-52 failure with unchanged committed prefix. Runtime proof remains
   pending.

3. **HIGH — fixed, verified at consumer milestone:** revision 44 originally persisted cover
   only as `(f,A,D_prev,next_clock)` and described occupied snow too coarsely,
   conflicting with SC-SNOWCOVER-001 OBL-SNOWCOVER-C-002 and the runtime fields.
   The current dirty cut adds exact `N`, site, regime, complete next clock and
   typed occupied-event custody. `SnowCoverCheckpointV1` now reconstructs
   through the checked constructor and bit-compares exact N; site/regime/clock
   are checked as part of restore. Occupied material validation remains a
   separate open finding below.

4. **MEDIUM — acceptance-evidence gap:** `artifacts/independent-audit/protocol.md`
   requires alias/cancellation mutations for carried/proposed cover, history as
   material, endpoint timing, drainage history, area normalization and contact
   sign, but the retained result has no mutation results. `field-lineage.md`
   also still says input locators are pending after d8 was frozen. This does not
   invalidate the bounded domain-failure characterization; it blocks use of
   this record as the package's independent science acceptance.

## Bounded evidence disposition

The d8 artifacts support only this conclusion: the supplied input is admitted,
the independent carried reference reaches the same first unsupported clock in
both refinement arms, and the failure is the existing strict lower
covered-mass support boundary. They do not establish a completed snowy 96-clock
trajectory or restart correctness. A bounded result must separately prove d8
supported-prefix fresh-process equivalence and identical fail-closed behavior,
plus a distinct predeclared in-domain completing V2 mechanics case. Overall
snowy completion remains HOLD.

Final Rust/source review, tests, fix verification and verdict: **pending**.

## Primitive custody checkpoint review

Reviewed the uncommitted `snow_cover.rs` and
`precipitation_caloric.rs` primitive cut while the consumer codec remained in
progress.

5. **HIGH — fixed, verified at consumer milestone:** `snow_cover.rs`, `SnowCoverCheckpointV1`. The inspected DTO
   omits `SnowCoverState.shape_exponent` (`N`) and restore recomputes it from
   `sigma_topo_m`. Revision 44 and OBL-SNOWCOVER-C-002 require exact persisted
   N custody. Persist N explicitly, verify exact equality with the
   constructor-derived value, and reject an altered N before returning state.

   The stable cut persists `shape_exponent`, reconstructs through `new`, then
   compares its exact bits. The focused round-trip/N mutation test passed.

6. **MEDIUM — fixed, verified at consumer milestone:** `snow_cover.rs`, `checkpoint_v1` /
   `restore_checkpoint_v1`. Export is infallible and emits an `"unsupported"`
   regime record, while restore rejects every regime except `"selected"`.
   Thus a method documented as exporting complete committed custody can mint a
   record guaranteed not to restore. For this selected-regime package, reject
   unsupported state through a typed fallible export before bytes are emitted,
   or restore the exact regime if canonical authority admits it. The stable cut
   makes export fallible and returns `UnsupportedScope` before minting a record.

7. **MEDIUM — fixed, verified statically:** the caloric design retains external
   witness origin separately from canonical producer receipts and routes
   restore through `admit_external_dry_receipt`, which is the correct science
   boundary. The new public checkpoint/re-admission surface should be mapped in
   SC-PRECIPCALORIC-001. Revision 6, `INV-PRECIPCALORIC-005`, the symbol map,
   Binding Exposure Index and changelog now bind that custody without changing
   solver or receipt physics.

One snow-cover focused test passed. A meteorology command observed transient
compile errors while that file was actively being edited; it is not terminal
evidence and must be rerun only after the source writer declares a stable cut.

## Consumer checkpoint V2 milestone

8. **HIGH — fixed statically; real day-terminal test pending:** `native_ground.rs:2889-2990`. Occupied restore formerly reran the
   arrival constructor from the original endpoint receipt and requires that
   result to equal the persisted current layer/upper/lower material. After any
   subsequent GenericCold clock, snow mass, heat, temperature/layer age and
   partitions evolve while the original receipt remains unchanged. The source
   clock also remains the arrival clock while cover advances. Consequently a
   real midnight checkpoint rejected its own serialized state. The current cut
   correctly re-admits the original external receipt without replaying arrival
   and then retains current evolved values. However,
   `evolved_generic_cold_snow_from_checkpoint` now reconstructs the canonical
   density-100 GenericCold layer from current upper M/H/age, requires no lower
   partition, enforces cold temperature support, and compares the complete
   layer exactly before construction. A real day-terminal round-trip and
   per-coordinate mutation set remain required evidence.

9. **HIGH — fixed statically; prefix proof remains at Direct boundary:** `native_ground.rs:2024-2068, 2889-2929`. Restored
   `generic_cold_endpoint_ids` are checked only for uniqueness/nonblank content.
   They are not cross-checked against the occupied event's exact
   `event:<event_id>` and `receipt:<receipt_id>` entries. Removal or replacement
   by arbitrary strings silently weakened replay protection. The correction
   now requires both current entries and rejects removal/duplication. The
   correction additionally binds supplied admission's
   `event_id = source.clock.ordinal + 1`, closing a crossed historical-event /
   current-receipt substitution. The Direct restore must still bind the exact
   complete historical prefix to the requalified day input.

10. **HIGH — regressed; see finding 21:** consumer decode accepts legacy V1 but
    always reserializes V2. Existing Direct RME restore compares the reserialized
    bytes to the retained consumer bytes at `direct_runtime/00_core_frames.rs`
    lines 3077-3082, so a genuine V1 checkpoint is rejected. Verify a frozen V1
    byte fixture through the real Direct/RME restore and implement
    version-aware canonicalization/migration after authentication. The current
    serializer emits version 1 and skips all new fields for a bare owner, but
    its current intermediate `Value` representation no longer preserves the
    original field order. A dedicated V1 serializer and frozen pre-change byte
    fixture through real Direct/RME restore are required.

11. **MEDIUM — partially fixed; canonical-version ambiguity remains:** the three V2 fields use
    `serde(default)` to decode V1, which also admits a V2 object with one or all
    required fields omitted. Consumer restore should distinguish V1 absence
    from V2 required empty/null values. Current mutations cover only N, witness
    count and upper mass; they omit version/field presence, source clock,
    stage, endpoint lineage, receipt provenance, layer/age, lower partition,
    and canonical bit-sign custody. Raw presence checks now reject an omitted
    V2 field, and V1 now rejects explicit V2 fields. V2 with all three fields
    present-but-empty is still accepted and then reserialized as V1. Reject an
    empty V2 owner (or
    define and preserve a canonical bare-V2 form). Mutations still need source
    clock, stage, crossed event/source, receipt provenance, every layer/age
    coordinate, lower partition, field presence, and canonical bit-sign cases.

12. **MEDIUM — fixed, verified statically:** SC-NATIVEGROUND, SC-NATIVEPARAM
    and SC-PRECIPCALORIC headers now declare versions 44, 23 and 6 respectively.

Ran against the stable milestone:

- cover checkpoint round-trip/N-regime mutation: 1 passed;
- caloric external-witness checkpoint/re-admission: 1 passed;
- arrival-instant GenericCold checkpoint/mutations: 1 passed;
- current unoccupied V2 checkpoint round-trip: 1 passed.

The earlier passing cases did not exercise the corrected portions of findings
8 and 9 or the remaining portions of findings 10 and 11. The current static
cut now does compare the canonical derived layer and partition coordinates;
real day-terminal and expanded mutation evidence remain pending.

## Direct supplied-V2 checkpoint milestone

Static inspection of `direct_runtime/00_core_frames.rs` found the immutable
hydraulic projection complete for the fields intended to be static across
days. The omitted layer theta/frozen coordinates and same-pass infiltration
are day-varying operands supplied by the requalified next-day packet, not
unrecorded persistent state. Restoring exact native consumer state plus plant
stress and retaining caller-supplied qualified percolation/subsurface inputs is
therefore the correct ownership split. The following blocking custody defects
remain.

13. **HIGH — fixed statically; mutation evidence pending:** The
    supplied export/restore no longer calls the RME-only
    `is_first_native_midnight`, and a real release CLI stopped after actual day
    one then resumed in a fresh process to the same expected day-two NG-E-003
    boundary. Restore now binds next cover clock 48 and derives exact endpoint
    and rain-receipt prefixes from requalified inputs. Restore now also builds
    the exact committed request-ID set from every qualified prefix-day request,
    extends it with every requalified cold thermal and cover-proposal ID, and
    compares exact set equality with the restored consumer's complete
    `consumed_interval_ids`. Qualification already rejects duplicate/aliased
    request and auxiliary identities. Missing, extra and alias mutations remain
    required execution evidence.

14. **HIGH — fixed statically:** The
    checkpoint now persists sorted `supplied_receipt_ids` and restores the set.
    This set is read at
    `direct_runtime/03_executor.rs:1889-1896` to reject a rain receipt already
    consumed on a prior day, and populated only after commit at lines
    2035-2042. Clearing it permits a day-one rain receipt ID to be reused on
    resumed day two. Restore now checks canonical ordering and compares the
    exact committed set reconstructed by the runner from authenticated prefix
    envelopes. Duplicate/cross-day mutation coverage remains pending evidence.

15. **HIGH — narrowed export strict-cursor trust gap:**
    `direct_runtime/00_core_frames.rs:3172-3205,3229-3272`. The checkpoint's
    `committed_day_interval_id` is compared only to the public caller context,
    never to the freshly qualified day's `day_identity.day_interval_id`.
    Restore now compares the day interval to the freshly qualified cold day and
    next ordinal to the restored cover. Export now cross-binds the context day
    ordinal to the consumer's last interval, exact end time and next cold clock.
    It still never validates `context.committed_day_interval_id`; a correct
    ordinal with an arbitrary interval ID can mint canonical checkpoint bytes
    that restore necessarily rejects against the requalified day identity.
    Require interval ID equal to ordinal plus one (the admitted supplied/day
    publication invariant), or pass the qualified day identity into export.

16. **HIGH — fixed statically:** Revision 44 requires the restart
    record to contain and reverify the V2 cold-support identities, including
    both engine-owned optical asset identities. `DirectSuppliedNativeV2CheckpointDto`
    now contains canonical IDs, digests and lengths for both engine V1/V2
    bases and compares them with current identities before owner construction.
    Fresh cold qualification independently binds the exact supplied V1 support.

17. **MEDIUM — fixed statically:** Direct and runner now require exactly 64
    lowercase hexadecimal characters for runfile, supplied input, sink,
    day-manifest and externally supplied checkpoint digests.

No Direct supplied-V2 checkpoint test was present in the inspected milestone.
Strict Clippy PASS was reported by the source writer but not independently
rerun in this bounded static review.

## Runner trust and recoverable publication review

The explicit CLI `--supplied-native-checkpoint-sha256` is the external trust
root: it has canonical digest grammar and must equal both marker content and
actual checkpoint bytes. The marker does not qualify itself. Its context is
subsequently compared to the authenticated checkpoint DTO by Direct restore,
while current runfile/supplied bytes are independently rehashed and the whole
document is requalified. This trust direction is correct.

18. **CRITICAL — fixed statically; execution evidence pending:** Normal stop
    derives manifest bytes and writes checkpoint/stage custody before day
    publication, then installs the marker last. Markerless recovery now checks
    the externally supplied checkpoint digest, validates the transaction and
    exact sink/manifest hashes, reconstructs the canonical manifest, and calls
    Direct restore so checkpoint/context/prefix custody is authenticated before
    either `publish_native_day` or marker creation. A forged stage can no longer
    poison a create-only visible day before checkpoint rejection. Genuine
    subprocess-abort and mutation evidence remain pending.

19. **HIGH — fixed statically under the declared external-caller protocol;
    execution evidence pending:** A create-only, self-contained envelope is now installed before
    the checkpoint, sink stage, manifest stage and transaction. Recovery can
    use envelope bytes for any missing component, while an existing conflicting
    component fails closed. Before envelope serialization or its first atomic
    link, the runner now emits a schema-tagged checkpoint digest/day receipt to
    stderr using `write_all`, newline and explicit `flush`; any write/flush
    failure returns before envelope visibility. A separately running caller
    that captures the pipe or redirects stderr therefore retains the trust root
    even if the child dies immediately after the envelope link. A death before
    the handoff leaves no envelope/day object and permits a fresh run. The
    genuine-abort test must prove the parent received this receipt for the
    envelope-only and each later boundary; run instructions must require
    external capture rather than recovering the digest from package files.

20. **HIGH — fixed statically; hard-abort evidence pending:**
    `supplied_native_publication.rs:419-465` installs the final-path result hard
    link before the day-manifest hard link. A hard process loss between links
    bypasses in-process cleanup and leaves an orphan result. The current
    recovery compares exact candidate bytes, creates the missing canonical
    manifest and revalidates the pair. Genuine subprocess-abort evidence is
    pending.

The fresh-process d8 execution proves the ordinary stop/resume path and same
science failure, but it does not exercise findings 18-20. Full snowy completion
remains HOLD independently of restart correctness.

21. **HIGH — fixed statically; frozen-byte execution evidence pending:**
    `native_ground.rs:1931-1943` now serializes legacy bare-owner checkpoints
    through a dedicated `NativeGroundCheckpointV1Dto` in historical struct
    field order rather than a lexicographically ordered `serde_json::Value`.
    This removes the identified Direct canonical-byte regression. A frozen
    pre-change V1 byte fixture through real Direct/RME restore is still required.

22. **MEDIUM — fixed statically; race-hardening residual:** Resume with an
    existing marker now requires the marker, sink and day-manifest paths to be
    regular files, verifies exact bytes against checkpoint-context hashes, and
    regenerates the canonical manifest from a fully validated sink/publication
    request for exact comparison. Static symlink/path substitutions therefore
    reject. The `symlink_metadata` followed by path-based `fs::read` remains a
    check/read race under a concurrent hostile filesystem; no such adversary is
    declared in this package, but a no-follow descriptor read would be required
    if that security model is intended.

23. **Static transaction/confinement verification:** The envelope is installed
    with the existing file-synced create-only hard-link primitive, so process
    visibility is atomic and an existing target is never replaced. Envelope
    transaction hashes cover checkpoint, sink and manifest bytes, and its sink
    and manifest digests must equal the restart context. Recovery output paths
    are derived only from the requalified run/config run ID and numeric day
    identity; no envelope field selects an output path. Existing component
    bytes are preferred only when they match the authenticated transaction;
    conflicts reject before output mutation. Host/power-loss directory
    durability is not established by the current process-abort evidence.

24. **MEDIUM — trust-critical duplicated prefix logic:**
    `supplied_native_runfile.rs` independently reconstructs the exact rain
    receipt and request-interval prefix and repeats the Direct restore argument
    plumbing in both markerless and marker-present branches (approximately
    lines 432–475 and 551–595 in the inspected cut). Future drift could admit
    different checkpoint history solely according to marker presence. Route
    both branches through one qualified-prefix/restore helper, or retain an
    explicit justification and one cross-branch mutation matrix. The stop path
    also rebuilds marker context after publication rather than retaining and
    comparing the pre-envelope context; this is a smaller mirrored-custody
    maintenance risk.

## Frozen-source final-review checkpoint

Evidence class: **Static + inspected Ran logs**. The reviewed frozen source is
base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` plus the tracked diff recorded
at `artifacts/validation/source.json`: SHA-256
`e2a7f6e30531b2ec098ea80f504443a5b3d2440197152c8a5c2c78baed01ffb2`,
UTC `2026-12-18T08:53:33.002041+00:00`. The retained
`validation/frozen-source.diff` independently hashes to the same value. The
package-scoped Rust-source diff for the orchestrator, meteorology and runner
files hashes to
`92858484f38cbf9e7f057667b40e2c9f0de5450555a9d3a5a66dda5eb3a11d11`.
Terminal common gates were still orchestrator-owned and running during this
checkpoint, so they are not claimed here.

25. **CRITICAL — open source blocker:**
    `crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:358-594,595-842`.
    A second resume after successful checkpoint completion is not rejected as
    an already-complete record before owner/output mutation. The runner
    authenticates the original day-one checkpoint, restores it, re-executes
    day two, accepts the existing identical day-two pair, and accepts the
    existing semantically identical final manifest. This violates revision 44's
    explicit already-complete-record and completed-run-replay rejection. Add a
    pre-mutation completed-run guard authenticated against the current complete
    output inventory. It must reject a present valid final manifest, while a
    missing final manifest after an interrupted final-manifest write must still
    permit the one checkpoint retry described below.

26. **HIGH — missing supplied-restart late-failure/retry evidence:**
    `supplied_native_runfile.rs:595-817`,
    `artifacts/live-restart-prefix/`. The retained live d8 artifact demonstrates
    one fresh-process resume reaching the expected clock-52 `NG-E-003`, but it
    retains no invocation/error receipt for two identical attempts. The test
    `day_two_manifest_publication_failure_rolls_back_only_day_two_and_retries_exactly`
    starts from initialization and therefore does not exercise retry from the
    same supplied-V2 checkpoint. Add a restart-arm ordinary returned-error case
    which uses the same checkpoint/digest twice, asserts the same typed late
    day-two failure, and proves the day-one bytes remain unchanged with no
    day-two or final-manifest publication after both attempts. The frozen d8
    case should supply the required NG-E-003 equivalence when practical; a
    separate qualified late-publication fault can prove completing retry
    mechanics but does not replace the d8 typed-failure claim.

27. **HIGH — missing supplied-restart final-manifest interruption evidence:**
    `supplied_native_runfile.rs:818-842,2679-2770`. The stage/install fault
    tests run from initialization. They show the shared final-manifest primitive
    cleans its owned stage and permits exact publication retry, but do not prove
    the revision-44 path's required retry from the same checkpoint. Static
    ordering is otherwise correct: resumed day two commits before final
    manifest creation; a returned final-manifest fault leaves the checkpoint
    and both day pairs available; retry can restore day one and exact-retry
    validate day two. Add checkpoint-resume rows for both stage and install
    faults, preserving both day pairs, leaving no final/stage after failure,
    installing the final manifest once on the same-checkpoint retry, then
    exercising finding 25's completed-run rejection before solver/output
    mutation.

28. **MEDIUM — negative mutation matrix overclaims semantic guard coverage:**
    `supplied_native_runfile.rs:2261-2337`. The outer test decodes the canonical
    checkpoint to `serde_json::Value`, mutates it and reserializes it. Without
    JSON insertion-order preservation, several rows reorder otherwise unchanged
    fields and therefore reject at the canonical-byte check before reaching the
    named semantic guard. The `profile` row alters only plant-stress bits, and
    the `consumer-state` row creates invalid inner JSON rather than a valid
    altered state. Retain canonical outer bytes while changing/recomputing the
    intended coordinate, or use typed canonical DTO construction, and assert
    the expected error boundary for actual history/profile/inventory/numerical
    state mutations. Lower-level consumer tests remain useful but do not prove
    the full runner trust seam.

Verified fixes in the frozen cut include exact cover `N`/site/regime custody,
external caloric-witness re-admission, evolved occupied-layer reconstruction,
V1 byte-compatible real Direct restore, required V2-field presence, exact
receipt/request/thermal/cover consumed prefixes, optical asset identities,
canonical digest grammar, external pre-envelope digest handoff, envelope-first
markerless recovery, regular/semantic prefix checks, orphan-result recovery,
and centralized `qualified_restart_prefix_ids`. Inspected focused logs report
PASS for the genuine seven-boundary subprocess-abort matrix, frozen V1 Direct
restore, stop/resume and markerless equality, negative paths, custody
mutations, and focused strict Clippy. Those logs do not close findings 25-28.

Current disposition: **HOLD** on bounded restart mechanics until findings
25-28 and terminal exact-source evidence are closed and independently
reverified. Full snowy 96-clock acceptance remains separately **HOLD** at the
retained covered-mass optical-support failure; no restart result may be used to
claim completed snowy science.

## Correction-batch fix verification

Evidence class: **Static + inspected Ran logs**. This bounded recheck covered
only findings 25–28 and the related orphan-publication correction. At the
review instant, the base-to-current binary diff for
`supplied_native_runfile.rs` and `supplied_native_publication.rs` hashed to
`862e141bf7883b936cdd3e79a2b1f94fbdf59448071e658cf8d10c8eb174e4b0`.
The orchestrator had not yet published the new whole-package frozen-source
record, so terminal identity remains subject to the planned broad freeze
recheck.

- **Finding 25 — fixed and same-reviewer verified.** A resume request now
  checks the requested final-manifest path immediately after full V2 input
  qualification and before hydraulic restore inputs, checkpoint restore or
  solver invocation. Any existing regular final manifest returns typed
  `supplied_native_v2.restart_completed`; a missing final manifest remains
  eligible for the one recovery retry. The checkpoint-resume final-fault test
  executes both stage and install faults, retries each once, then proves a
  third resume rejects. `focused-resumed-final-retry.log` reports PASS
  (SHA-256 `973a75a64a5cf02555d353fd6ee1e04930026446b695efc63ad7745371c6c7bb`).
- **Finding 26 — fixed and same-reviewer verified.** The actual frozen d8 input
  stops after day one, then uses the same checkpoint and digest for two resume
  attempts. Both return `CLIHILL-E-021` with `generic cold optical response`,
  preserve the exact day-one pair and create neither day-two output nor final
  manifest. `focused-d8-late-retry.log` reports PASS in 259.92 s (SHA-256
  `2cefccd7c4ce192d16fbdb2958745a89829ed3fe42e10c65c2c437bce184ac61`).
- **Finding 27 — fixed and same-reviewer verified.** Both final-manifest fault
  rows are now entered through stop/checkpoint/resume. They retain both daily
  pairs after the returned fault, leave no final manifest, accept one identical
  same-checkpoint retry and then reject completed replay while preserving final
  bytes. This is the same PASS log cited for finding 25.
- **Finding 28 — fixed and same-reviewer verified.** The runner matrix now
  edits canonical production bytes without reordering the outer DTO and, for
  inner consumer fields, decodes/re-encodes only the canonical byte vector.
  It reaches distinct valid mutations for schema, cursor, area, context,
  receipt inventory, hydraulic profile, consumed history, plant-stress state,
  optical seal and consumer thermal state; every row checks its typed semantic
  boundary and protected-prefix/no-write behavior. The final matrix plus strict
  runner/workspace Clippy PASS in
  `focused-canonical-semantic-mutations-freeze-2.log` (SHA-256
  `1e517a7779cd21a0e30c1a219802774c846159ec9b7f9ca3d882711612acc752`).

The orphan-result exception is also correctly narrowed: ordinary
`publish_native_day` remains fail-closed for an orphan pair, while only the
markerless path that has already authenticated checkpoint, transaction,
candidate sink and canonical manifest calls
`recover_authenticated_native_day`. The formerly failing ordinary publisher
test now passes in `focused-scoped-orphan-recovery.log` (SHA-256
`153a649fd13cda6c57c6435a341c638999d3fa5c1104d3c9d69f0949ec760471`).

**Remaining blockers:** none within findings 25–28. Bounded mechanics approval
still depends on the orchestrator's new exact-source freeze and broad terminal
evidence reconciliation. Full snowy 96-clock science acceptance remains HOLD
for the unchanged, authority-retained clock-52 covered-mass support failure.

## Final substantive-freeze disposition

Evidence class: **Static + inspected Ran logs**. The final substantive source
freeze is base `24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` plus tracked diff
SHA-256 `5ea2a782cfbea4e3a2d7946cebf15f9add1fb3f4c755a290a6a5c7dd73518d65`
at `2026-12-18T09:48:09.683262+00:00`, as recorded in
`artifacts/validation-final/source.json`. I independently verified both the
retained `frozen-source.diff` and the live base-to-current binary diff hash to
that exact digest; `git diff --check` passes.

All correctness findings 1–3 and 5–28 are fixed and same-reviewer verified for
the bounded restart mechanics. In particular, the final ten-row canonical
mutation matrix reaches actual consumer history and thermal state plus receipt
inventory, hydraulic profile, plant stress and optical identity guards without
outer-map reordering; its final focused test and strict Clippy both PASS.
Ordinary orphan publication remains fail-closed, authenticated markerless
recovery is scoped, completed replay rejects before restore/solver entry,
final-manifest interruption permits exactly one same-checkpoint retry, and the
actual d8 checkpoint produces the same typed NG-E-003 failure twice without
changing the committed prefix.

**Bounded mechanics correctness verdict: PASS conditional only on** the
orchestrator's exact-freeze terminal gate batch and the independently required
one-binary CLI evidence/reconciled checksum receipt. No remaining production
source or focused-evidence blocker was found in this review scope.

This verdict does not close finding 4's full independent-science mutation
campaign and does not claim snowy completion. The supplied d8 trajectory still
stops at the authority-retained clock-52 covered-mass optical-support boundary;
full snowy 96-clock science acceptance therefore remains **HOLD**.

## Terminal evidence reconciliation

Evidence class: **Static + Ran evidence inspected; checksum verification ran by
reviewer**. The live tracked diff still hashes to the sealed
`5ea2a782cfbea4e3a2d7946cebf15f9add1fb3f4c755a290a6a5c7dd73518d65`.
The final validation records show PASS for whitespace/diff-check, package
admission, all affected exposure/unit checks, anti-evasion, formatting, strict
workspace Clippy, doctests, AUTH11, build, and the full nextest profile. The
full profile ran 3025 tests with 3025 passed, 41 skipped, in 1294.566 s.

`cargo deny check` remains nonzero for ten pre-existing dependency advisories
or yanks. I verified every named affected package/version is identical in the
base and frozen lockfiles; this package changes only the existing meteorology
package's dependency list to include the already-locked `serde`. These inherited
repository holds are not introduced or widened by the reviewed source.

The retained common-binary CLI evidence uses binary SHA-256
`1072eaf9dc736b5f0cbacd06b775e698162eac6ba8fdb2c16a284b34a1608ef9`
for every uninterrupted, stop, resume, retry and completed-replay invocation.
The completing dry case has byte-identical day-one/day-two result and manifest
pairs, unchanged protected day one, semantically identical final manifests
after the explicitly allowed argv/time/root-path differences, and typed
completed-replay rejection without file mutation. The snowy control has exact
day-one result/manifest hashes across uninterrupted and restart arms; the
uninterrupted, resume and retry executions all return the same
`CLIHILL-E-021` / `NG-E-003 generic cold optical response`, with no day-two or
final-manifest file. I ran `sha256sum -c` against the non-self-referential
`final-cli/SHA256SUMS.txt`; every retained entry passed.

**Final correctness disposition:** bounded supplied-V2 restart mechanics
**PASS** for the sealed source. There are no remaining correctness findings or
missing mechanics tests in this package scope. Full snowy 96-clock science and
the package's wider independent-science acceptance remain **HOLD**, because the
same retained clock-52 covered-mass support failure prevents completion; the
mechanics result does not relax or tune that physics boundary.
