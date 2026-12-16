# Native recovery correctness-review custody record

Reviewer: `/root/native_recovery_correctness`
Role: independent primary correctness review, read-only except for this record
Recovery context: this reviewer conversation replaced the pre-outage native
science/correctness conversation. The package explicitly retained the unchanged
prior core reviews and scoped this replacement reviewer to changed recovery
work.

## Evidence classification and wording limits

- **Verbatim retained** sections below reproduce responses still present in the
  reviewer conversation.
- **Reconstructed from retained records** sections summarize earlier responses
  whose original conversation text was lost in the outage or is not present in
  the surviving conversation. They are based on the package ledger, frozen
  hashes, named logs, and reviewer/root messages. They are deliberately not
  presented as verbatim quotations.
- This is custody of already-performed review. It is not a new review wave and
  does not add qualification beyond the recorded bounded dispositions.
- The reviewer did not edit production source, science authority, or the package
  ledger and did not run concurrent Cargo during writer-owned phases.

## Reconstructed from retained records: findings and same-review dispositions

### Core envelope, hourly snapshots, and phase access

Initial replacement scope was the immutable hourly snapshot/phase access and
typed V15 envelope join on uncommitted base `e44182975...`. The unchanged core
mechanism already had independent R2/R3 acceptance and was not reopened.

The reviewer accepted strict envelope identity/chronology/custody, global
receipt uniqueness, packet equality, source-clone isolation, canonical hourly
phase views, and actual late-hour rollback, subject to two blocking findings:

1. The published hourly post-state stopped before material transport. It had to
   include the canonical transport post-state/phases and demonstrate continuity
   with a genuinely nonzero-transfer control. The first dry discriminator
   failed because it had no state-changing transport; that failure was retained
   as `core-transport-poststate-r3.log` rather than relabeled.
2. The generic plant-free join had to reject nonzero PAI, canopy presence,
   `management_pltol`, and non-neutral categorical state before proposal, with
   rollback negatives.

The author added the read-only transport phase access and categorical guards.
The reviewer later verified the corrected source and qualified nonzero transport
evidence. The package records the bounded core mechanism as PASS, reusing the
prior independent reviews; this was not an A/default-adoption qualification.

### Native daily serializer and independent checker

The first placeholder/debug-string serializer draft was rejected and never
claimed as sink evidence. During the typed replacement the reviewer raised two
blocking findings:

- **S1 edge custody:** exact gross amount conversion (`amount_m * 1000`),
  transport mass, transfer-embedded mass, canonical ingress/internal/egress
  lineage and caloric fields, and donor-debit/receiver-credit mass and enthalpy
  parity had to agree.
- **S2 result identity:** the sealed result had to validate run/day/area identity
  against the envelope before serialization.

The same reviewer verified both corrections, including canonical ingress
temperature inversion and source/sink-derived topology. The frozen serializer
source/input cut was retained at validation commit
`05662a567596704288cbe0e4a7b63e0cafe7f205`.

The first independent rain and dry audits then failed by one ULP at exact
producer-aggregate comparisons. The reviewer diagnosed this as a checker bug,
not a scientific tolerance failure: Python 3.12 `sum` did not reproduce the
producer's ordered binary64 `+=` traversal, while an explicit ordered fold did.
The accepted correction changed only the three exact aggregate-parity sites,
including nested hourly phase folds. It retained `math.fsum` for independent
physical closure, every scale, and every threshold. Self-check and checker
identities were:

- checker SHA256
  `3dd459a364cb45d4643237aedf11b83d6b5b16c9178a75c1d3159357f489faa0`;
- self-check SHA256
  `7e9165af173db0b6aa03675596c5ae3d1b07158c0b0615872c8884a714df6d3f`.

The same reviewer verified the self-check and four real dry/rain day audits
PASS. This closed the bounded S1/S2/checker findings; QA-owned private helper
negatives remained separate at that point.

### Day publisher P1/P2/P3

The initial publisher review was HOLD despite seven focused passes:

1. **P1 identity:** bind sink schema/version/run/lane/day/date to the publication
   request before any write.
2. **P2 platform behavior:** non-Unix cleanup could not silently no-op; support
   it or reject the unsupported platform before writes.
3. **P3 typed cleanup:** preserve both primary and cleanup causes, serialize the
   manifest before staging, and clean only attempt-owned files using retained
   file identity. Early manifest-serialization cleanup and raced replacement
   paths required explicit witnesses.

An initial pointer restriction was withdrawn after confirming that
`supplied_pointer` is the exact TOML path string. The r2 ownership test correctly
failed because inode reuse allowed a replacement sentinel to be removed; the
retained open handle correction closed it. Same-review verification on publisher
SHA256 `1ea8775f4bfe79c2edaddc47c82e099dc1e306d413797e2305f3f23e66c4b4c6`
and `native-publisher-finish-complete-r3.log` (11 serial and 11 parallel PASS)
closed P1/P2/P3. The bounded PASS expressly made no non-Unix execution or hostile
pathname-race proof claim.

### Ordinary admission HOLD and correction

