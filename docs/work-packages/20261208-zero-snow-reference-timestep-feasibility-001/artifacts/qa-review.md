# QA/evidence review — zero-snow reference/timestep feasibility

Reviewer: `/root/regime_qa`, independent QA/evidence reviewer. Scope is the
new bounded numerical-admission/timestep experiment and its evidence workflow.
The numerical adviser's design is evidence input, not QA acceptance; unchanged
physical equations and prior evidence are not re-reviewed as new authority.

Evidence class: **Static.** Inspected `package.md`, `protocol.json`,
`run_study.py`, `analyze_study.py`, the correctness review, trace records, and
attributed advice. The final corrected source/custody cut has not yet been
declared ready and no 132-cell result-bearing study has run.

## Findings

No protocol/runner blocker found in this draft review.

The cell inventory independently reconciles: 12 references (the three-member
triangle across three reset fixtures plus chronology), 108 timed reset-day
cells (12 configurations × 3 regimes × 3 repeats), and 12 carried chronology
cells, totaling 132. The analysis requires both R0–R1 and R1–R2 pairwise
resolution for each screen; missing/failed legs yield `UNRESOLVED`. It does not
promote the triangle to physical truth or a production setting.

The runner preserves raw output before validation and fails closed on malformed
cells. A nonzero process is retained only for the explicit minimum-step or
64-rejection taxonomy, with failure day equal to completed rows and finite
local support; other domain/closure/nonfinite/CLI/infrastructure failures halt
rather than being relabeled scientific limitations. Partial/failed cells carry
no cost denominator. It binds multiplier, cap, chronology/reset identity,
event accounting, and original controller identity.

The analysis keeps CPU, internal wall, and process wall distinct; reports
three-regime vectors without invented weights; treats capped/missing event
topology as unresolved; and computes an observed Pareto frontier only among
screen-passing complete timing configurations. The one-day/carry chronology
paths, two reference perturbation axes, and full-trial cap semantics are
explicitly distinguishable.

## Non-blocking prefreeze conditions

- On declared source readiness, verify the concrete reduced-enthalpy closure,
  changed physical-consequence history norm, retained current-cover/error
  operands, exact-zero behavior, and focused controls against the reviewer
  requirements before freezing results.
- On declared custody readiness, verify exact source/binary/fixture/protocol/
  runner/analysis/toolchain identities and the focused format, Clippy,
  warnings-denied test, original-trace, and control evidence. This is a pending
  readiness check, not a defect in the in-progress cut.
- Preserve the old trace separately. A changed corrected trajectory is never
  presented as an unchanged old-reference reproduction.

## Draft QA checkpoint

**Protocol provisionally suitable; HOLD for the final corrected source and
custody cut.** The declared failure policy correctly makes missing reference,
incomplete support, or truncated events unresolved rather than passing. No
production tolerance, runtime, or science/default activation is authorized.

## Corrected-source readiness checkpoint

Evidence class: **Static + supplied focused controls.** Inspected corrected
source SHA-256 `4c6b…9896`, observed binary SHA-256 `47a5…7cba`, current build
identity, source tests, and the cap-60 chronology control. The source implements
the reduced-enthalpy path with closure against the independently supplied actual
target, retains fixed closure/domain checks, and compares the bounded shared
history mass while continuing to report raw `Wmax`. The 90-day corrected
scale-1/cap-60 control completes, so the prior minimum-step failure is not
silently replayed as a result claim; its event evidence is visibly truncated
and must remain unresolved.

### Pending final evidence condition

`build-identity.json` claims 17 observed and 16 default tests passing, but the
currently retained `correction-test-run.log` is an earlier 14/15 failed run and
there is not yet an unambiguous final observed-mode test-run log beside the
final build logs. Retain the final observed 17-test and default 16-test outputs
with the corrected source/binary before final custody clearance. This is an
evidence-identity condition, not a finding that the corrected source is wrong.

## Same-reviewer final prefreeze verification

Evidence class: **Static + supplied focused gate/guard records.** The final
source is now SHA-256 `5392…e7a3` and the observed binary is
`3d42…d459`; both match `build-identity.json` and the refreshed 19-file
custody record. Direct recomputation found zero custody mismatches. The protocol
is explicitly `FROZEN_FOR_REVIEW`.

The prior final-test evidence condition is resolved: retained parent logs show
18 observed and 17 default tests passing under the exact pinned optimized flags,
including exact upper/lower phase ties and tiny signed heat cases. The build
identity retains exact argv, cwd, and zero exit status for formatting,
warnings-denied Clippy, tests, and both binaries. The corrected 90-day
scale-1/cap-60 smoke completes without stderr. Optimized-Python runner probes
accept the real schema and reject all eight malformed/taxonomy cases; analysis
probes cover missing/unconverged references, truncation, numeric failure, and
non-scalar Pareto behavior.

