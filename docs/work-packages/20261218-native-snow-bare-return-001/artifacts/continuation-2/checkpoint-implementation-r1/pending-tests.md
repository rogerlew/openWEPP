# SC49 checkpoint pending test design

Paused pending root's frozen R7 binary and authentic four-day V4 checkpoint A
and successor B custody.  This note is planning only; it records no result.

## Captured inputs

Use the frozen authentic A checkpoint, A sink/manifest/envelope/transaction,
fresh four-day input and release binary supplied by root.  Capture B only from
the root-owned valid chain.  Do not regenerate the 96-clock R6 trajectory in
Rust test setup.  Existing frozen R6 day-two sink remains the reader fixture.

## Direct/checkpoint admission matrix

For a valid V4 A, assert V2 wrapper admission and atomic rejection (owner,
stress, native inventory, output files and solver invocation unchanged) for:

- wrapper version downgrade to V1; unknown wrapper version/field; V2 paired
  with a non-V4 sink; V1 paired with A;
- each missing or foreign `v4_basis` member; changed historical `common_node`;
  historical nonzero snow; missing retirement / post-vs-event substitution;
- empty, missing, duplicated or reordered `event_clock_ids`; changed cursor;
  cursor disagreement with consumer and next-clock ordinal;
- digest mismatch, altered terminal ground/snow/cover in sink, missing fresh
  parameters, and noncanonical wrapper reserialization.

Run these through `authenticated_v4_checkpoint_witness` and the Direct restore
path, not a reconstructed R5 JSON candidate.  Keep one positive V1 fixture to
prove exact legacy wrapper bytes.

## Recovery/fault matrix

Reuse existing publisher-fault hooks with authentic A custody.  Cover staged
envelope, checkpoint, sink-stage, manifest-stage and transaction recovery;
committed prefix/marker recovery; late publication failure, process loss,
orphan, retry and replay.  Each control verifies retained bytes/digests and
does not rerun A.  Corrupt A and successor B independently, retaining all
files and rejecting before mutation.  Completed replay remains rejected.

## Chain boundary

Root executes the release CLI chain and compares exact daily bytes:
day1 stop; fresh resume+stop day2 V4 A; fresh resume+stop day3 V1 B; fresh
resume day4 C.  Rust tests may consume captured A/B state to assert wrapper
mapping and no reexecution.  Combined resume+stop when only final day remains
must fail before staged recovery, Direct installation, publication or solver
invocation.

## Required focused rerun after implementation

Run the actual-R6 V4 reader and all new poison/fault tests, the existing
supplied-V2 recovery suite, `cargo fmt --check`, strict all-target Clippy for
orchestrator/output/runner, then provide source and command evidence for both
independent reviewers.  Package/full critical validation remains root-owned.
