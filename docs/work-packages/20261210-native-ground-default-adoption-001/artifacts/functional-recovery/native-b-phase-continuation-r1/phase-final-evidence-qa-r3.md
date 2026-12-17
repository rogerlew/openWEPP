# Secondary QA — final partial phase evidence r3

**Evidence class: Ran + Static.** I verified r6 snapshot hashes against its
archived files, then ran the assigned current component selfcheck once with the
repo `.venv` and recorded Nix library path. The raw result is
`../../phase-reference-final-selfcheck-r2.log` (SHA-256
`4358189c8e3415980d5f81a1cc98d8f3e1b7d37325476ab50cc7d61de9c64b30`) and
its before/after source, helper, fixture, command, time and environment custody
is in the adjacent JSON record.

## Findings

No new component blocker. The current exact sources remained unchanged before
and after the run: reference `ad8f3823…`, selfcheck `59d5a58c…`, audit
`3c36fb22…`. The command exited 0 in 17.935 s and explicitly reported
`trajectory:"NOT_RUN"`.

## Verified affected controls

- The selfcheck rejects a positive-duration remainder with null/zero drainage
  or zero melt, while accepting only the exact-end zero-remainder/null-drainage
  shape. This makes the nullable receipt semantics discriminating.
- The retained-cold mutation that changes one soil-melt value is rejected by
  the independent liquid/ice closure, so the new soil phase closure is reached
  rather than merely parsed.
- The run has now closed the prior r2 evidence-custody finding for this bounded
  component check. It does not close executable dependency custody generally.

## Non-blocking scope limits

This was one component selfcheck, not an authentic phase trajectory, producer
comparison, phase publication, or full Rust test run. `physical-reference-
review-r6/source.json` still declares mixed hourly/request/rain and hydraulic
edge joins, global daily/prefix ground fold/scales, and executable dependency
custody incomplete. The frozen Rust full-correctness campaign was not claimed
as complete here.

## Bounded disposition

**PASS — r6 current component selfcheck and its evidence custody.** Overall
NG40/reference/integration qualification remains **HOLD** for the listed
unmet acceptance and workflow evidence.
