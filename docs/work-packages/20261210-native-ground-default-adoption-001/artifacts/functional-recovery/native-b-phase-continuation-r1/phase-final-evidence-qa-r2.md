# Secondary QA — final partial phase evidence r2

**Evidence class: Static.** I inspected
`physical-reference-review-r4/source.json`, whose three source hashes match
the archived r4 files, the raw `r3-phase-ground-r1.log`, and the still-running
Rust full-correctness status record. I did not run Python, Cargo, a trajectory,
or an authentic producer comparison.

## Findings

1. **HIGH — `r3-phase-ground-r1.log` is not self-binding execution evidence
   for the r4 snapshot.** It contains only one JSON result and no command,
   timestamps, interpreter/environment, source hashes, fixture hashes, or
   output hash. Thus its PASS cannot establish that r4 (`ad8f3823…`,
   `cc39df7e…`, `d6a1bb47…`) produced the reported wet endpoint. Retain it as
   a useful diagnostic observation, but a later current-source run must record
   those custody fields before it supports qualification.

2. **HIGH — the full Rust correctness gate remains incomplete at this cut.**
   `phase-full-correctness-r1.json` reports `RUNNING`; its log has only reached
   nextest startup. There is no current completed result for the frozen 11-file
   patch, so no V1/V2 preservation, parser, or integration PASS may be claimed.

## Verified repairs

- The r4 archived reference now retains a complete 40-coordinate wet cold
  terminal state and validates/records its receiver closure before it becomes
  next-clock carry; the selfcheck adds a next-factory seam assertion.
- The r4 audit adds phase GroundClock water/litter/soil-face closure,
  input/request/thermal/cover joins, retained mixed-V2 body validation,
  cross-variant continuity, and V3 endpoint checks. These are meaningful
  static improvements over r3.
- The source manifest accurately retains the remaining limits: no authentic
  phase trajectory, incomplete mixed joins/hydraulic edges, incomplete global
  daily/prefix ground fold/scales, and incomplete executable dependency
  custody.

## Bounded verdict

**HOLD — partial evidence only.** No physical trajectory, V3 publication,
full Rust gate, full NG40 matrix, full-B behavior, security qualification, or
default adoption is accepted. The earlier endpoint-adapter component PASS and
all previously documented source/reference HOLDs remain unchanged.
