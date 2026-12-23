# q01/q02 native-test-binary release proposal

Scope is exactly the fresh `selection-manifest.json` rows under
`/tmp/owc.zYs3sr` and `/tmp/owc.NZ5EbA`: regular, single-link files whose
basename is `native-test-binary`. Nothing else in either root is selected.

The source establishes the role: `native_argv` copies the current test
executable to `dir.join("native-test-binary")` for an isolated native-runfile
test (`crates/openwepp-runner/src/hillslope/supplied_native_runfile.rs:8707-8711`).
The retained `output/final.json` records in the old roots identify each copied
path as `binary_path` and record its content digest. The two observed copied
binary digests are `51c28745373b6442c56574132b5f9f42f94be3c62db6db64240593eaf3a58cc1`
and `50666fd46582bdfb736a37b8f8de86a4c9bf004747723f48c7b9c46997a2840c`;
their observed sizes are respectively 362315120 and 352888040 bytes.

q01/q02 are completed historical qualification roots. Their raw logs and JUnit
records are retained outside these roots, and the workflow's required release
binaries are durable outside `/tmp`, per the package owner. No exact-byte
receipt, reproduction, or live-consumer obligation has been identified for the
552 isolated copies. Their sidecars, final manifests, inputs, outputs, every
other executable, and all other files remain protected by the manifest and are
not selected.

This is an inventory-only proposal. It requires independent QA approval before
the review-gated script may be run. The script acquires the host heavy-operation
cleanup-owner lock for these two old roots. Their lock inventory is empty;
full03's host-heavy lock and Cargo target govern a distinct root and are not an
applicable mutation-exclusion lock here. The script rejects active `/proc`
cwd/exe/fd users, rechecks identity and symlink ancestry before each unlink,
journals each mutation durably, and verifies the protected inventory and free
bytes after completion.
