# Qualification scratch executable-copy audit — 2026-12-21

Status: **inventory-only clearance; no deletion performed or authorized by this record.**

Scope is exactly the 133 regular, single-link executable copies selected from
`/workdir/owc.tvpgpR` by all of:

```text
-xdev -type f -links 1 -size 354529976c -perm /111
```

The sorted newline-delimited path list has SHA-256
`d4ec454b50c4f29b0745a15b5d824955d5ad1394903712cf3f5e906a455f1040`.
The sorted NUL-delimited list has SHA-256
`41bd2106795c60ace82ad995c69036facdf5581764c21515f7b49c7f37e13564`.
These two digests, count, root and predicate jointly identify the cleared path
set; root must materialize that exact list in its deletion journal and re-stat
every row immediately before unlink.

Every selected copy was independently SHA-256 checked and matched:

```text
74e72205a5dafb721a06f1d9a1473b0e3774fdc5d3cd91b52858c0fae72faef4
```

The retained recovery reference is
`/workdir/.cache/openwepp/connected-20261220-qualification-01-retained/native-test-binary`:

```text
device=64515 inode=3582659 mode=0555 nlink=1 size=354529976
```

It is on the same ext4 device as the scratch root, lies outside it, and its
record binds it to source commit `71c059a984f170cec99017981ca4ddf4d62fc1a4`
with retention through final disposition and correction-evidence review.

At inventory time the selection occupied 47,152,486,808 logical bytes and
47,154,020,352 allocated bytes. The scratch root contained 12 symlinks and
4,488 nonselected regular files; neither class is selected. No cargo, rustc,
nextest, or openwepp-runner process was live at the final process check.

Conditions for root's separately owned unlink journal:

1. Recreate and compare both list hashes and count; reject any path, inode,
   link-count, size, mode, ownership, device or digest change.
2. Recheck `/proc` cwd/exe/fd use and relevant Cargo locks immediately before
   each batch; abort on a live or ambiguous user.
3. Keep the retained reference, package evidence, frozen executables, source
   and every nonselected scratch entry in the protected inventory.
4. Rehash each candidate immediately before individual unlink; journal and
   fsync each completed cohort. No glob, recursive removal, hardlink rewrite,
   deduplication or deletion of this reference is cleared here.

