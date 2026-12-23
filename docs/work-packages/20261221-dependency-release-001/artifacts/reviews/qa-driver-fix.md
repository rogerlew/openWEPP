# QA fix verification — comparison-driver custody

Reviewer: `/root/qa_review`, same independent QA reviewer that raised the
initial driver-custody finding in `qa-initial.md`.

Evidence class: **Static:** reviewed the new
`artifacts/compare-workflows.sh`, revised `run-common.sh`, all directly invoked
package and legacy comparison drivers, and the frozen baseline map. **Ran:**
`bash -n` over the three shell drivers; Python AST parsing of the two package
Python drivers; and `git diff --check`. All passed. No build, test, workflow,
or qualification command was run.

## Fix verification

**ACCEPTED.** `compare-workflows.sh` now requires the expected clean source
commit, captures before/after SHA-256 maps for the package, legacy, QA,
reproduction, and durable-root direct driver sources, records every comparison
argv/UTC/exit/log, and compares the maps after all commands. It fail-closes if
either durable `same-path-check.py` or `same-path-check-v3.py` differs from the
tracked reviewed `reproduction-05` original. It also verifies all 26 frozen old
Parquet hashes against `baseline-workflow-controls.json` before comparison.

The revised `run-common.sh` records and compares its own SHA-256 before/after
the actual reproduction. The comparison wrapper captures that wrapper along
with the imported v1/v2 comparator and native oracle; the source commit plus
clean-tracked-diff checks bind Git-tracked transitive materials such as the
protected-daily comparator's retained baseline. `PYTHONDONTWRITEBYTECODE=1` is
set for future driver execution, and no `.pyc` files remain under this package
artifact tree.

No concrete remaining defect was found in the bounded custody correction.
Actual candidate/fresh comparison evidence, including its before/after input
maps and exit records, remains required before the final QA verdict. The
independent chrono/cargo-deny blocker is unaffected and remains blocking.
