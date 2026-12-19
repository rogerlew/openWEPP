# Continuation 2 SC47 audit readiness QA review

Reviewer: `/root/qa`, independent QA/evidence reviewer. Scope: the prospective
SC47 V2 audit harness and frozen protocol only; no production Rust or Cargo
execution.

**Static:** inspected `SC47-READY.md`, protocol V2, runner, audit, material,
schema and inherited-trajectory modules, plus ready receipt. **Ran:** no R6
baseline or wire mutation. The supplied syntax/R5-missing-schema results are
read as development evidence only.

## Findings

1. **High — the advertised premeasurement source/protocol freeze omits an
   executed protocol dependency.** `run_sc47_v2.py:16` freezes V2 protocol and
   its five named modules, but imports `compare_sc47_v1.py`; that module
   actually hashes/records and relies on `sc47-protocol-v1.md`
   (`compare_sc47_v1.py:136-139`) for the inherited physical-coordinate
   comparison. A V1 protocol edit between the runner's premeasurement snapshot
   and comparison would not be covered by the top-level freeze it promises.
   Add `sc47-protocol-v1.md` (and any explicitly imported protocol/source
   identity not already a raw input) to the top-level premeasurement manifest,
   then ensure the actual R6 run records a single complete source closure
   before baseline validation. The comparison's later local hash is useful but
   is not equivalent to the claimed before-measurement closure.

## Readiness assessment

- The raw audit has non-tautological owner/epoch/day/two-day construction:
  physical internal pair sides enter system gross scales before cancellation;
  merge/retirement H is separately asserted as ownership bookkeeping, not
  injected as extra physical system heat. Material M/W/I footer reconstruction
  uses literal hourly channels, phase transfers, transport edges and endpoint
  stores with the stated `1e-9 + 1e-8*scale` rule.
- Closed schema checks cover V4/ordinary variants, clock/hour/cardinality
  shape, unknown fields and common-node null/owner forms. The runner freezes
  raw days and independent V5/R16/input dependencies, validates raw audit plus
  both inherited arms before mutation, and fails closed with poisons NOT RUN on
  a baseline failure.
- The 17 mutation definitions are genuine produced-wire mutations routed
  through the same combined validator. Their intended cancellation cases need
  the normalized per-owner/segment comparison; their rejection must not be
  attributed to digest mismatch. The protocol states this correctly.

## Verdict

**HOLD pending finding 1 and actual R6 evidence.** After the source-closure
fix, readiness is otherwise adequate for one R6 baseline and its 17 actual
wire poisons. No full or production acceptance is claimed until those results,
including both inherited trajectory comparisons, are retained.

## Same-reviewer source-closure fix verification

**Static:** exact `run_sc47_v2.py` → `run_sc47_v3.py` diff changes only the
self-runner source name and adds `sc47-protocol-v1.md` beside the already
frozen V2 protocol. Audit/material/schema/comparison module hashes are
unchanged; no accounting equation, schema rule, trajectory predicate or one of
the 17 mutations changed. `sc47-ready-v3.json` identities match the inspected
bytes and records actual R6/poisons as NOT RUN.

**Verified — finding 1 fixed.** V3 now freezes the inherited protocol consumed
by `compare_sc47_v1.py` in the same premeasurement closure as its runner and
V2 protocol. The audit is ready for the bounded actual R6 run; this does not
provide positive R6 evidence or alter the HOLD pending that run and its
mutations.
