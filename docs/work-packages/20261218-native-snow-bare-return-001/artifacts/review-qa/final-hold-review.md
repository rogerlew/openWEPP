# QA final-hold review

Reviewer: `/root/qa`, same independent QA reviewer as the initial review.
Scope: frozen current candidate's publication/restart/test/evidence posture and
the active terminal validation record. No source, authority, or package edits.

**Static:** inspected the current staged candidate, V4 emission/reader paths,
checkpoint schema, focused publication tests, package disposition, and terminal
validation receipts. **Ran:** no heavy workflow or Rust test by this reviewer.
Terminal receipts are inspected execution evidence, not reviewer-run evidence.

## Findings

1. **High — scientific acceptance remains HOLD.** The independent correctness
review accepted at package `:1424-1444` identifies an unqualified all-ice
cold-state stability gap: the canonical cold CFL lacks atmospheric damping and
the 10-s/3-s independent arms amplify a tiny clock-54 difference at clock 55.
No relaxation or new physics is authorized within this package. This prevents
the requested independent physical proof and therefore any production/terminal
PASS, irrespective of the R3 96-clock or R1 restart diagnostics.

2. **High — required strict Clippy is currently failing.** Package `:1461-1474`
records 46 current-candidate diagnostics and terminal receipt
`artifacts/validation/terminal-hold-r1/clippy.exit` is `101`. These are not
an inherited waiver. `cargo clippy --workspace --all-targets -- -D warnings`
is a required critical gate, so the candidate cannot reach final QA acceptance.

3. **High — V4 restart custody is not implemented/tested.**
`native_ground.rs:2904-2922` defines only
`NATIVE_GROUND_CHECKPOINT_VERSION = 2` and a V2 checkpoint DTO; the current
checkpoint/publication searches expose V4 only in daily-sink reader/writer
surfaces. The V4 reader test at
`supplied_native_publication.rs:5582-5669` gives useful actual-wire and
duplicate/basis/melt poison coverage, but it is not fresh-process V4
checkpoint metadata, restore, rollback, or byte-equality evidence. This leaves
an explicit package acceptance obligation unmet.

4. **High — V4/daily proof is incomplete despite the reader grammar tests.**
The reader validates V4 clock grammar and selected gross poisons
(`supplied_native_publication.rs:772-1265`), but the package itself records
that complete segment/daily-owner reconstruction and physical gross-operand
scale poisons remain incomplete (`package.md:1408-1423`). The foreign canonical
basis-identity poison is now covered: changing both V4 basis locations to a
different syntactically valid digest is rejected. The single R3 V4 golden
nonetheless cannot replace the required independent ownerwise daily
reconstruction. Do not label the 33 focused reader tests or R3 diagnostic as
full publication qualification.

## Verified evidence custody

The initial-review source-freeze finding is fixed for this frozen terminal
candidate. `terminal-hold-r1/untracked-build-inputs.before` is empty; the
candidate's new Rust module, V3 asset, and five active-package golden fixtures
are staged, hence included in both retained `source.before.diff` and
`index.before.diff`. The early terminal receipts passed: whitespace, admission,
SC-NATIVEGROUND exposure/unit checks, anti-evasion, and fmt all exit 0. The
terminal run is still active: its after-freeze comparison, remaining gates,
release binary, and CLI evidence are **NOT RUN / not yet available** at this
review cut. A terminal PASS must be assessed only after those receipts exist
and the before/after freeze comparisons pass.

## Non-blocking follow-up

- The V4 reader's exact-object/poison tests are a maintainable, well-contained
  admission boundary. Preserve that separation when a successor adds checkpoint
  custody; do not bury restore tests in fixture-only grammar tests.

## Verdict

**QA final acceptance: HOLD.** The source-freeze correction is verified, but
the scientific stability hold, strict-Clippy failure, missing V4 restart
custody, incomplete independent daily reconstruction, and unfinished terminal
workflow evidence prevent acceptance. This is a truthful final-hold review,
not an acceptance waiver or a request for in-package expansion.

## Terminal-results addendum — same frozen source

**Ran evidence inspected:** `validation/terminal-hold-r1` completed with all
four source-freeze checks passing (`head`, source diff, index diff and
untracked-build-input inventory). Admission, binding exposure, unit, anti-
evasion, fmt, doctests, auth11, physical contracts, assurance, placeholder
scan and release build passed. The selected focused evidence records the actual
V4 reader poison test PASS and the D8 actual-96/replay test PASS (319.242 s).

The full workspace result is **3050 PASS, 13 FAIL, 41 skipped** (3063 run;
exit 100), and strict Clippy remains **exit 101**. The JUnit identifies current
failures across Direct runtime, native-ground, supplied-native and RME rollback
tests, including warm-wet active-vapor rejections; regardless of root cause,
these are required current-source gate failures and remain blockers.

**Ran evidence inspected:** `validation/v4-terminal-candidate-r4` completed
the actual CLI in 20.798445 s wall / 20.703273 s CPU with binary SHA-256
`c1c2b169815618e66af8d150ebfb31e07b6151d769f9fcdd349fa40bcb23af85` and
local source-freeze check PASS. Its `v4-terminal-restart-r2` comparison records
dry and snowy uninterrupted versus fresh-process resumed day bytes equal, day
one untouched, normalized final manifests equal, and completed replay rejected;
its checksum manifest verifies. This is valuable end-to-end evidence that a
day-one checkpoint can resume through V4 day-two publication. It does not add a
V4 checkpoint schema/metadata implementation or replace the missing ownerwise
independent daily reconstruction identified above.

**Updated verdict: HOLD unchanged.** Terminal execution and V4/restart
diagnostics are genuine positive evidence, but they cannot override the
accepted cold-CFL scientific support gap, failed full regression/Clippy gates,
or remaining V4 custody/reconstruction obligations.
