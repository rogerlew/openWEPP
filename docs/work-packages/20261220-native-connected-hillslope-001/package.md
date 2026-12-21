# Run two connected native overland flow elements

## Principal decision, 2026-12-20 Pacific

**Planned. NOT RUN.** Deliver one reproducible, snow-free, two-day hillslope
job with two unequal-area overland flow elements (OFEs). Water leaving
the upper element must change the lower element's water balance through
an actual transfer with matching heat. Publish per-element results and
a hillslope outlet balance. Require uninterrupted and fresh-process
restart equivalence through the real runner. Two independent columns
cannot establish this milestone.

**Static review.** [Vegetation closure](../20261218-native-vegetated-hillslope-001/package.md#current-closure-disposition-2026-12-21-utc)
resolved all four prior findings. All 33 source hashes in the
[fresh-checkout record](../20261218-native-vegetated-hillslope-001/artifacts/closure-20261220/fresh-reproduction-r1/verification.json)
match d051a609b. Qualified source f254e8134 passed 3,168 tests with 42
skips. Prior two-day wheat runs took 0.49 and 0.77 s wall. Runtime remains
non-blocking. Keep the ten dependency findings open for adoption/release.
No default switch, C3 expansion, snow study, erosion or watershed PASS
qualification in this increment.

## Effort and order

Prior ledger reached 73.8022 active hours plus unobserved publication
time. Proposed ceiling on commissioning is eight additional active hours,
including corrections and review. No rollover or automatic renewal.
This is a bounded attempt. Main uncertainty is joining the upstream
transfer to the existing native hydraulic and publication transactions.

| Active hours | Target |
| --- | --- |
| 0–1 | Freeze an eligible supplied case and the transfer equations. Demonstrate the current single-lane restriction. |
| 1–4 | Implement the native transfer. Prove nonzero downstream response in the real runner. |
| 4–6 | Complete public balances, restart, fault injection and independent reconstruction. |
| 6–8 | Reserve for review fixes, full regression and source delivery. |

Use [bounded execution](../../standards/bounded-agent-execution.md).
Track UTC, active time, waits, delegated work, cumulative effort, remaining
hours and results here. Count overlaps once. Reassess at 60 active minutes
or two failed cycles. At four hours without an end-to-end transfer record
the failure and change approach. At eight stop implementation and preserve
recoverable work. Keep raw evidence compact and reference unchanged inputs
by identity. Start independent reconstruction early.

## Entry point

Use a clean checkout of current origin/main containing d051a609b. The
older reset worktree was behind main with staged and unstaged changes at
planning time. Preserve it. Do not reapply any vegetation recovery patch.
Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Check
nearest instructions before edits. Record actual base, paths, sources,
protocol and pre-edit gates here.

From the clean repository root verify the qualified source and run a
single-OFE control in a disposable directory.

```bash
set -eu
git merge-base --is-ancestor d051a609b HEAD
git status --short --branch
v=docs/work-packages/20261218-native-vegetated-hillslope-001
.venv/bin/python - "$v/artifacts/closure-20261220/fresh-reproduction-r1/verification.json" <<'PY'
import hashlib, json, pathlib, sys
r = json.loads(pathlib.Path(sys.argv[1]).read_text())
for path, digest in r['source_files'].items():
    assert hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest() == digest, path
PY
run=$(mktemp -d)
echo "$run"
cp "$v/inputs/limited/"{case.run,input.json} "$run/"
tools/dev/develop bash -eu -c '
  tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
  bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
  sha256sum "$bin"
  "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
' bash "$run"
```

The hash check applies to the unchanged starting source. Inspect and
reconcile legitimate later changes against the qualified commit. Use a
new directory and the connected inputs for each result arm. Permit one
baseline and one run per distinct correction plus the required controls,
restart, failure and refinement arms. Record causes before repeating.

## Implementation and exit tests

1. **Freeze the experiment.** Use the qualified native crop route with
   dated management and explicit external canopy forcing. Select a
   source-supported liquid event with positive upper export and a lower
   element capable of receiving water. Predeclare areas, slope order,
   layer profiles, event timing, heat basis, bindings and an isolated
   lower-element comparison with identical local inputs. Require a
   measurable downstream response. Do not prescribe the upstream output.
2. **Choose one transfer path.** Trace SC-RUNOFFPART-001 invariants
   028–031, SC-OFEROUTE-001 invariant 009, SC-WATBAL-001, SC-SUBHYD-001,
   SC-NATIVEGROUND-001 and SC-NATIVEPARAM-001. Target the ordinary
   hourly carry and WB14 runon path with active surface routing off.
   Inspect direct_runtime/runoff.rs, laned_active.rs, subsurface.rs,
   03_executor.rs and supplied_native.rs. Establish applicability and
   amend canonical contracts for native receipt timing, heat, reader and
   restart before implementation. Never combine routed surface supply
   with daily runon. Reject unsupported combinations. Preserve the
   [solver standard](../../standards/numerical-solver-architecture.md).
   Add derived failing tests and capture pre-implementation evidence.
3. **Implement actual connected flow.** Replace singleton assumptions
   only on a closed, validated connected input. Validate all days and
   topology before mutation. Execute upstream to downstream with distinct
   per-OFE biology, soil, litter, stress and receipt histories. Preserve
   all 24 hourly slots, separate surface and lateral components, donor
   liquid enthalpy and source/recipient identities. Convert per-area
   quantities exactly once using donor area divided by receiver area.
   Respect WB14 eligibility and the no-local-rain case. Reject stale,
   cyclic, duplicate, missing, nonfinite and cross-bound transfers.
4. **Prove closure independently.** Before edits freeze the table of
   fields, units, signs, supports, areas, normalization, source authority
   and diagnostic roles. Reconstruct donor export and receiver import
   separately in kg and J. Cancel only matched internal transfers in the
   full hillslope budget. Account for initial and final storage, external
   inputs, vapor, plant export, deep losses, routed storage if applicable
   and outlet fluxes. Verify daily and whole-run totals, physical
   magnitudes and existing tolerances. Distinguish mixed surface/lateral
   carry, reversed area ratios, duplicate rain, lost heat, wrong time
   slots, compensation and internal export miscounted as outlet runoff.
5. **Deliver one recoverable job.** Reuse the shared publication and
   trusted restart protocol. Version incompatible records. Bind topology,
   all OFE states, outstanding transfers and committed outputs. Verify
   library Direct, standalone CLI and supervised worker with public
   readback. Require fresh-process day-two resume with identical daily
   bytes and no replay. Inject downstream and final-publication faults,
   prove no partially accepted hillslope day or orphan, and retry once.
   Reject altered topology and foreign receipts before advancement.
   Preserve both wheat cases and protected dry and snowy workflows.

## Qualification and handoff

Treat this as critical. Run [applicable commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with the actual base and contracts. Include focused transfer and consumer
suites, A0/A1/A3, units, binding, schema, assurance, anti-evasion, auth11,
formatting, strict lint, doctests, applicable security checks and immediate
full workspace correctness. Freeze source, HEAD and index during full runs.
Require independent Rust/science and QA reviews with reviewer verification
of fixes. Reconcile the terminal diff and report all unmet requirements.
No clipping, fallback, tolerance relaxation or calibration claim.

Deliver inputs, command lines, restart procedure, output paths and a short
table showing upstream export, downstream receipt and outlet totals with
units. Report CPU and wall costs separately. Commit and push qualified
source and verify fresh-checkout reproduction. On HOLD preserve the first
failure and recoverable source. Update the [roadmap](../../ROADMAP.md#functional-model-recovery).