**Prefreeze clearance: APPROVED FOR THE DECLARED 132-CELL DIAGNOSTIC STUDY.**
The final correction/custody cut resolves the readiness conditions. Event
truncation remains an explicit unresolved topology/timing outcome, and the old
immutable failure trace remains distinct provenance. This clearance authorizes
only the frozen synthetic study; same-reviewer raw-record, arithmetic, and
terminal-claim verification remain required after execution.

## Same-reviewer continuation review — parser-only halt

Evidence class: **Ran (preserved first four raw process records) + Static.**
The initial runner stopped after cells 000–003. Cells 000–002 are successful
raw reference processes. Cell 003's raw stderr is exactly one documented
metadata line,
`trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax`,
followed by the allowed day-0 minimum-step error; stdout identifies zero
completed days and the correct r0/chronology/cap-60 cell. No domain, closure,
or source failure is present.

### Required continuation conditions

The proposed evidence-parser repair is in scope only if it:

1. snapshots the original runner, custody record, and all twelve raw bytes for
   cells 000–003 with a durable hash manifest before alteration;
2. accepts only the exact, single whitelisted metadata line immediately before
   the existing exact numerical-error grammar—no arbitrary stderr, alternate
   labels, or extra lines;
3. reparses/validates the preserved cell-003 bytes into `TYPED_FAILURE` without
   a subprocess rerun, preserving its CPU/wall record but excluding it from all
   cost denominators;
4. validates the three successful preserved cells against the frozen identities
   and exact cell specifications, then resumes at cell 004 only; and
5. freezes a new runner/custody identity while leaving source, both binaries,
   protocol, reference matrix, and old trace unchanged.

Under those conditions, the r0 chronology remains a valid `TYPED_FAILURE` and
its reference/screen remains `UNRESOLVED`; this is not a simulation retry,
retuning, or scientific correction. **HOLD pending same-reviewer inspection of
the concrete continuation/custody cut.**

## Same-reviewer continuation-fix verification

Evidence class: **Static + supplied optimized-Python guard record.** The new
runner whitelists only the exact single `trace_norm` metadata line and then
requires the original exact numerical-error grammar; arbitrary or altered
metadata remains rejected. Its retained-prefix path requires precisely the 12
files for cells 000–003, byte-equality with the archived snapshot and archived
hashes, cross-epoch equality of every non-runner custody input, exact command/
cell identity, no overwrite, and first execution index 004. Cell 003 is
enriched from archived raw streams and original clocks as `TYPED_FAILURE`, with
no cost field and no subprocess rerun.

`resume-manifest.json` binds every archived/live prefix byte; the refreshed
35-file custody binds both epochs, manifest, parser continuation evidence, and
unchanged source/binaries/protocol/analysis. Direct recomputation found no
custody mismatch. The supplied Python-`-O` controls accept real cell 003 and
reject ten malformed/taxonomy variants with the stated exact reason.

**Continuation approval: APPROVED.** The repair is a bounded evidence-parser
correction. It preserves the r0 chronology failure and authorizes only execution
of cells 004–131 under the new custody cut. Same-reviewer raw campaign and
arithmetic verification remain required after completion.

## Partial-execution custody checkpoint

Evidence class: **Ran (retained raw records).** The resumed process terminated
without an index after cell 122. The exact invocation was
`.venv/bin/python docs/work-packages/20261208-zero-snow-reference-timestep-feasibility-001/artifacts/run_study.py --resume-retained`
from repository root; the reviewer interrupted its interactive session when it
was observed running. No tool stdout or separate runner-log path was returned.

Direct raw-record audit finds a contiguous immutable prefix 000–122: 123 fully
enriched records, **120 COMPLETE / 2,007 completed days** and **3
TYPED_FAILURE / zero completed days**. The only nonempty stderr files are
003/007/011, consistent with retained chronology-reference failures. Every
complete record has a cost field, full requested support, and zero exit; every
typed failure has no cost field, incomplete support, and return code one. No
runner/diagnostic process remains and no `index.json` exists. The continuation
must snapshot/bind this expanded prefix and begin at cell 123 without overwriting
or rerunning cells 000–122.

## Final nine-cell continuation review

### Blocker — expanded-prefix snapshot is not enforced by the finisher

`artifacts/finish_interrupted_study.py` correctly requires exactly cells
000–122, validates each cell identity/argv/derived record, and refuses output
overwrite. However, it never reads or hashes
`artifacts/interrupted-prefix-identity.json`. The snapshot exists but is not an
execution guard, and the current custody cut does not demonstrate binding of the
123-cell snapshot and finisher. A modified retained byte stream could therefore
be accepted if it remains internally self-consistent.

