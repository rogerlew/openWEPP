# Independent QA/evidence review — initial cut

Reviewer: `/root/qa_review`, independent of the parent, implementation writer,
and correctness reviewer. Scope: test/gate quality, compatibility coverage,
evidence custody, and package-local qualification/reproduction drivers. This is
an initial review only; it must be rebound to the frozen final diff and results.

Evidence class: **Static:** exact dirty-worktree diff at base
`7e59ce7d4b24d8911acd7490fbdf3e148e129166`; package record; manifests/lock
and `deny.toml`; YAML contract test; qualification/reproduction/comparison
drivers; and raw `execution-01` logs. **Ran:** no build, test, workflow, or
qualification command by this reviewer while implementation is active. Supplied
logs are producer evidence, not reviewer-run evidence.

## Findings

### BLOCKER — mandatory zero-finding dependency criterion remains unmet

Locations: `Cargo.lock`; `artifacts/execution-01/cargo-deny-final.log`; and
`package.md`.

The final recorded candidate `cargo deny check` is nonzero solely for
RUSTSEC-2026-0543 (`chrono 0.4.44`), retained non-optionally through
Arrow/Parquet 59.3.3. The baseline/candidate logs credibly show that the other
recorded leaves have been addressed, but a partial reduction is not clearance.
The package correctly records this as an external all-version blocker. No
dependency-clearance, merge, release, or activation disposition is supportable
unless a qualified resolution changes that fact; adding an ignore is outside
the package authority.

### MEDIUM — final reproduction/comparison evidence needs explicit custody of
its package-local driver set

Locations: `artifacts/qualify.sh`, `run-common.sh`, `compare-public.py`, and
`challenge-comparison.py`.

`qualify.sh` freezes itself and the tracked source diff during its full run,
which is good. The separately run common/reproduction and public-comparison
drivers, however, are untracked package artifacts and are neither included in
that freeze nor self-recorded by `run-common.sh`/`compare-public.py`. The
challenge adapter also imports prior retained scripts by path. Consequently a
future PASS could lack enough identity evidence to establish which comparison
logic actually ran.

Before final disposition, retain a source identity (path plus SHA-256) for all
four package drivers and every imported prior comparator/oracle, record the
exact commands and their exit statuses, and show that those identities stayed
fixed for the candidate/fresh runs. Remove the generated `__pycache__/*.pyc`
files from the reviewable artifact set or explicitly exclude them as generated
non-evidence; they must not be presented as authored driver inputs.

## Non-blocking debt / required final evidence

- The raw focused evidence is soundly scoped: root YAML/Parquet contracts
  passed 5/5; the new YAML compatibility run passed 4/4; and the post-LFS
  affected-crate run passed 124/124. The YAML test directly covers quoted
  scalar preservation, enum deserialization, serialization round trip, and
  duplicate-key rejection. It does not replace the planned assurance,
  management/migration, and full-regression checks.
- The manifest diff retains member `arrow` + `snap` features and root default
  Parquet features, while `compare-public.py` checks schema metadata, physical
  schema, ordered values/nulls, and compression across the 26 retained tables.
  Its present self-comparison is only an adapter smoke check; candidate versus
  old-output evidence, old/new IPC fixture reads, and independently decoded
  new outputs remain required.
- `challenge-comparison.py` appears a bounded path adapter: it changes the
  foreign build input while reusing the historical structural comparator. The
  retained self-check must be accompanied by a candidate/fresh execution and
  hashes of the imported historical modules; do not treat naming reuse
  (`qualified-04`, `fresh-05`, `common-05`) as provenance.
- Required terminal evidence remains absent at this initial cut: format,
  workspace `clippy -D warnings`, doctests, full nextest/full correctness,
  authority/anti-evasion/auth11/assurance, release builds, protected/restart
  workflow controls, frozen terminal diff, and clean-checkout reproduction.

## Initial QA verdict

**BLOCKED pending final evidence, independently of the accepted chrono
blocker.** The narrow dependency/test direction is maintainable and no silent
codec/feature removal is visible in this cut. Re-review the frozen final source
and results, including reviewer-owned verification of any correction to the
driver-custody finding.
