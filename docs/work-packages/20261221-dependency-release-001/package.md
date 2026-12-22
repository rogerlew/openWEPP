# Clear inherited dependency findings before native adoption

## Principal decision, 2026-12-21 Pacific

**Proposed. Implementation NOT RUN.** Deliver a locked workspace that passes
the existing dependency checks and preserves the qualified hillslope and
watershed workflows. Close every inherited finding with evidence from the
resolved graph, the current advisory database and the real consumers.
Keep Legacy Direct as default. Release and activation require their own
qualification. Runtime remains non-blocking for functional recovery.

**Review at e67a23aa7.** The [watershed delivery](../20261221-native-watershed-handoff-001/package.md#production-merge-and-fresh-checkout)
qualified 8984c3567 and reproduced the liquid event through a fresh build.
The [corrected comparison](../20261221-native-watershed-handoff-001/artifacts/reproduction-05/common-05/comparison.json)
passes. The qualified full profile passed 3,223 with 42 documented skips.
No executable paths changed in the closing evidence commits. The recorded
event increased outlet volume by 0.235685981 m³. Retain this case and the
20 protected daily files as regression controls.

### Baseline to verify

Planning checked both log hashes in the [ten-finding inventory](../20261221-native-watershed-handoff-001/artifacts/qualification-04/hold-comparison.json)
and matched the eight named package versions to Cargo.lock. These are
historical diagnostics. Refresh the database and resolve all new findings
under the same policy. Record database revision, tool versions and scope.

| Dependency path in the recorded lock | Findings | First decision |
| --- | ---: | --- |
| Arrow and Parquet → chrono 0.4.44 | 1 | Check maintained compatible graph and date behavior |
| Parquet → thrift 0.17.0 | 1 | Identify a supported reader/writer dependency set |
| Parquet → zstd 0.13.3, zstd-safe 7.2.4, zstd-sys 2.0.16+zstd.1.5.7 | 4 | Inspect root and member feature unification and actual codec requirements |
| serde_yaml → unsafe-libyaml 0.2.11 | 1 | Qualify maintained YAML handling across all consumers |
| openwepp-assurance → pulldown-cmark 0.13.4 | 2 | Check compatible resolution against assurance fixtures |
| futures-util → pin-project-lite 0.2.17 | 1 | Resolve the yanked version and confirm deterministic builds |

## Effort and execution

The prior acceptance checkpoint recorded 94.2341 cumulative active hours
plus unobserved publication time. The owner's final report places the
watershed package at approximately 12 h 42 min including rebudget.
Do not double-count that package. Proposed ceiling when commissioned is
eight additional active hours including review and validation. No rollover.
Apply [bounded execution](../../standards/bounded-agent-execution.md).

| Active hours | Target |
| --- | --- |
| 0–1 | Reproduce checks, trace feature owners, test feasibility of the coupled Arrow/Parquet and YAML changes |
| 1–4 | Resolve the graph and adapt consumers with focused compatibility tests |
| 4–6 | Exercise real workflows and independent review, correct integration failures |
| 6–8 | Reserve for full regression, verification, merge and clean reproduction |

Log UTC, waits, delegated work, active totals, results and remaining hours
here. Count overlaps once. Reassess after 60 active minutes or two failed
cycles. At four hours without a demonstrably improved graph, record the
specific dependency constraint and change approach. At eight stop edits,
preserve recoverable work and report remaining blockers. No automatic renewal.

Start from clean current origin/main. Read [package guidance](../AGENTS.md),
[orchestration](../role-orchestration.md), [testing strategy](../../standards/testing-and-gate-strategy.md)
and nearest instructions via tools/agents/find-agents before edits.
Record base, manifests, feature graph, compatibility predicates and intended
checks. Preserve unrelated work. Capture the baseline failure separately
from the final check. A database fetch failure is inconclusive.

```bash
git merge-base --is-ancestor e67a23aa7 HEAD
git status --short --branch
tools/dev/develop tools/dev/heavy cargo deny check
```

```bash
tools/dev/develop bash -eu -c '
  for dep in chrono thrift zstd zstd-safe zstd-sys unsafe-libyaml pulldown-cmark pin-project-lite; do
    cargo tree --locked --workspace --target all -e features -i "$dep"
  done
'
```

1. Inspect root dev dependencies and member production consumers together.
   Distinguish locked, target-specific, test-only and production paths.
   Verify actual compatible versions from the registry and primary upstream
   records. Prefer narrow updates. Keep Arrow array, IPC, schema and Parquet
   interoperable. Preserve supported compression formats and pinned toolchain.
   No blanket lock refresh, new ignore, downgrade of policy, unreviewed
   substitute source, skipped workspace member or hidden feature removal.
   Evaluate the old paste exception separately if its dependency disappears.
2. Exercise openwepp-assurance, management-schema, landuse-migrate, runner,
   hillslope-output and root integration tests. Freeze representative old
   outputs before editing. Check YAML parsing, duplicate keys, typed failures,
   scalar and enum handling, migration and round trips. Check Markdown
   extraction and generated assurance content. Read old Parquet/IPC fixtures
   with the new consumer, inspect new files independently and verify schema,
   precision, nullability, dates, units, ordering and compression. Preserve
   exact byte requirements wherever contractual. Keep negative cases.
3. Treat resolution changes as critical. Run immediate campaign-strength
   full correctness on the integrated change. Include fmt, strict workspace
   Clippy, doctests, assurance, physical authority, anti-evasion, auth11,
   affected schema and fixture checks. Include the root targets
   `infile_management_yaml_contract` and
   `cli04_runner_wat_parquet_contract_derived_tests`. Reconcile terminal
   diff. If scientific behavior changes, stop that migration path and
   investigate the cause under applicable science authority. No physics,
   C3, tolerances, default selection or calibration changes.
4. Require cargo deny check to exit zero across advisories, licenses,
   bans and sources on the delivered resolution. Record each original
   finding, dependency path, correction and final evidence. Recheck new
   transitive dependencies. Retain a failure if no qualified resolution
   exists and continue independent fixes. No waiver or release claim.
5. Rebuild the hillslope CLI, worker and watershed CLI. Repeat the
   [qualified workflows](../20261221-native-watershed-handoff-001/package.md#qualification-of-8984c3567),
   protected daily comparisons, restart, failure paths and independent
   outlet reconstruction. Preserve actual source and binary identities.
   New dependencies can change executable hashes. Compare candidate and
   fresh builds under matched Nix paths with separate targets. Use the
   reviewed structural comparison and retain original failed evidence.

Require independent correctness and QA review including supply chain,
consumer interoperability and validation coverage. Return fixes to reviewers.
Freeze source, HEAD and index during full runs. Record commands, results,
reviewers and disposition. Reuse unchanged evidence by identity. Commit and
push qualified changes, verify from a clean checkout and update the
[roadmap](../../ROADMAP.md#functional-model-recovery). Report dependency
clearance separately from release readiness and default activation.