The full admission pass remained HOLD after an early passing matrix. The
reviewer's consolidated blockers were:

- duplicated rain-caloric validation required bit-exact enthalpy instead of the
  existing canonical tolerance;
- a later-day 200 K receipt and invalid boundary geometry could pass preflight
  and fail only after day-one publication;
- top-level initial plant state could differ from day zero and be discarded;
- signed years were admitted by incomplete date grammar;
- unknown fields collapsed to `Schema`, lane mismatch to `Binding`, and snapshot
  changes used a non-contract field;
- native-parameter vector lengths were not all checked before indexed access;
- canonical request/rain extraction, provenance and identity checks had to be
  completed before owner installation;
- the native selector had to preserve legacy missing/UTF-8/TOML error precedence;
- evidence was missing for within/outside caloric tolerance, later-day rejection
  with no output, and all three legacy public-entry cases.

The reviewer explicitly did not require whole-object/provenance byte equality
where canonical authority did not require it, and did not invent provenance
authentication.

The first claimed 13-test return did not close the source/evidence gaps and the
review remained HOLD. A fresh finisher produced 15 supplied-native tests plus
three actual public-entry tests, an r5 external 21-check matrix, and frozen
source identities. Same-review verification closed all admission findings:

- `supplied_native.rs`
  `0f25bbec949e65d856debf08648066675546338cf3010cbe3ac277dd7563862f`;
- `supplied_native_runfile.rs`
  `5062978981646873312c6bd571348575d402258046aa23639d49610b87df5fdf`;
- core identity file
  `34b83bd8316f73e5bf03604a5e3db4d8f28bf9ea7dfeb337f8dc36c14f2613dd`.

The bounded admission PASS retained a low residual that UnknownField taxonomy
depended on serde error wording. Root's concrete wrong-type string
`"unknown field"` then demonstrated misclassification. The exact known-prefix
fix plus paired wrong-type/actual-extra-field public-entry tests closed that
edge later; the original failure remains retained.

### Final manifest, public error boundary, and consumer transaction

The reviewer verified the staged, synced, create-only final-manifest mechanism
and strict immutable provenance on runfile prefix `fa0d7728...` and publisher
`77e0e214...`: no truncation/overwrite or stable symlink following, owned-stage
cleanup with nested causes, preservation of both completed day pairs, and
successful retry. Explicit limits were no directory-fsync/crash-persistence
claim, no arbitrary pathname-swap proof, and no non-Unix execution.

The initial public mapper incorrectly used `ParseFailure`; it was corrected to
the closed `SinkCommit` category with bounded diagnostic details preserving
both causes. Stored `invoked_utc` validation was narrowed to the producer's UTC-Z
grammar. The paired UnknownField fix was also verified from 37 focused tests.
Because the runfile changed during that read, the reviewer preserved an
exact-source caveat and required a final frozen binding rather than claiming a
whole-file review of the earlier `fefb...` identity.

The final consumer verification bound:

- runfile
  `2801738bf65fb6c2921c98e5af94244d00d53e3e8de16b7c4b7a834a28f00087`;
- publisher
  `ab5ece4e6e1070575a6587d5c17a838a3ddb40a2147d6033c8c78ebaf2b3e837`;
- supplied-native mapper
  `6e51b252d49c09f4521419f2115ff0d74b441d132ae156737ed530e5cfc95128`;
- errors
  `29f790974c00d52089b403bbc229aaa221606b1022f7d7dda54f6733342be3ff`.

The retained evidence was 40/40 focused tests, a rebuilt binary SHA256
`06a0d4191780b369b1a11be8a554831609a7fac24a967367139cf7a1179ef684`,
and the r6 external matrix 21/21 PASS.

## Verbatim retained: final consumer response

> Static + retained Ran evidence.
>
> No blocking findings. Final consumer scope passes at the frozen source hashes.
>
> Verified:
>
> - Mutation and fault hooks are `#[cfg(test)]` only.
> - Production custody rechecks occur before each day, after candidate execution, and before final-manifest publication.
> - Source mutations return `Binding`, preserve committed bytes, produce no later output, and permit retry after exact restoration.
> - Late day-two publication failure returns `SinkCommit`, preserves day one, leaves no orphan/stage, and retry matches uninterrupted output byte-for-byte.
> - Legacy error precedence, UnknownField classification, bounded SinkCommit detail, and strict UTC-Z retry grammar remain correctly implemented.
> - Evidence records 40/40 focused tests and 21/21 CLI checks passing; the current binary matches recorded SHA `06a0d419…`.
>
> Residual risk: I did not rerun Cargo. Full regression, lint, security, and global/default-adoption qualification remain outstanding.

## Verbatim retained: core/output lint cleanup response

