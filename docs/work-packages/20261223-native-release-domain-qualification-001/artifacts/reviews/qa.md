# QA and evidence review — initial forwarding cut

Reviewer: `/root/release_qa` (independent QA/evidence reviewer; no authorship
or science-adviser role). Scope: current bounded worker stop/resume forwarding
diff in `crates/openwepp-runner/src/{api.rs,launch.rs,bin/open_wepp_runner.rs,lib.rs,watershed_supervisor.rs}`, the runner-pairs and refreeze qualification
artifacts, lifecycle-only documentation correction, and durable evidence custody.

**Static:** inspected the uncommitted candidate diff against
`819d90cea291a38659eff50022deb0d0ca3eed24`, package record and the retained
`/home/roger/.cache/openwepp/release-domain-20261223` baseline records.
**Ran:** none. Cargo was deliberately not run: the author owns the active build
and heavy-job slot. Supplied baseline execution records were inspected evidence,
not reviewer execution.

## Findings

### MEDIUM — resolved: public worker help omitted the new restart protocol

The initial candidate accepted the restart controls but omitted them from the
`run-hillslope` usage synopsis. This made the public worker surface difficult to
discover and did not document that the resume path and SHA-256 are one pair.

Verified fixed in the current candidate at
`crates/openwepp-runner/src/bin/open_wepp_runner.rs:366-369`: the synopsis now
lists stop-after-commit and the paired resume/digest controls. Existing parser
negative tests and real-child argv capture cover pairing and forwarding. No
source blocker remains for this finding.

## Non-blocking debt and follow-ups

- The forwarded digest intentionally remains opaque at the worker boundary;
  canonical digest validation, checkpoint authentication, stale/foreign and
  completed-replay rejection remain owned by the native child. This matches the
  API comment and avoids a second custody authority. Candidate execution must
  nevertheless demonstrate the real child routes, not only argv construction.
- Current positive runner-pairs evidence is correctly retained as a base-819
  failure record: it proves the first real worker rejection after the dry
  uninterrupted success, not a candidate pass. Candidate evidence still needs
  all four uninterrupted/stop/resume/replay pairs with immutable binary/input
  identities, byte equality and no mutation after rejected replay.
- The 269 K refreeze run remains diagnostic FAIL (`NG-E-003 resolved litter
  phase`), and the correctness review identifies a frozen predicate/V4
  retirement contradiction. Neither worker forwarding nor lifecycle prose can
  convert either refreeze or cold two-volume obligations into release PASS.
- Exact-head release validation, format, warnings-denied Clippy, doctests,
  full-workspace correctness, dependency policy (with only the scoped chrono
  RUSTSEC-2026-0543 waiver), authority/anti-evasion checks and remote
  reproduction are not yet available for review. They remain required before
  any qualified release claim.

## Interim QA verdict

**HOLD — no release PASS.** The current source design is cohesive and preserves
typed restart pairing, child custody, existing supervisor behavior, and the
bounded lifecycle-only NG reconciliation. The help omission has been
same-reviewer verified fixed. This is a static interim review only; acceptance
awaits clean exact-source execution evidence and review of any resulting fixes.
