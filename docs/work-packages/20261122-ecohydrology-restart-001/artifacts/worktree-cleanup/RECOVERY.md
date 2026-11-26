# Private recovery and completed retirement

Owner: the ecohydrology restart package. Retain the compressed archives, source
inventories/patches, Git bundle/admin archive and proof journals until the owner
explicitly releases their historical evidence obligations. These are local,
private recovery artifacts; publishing this record does not publish their bytes.

Recovery root (requires local sudo):
`/workdir/openwepp-recovery/20261126-reset-cleanup/20261126T203806Z-capture`.

- `inventory/{main,restart,successor}`: original entry/stat/hash inventories,
  Git status, staged/unstaged binary patches and untracked/ignored inventories.
- `python-continuation/{main,restart,successor}`: numbered `.tar.zst` cohorts,
  bound member lists, archive/decompressed hashes, completed journals and
  `RESTORE-PASS`. These are the retained source/evidence archives.
- `git-recovery`: complete bundle including every recorded worktree HEAD,
  worktree administration and primary index archive, and final recovery proof.
- `admin-bundle-restore-proof`: verified Git administration restoration and
  fresh bare bundle import. The failed first bundle-import attempt is retained;
  the corrected `bundle-bare2` proves recovery.
- `retirement-plan.json` and `retirement-journal.jsonl`: exact private plan and
  completed deletion journal. Superseded plans were never executed.

Restore only into a new, empty, non-symlink destination. Verify the selected
archive hashes against the retained journals, then extract that label's cohorts
in numerical order, preserving owners/modes/timestamps. The final directory
cohort restores directory metadata. Verify the recovered files against the
original inventory and archived hashes. Do not extract over an active checkout.

The source archive excludes `.git`; detached pointer files are retained separately
in their inventories. For a new working repository, import the retained bundle
into a fresh Git repository and select the recorded commit/index state without
overwriting restored working bytes. The independently restored administration
provides original index/HEAD state. Do not copy an old absolute `.git` pointer
into a new path or restore old administration over the current shared repository.
The source snapshots include materialized LFS bytes; the Git bundle alone does not.

External symlink targets, Nix stores and caches outside the selected worktree
roots remain governed by their existing custody rules. No Nix pin or external
build target was released by this worktree cleanup.

The verified scratch source restorations under `python-continuation/restore`
are disposable proof copies, not the retained archives. Their separate release
is recorded in the package and restore-release journal. Private capture mode
is 0700; retain this access restriction. Missing pre-existing `/tmp` source is
not reconstructed merely by retaining its surviving Git registration.