Before executing cells 123–131, require the finisher to verify SHA-256 of every
retained JSON/stdout/stderr entry against the 123-cell snapshot, and freeze a
refreshed custody record binding the snapshot and finisher alongside unchanged
scientific inputs. Then re-submit the bounded continuation for same-reviewer
clearance. No cells 000–122 may be rerun or overwritten.

## Same-reviewer final-continuation fix verification

Evidence class: **Static.** The finisher now loads the expanded identity
manifest, requires its exact 369-path set (123 cells × JSON/stdout/stderr), and
SHA-256 verifies every retained byte before parsing derived records. Refreshed
37-file custody binds both the finisher and manifest. Independent hash
recomputation found zero mismatches for all 369 retained files and all 37
custody files.

**Final-continuation approval: APPROVED.** The former snapshot-enforcement
blocker is resolved. The finisher may execute only cells 123–131, then produce
the index; it must preserve all prior cells unchanged. Same-reviewer final raw
and claim verification remains required.

## Terminal campaign, arithmetic, and claim verification

Evidence class: **Ran (retained raw records) + Static.** No simulation was
launched for this review. I inspected all 132 retained cell records, the final
index and analysis, package narrative, and final 37-file custody.

### Findings

No terminal QA blocker found.

- **PASS — complete, non-overwritten campaign evidence.** `results/index.json`
  names all 132 cells. Independent raw enumeration found no missing indices or
  incomplete records: 129 `COMPLETE` cells provide 2,817 completed days and
  three chronology-reference cells (003/007/011) are return-code-one,
  zero-day `TYPED_FAILURE`s with no cost field. Every complete cell has the
  requested support, a zero exit, all daily records, and a cost record; no
  complete cell has stderr. This agrees with the index totals. The 369-file
  retained-prefix snapshot and all 37 custody entries recompute with zero
  SHA-256 mismatches, so the one-shot completion did not alter the retained
  000–122 evidence.

- **PASS — raw timing and median arithmetic.** For every timing cell, raw
  CPU/day equals `(user_cpu_s + system_cpu_s) * 1e6 / completed_days`; internal
  wall/day equals `internal_wall_ns / 1000 / completed_days`; and process
  wall/day equals `process_wall_ns / 1000 / completed_days`. All 108 raw
  timing records satisfy those equations. Recalculated medians agree exactly
  with `analysis.json` for all 36 configuration/regime groups (three retained
  replicates per group) across CPU, internal wall, and process wall. This
  supports the selected-table values, including m1000000/c900 CPU
  82.19/176.56/263.69 microseconds and internal/process wall
  27.70/128.88/202.86 and 90.32/195.07/282.28 microseconds per completed
  synthetic diagnostic day.

- **PASS — screens and result limits are represented truthfully.** The nine
  one-day reference cells complete and both reference legs are `AVAILABLE` for
  each reset regime. The three 90-day reference legs are preserved day-zero
  minimum-step failures, therefore every candidate's `full_90day` screen is
  `UNRESOLVED`; all reported frontiers are one-day only. Raw daily accounting
  has 4,562 event records, 70 truncation flags, and zero boundary-accounting
  mismatches. The package correctly leaves seasonal/event qualification,
  full-production cost, population weighting, and default activation outside
  the result. Its statement that no event-time threshold was adopted and that
  seasonal evidence remains unresolved is consistent with the analysis.

- **PASS — narrative scope and provenance.** `package.md` labels the result a
  component-level isolated diagnostic with observation/startup-inclusive CPU,
  separately stated internal/process wall, and no native ET or full OFE
  overhead. It does not convert the exploratory one-day panel pass or observed
  cost comparisons into production accuracy, release timing, or a default
  change. The final source identity recorded by custody remains
  `5392bc1b…e7a3`; no frozen input changed after the approved continuation.

### Non-blocking debt/follow-up

- Retain the raw records, interruption history, immutable old trace, and both
  custody epochs with this study. Any successor should predeclare a usable
  seasonal reference/event policy before treating chronology results as an
  accuracy frontier.
- The next production-feasibility package still needs authentic coupled-path
  measurement (including native ET and whole-OFE/run overhead); these synthetic
  component medians are not that measurement.

## Terminal QA disposition

**QA PASS — bounded diagnostic study complete.** The campaign, continuation
custody, arithmetic, and measured-result narrative are internally consistent.
This accepts only the documented negative/limited observational conclusion:
one-day numerical frontiers and component costs are measured, while tight
reference chronology and seasonal/event qualification remain unresolved. It
does not authorize production/default activation or a production runtime claim.
