# Route native hillslope runoff through the watershed runner

## Principal decision, 2026-12-21

**Proposed. Implementation NOT RUN.** Deliver a reproducible snow-free
two-day native hillslope job whose actual PASS file is accepted by the
watershed supervisor and drives a measurable channel outlet response.
Keep the qualified two-OFE crop path, external canopy boundary, C3 exclusions,
legacy defaults and all ten dependency adoption/release holds. Runtime
remains non-blocking. No general erosion calibration or default cutover.

**Review at 11b747fa3.** The [previous delivery](../20261220-native-connected-hillslope-001/package.md#terminal-closure-and-fresh-checkout-reproduction)
qualified source f52da890e with 3,195 tests passing and 42 skips. Planning
verification rehashed all 20 daily files from each build against the
[comparison](../20261220-native-connected-hillslope-001/artifacts/fresh-versus-qualified.json).
The [independent budget](../20261220-native-connected-hillslope-001/artifacts/fresh-reproduction-01/reconstruction.json)
records 2,851.9527 kg transferred internally, 37.3861 kg lost at depth and
only 2.0613e−7 kg at the hydraulic outlet. Preserve that control unchanged.
It cannot establish a meaningful runoff event. Supplied runs currently
leave output_pass empty. The supervisor rejects a missing inventory.

## Budget and order

Last acceptance checkpoint was 81.5681 active recovery hours plus unobserved
publication time. Proposed ceiling on commissioning is eight additional active
hours, including review and validation. No rollover or automatic extension.
The largest uncertainty is whether the native event can supply every
required hydraulic and sediment field without invented values.

| Active hours | Target |
| --- | --- |
| 0–1 | Freeze the outlet field map and positive event. Reproduce the missing producer or first unsupported operand. |
| 1–4 | Connect the authoritative outlet to the existing PASS writer and run the actual watershed consumer. |
| 4–6 | Verify downstream response, independent balances, restart and negative controls. |
| 6–8 | Reserve for review fixes, regression and source delivery. |

Apply [bounded execution](../../standards/bounded-agent-execution.md).
Record UTC, active increments, waits, assignments, remaining effort, first
failure and next decision here. Count overlaps once. Reassess after two
failed cycles or 60 active minutes. At four hours without an end-to-end
transfer reassess feasibility and change approach. Stop implementation at
eight and preserve recoverable work. Reuse unchanged evidence by identity.

## Begin with the qualified control

Use a clean current origin/main checkout. Preserve unrelated worktrees.
Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Discover
nearest instructions before edits. Record actual base, paths, source and
binary identities, controls, predicates and selected checks before measuring.

```bash
set -eu
git merge-base --is-ancestor 11b747fa3 HEAD
git status --short --branch
old=docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected
(cd "$old" && sha256sum -c <<'SUMS'
1e8e4b21ef18b4274ee69ce41273f73f9a0c52d0c3d324f2a5ea2d29235e8174  case.run
093e08d599656be5e730f5a237eacf31e08e706e83a3536566d128499d25f9d0  input.json
SUMS
)
run=$(mktemp -d)
echo "$run"
cp "$old/"{case.run,input.json} "$run/"
tools/dev/develop bash -eu -c '
  tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill --bin openwepp-cli-watershed
  "$CARGO_TARGET_DIR/release/openwepp-cli-hill" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
' bash "$run"
```

## Implementation and acceptance

1. Trace supplied_native_runfile.rs, hillslope/02_output_and_climate_helpers.rs,
   04_direct_publication.rs, watershed_supervisor.rs and the actual binary
   reader and routing owner. Inspect tests/fixtures/watershed for a supported
   receiving network. Verify format, dates, contributing areas, hillslope
   IDs, required channel inputs and particle metadata before writing code.
   Freeze a separate source-backed liquid event with material lower-OFE
   export and its comparison case. No tuning of the qualified control.
2. Bind SC-NATIVEGROUND-001, SC-NATIVEPARAM-001, SC-RUNOFFPART-001,
   SC-OFEROUTE-001, SC-ROUTE-001 and applicable water balance, sediment and
   binary interface authority. Record field, support, unit, denominator,
   sign, provenance, receiver and authoritative role. Confirm or amend
   contracts, capture failing derived tests, then implement. Preserve the
   [solver standard](../../standards/numerical-solver-architecture.md).
3. Derive surface and subsurface volumes separately. Exclude internal
   runon, deep loss and plant uptake. Derive peak and timing from qualified
   event operands. Never substitute a daily mean for peak flow. Use actual
   particle and sediment producers or an explicitly authorized physical
   no-sediment regime. Reject missing required fields. No fabricated zeros,
   fixture branches, duplicate surface routing, fallback or relaxed limits.
4. Run real CLI and supervised worker through PASS generation, inventory,
   decode, channel routing and public outlet readback. Verify actual process
   entry, source identity and chronology. Independently reconstruct event
   and two-day water volumes, channel storage, losses and outlet response.
   Retain hillslope heat closure without claiming downstream energy transport
   where the interface lacks it. Include wrong area, duplicated internal
   flow, swapped surface/lateral, peak, time and cancellation mutations.
5. Exercise trusted midnight restart, late worker failure, final retry and
   corrupt, truncated, stale, duplicate and foreign PASS files. Require
   preserved committed outputs, no partial accepted inventory or replay,
   and equal uninterrupted/resumed scientific results. Preserve connected,
   wheat, dry and snow controls. Record exact input paths, commands, PASS
   location, daily result table and measured CPU and wall costs.

Critical change. Run [applicable commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with actual base and touched contracts. Include focused producer/consumer
and binary interoperability tests, A0/A1/A3, schema, units, binding,
authority, anti-evasion, auth11, formatting, strict lint, doctests, applicable
security checks and immediate full workspace correctness. Freeze source,
HEAD and index during full runs. Require independent Rust/science and QA
reviews with reviewer verification of fixes. Reconcile the terminal diff.
Push qualified source and reproduce from a fresh checkout. On HOLD preserve
the first failing operand and recoverable work. A parsed file alone cannot
close this package. Update the [roadmap](../../ROADMAP.md#functional-model-recovery).
