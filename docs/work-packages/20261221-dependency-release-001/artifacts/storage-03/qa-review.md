# Independent QA review — q01/q02 native-test-binary release proposal

Reviewer: `/root/qa_review`, independent read-only cleanup reviewer.

**Static:** read `docs/standards/storage-cleanup.md`,
`retention-rationale.md`, `selection-manifest.json`, and
`delete-approved.sh`; inspected current selected-file identities, mount, active
users, and operation locks. **Ran:** no deletion or mutation command.

## Scope and retention findings

The reviewed manifest SHA-256 is
`2579d3914b4d5b01856831266a4b0b9259087c332a332616a7a0b188d37c842b`.
It selects exactly 552 `native-test-binary` files: all are regular, single-link
files on device 64514, with no duplicate path/inode and no symlink ancestor.
Current lstat fields match every selected row. The total selected allocation is
197,398,908,928 bytes (197.4 GB); 276 rows are under each approved completed
q01/q02 TMPDIR root. The 17,338 protected rows are disjoint and are not a
selection expansion.

The retention rationale is adequate: these are isolated copies of native test
executables, while raw logs/JUnit, sources, fixtures, manifests, outputs, and
the durable workflow release binaries remain retained outside the selected
TMPDIRs. No exact-byte, live-consumer, receipt, hardlink, or reproduction
obligation for these copies was identified. The active full03 process uses a
distinct Cargo target and a distinct TMPDIR; `/proc` inspection found no
consumer under either selected root. The current `/tmp` mount is device 64514
with 125,362,565,120 bytes free before release; this review does not authorize
any broader cache cleanup.

## Script safety assessment

The reviewed script SHA-256 is
`34f019c5dc372c43847dba8bb0821165721563eb32a1465a84df9e01b586b930`.
It is default-no-op, requires the explicit approval switch, refuses an existing
journal, takes an operation-specific nonblocking lock, rejects active root
users, checks selected path ancestry and identity immediately before each
unlink, fsyncs the per-entry journal and directories, and snapshots/verifies
protected files before and after. It neither follows selected symlinks nor
touches the active target/root.

### Required execution condition — manifest/script identity

The script revalidates every row, but it does not itself require the reviewed
SHA-256 of the manifest or script. Before execution, the operator must
recompute and record equality to both SHA-256 values above for the exact
manifest and script passed to the command. If either differs, stop and obtain a
new independent review; do not rely on a same-name replacement manifest. This
condition preserves the review's exact selection boundary without broadening
scope.

## Bounded approval

**APPROVED, conditional on the identity check above.** Only invoke the reviewed
script once against the two named completed roots, the named manifest, and a
new journal path. Retain the fsynced journal, protected before/after snapshots,
and post-release free-space record. Any active user, identity drift, existing
journal, failed protected comparison, or unexplained post-state stops the
operation; do not retry through a broader deletion.

## Executed-result verification

**Ran evidence inspected:** `execution-preflight.sha256` and its verification
log match the exact reviewed manifest and script SHA-256 values above. The
operation exited 0. `deletion-journal.jsonl` contains exactly one start and one
complete record, plus 552 unique `verified` and 552 unique `deleted` records;
there is no duplicate or unjournaled selected path.

The protected before/after inventories each retain 17,338 rows and have the
identical SHA-256
`04fcadd0fb14fd9a59e6e338a2e3ca9b505616a28c5ea5e5caba46f822a58974`.
No selected `native-test-binary` remains under either retired root. The journal
records free space rising from 148,486,041,600 to 345,884,364,800 bytes, which
is consistent with the manifest's 197,398,908,928-byte selected allocation.

The active full03 qualification remains on its distinct
`/tmp/openwepp-dependency-release-20261223-target`; observed live test processes
are executing from that target, not either retired TMPDIR root. No active q03
root or target was selected or altered.

**EXECUTED VERDICT: PASS.** The reviewed, bounded deletion completed with its
identity precondition, per-file journal, protected-file preservation, and
active-run isolation intact. No additional cleanup is approved by this review.
