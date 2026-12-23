# Independent terminal remote-closure QA review — waiver-03

Reviewer: `/root/qa_review`, independent of the package author and
implementation writer. Scope: published remote provenance, remote fresh build,
workflow/comparison closure, and custody of the external build-identity helper.
This reuses unchanged qualification-03, candidate workflow, pre-publication,
cleanup, and prior same-reviewer fix-verification evidence by exact identity.

**Static:** inspected retained publication/clone/build/workflow commands and
exits, remote provenance, binary/source records, comparison outputs, negative
challenges, and before/after driver hashes. **Ran:** no build, test, clone,
workflow, or publication command by this reviewer; all execution results cited
are primary producer evidence.

## Findings

No QA, custody, compatibility, or reproduction defect found.

## Remote evidence verified

- Publication succeeded from the reviewed fast-forward:
  `origin/main` and the detached remote clone both resolve to
  `b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9`. The clone transcript records
  HTTPS `--depth 1 --single-branch` acquisition, no Git alternates, its own
  `.git/lfs` storage, 111 materialized LFS entries, successful LFS fsck, and
  clean status.
- The remote build used the new empty
  `/tmp/openwepp-dependency-release-20261223-remote-target` under the matched
  Nix path. Its source/input maps match, remote cargo-deny exits zero under the
  scoped waiver, and all three release binaries are byte-identical to the
  qualified candidate. The external identity helper's initial and rechecked
  JSON outputs are byte-identical and its before/after hashes match, closing
  its earlier custody gap without changing any predicate.
- The remote workflow has all 14 top-level checks passing; it binds the
  published commit, stable source snapshot, three binaries, and 31 verified
  inputs. Common qualified/fresh comparison drivers are stable.
- Old-to-candidate and candidate-to-remote-fresh public comparisons each pass
  all 26 tables, including schema/metadata, physical schema, order,
  values/nulls, and compression. Both retain signed outlet delta
  `0.23568598088577514 m³`. Protected comparison passes all 20 daily files;
  structural comparison passes; all nine negative challenge mutations are
  rejected. Comparison input capture and tracked-source freezes pass.

## Completion verdict

**QA PASS — package execution is complete for the bounded dependency
maintenance objective.** Evidence supports the accurate outcome: nine recorded
findings are resolved and the remaining chrono maintenance advisory is accepted
only through the owner-approved, named `RUSTSEC-2026-0543` waiver. No default
activation is implied.

This verdict is conditional only on final documentation binding: the closure
record, roadmap, and active-package locator must accurately cite this exact
published commit and retained evidence without altering build inputs,
scientific predicates, or the waiver scope. Wider release qualification and
any default-activation decision remain separate work.
