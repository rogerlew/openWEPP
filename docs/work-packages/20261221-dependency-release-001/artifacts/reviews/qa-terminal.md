# Independent terminal QA review — `880924111`

Reviewer: `/root/qa_review`, independent of the parent, implementation writer,
and correctness reviewer. This rebinds the initial driver-custody finding, its
accepted fix, the codec-assertion finding, its accepted correction, and the
external wrapper-custody fix.

**Static:** inspected primary retained commands, exit records, JUnit summary,
source/build identities, workflow records, public/structural/protected
comparisons, negative challenges, and wrapper/capture hashes under
`/home/roger/.cache/openwepp/dependency-release-20261223`. **Ran:** no heavy
build, test, workflow, or qualification command by this reviewer; retained logs
are producer execution evidence.

## Findings

No new QA/evidence or maintainability defect found in the terminal evidence.

The sole unresolved required criterion is the accepted external blocker:
`cargo deny check` exits 1 for `RUSTSEC-2026-0543` on the all-version,
non-optional `chrono` dependency of Arrow/Parquet. Its record shows bans,
licenses, and sources pass. This prevents dependency clearance, merge, release,
and activation; it is not waived by the otherwise successful evidence.

## Evidence and fix verification

- Qualification source is `880924111ad84d9f1d748a78218245fe02d51e61`.
  All 28 retained qualification exits are zero except `dependencies=1`; source,
  index, HEAD, untracked-input, and qualification-driver freezes pass. The full
  JUnit summary records 3,226 tests, zero failures/errors, with 42 unchanged
  skips. Format, strict workspace Clippy, doctests, admission, anti-evasion,
  auth11, authority/consumer/assurance checks, root compatibility tests, and
  release builds all exit zero.
- The accepted codec correction is covered by the frozen qualification's root
  compatibility target. It directly verifies Parquet footer codecs for all
  seven new and three legacy formats, while retaining exact null, float,
  metadata, IPC, and malformed-input checks. The corresponding authority-map
  correction has admission and anti-evasion evidence; no policy weakening is
  present.
- Candidate and separately targeted fresh builds each carry the same source
  commit, stable source records, 31 verified inputs, and three recorded
  binaries. `fresh-binary-identity.json` confirms all three candidate/fresh
  executable pairs are byte-identical. Each workflow arm has 14 top-level
  checks, all zero.
- Public comparisons pass for 26 old-to-candidate tables and 26
  candidate-to-fresh tables, including schema/metadata, physical schema,
  ordered values/nulls, compression, and the unchanged signed outlet delta
  `0.23568598088577514 m³`. Protected comparisons retain all 20 daily files;
  structural comparison passes.
- The challenge suite passes its nine negative cases: foreign producer,
  footer/count, CRC/payload/header mutations, and missing/mismatched/escaping/
  absolute manifest paths are rejected. This supports fail-closed comparison
  behavior rather than only a positive-path match.
- The external invocation wrapper exits zero and its before/after SHA-256
  records match. The comparison driver's before/after captured input maps also
  match. This verifies the previously identified orchestration-driver custody
  gap is fixed for the executed run.

## QA verdict

**PASS for the bounded maintenance change and local unmerged reproduction.**
The QA findings raised in this review have been independently rechecked and
accepted. **Overall package disposition remains BLOCKED:** zero-finding
dependency clearance is impossible on the adopted published Arrow/Parquet
graph because of chrono; do not merge, release, or activate this candidate.
