# Run a vegetated native hillslope through growth and soil water uptake

## Principal decision, 2026-12-18 Pacific

**Ready for execution. Implementation NOT RUN.** Deliver a snow-free,
single-OFE, two-day annual crop job through the supplied hillslope runner,
real Direct and a fresh-process restart. Show positive growth, actual water
withdrawal from multiple rooted layers, a water-limited first day and a
measurable effect of that day's water stress on the next day's growth.
Publish daily vegetation and water results and demonstrate that the final
state correctly seeds day three. A user must be able to run and read the
job without changing Rust or calculating tomorrow's plant state.

### Why this is next

**Static review at 1bd68748c.** The [snow delivery](../20261218-native-snow-bare-return-001/package.md#qualified-disposition--2026-12-19-utc)
completed all 96 frozen clocks through bare return, restart and independent
closure. The [exact-commit record](../20261218-native-snow-bare-return-001/artifacts/publication-custody/exact-commit-qualification.json)
binds 18 successful checks, 3,105 tests and 42 skips to 2814d1370. Both
reviewers accepted that bounded result. The two-day run measured 20.64 s
wall and 20.53 s user CPU. Runtime remains non-blocking. Preserve the snow
job as a regression control. Broader snow qualification stays open.

The supplied executor still requires a plant-free declaration, zero LAI
and root depth, and unit stress. Direct already has shared growth and
hour-24 plant demand and uptake. Connect these owners to one ordinary
job before multiplying the number of OFEs. Scope is modeled external
canopy forcing and an active crop. Preserve every C3 exclusion, legacy
default, existing plant-free grammar and existing protected bytes.

## Effort and schedule

The [previous ledger](../20261218-native-snow-bare-return-001/package.md#terminal-accounting-and-evidence-only-disposition)
closed at 53.2167 cumulative recovery hours. Its two windows used 13.6500
hours in total including publication reserves. No carryover. Proposed new
ceiling when commissioned is **eight active hours** including review, fixes
and validation. This is a cost limit for an attempt, with no billing
estimate or automatic extension.

| Active hours | Outcome |
| --- | --- |
| 0–1 | Preflight the crop, zero-transfer eligibility and stress contrast. Capture the failing ordinary workflow. |
| 1–3 | Establish authority, typed input and real growth-to-hydraulic integration. Run the first positive day. |
| 3–6 | Complete two days, readback, restart, fault injection and independent reconstruction. |
| 6–8 | Reserve for review corrections, complete correctness regression and disposition. |

Apply [bounded execution](../../standards/bounded-agent-execution.md).
Log UTC, active increments, recorded waits, delegated effort, cumulative
hours, remaining allowance, evidence and next decision here. Charge
overlapping time once. Reassess after two failed cycles or 60 active minutes.
At four hours without a new functional result document the first failure
and change approach. At eight stop implementation and preserve recoverable
work. Start independent checking early. Avoid duplicate frozen runs or
copies of prior large evidence. Preserve required raw results and failures.

## Begin with two controls

Read [package guidance](../AGENTS.md), [orchestration](../role-orchestration.md),
[science obligations](../science-obligations.md), the [science guide](../../specifications/science-contracts/AGENTS.md),
[kernel preparation](../../standards/kernel-work-package-preparation.md) and
[testing strategy](../../standards/testing-and-gate-strategy.md). Discover
nearest instructions before editing. Preserve unrelated work, environment
pins and prior LFS evidence. Record actual base, binary, sources, authority,
intended paths, predicates and checks before measuring.

```bash
cd /workdir/openWEPP-ecohydrology-reset
git status --short --branch --untracked-files=no
git rev-parse HEAD
dry=docs/work-packages/20261217-native-snow-restart-001/inputs/in-domain-control
crop=docs/work-packages/20260707-laned-router-d16-rowcrop-canhgt-active-runtime-publication-001/artifacts/selected-cohort-runs/mn_corn_h4/p4.man
sha256sum -c <<SUMS
1374d4163104d724487ea36f48b7b5d85b170465337746a55009906e66b11146  $dry/case.run
6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47  $dry/input.json
968b539a790904ed759222fc34b01d61b76685ea3f9bc9250ed42c100c32aa98  $crop
SUMS
```

The dry case is the plant-free compatibility control. The corn management
file is a candidate source of crop parameters and schedule only. Inspect
actual crop-year selection and units. Do not attach it to the dry case's
January dates. Select an active growing interval and compatible soil,
weather and management with explicit provenance. Check source eligibility
before freezing. Record assumptions and the reason for any other crop
source. No empirical site claim or hidden forcing substitution.

Use a fresh directory per arm. For the positive job replace the copy step
with the new package-owned input set. Keep the real CLI command unchanged.

```bash
(
  set -eu
  run=$(mktemp -d)
  echo "$run"
  cp "$dry/"{case.run,input.json} "$run/"
  tools/dev/develop bash -eu -c '
    tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
    bin="$CARGO_TARGET_DIR/release/openwepp-cli-hill"
    sha256sum "$bin"
    "$bin" --run-dir "$1" --run-file case.run --output-dir "$1/output" --policy compat
  ' bash "$run" >"$run/cli.log" 2>&1
)
```

Allow a baseline and one workflow run per distinct corrected candidate
plus required controls, refinements, restart and rollback arms. Preserve
the first failure. Repeat unchanged work only for a recorded evidence gap.

## Implementation and acceptance

1. **Freeze a meaningful experiment.** Use a dated management record,
   qualified prior plant state, supplied external subcanopy boundary with
   provenance for positive PAI, and independently supported atmospheric
   PMET inputs. Require positive LAI and roots crossing a layer interface.
   Predeclare a water-limited case and a water-sufficient comparison with
   the same crop, schedule and weather. Identify the source of the initial
   stress. Show day-one uptake is positive and incomplete, with sealed
   Ws below the next growth temperature factor. Predict the direction
   of the growth contrast before execution. Never prescribe actual uptake,
   stress or growth to the runner. No post-result forcing search.
2. **Authority first.** Read SC-NATIVEGROUND-001 revisions 13–16 and the
   applicable supplied-input, publication and restart amendments, especially
   INV-NATIVEGROUND-013 through 018. Trace SC-NATIVEPARAM-001, SC-PLANT-001
   including INV-PLANT-042/043, SC-VEGETATION-001, SC-INFILE-MANAGEMENT-001,
   SC-RESIDUE-001, SC-EVAP-001, SC-WATBAL-001 and SC-SUBHYD-001. Confirm
   source equations against the pinned legacy baseline. Amend canonical
   contracts for the bounded vegetated input, producer, output and restart
   before production edits. Capture derived failing tests and pre-edit gates.
   Follow the [solver standard](../../standards/numerical-solver-architecture.md).
3. **Keep one growth owner.** Trace runner `hillslope/supplied_native.rs`,
   `supplied_native_runfile.rs`, orchestrator `supplied_native_contract.rs`
   and `direct_runtime/{00_core_frames,01_publication,03_executor,growth}.rs`.
   Introduce a closed vegetated alternative without loosening plant-free
   validation. Validate all source days before mutation. Bind the selected
   shared growth result and immutable daily demand witness in the correct
   order. Preserve exact post-growth root-depth and LAI agreement. If a
   new internal witness producer is needed, explicitly amend its authority
   and demonstrate independence from caller overrides. Never rewrite a
   mismatched packet or run growth twice. Verify REG=min(prior Ws,TS),
   nonzero growth on both days and exact day-three biological seed.
4. **Respect material ownership.** Require actual decomposition inputs,
   management and results proving zero gross incoming tissues, losses,
   senescence and pending transfers under INV-NATIVEGROUND-018. Reject
   rounded net-zero aliases, missing provenance and conflicting operations.
   If an active crop cannot satisfy this predicate, establish that early.
   Authorize bounded source-backed implementation and review of only the
   unavoidable tissue transfer and associated mass, energy and litter
   geometry updates. Keep unsupported operations typed and atomic. Never
   synthesize zero flux or discard tissue to fit the test.
5. **Prove plant withdrawal.** Trace `direct_runtime/native_pmet.rs` and
   `subsurface.rs::bind_native_demand_and_pore_cap`. Preserve hour-24
   chronology, rooted overlap, native availability, coefficient provenance,
   uptake using prior actual withdrawals and sealed stress. Each soil debit
   has one matching external plant mass and liquid enthalpy credit. Keep
   litter vapor distinct. Exclude legacy ET shadow writers and leaf energy
   closure. Reject stale state, forged demand, bad units, missing canopy
   evidence and reused identities before commit.
6. **Deliver and recover.** Version incompatible records. Publish dated
   growth, LAI, root depth, potential demand, actual uptake by layer,
   transpiration, stress, soil water, runoff and water/energy balances with
   units and provenance. Verify library, CLI and public reader. Extend the
   [trusted restart workflow](../20261217-native-snow-restart-001/package.md#reproduce-without-editing-rust)
   to the vegetated job. Restore only after complete input requalification.
   Require identical daily bytes, preserved day one, no replay, final state
   equality and exactly one successful retry after late hydraulic and
   publication failures. Reject changed management and substituted biology.
7. **Independent proof.** Freeze the operand table before edits with field,
   units, sign, time, area, denominator, authority and receiver. Reconstruct
   growth and stress from dated inputs and independent prior state. Check
   actual per-layer withdrawals, external heat and day/whole-run closure
   from independent operands. Retain applicable scale and refinement limits.
   Distinguish potential from actual, prior from current stress, partial
   from full root overlap, and rates from totals. Require mutation tests,
   two-sided magnitudes and a physiological response to the stress contrast.
   Preserve dry and snowy 96-clock compatibility and relevant failure tests.

## Review and disposition

Critical increment. Run [applicable commands](../20261210-native-ground-default-adoption-001/package.md#scientific-and-validation-protocol)
with the actual base and touched contracts. Include A0/A1/A3, units, binding,
schema, authority, fixture, anti-evasion and auth11 checks, focused producer
and consumer suites, fmt, strict workspace lint, doctests, applicable security
checks and immediate full workspace correctness. Freeze source, HEAD and index
during full runs. Keep ten inherited dependency findings open until verified.

Use independent Rust/science and QA reviewers separate from authors and
designers. Require same-reviewer fix verification. Retain source identities,
commands, measurements, findings and terminal diff reconciliation. No PASS
with unmet criteria. Deliver the reproducible run directory, invocation,
restart command, output paths and short comparison with units. Report
elapsed and CPU costs separately. Commit and push qualified work. On HOLD
preserve recoverable source and the first unmet requirement.

No general canopy solver, broader snow study, multi-OFE routing, performance
campaign or default switch. Preserve no-clipping, typed failure, single-solver
and unchanged-tolerance rules. Update the [roadmap](../../ROADMAP.md#functional-model-recovery)
from the resulting evidence. **First action** is input verification and
the active-crop material and stress feasibility check.