> Static + retained Ran evidence.
>
> No blocking findings. The bounded lint cleanup passes at the four supplied hashes.
>
> - Clippy allowances are function-local and justified by exact custody comparisons, schema field names, and ordered audit transactions.
> - `#[must_use]` is annotation-only.
> - The `checked_mul(...).is_none_or(...)` form remains fail-closed and cannot alter an otherwise valid 86,400-second support interval.
> - `PlantExportTotals` is an internal tuple alias only.
> - No arithmetic order, thresholds, schema, custody behavior, or duplicated logic changed.
>
> Retained evidence shows strict Clippy passing, core focused tests 3+3 passing, output tests 30+3 passing, and the runner serializer test 1/1 passing.
>
> Residual: I did not rerun Cargo; runner files were intentionally excluded.

This response bound the following exact source hashes:

- `supplied_native_contract.rs`
  `e5d754ba7cf4a1828b80991d67652ce4020746d96916ab3fc3a93ff35d1cc6ec`;
- `direct_runtime/03_executor.rs`
  `4aeb7a3dc4f1e646274172e03741215f1a58a4d005553049889f4e1ec603e0bf`;
- `native_ground.rs`
  `a0eba9b879b61f3b4a0a9d6a5b36cc4bcfc6190df60927bc82540e641cc3eaf1`;
- `native_daily_sink.rs`
  `1d9e7ecef9040f4acadf6030422b615f04314e12e058ad59e027ab83903e140b`.

## Verbatim retained: runner lint cleanup response and open LOW

> Static + retained Ran evidence.
>
> Low-severity finding:
>
> - [supplied_native.rs](/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native.rs:1808) applies four Clippy allowances to the entire large test module. Exact-float and long-test allowances should be scoped to affected tests; the isolated import-order and missing-semicolon diagnostics should be fixed directly. The current scope can mask future unrelated test lint issues.
>
> No production correctness findings. Calendar conversion, publication loop behavior, error mapping, admission order, custody rechecks, schema, and test hooks remain semantically unchanged.
>
> Retained evidence shows the disclosed 25-diagnostic failure, subsequent workspace Clippy pass, focused 40/40 tests, and formatting pass. I did not rerun Cargo.

The production cleanup PASS and LOW test-scope finding were bound to:

- `supplied_native.rs`
  `f53229a635698d763578f905067a6b3a56604e0b0e3f315edaed93a2db583cd3`;
- `supplied_native_publication.rs`
  `26d4e9835ed0e8e138b2b8e0176b04559de15aed4e05c563ccc60f5b0df28859`;
- `supplied_native_runfile.rs`
  `8354360dd522732322254913b3a94943b789bea5cfab25057309580dcc35881c`.

Root accepted the LOW finding and assigned removal of the module-wide allows
and direct correction of the isolated style sites after full-regression evidence
collection. That correction was pending same-review verification when this
custody record was written.

## Evidence limits at this custody checkpoint

- Earlier HOLD wording is reconstructed and not verbatim because the original
  pre-outage conversation is unavailable.
- The final consumer, core/output lint, and runner lint responses above are
  verbatim retained responses from this reviewer conversation.
- Test counts and hashes are custody anchors, not substitutes for the cited raw
  logs or a global qualification review.
- Bounded PASS responses did not qualify full regression, docs, lint outside the
  stated scopes, dependency/security gates, snow, empirical calibration,
  performance, or default adoption.
- The latest runner LOW remained open pending the specifically assigned
  test-scope correction and same-reviewer verification.

## Verbatim retained: final runner LOW and authority-assertion fix verification

> Static plus retained Ran evidence.
>
> No remaining finding in this bounded fix scope. The runner lint LOW is closed
> at `supplied_native.rs` SHA256
> `e2cc64547aa4c302ab5c5300703aba453d6f0d8fe9c6e1c8dd84bd379c630bf7`:
> the module-wide suppressions are gone; exact binary64 assertions and the one
> ordered transaction witness have per-test allowances with concrete reasons;
> `sha2::Digest` is at module import scope; and both isolated terminal expressions
> now have semicolons. No production code, admission order, schema, arithmetic,
> custody, or error taxonomy changed.
>
> The authority regression correction is conservative at
> `advisory_linter_authority_contract.rs` SHA256
> `dae8188462a3b7d6a77eeeaeeb74de3ec4dbb324ad1afa6b87369e2424d10b02`.
> It updates the exact expected sets for the already-present NativeParam core
> bindings and NativeGround/NativeParam runner execution bindings. It retains
> sorted exact equality, all prior WAT5/Plant/NativeGround expectations, the
> WAT5 cardinality assertion, and the no-retired-row assertions; it does not
> weaken the test to subset or presence-only matching and does not alter the
> authority map.
>
> Retained evidence: supplied-native runner 40/40 PASS; authority contract 7/7
> PASS; required-suite guards 3/3 PASS; source anti-evasion PASS; strict workspace
> Clippy PASS; fmt and diff-check PASS. The earlier full run remains accurately
> reported as 2,869/2,870 PASS with 39 skips and one stale expected-set assertion;
> the focused 7/7 rerun closes that assertion, but is not relabeled as a complete
> post-fix full-regression rerun. Doctests were still running outside this bounded
> review. The diff-check log is zero bytes and therefore does not independently
> encode its exit status; its PASS attribution relies on the retained command
> custody reported by root. I did not run Cargo.
