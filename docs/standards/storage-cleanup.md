# Storage cleanup procedure

This procedure keeps storage recovery reproducible without treating build output as automatically disposable. It does not install a timer, authorize automatic deletion, disable host OS cleanup, or replace package retention decisions.

Run a read-only inventory weekly, before a qualification when capacity is low, and before any cleanup proposal. Review storage and perform eligible cleanup monthly; perform additional cleanup as needed within an existing authorized package scope.

## Retention decision

The package executor records each retained item at handoff with its owner, path, purpose or pin, release condition, and recovery route. Classify every proposed path before selecting it:

| Class | Default treatment |
| --- | --- |
| Cargo incremental objects, `.rlib`, `.rmeta`, and object files | Rebuildable; may be selected by an explicit fresh manifest. |
| Current or pinned executable, shared library, hardlink | Retain live. Do not infer a replacement from filename or age. |
| Frozen source, patches, fixtures, raw logs, scientific outputs | Retain durable recovery material outside `/tmp`. |
| Nix environment needed by an unfinished experiment | Retain a package GC pin with identifier, reason, and release condition. |
| Unpinned Nix environments | Follow `tools/dev/nix-lifecycle`'s documented list/prune scope. |
| Obsolete generated executable | Release directly after the exact file clears the retention review. Archive only for an identified exact-byte obligation that permits restoration to replace live custody. |

When no live-user, receipt, reproduction, or other recorded recovery obligation remains, the retention owner may record release and select an obsolete binary for direct manifest-bound deletion under the existing package authority. Cold archive when exact bytes remain needed but the live path does not. Hold ambiguous cases. Age or a newer family variant alone never proves an obligation ended. Review existing cold archives monthly against their recorded release conditions.

### Missing provenance and generated cache

Base generated-cache retention on the file's role and concrete obligations.
Proceed with scoped release when the available evidence establishes the file's
generated role and a review clears live use, pins, receipt requirements and
recovery obligations. This applies even when the source checkout is lost, the
build manifest is incomplete, or the exact binary cannot be reproduced.
Preserve identified dependencies by exact path. Hold individual files whose
generated role or concrete obligation remains unresolved.

Record the provenance gap and restrict the associated historical claim to
the evidence still available. Preserve surviving source, patches, inputs,
logs and required binaries. Carry the provenance gap forward after releasing
the cache. A package-wide hold requires a
named consumer or obligation for the whole target, with an owner and release
condition.

The [2026-10-14 TMP loss summary](https://github.com/rogerlew/openWEPP/blob/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/work-packages/20261005-cold-canopy-capture-readiness-001/artifacts/cleanup-20261014-tmp-loss-summary.json) records the relevant OS temporary-file policy and Native11 loss context; it does not prove individual causation. Do not disable host cleanup implicitly; durable evidence must be outside `/tmp` before relying on it.

## Inventory and proposal

Use the actual mounted filesystem, not a nominal directory size.
Record whether proposed roots cross devices.
Record free bytes immediately before the operation.
Record free bytes after every completed cohort.
Do not treat apparent free space as a promise for another filesystem.

The manifest is evidence for one run only.
It must identify the filesystem and exact object before selection.
It must be regenerated if a path, inode, link count, or owner changes.
An inventory from a closed package can explain history but cannot authorize reuse.

On this host, run these read-only checks against the fixed operational roots:

```bash
df -B1 /workdir /tmp /home/roger
for cleanup_path in /workdir /tmp /home/roger; do findmnt -T "$cleanup_path"; done
du -sh /workdir/.cache/openwepp/targets /workdir/openWEPP/target /tmp
tools/dev/nix-lifecycle list
journalctl -u systemd-tmpfiles-clean.service --since '7 days ago'
systemd-tmpfiles --cat-config
```

1. Record `df -B1`, filesystem device identity, mounted path, and free bytes for every proposed root. Record hardlink counts and reject symlinks or changing paths.
2. Check active Cargo/rustc/nextest/openWEPP users, target ownership locks, and `/proc` cwd/exe/fd users. Acquire and hold the actual locks through mutation; compare lock PID and start time, fail on a live or ambiguous owner, and treat stale lock contents as metadata rather than a live owner. Recheck users immediately before each action.
3. Create a fresh per-run inventory and explicit manifest with path, device, inode, uid, gid, type, mode, link count, size, allocated size, and mtime. Reject symlinked roots or ancestors. Never replay an old manifest such as the 2026-10-14 plan.
4. State the source of capacity pressure and the package's accepted storage budget. Do not use broad `rm`, `cargo clean`, host GC, or a whole-target deletion as a shortcut.
5. Preserve source, evidence, pins, hardlinks, shared libraries, and any path bound by a receipt unless the package has an approved recovery/release decision. Do not change source, build flags, or strip debug information to recover disk space.

Select regular, non-executable compiler intermediates that meet the approved
generated-cache classifier. The default selection is single-link files. A
package may approve release of an entire hardlink group when every name is
verified as a generated incremental compiler output inside one exact cache
root, the observed names account for the full link count, and review clears
every name of live use and receipt or recovery dependencies. Keep a group if
any name is outside that root or remains held. Bind all aliases to one inode in
the manifest, verify the expected link count through removal, and count the
allocation once per inode. Record a fsynced deletion journal and protected-file
inventory before and after. Removing intermediates may require a later rebuild.
Record historical inventories as pre-release evidence where their contents
describe files this operation retires.

Do not remove source because a Git commit exists without checking its retained base,
patches, and hashes.
Do not remove evidence because a report describes it.
Do not remove an executable because another family member has a similar name.
Do not remove a Nix closure because a receipt names a tool path.
Each of those cases needs its stated recovery route and release condition.

## Reviewed cleanup

Use an independent review appropriate to the package consequence before execution. Re-stat every selected manifest row immediately before action. Compare a protected-file inventory before and after, and investigate unexpected changes, including possible host OS cleanup.

The review names the precise manifest, selected batch, and retention exceptions.
It verifies that no scientific source, input, output, or pinned environment entered
the selected set accidentally.
It does not substitute a successful archive command for restoration evidence.
It does not convert an unfinished experiment into a closed one.

For older generic executables, a newest binary per target/family is a convenience retention rule, not evidence that older variants are equivalent. Keep pins, hardlinks, and shared libraries live. Cold-archive a classified older executable only when its obligation permits a restorable copy:

1. Use batches of at most 20 GB raw data, or a stricter package limit.
2. Admit a batch only when current free bytes cover a worst-case archive bound plus the larger of a 125 GB free-space floor and the package's remaining qualification-capacity requirement.
3. Write new archive members exclusively. Record raw, compressed, and decompressed SHA-256 and sizes; fsync members, journals, and directories.
4. Require a completed journal that binds the exact manifest identity and batch slice. Verify decompression before considering retirement.
5. Prove one no-overwrite restore to a fresh destination in a pre-existing, non-symlink parent, including byte hash, mode, and mtime. Keep restoration instructions with the completed journal.
6. Retire only journal-listed originals after fresh stat and raw/archive/decompression verification. Write and fsync a separate retirement journal.

No step may overwrite an archive member, a restore destination, or a prior journal. If interruption occurs during retirement, stop; preserve archive and journals, reconcile verified and deleted statuses against actual paths, and resume only the exact remaining journal entries without overwrite. The next cohort uses a new archive directory and fresh capacity observation; it does not silently broaden the manifest or release condition.

The 2026-10-14 executable helper and receipts are a historical reviewed example, not generic automation: see the [implementation audit](https://github.com/rogerlew/openWEPP/blob/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/work-packages/20261005-cold-canopy-capture-readiness-001/artifacts/cleanup-executables-20261014-implementation.json) and [independent verification](https://github.com/rogerlew/openWEPP/blob/dfd0926b53a5479cbd4a4def42b41d53f3b14b5a/docs/work-packages/20261005-cold-canopy-capture-readiness-001/artifacts/cleanup-executables-20261014-independent-verification.json). That verification passed the archive cohort checks but recorded a TMP protected-snapshot failure; it is not a blanket preservation success. Reuse its implementation only after adapting its hard-coded roots and manifest schema to the new approved scope.

Use `tools/dev/develop` for the pinned development environment.
Use `tools/dev/nix-lifecycle` only for its documented Nix lifecycle operations.
Neither command authorizes a Cargo-target purge, broad host garbage collection, or
the release of a package-owned pin.

## Qualification capacity

Before a qualification, reserve its documented target, output, temporary, and
evidence capacity on their actual devices.
Use a disposable Cargo target for new validation builds unless the run needs a
specific retained target for reproducibility. Budget build outputs separately
from evidence, including the expected size of test executables. At closeout,
retain the exact source, inputs, logs and only the binaries required by a
recorded obligation. Verify their recovery before releasing the disposable
target through the reviewed cleanup procedure. A whole target can be retained
when a named obligation requires it, with its size, owner and release condition
recorded in the package.
Reuse an existing verified source recovery base and retain the exact patch and
input identities for each new cut when that suffices to reconstruct it.
Materialize only the LFS inputs required by the run. A full hydrated source
copy is appropriate when an actual consumer needs it or the smaller recovery
route cannot reproduce the required state.

The [disposable target pilot](../../tools/dev/README.md#periodic-storage-cleanup)
automates release for targets that it allocates privately for opt-in
developer runs. It records the target identity and command status, retains
requested evidence, and checks for surviving run descendants before release.
Held or interrupted targets remain visible in its registry for review.
Existing targets and package-owned pins continue to use their recorded
retention decisions.

The opt-in [development cache pool](../../tools/dev/README.md#periodic-storage-cleanup)
applies a byte budget and filesystem reserve to regenerable Cargo output it
creates. It measures the pool at command boundaries and may release idle
registered targets under its pool lease. Keep evidence and exact binary
obligations outside these pools. An interrupted or unknown entry requires
review before the pool can run again.

If the reserve does not fit, stop before launch and prepare a reviewed cleanup
proposal or request storage direction.
Do not consume the reserve with an archive whose compression ratio is only an
estimate.
Do not use an old target as a new qualification target merely because it has
space after cleanup.

## Operator record

The existing package record names the retention owner and the next release
condition for every exception.
It links the inventory, selected manifest, review, execution journal, and restore
proof when those artifacts exist.
It labels an inventory-only pass as no cleanup performed.
It labels a stopped batch as incomplete and retains its recoverable archive state.

## Closeout

Record actual deleted or cold-archived paths, allocated and free bytes before and after, the exact manifest and journal hashes, protected-file comparison, restore proof, and remaining retention obligations compactly in the existing package's `package.md`. This procedure creates no new package, universal checklist, automatic threshold, or automatic deletion policy. Keep source and evidence recovery material durable; release package Nix pins only after their recorded release condition. Scheduled cleanup, if later proposed, must have an explicit owned cache/environment scope and fail closed on active use or ambiguous ownership.
