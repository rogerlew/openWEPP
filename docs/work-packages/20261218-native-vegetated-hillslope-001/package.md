# Run a vegetated native hillslope through growth and soil water uptake

## Principal decision, 2026-12-18 Pacific

**Both frozen scientific input arms emit full V5 for two days; qualification HOLD.**
Implementation remains NOT QUALIFIED. Deliver a snow-free,
single-OFE, two-day annual crop job through the supplied hillslope runner,
real Direct and a fresh-process restart. Show positive growth, actual water
withdrawal from multiple rooted layers, a water-limited first day and a
measurable effect of that day's water stress on the next day's growth.
Publish daily vegetation and water results and demonstrate that the final
state correctly seeds day three. A user must be able to run and read the
job without changing Rust or calculating tomorrow's plant state.

Current functional evidence: the 11:48 UTC corrected binary completes both
frozen arms and passes all 31 CLI admission negatives with no publication on
rejection. Independent reconstruction passes growth, PMET/SWU, two-layer uptake,
Plant heat, full material history, all nine next-day seed values and daily/whole-run
closure. All four daily files exactly match the accepted 11:04 candidate.
Whole-run cost remains about 0.24/0.55 s wall for limited/sufficient; this does
not qualify older deployment targets. Receipt precedence, frame size (15,480
bytes under 15,600), two material-codec tests and protected V2 fresh-process
checkpoint all pass focused checks. The current full profile passes all 3,135 tests with 42 existing skips. Strict lint fails on unfinished codec and three style diagnostics; A0
reports a missing binding for a mechanically touched test file; formatting has
two differences. Strict V5 readback and trusted V3 restart/fault remain HIGH HOLD.
No qualified implementation commit/push. Source recovery is verified from the
recorded base plus patch. Evidence-only commit `d3df21212` is pushed and remote
availability verified; no vegetated runtime is activated. Publication receipts
are being finalized in an evidence-only follow-up.
Hard stop 12:28 UTC remains unchanged.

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

## Execution record — commissioned 2026-12-19 UTC

User authorization: execute autonomously under eight active hours, including
implementation, independent review, correction, validation, commit and push of
qualified work. Started 2026-12-19T04:28:00Z. Conservative wall stop is
12:28:00Z until any pure-wait exclusions are explicitly recorded. No carryover
from the previous 53.2167 recovery hours; this attempt adds to that history.

Base `44f07f194e4905eba2d18ee423701b548e5ce2ac`, branch `main`, remote `origin`.
Ran: all three frozen source hashes above match; tracked worktree/index clean.
Many prior untracked artifacts exist and remain outside this package's changes.
Available `/workdir` space at preflight: 520 GiB. Runtime remains non-blocking
under the recorded functional-recovery direction; report actual CPU and wall
costs without claiming the older deployment targets are met.

Intent: implementation, no empirical calibration or site-validation claim.
Initial surfaces are supplied-native runner/runfile/contract, Direct growth,
publication/executor and native demand joins, their canonical authority, derived
tests and package-owned reproducible inputs/evidence. Expand only for the
explicit acceptance obligations. Preserve all listed exclusions, scientific
limits and plant-free protected behavior. Before production edits the writer
will freeze actual experiment operands, provenance and the material eligibility
result; active-crop input feasibility is the first decision.

Validation selection: critical increment, with contract-first derived red tests;
current admission and applicable A0/A1/A3, BEI/units/schema/authority/fixture checks;
focused producer/consumer and real CLI workflows; independent growth, withdrawal
and heat/closure reconstruction; two-day stress contrast, day-three seed,
fresh-process restart and late-failure/retry arms; unchanged dry/snow controls;
fmt, strict workspace Clippy, workspace doctests, placeholder/assurance,
anti-evasion/auth11 and immediate full workspace correctness on frozen source.
Use commands from the linked scientific protocol with this actual base. Retain
all ten inherited dependency findings; rerun security checks when triggered.
No current acceptance requirement is deferred.

Assignments: `/root/implementation` (implementer role) owns source, authority,
fixtures/tests and focused verification; `/root/correctness` (independent Rust
correctness role) begins read-only science/correctness acceptance inspection.
Principal owns this record, integration, full validation and publication.
A distinct QA/evidence reviewer will inspect the candidate. Reviewers author no
solution and verify their own accepted fixes. Actual service billing is unknown.

| UTC | Active increment h | Cumulative attempt h | Recorded pure waits h | Delegation / evidence / next decision |
| --- | ---: | ---: | ---: | --- |
| 2026-12-19T04:29:30Z | 0.0251 | 0.0251 | 0 | Source writer and independent correctness inspection overlap; source identities verified. 7.9749 h remain. Decide material/stress feasibility before production edits. |

Science implementation status: `NOT_IMPLEMENTED` for ordinary vegetated delivery;
calibration evidence status: `NOT_APPLICABLE` to this bounded implementation
claim; identifiability status: `NOT_ASSESSED`. Demonstration assumptions must be
labeled `ASSUMED_FOR_EXECUTION`, and do not become empirical observations.

### Pre-measurement intent and operand freeze

Static preflight by implementation agent: candidate corn planting DOY 130,
harvest DOY 288; tillage through DOY 156. Proposed DOY 157/158 must still pass
actual crop-year/operation selection. The file's NativeCropland label is not
permission to substitute perennial or forest biology. Its associated 1990
Preston MN climate and p4 soil are candidate source records, not observations
of this experiment. Exact numeric source/forcing/state selection remains pending;
freeze it before result-bearing execution. Initial biological state must have
explicit qualified provenance, rather than a generic Ws constructor.

Principal adopts an additive closed vegetated grammar/version while preserving
V1/V2 plant-free validation. Shared annual growth runs once per day. Admit
no-transfer only on authenticated actual decomposition inputs/results showing
exact unrounded zero applicable gross tissues, losses, senescence and pending or
scheduled transfers, with unchanged native litter geometry/dry heat capacity.
If that predicate fails, implement only unavoidable source-backed transfer and
its receivers under amended authority. Never infer gross zero from net gain.

Predeclared prediction: with identical dated crop/schedule/weather, the limited
arm has positive incomplete day-one withdrawal and sealed Ws below day-two Ts.
Its day-two REG and positive growth must be lower than the sufficient arm.
Both arms retain positive LAI and roots crossing a layer interface. Numeric
forcing/state is not searched after observing results.

The following independent operand lineage is frozen before production edits.
Names here are scientific aliases; output names must map explicitly to them.
All mass and energy area quantities use the same OFE horizontal ground area,
not leaf area or the rooted fraction. Internal transfers cancel only after
checking both gross sides. Rates are never summed as daily totals.

| Operand | Units; support / denominator | Sign / receiver | Authority and independent source |
| --- | --- | --- | --- |
| Prior/post biological biomass, daily growth | kg m^-2 ground; day-boundary stores and daily increment | positive storage/gain; plant pool | SC-PLANT selected annual equations, qualified prior state and dated weather/management; reconstruct without copying published increment |
| LAI, root depth | m² leaf/m² ground; m; actual post-growth daily state | plant geometry, immutable demand witness | SC-PLANT/VEGETATION; compare actual biological state exactly with PMET witness |
| Prior Ws, Ts, REG | dimensionless; prior committed day, current dated temperature, current growth event | REG=min(prior Ws,Ts) | SC-PLANT-003/042/043; independently reconstruct Ts and consume prior sealed Ws |
| ETo, potential plant demand, transpiration | ETo mm/day; potential/actual event depths m/day | positive demand/export; external plant | SC-EVAP and NATIVEGROUND-013; atmospheric inputs/coefficient branch independent of actual uptake |
| Root overlap, available water, actual U_i | dimensionless overlap; m water per layer ground area; hour-24 event | positive availability/debit; layer i to plant | NATIVEGROUND revision 13; initial native water and accepted prior fluxes, root interfaces and prior actual withdrawals |
| W_i/I_i/M_i and litter water | kg m^-2 ground; start/end stores and gross event masses | positive storage; named soil/litter owner | NATIVEGROUND-005/016; independent initial state and receipt operands |
| H_i and litter enthalpy | J m^-2 ground; start/end stores | signed storage; named soil/litter owner | native caloric authority; independent pre/post inventories |
| Plant mass/H edge | kg m^-2, J m^-2 ground; hour-24 transport | soil debit exactly paired with external plant credit | NATIVEGROUND-013; actual per-layer U_i and liquid enthalpy transport; no leaf-latent debit |
| Rain, vapor/condensation, drainage, runoff | kg m^-2 and J m^-2 ground; gross directional events integrated over day | incoming positive; named external or layer receiver | NATIVEGROUND receipts; keep phase/direction separate and count ingress once |
| Radiation, sensible, conductive energy | W m^-2 rates; J m^-2 accepted-step quadrature | shortwave/longwave incoming positive; sensible is subtracted under native signed convention; paired conductive receiver | NATIVEGROUND-016/036; use integrated receipts rather than endpoint samples |
| Gross tissue/material movements | kg m^-2 ground; dated actual decomposition/management result | named donor debit/receiver credit, no net alias | SC-RESIDUE/PLANT and NATIVEGROUND-018; actual prestate/inputs/operator diagnostics |
| Checkpoint biological/soil state, day identity | exact typed state/bytes; committed day boundary | next-day seed and trusted restart | selected supplied-input/restart authority; independent uninterrupted/restarted readback |

All current independent reconstruction, mutation, scale/refinement, closure,
rollback and whole-run acceptance remain binding. This table does not assert
that a valid active input or physiological response has already been obtained.

### Independent correctness preflight

Static: `/root/correctness`, base `44f07f194`, no production diff reviewed yet.
Six acceptance gaps identified and sent to the implementation writer: native
commit currently returns before biological carry; native hydrology bypasses
biological phases; supplied construction cannot use the genuine initial biology
receipt; restart omits biological state/management; decomposition results alone
lack complete exact gross-transfer provenance; plant-free sink lacks vegetated
growth/demand/readback semantics. All are current acceptance obligations, not
permission to weaken the plant-free guard. Reviewer will verify candidate fixes
against source and primary evidence. No approval or executed workflow claimed.

### Current preflight decision — 2026-12-19T04:35:50Z

Static source inspection: `runtime_inputs/01_management.rs` initializes annual
corn with zero canopy/root when planting precedes harvest. Its cold-start
receipt therefore cannot qualify a positive midseason seed merely by changing
the requested date. Principal directed a bounded search for an existing annual
overwinter source with a genuine positive initial state; otherwise use explicitly
qualified source-backed prior growth, with canonical authority amendment as
needed. Do not override the genuine initial receipt or silently change the
schedule. The original two-day physiological acceptance is unchanged.

Writer reports a focused native carry copy/seed test passing (one test); this
is component evidence only, with independent review pending, not a real selected
growth/CLI result. The exact frozen numeric input candidate remains pending.

Environment: `tools/dev/develop` reports Rust/Cargo 1.95.0 and toolchain identity
`8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49`.
Package-owned Nix pin `native-vegetated-hillslope-20261218` retains it while
qualification/recovery remains open. Writer target is
`/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3`;
principal may reuse it after source freeze. Required evidence lives in this
package, outside disposable targets; preserve any needed frozen executable
before cache release. Owner is the package principal; release pin after all
recovery obligations end. Earlier package pins remain untouched.

Accounting at this update: 0.1307 active hours conservatively charged from
04:28Z, 7.8693 hours remaining. Concurrent delegation charged once, no pure
wait exclusion claimed; separate delegated service usage is unobserved.

### Source selection update

Static: rejected baseline fuzz candidate `p962.man`: its recorded mutations
make `rdmax=-0.174364` and `xmxlai=-0.030833` (printed rounded), so it cannot
qualify despite a recognizable crop name. No numerical workflow used it.
Selected candidate now is repository fixture
`tests/fixtures/infile/management/canonical_rotation_nonzero_98_4.man`,
SHA-256 `45b9d4e249c8371344c396ec05a9ca24ede4d59d0631e3b1c56907d2a011fd1d`.
Its first OFE/year uses `Whe_27068`, an overwinter annual (harvest227,
planting274), initial canopy0.2, rdmax1.49989 m and maximum LAI5.0.
Source has three OFEs; qualification must bind only selected OFE1 and reject
cross-OFE substitution. First-year operation DOY288 is outside the intended
preharvest interval. Actual parsed prior state and numeric dates/weather/soil
are still pending freeze. This is a modeled demonstration using fixture source
parameters; no empirical-site claim or source-data validation is implied.

Independent correctness review `/root/correctness` additionally blocks package
acceptance until native commit proves its carried result came from actual shared
growth with bound management/date/prior state and exact root/LAI witness. Mutable
active-context flags and injected test results alone are insufficient. Caller
`ep_m`/transpiration/withdrawal fields from the old zero-demand DTO must never
prescribe vegetated outcomes. These findings are accepted for integrated fixes.

### Baseline ordinary control — Ran

The unchanged dry two-day CLI control completed exit0 and published both daily
sinks/manifests. Raw command/stdout/stderr/time and output identities are in
[runs/baseline-dry](runs/baseline-dry/); [identity record](runs/baseline-dry/baseline-identity.json)
binds input/output hashes and the retained previously qualified binary. Measured
wall0.52 s, user CPU0.47 s, system CPU0.03 s. This is baseline behavior only;
it excludes the current uncommitted carry correction and proves no vegetation.
The source equivalence check found no changes between prior qualified commit
2814d1370 and package base in production crates/build inputs. Candidate controls
must compare protected daily bytes against these retained outputs.

### Principal material-composition decision — 2026-12-19T04:56:25Z

Ran: [initial-receipt test](artifacts/validation/winter-wheat-initial-biology.log)
confirms selected wheat biomass0.04291222140657879 kg/m², LAI0.47196524437101250,
root depth0.03019893665638320 m, root mass0.01072805535164470 kg/m², canopy0.2.
This resolves the early review's incomplete zero-default inference: initial
assimilation runs after defaults in `01_management.rs:221`.

Static scientific extraction/design: `/root/material_preflight` and
`/root/material_authority` are advisers, not independent acceptance reviewers.
Pinned `watbal_hourly.for:1021` proves decomposition `soilw` is total liquid,
not availability above residual; retain physical upper0.20m WCF support under
refinement. An artificial two-thin-cell support is rejected. Wheat FACT=.99
with standing0 invokes the source1e-5 kg/m² floor then transfers1e-7 kg/m².
The selected source therefore cannot meet unchanged gross-operator no-transfer
admission merely by declaring ENV=0. Actual physical decay still requires the
dated environmental calculation. Do not delete tissue or tune forcing afterward.

Under package§4 the principal adopts the following bounded source/conservation
composition for canonical amendment, implementation and independent review.
This is an explicit open-system control-volume choice, not a provisional
replacement for decomposition, a new biochemical reaction solver or a claim of
complete biological thermal closure. Source decomposition and FACT equations
remain unchanged. Native water/sensible-energy acceptance remains binding.

- Keep source total standing/ridge/rill recurrence and consumers. Track physical
  and numerical-origin components whose sum reconciles to that total. Genuine
  parsed material is physical; floor additions are numerical only. Propagate
  source decay and FACT to both components. Retain all numerical mass and its
  later movement in the ledger/restart; never call it physical incoming tissue.
- Bind native dry litter mass to physical weighted flat inventory
  `G=sum(w*physical_ridge+(1-w)*physical_rill)`, where
  `w=(rspace-width)/rspace`; do not sum two regional densities or count sumsrm
  again. FACT credits both local densities but weighted total credit is D once.
- Physical flat decay retires `L=G*(-expm1(-ENV*k))` to a named external
  decomposition-product/material receiver. Actual native donor calorics give
  signed `Q=L*c*(Tl-273.15)`, with c in J/(kg K). Carry
  `G'=G-L`, `dz'=G'/rho`, `C_d'=G'*c`, `H_l'=H_l-Q`, using compatible source
  density/depth/heat-capacity provenance and existing caloric inversion. The
  receiver gets matching mass and sensible enthalpy. Chemical transformations
  occur outside this defined native control volume; missing source heat does
  not mean zero heat. Do not claim resolved biochemical reaction-energy closure.
- Dead-root residue remains distinct from live roots and surface litter, with
  its own exact source mass/export ledger. Its separately owned material is
  explicitly excluded from the initial native soil-solid caloric inventory;
  therefore no native root-material thermal receipt is claimed. This scope is
  not a claim that real root decomposition has zero heat. Input qualification
  must establish this separation and prevent double counting.
- The case admits no physical standing inputs/unsupported operations. Missing
  donor heat, physical overdraw, exhaustion of required positive-depth owner,
  inconsistent initial material identity, unsupported incoming transfers or
  violated retained-water capacity reject atomically. A shrinking dry geometry
  never discards liquid. Restart retains split custody and native owner together.

Independent reviewers must assess this exact composition, its source authority,
floor/roundoff separation, thermal boundary, weighted normalization, capacity
checks and real closure. Principal adoption does not substitute for their
acceptance. The earlier draft permission to record zero enthalpy merely because
legacy decomposition lacks thermal content is rejected and must be removed.

New operands: physical/numerical source mass, floor additions, per-component
FACT/decay, and external product receiver mass in kg/m² ground; regional operands
retain local-area densities and explicit w. Actual donor Tl [K], rho [kg/m³],
c [J/(kg K)], dry thickness [m], dry areal capacity [J/(m² K)] and signed Q
[J/m² ground] bind the same dated pre-hourly event. Record floating arithmetic
residual separately from physical transfers and numerical source floors.

Accounting: 0.4737 active attempt hours, 7.5263 remaining; concurrent work
counted once and no wait deductions. The positive vegetated CLI day remains
NOT RUN. The next decision is the frozen numeric experiment and first real run.

### Independent review tracking (current HOLD)

`/root/correctness` independently inspected the evolving source and adopted
material decision; Static unless a command is named. No terminal stable-source
approval has been issued. Accepted early findings remain open until the same
reviewer verifies fixes:

| ID | Required correction / acceptance | State |
| --- | --- | --- |
| C1 | Internal growth provenance and once-only execution, exact root/LAI agreement; reject injected active-context/state results | Open integration |
| C2 | Complete closed V3 wire/output/restart grammar, units/support, source/OFE/initial-state qualification; annual-only | Open integration |
| C3 | Reconcile all canonical decay authorization clauses; remove missing-heat→zero-H permission | Open authority verification |
| C4 | Preserve RESIDUE sole dry-material ownership; atomic new geometry/capacity/optics handoff to native W/I/H/T owner, cache identities and restart | Open authority/implementation |
| C5 | Explicit signed source-total/physical/numerical-floor/roundoff recurrence; stable losses cannot silently equal rounded poststate deltas | Open authority/implementation |
| C6 | Exactly-once signed external product mass/H receiver with matching support/area; separate dead-root debit/export closure | Open authority/implementation |
| C7 | Reject nonzero physical standing/FACT; canonical weighted regional normalization; distinct M_d dry-mass symbol, not conductive G | Open authority/implementation |
| C8 | Warm/cold heat magnitudes, retained temperature, roundoff/FACT telescoping, shrink-water rollback, omitted/duplicate receivers, split/geometry restart and unchanged protected bytes | Not run |

Reviewer finds the sensible-enthalpy datum/sign sound, chemistry outside the
native thermal volume honest with exact external closure, and root exclusion
potentially valid with explicit separate ownership/non-double-counting. These
bounded scientific observations are not implementation or package approval.
The review's initial zero-growth-default claim was challenged with the later
initial assimilation call and the actual positive-receipt test; same-reviewer
reconciliation remains required.

Distinct `/root/qa` now begins bounded evidence/protocol inspection and will
perform complementary final QA and independent operand checks on stable actual
outputs. Advisers and implementation authors do not satisfy either review.

### Principal execution reassessment — 2026-12-19T05:07:27Z

Repeated source-writer returns delivered prerequisites but left the V3 runner
at `execution_unwired`. This is a stalled functional milestone, not a failed
scientific experiment or evidence that the task is impossible. Principal revokes
`/root/implementation` write ownership and assigns fresh `/root/v3_execution`
as sole production/authority/fixture writer. Preserve current source and all
first-failure evidence; no branch/source reset. Immediate deliverable is the
actual V3 daily transaction and first real execution, followed by material,
sink/restart and complete qualification. No further permission is needed.

Current evidence: baseline dry2days passes; initial wheat receipt and focused
component tests pass; V3 CLI, physiological stress contrast, material receiver,
output/restart and full critical regression are NOT RUN. QA independently
confirms these gaps and the remaining contradictory authority clauses; neither
reviewer approves the package. Parent retains integration/review/publication
ownership and adds scoped `.gitattributes` rules solely to preserve raw evidence
whitespace. All exclusions, scientific acceptance and owner bounds are unchanged.

Cumulative attempt 0.6577 active hours, remaining 7.3423; no pure-wait credit,
concurrent work counted once. Conservative implementation stop remains12:28Z.

### Prospective dated-weather freeze

Parent independently applied the prospectively declared dry/warm eligibility
criterion to actual p4.cli source rows and selected **1990-05-05/06** (DOY125/126).
[Input selection](artifacts/input-selection.json) retains exact raw rows, hashes,
units, station metadata, criterion and remaining unfrozen inputs. The extractor's
first proposed March pair had nonzero rain and was rejected before any run;
no threshold was expanded. This selection precedes all crop result-bearing
execution. No climate/forcing search after observing a crop result is permitted.
The source is CLIGEN weather for a modeled experiment, not empirical validation.

The parsed winter-wheat initial scenario must be explicitly qualified at this
modeled cold-start date; it is not state evolved through January–May. Neither
its source initial biomass nor its genuine initial Ws is overwritten. Canonical
date-binding and complete source/forcing/material qualification remain required.

### First-hour reassessment — 2026-12-19T05:28:40Z

Cumulative active attempt 1.0114h, remaining 6.9886h; cumulative recovery
history 54.2281h. No pure-wait exclusion, no allowance reset. Source-writer
window `/root/implementation` was approximately04:28–05:07 (0.65h elapsed,
including tools); `/root/v3_execution` owns source since05:07. Independent
review/advice windows overlap these charges once; detailed service/billing usage
remains unobserved.

Preflight established a genuine positive wheat receipt, selected weather and
unavoidable material effects. Remaining numeric grid/water/canopy/PMET operands
are not yet frozen, and the expected old-CLI crop rejection has not run. Current
V3 route compiles through native hourly execution but remains guarded at
publication; no positive vegetated workflow or physiological contrast is claimed.
The isolated dry-event warm/cold test passes only its tested zero-water states.
Independent review finds wet-phase preservation, fresh-day binding, distinct
material-event replay history, actual source ownership and reconstructable
receipt fields still unmet. These findings are accepted, not waived.

Decision: continue bounded execution with the reassigned writer. Immediate
priority is complete source-backed material custody and corrected native event,
freeze remaining numeric inputs, then retain the first ordinary crop CLI attempt.
Target first positive native day within the original1–3h window; reserve at least
the final2h for independent fixes and full correctness. At4h without a new
functional milestone, reassess approach explicitly. At8h stop implementation and
preserve recoverable work if qualification remains incomplete.

### Same-reviewer material correction check — 2026-12-19T05:41:16Z

Static: `/root/correctness` inspected live scoped diff SHA256
`f32bf7947ffb5840a8d2f6977f508ce6a4a696306deaf3882d7cb320589464a`.
No terminal approval while the writer is active. Verified improvements: private
raw event/report, separate material custody namespace, source pre/post identity,
exact W/I bits, snow guard, initial binding, actual pre-depth/c/rho/capacity,
explicit old checkpoint serializers, and signed sensible heat without a
missing-heat zero default.

Accepted remaining blockers: old checkpoint versions can admit the new custody
field; V3 permits an empty material history; distinct arbitrary IDs can replay
the same logical event; reported donor temperature is shadowed by post-inversion
temperature; total-water reconstruction and bootstrap atomicity lack wet/failure
proof; checkpoint strings alone do not authenticate material/source/receiver
custody. Canonical positive-gross rejection and physical/numerical recurrences
remain inconsistent. These findings are assigned to `/root/v3_execution` for
integrated correction and same-reviewer verification. Package remains HOLD;
no vegetated CLI, public readback or restart has yet passed.

### Complementary QA operand check — Static

`/root/qa` independently inspected dated source selection and the draft V5 sink.
The selected dates qualify only as an explicitly modeled cold start, with full
management hash, OFE1 and genuine initial-receipt identity. Draft V5 lacks the
full nine-field growth state, dated weather/management/Ts operands, per-layer
withdrawals and plant heat edges, raw closure receipts and material ledger.
These are accepted delivery blockers assigned to the writer, not optional
reporting. Independent reconstruction will parse source management and weather,
rebuild Ts/REG and growth, root overlaps, layer withdrawals and paired heat/mass,
day/whole-run closure, and exact day-two biological state/Ws as day-three seed.
WCF evidence must use total liquid over physical upper0.20m with interval and
source capacity identities. No QA approval or physiological result is claimed.

### Functional-delivery reassignment — 2026-12-19T05:52Z

The daily material invocation is now present, but repeated partial returns from
`/root/v3_execution` still leave no complete numeric input pair or actual crop
CLI result. Principal revokes its write ownership and assigns fresh
`/root/vegetated_delivery` sole production/authority/fixture ownership. Existing
source is preserved. Immediate deliverable is the complete prospective numeric
experiment and ordinary CLI execution, followed by output/restart qualification.
The draft `artifacts/v3-numeric-protocol.md` does not freeze missing numeric water,
canopy or PMET values; it is incomplete and cannot establish trajectory readiness.
No crop trajectory has run. Source corrections still include actual parsed
root-decay coefficient and day-two WCF/native-liquid agreement. The reported
103-test focused run has no retained final exit yet and is not claimed PASS.

Cumulative attempt1.4000h, remaining6.6000h, cumulative recovery54.6167h.
No pure-wait exclusion or renewed allowance. Hard stop remains12:28UTC.

### Focused component execution — Ran

The prior writer's existing supplied-native libtest run completed exit0:
102passed,0failed,1ignored,245filtered,476.92s. Its
[command](artifacts/validation/supplied-native-component.command),
[terminal capture](artifacts/validation/supplied-native-component.log) and
[exit](artifacts/validation/supplied-native-component.exit) are retained.
Earlier raw chunks are missing; this is an evidence-capture gap, not lack of
authorization to retain logs. The log's author described an evidence-authority
delay, but package authorization always permitted evidence capture. This run
predates current writer fixes and is component evidence only. Final corrected
source requires complete direct validation and ordinary workflows.

Protected-control verification will compare new uninterrupted/restarted runs
and separately compare all four daily JSON files to retained qualified dry and
snow bytes using `artifacts/validation/compare_protected_bytes.py`.

### Connected material review — 2026-12-19T06:00:53Z

Static: same `/root/correctness`, scoped moving diff SHA256
`8a133a74275d58a2c0aa101af5ba2367488cb1d85e10753945b5ff246ec2448a`;
no tests or terminal approval. Accepted blockers: dry-event report discarded
instead of retained matching external mass/H credit; expm1 loss versus rounded
persisted physical exp recurrence with ignored signed roundoff; noncanonical
FACT arithmetic and numerical pool absorbing subtraction residual; parsed dead
roots and buried pools absent from actual custody/advance; day-index strings
instead of dated logical custody; later hydraulic replacement can alter WCF
without equality to native carried liquid; split material custody not yet in
restart. Assigned to sole writer `/root/vegetated_delivery`.

Verified bounded improvements: initial physical litter uses weighted regional
mass, physical standing and numerical custody start zero, moisture is evaluated
pre-hourly, and the outer V3 frame transaction rolls back after failure. Principal
clarified that source FACT=.99 acting on numerical floor is explicitly permitted;
the restriction concerns unsupported physical standing/input transfers, not a
blanket FACT<1 rejection. The reviewer withdrew that finding after verifying
physical standing is hard-set zero and has no incoming mutation in this route;
future restart/management constructors must preserve that guard. Other findings
stand. No material conservation or workflow PASS is claimed.

### First ordinary crop CLI failure and protocol correction

Ran: writer `/root/vegetated_delivery` built an explicit release CLI and ran
`runs/v3-first`. Two initial input-admission failures exposed exact hydraulic
field-capacity/upper-limit operation-order mismatches. The corrected engineering
input SHA256 `52efc4495d3b179a3460d455c762818da49ebc9d4844697fb9e72883fc949dc2`
reached `native_daily_inventory.prior_owner`, exit1; retained
[runtime failure](runs/v3-first/cli.retry2.stderr). No daily publication succeeded.
Hourly calculations may precede that commit error, so no-accepted-result does
not imply no trajectory execution. Keep the prior-owner guard: record the true
pre-day state and explicit material receiver through the daily transaction.

Principal rejects this input as the scientific comparison protocol. Assumed
ETo3/Kcb0.8/rawp0.5 lacks the required independent source basis; PAI0.2 lacks a
biological/physical relation; no limited/sufficient input pair was frozen. The
historical probe is preserved, with no result-driven forcing search permitted.
`/root/material_preflight` now extracts pinned atmospheric equations/coefficients
from the fixed weather and management while the writer corrects material
sequence/ledger/restart. New prospective scientific operands must derive from
those sources independently of this probe. Fixed source dates remain unchanged.

### Source-supported atmospheric PMET selection

Static extraction by `/root/material_preflight`; parent verified source bytes.
Principal adopts `tests/fixtures/cli01/hillslope_run_dir/pmetpara.txt`, SHA256
`c1ab053eedca5f4a4df3b05746e3a8660dbe44c00d92b54de60a71789742c8fa`, tracked
blob`e81368a6cb3f8169cbbdc6643e6ec51a7f198174`, actual row
`WHEAT,1.05,0.45,2,cover` for the modeled wheat experiment. The source case.run
selects this sidecar; present sidecar selects PMET/iflget2. Explicit row/crop
mapping and complete sidecar provenance must be bound in the new V3 input.
This is a reusable fixture source, not measured Preston wheat coefficients.
The original corn sidecar is not used for wheat.

The fixed daily weather, latitude43.67/elevation286 and existing pinned
atmospheric equations give approximately ETo3.4434865372/4.5943093846mm/day,
10m-to-reference wind2.7674189781m/s and RH48.46054084/37.82968431percent.
These are static derived expectations, not executed native plant uptake.
Reuse the established pure atmospheric equations at
`direct_runtime/evapotranspiration.rs:707–740` and pinned `evappm.for:207–290`.
Kcb adjustment must use actual post-growth daily canopy height; initial-height
conditional values are not frozen daily values. No legacy ET water writer joins
this atmospheric-only derivation.

Growth monthly inputs must use the actual climate header arrays, not repeated
daily temperatures: Tmax[-4.1,-1.1,5.6,14.2,20.8,26.0,28.6,27.0,22.8,15.7,6.4,-1.7],
Tmin[-15.1,-12.5,-5.6,1.1,7.1,12.4,15.1,13.5,8.5,1.8,-4.4,-11.9]C.
Corrections are independently source-derived; no failed-probe response is used
to select forcing. A complete prospective two-arm water/canopy protocol remains
unfrozen. `v3-first` remains rejected engineering evidence only.

### Principal finite-precision material decision

Static design from `/root/material_authority`, not independent acceptance.
Principal adopts explicit floating representation to resolve C5; existing
physical equations and closure tolerances remain unchanged. The earlier
`G'=G-L` is a real-arithmetic identity, not a requirement that three separately
rounded binary64 expressions coincide.

Persist source TOTAL independently with unchanged source exp/floor/FACT operator.
Persist physical P and numerical-origin N independently: each decays with source
exp; only N receives the actual source TOTAL floor additions. Each applies FACT
using canonical before-minus-after debit and matching regional credits. Existing
source consumers receive TOTAL. Signed `Rsplit=Tnext-(Pnext+Nnext)` and
`Rdecay=Pdecay-Pbefore+Pbefore*(-expm1(-x))` remain diagnostics, never N/tissue/heat.
All T/P/N remain finite and nonnegative; physical standing remains zero.

RESIDUE owns a fixed-order projection `Gnext=weighted_sum(Pnext)`,
`dznext=fl(Gnext/rho)`, `Mdnext=fl(dznext*rho)`, `Cdnext=fl(Mdnext*c)`.
Retain and authenticate all operands/results. Native installs this geometry and
compares the next exact pre-owner identity with carried Md, not recomputed G or
`fl(Md-L)`. Keep signed `Rprojection=Md-G` and
`Rmass=Mdnext-Mdbefore+weighted_sum(Pbefore*(-expm1(-x)))` explicit.
Stable physical L alone supplies external mass and signed
`Q=fl(fl(L*c)*fl(Tdonor-Tf))`; `Hnext=fl(Hbefore-Q)` and
`Renergy=Hnext-Hbefore+Q` retain actual arithmetic. No compensating physical heat
or numerical-floor thermal inventory is introduced.

Authenticate operation-level reconstruction AND existing mass/energy closure
limits; tolerance alone cannot authenticate arbitrary material change. Use the
actual installed Cdry in inversion; retain exact water/capacity/domain guards.
Required tests include unequal regions, several days/restart, exp-rounds-to-one
with positive expm1 loss, zero-physical-loss floor/FACT, nonexact geometry
roundtrip, warm/cold heat and late rollback. Same independent reviewers must
assess canonical amendments, implementation and evidence before acceptance.

### Same-reviewer biology provenance check — 2026-12-19T06:13:33Z

Static: `/root/correctness`, scoped diff SHA256
`6c3686d9acc55d24267b16f6f1e024643ae063437ad08d7baa2d79e6c07d9500`.
C1 remains blocking. Public `prepare_supplied_native_annual_biology` validates
only context class/prior state/Ws, never the retained parsed-management receipt.
The caller can substitute slot/crop indices999/999 without changing equations,
or use `TypedStateOverride` to bypass selected growth. `run_supplied_native_v3_daily_packet`
also accepts biology computed from A alongside different input B when prior
state/Ws match. The normal runner's source-built inputs are call-site convention,
not public executor proof. No negative substitution tests were found; no tests
run by this review. These findings are accepted for source-bound producer/seal
correction and same-reviewer verification. Private fields alone do not prove
origin. Reviewer's applicability: INV-PLANT-042/043 and INV-NATIVEGROUND-018;
plant-free INV-NATIVEGROUND-019 does not apply to active vegetation.

### Engineering transaction and bounded authority route

Ran: `runs/v3-material-exact/chain.exit` records0 and two V5 daily files plus
manifests exist. This is the rejected-forcing engineering case, not the required
scientific comparison. Actual sink post-growth roots are0.08522237900435212m
and0.09271976726837328m, so this case does not cross the .10m interface.
The earlier unexecuted .12m estimate was incorrect. Source-derived pure-growth
preflight and aligned refinement preserving the physical upper.20m WCF remain
required before the new scientific input pair; no forcing is selected from the
engineering outcome. Static stress-feasibility analysis is assigned to adviser
`/root/material_authority` before selecting initial water contrast.

Independent correctness and QA both accept the bounded authority placement
proposal, not the current text: unchanged draft SC-RESIDUE27 retains its broad
lifecycle and source TOTAL authority; complete new native-specific composition
belongs in SC-NATIVEGROUND50. Native-ground must itself print the selected
pinned-source equations, domains, units, custody/receiver and atomic guards;
draft residue cross-references alone grant no runtime permission. No scientific
or validation obligation is waived. Current prose contradictions, missing BEI,
prospective status and incomplete equations still block admission.

Principal pauses `/root/vegetated_delivery` source ownership for this unit and
assigns `/root/native_authority_completion` sole contract writer, with no Rust
or fixture edits. Complete text will receive the same independent reviewers'
verification before adoption; then Rust integration resumes. Existing source
and failed/positive engineering evidence are preserved. The initial failed
probe executable is retained locally at `runs/v3-first/openwepp-cli-hill`, hash
fadc143fb32170f87627f659e1f2a51ff79d71f0ca7f6d43884c1df6fe608feb;
it is unqualified, not selected for publication, and exact build-source diff
was not captured. See its retention record for that provenance limit.

### Prospective water-stress feasibility and contrast adoption

Static source analysis and direct arithmetic by adviser `/root/material_authority`,
not simulation or independent acceptance. Principal adopts uniform total liquid
contents0.06 (limited) and0.25 (sufficient) for the aligned four×.05m modeled
column, residual0.05, absolute FC0.25, porosity0.45. The limited choice is derived
prospectively as `theta_res + 0.1*PLTOL*(phi-theta_res)` with source PLTOL0.25;
this fixes an initial SWU factor0.1 rather than fitting an observed trajectory.
Above-residual FC depth is `(0.25-0.05)*dz`; WCF retains physical upper.20m.
The source gddmax1700 is explicit, so monthly arrays do not affect this selected
branch but remain authentic required inputs. Arithmetic predicts roots about
0.08522/0.09272m and day-two Ts0.9469301.

For two rooted cells, source cumulative fractions are approximately b1=.8752432,
b2=1.000000166; actual-prior recurrence gives
`Ws=F*b1+F*(b2-F*b1)≈0.1787719` at F=.1, with two positive withdrawals.
Atmospheric PMET Ks reduces demand but does not remove this SWU contrast when
availability caps are inactive. High-arm FC predicts Ks/F/Ws1. Both first-day
growth results should agree, followed by positive lower limited-arm growth on
day two. These are conditional predictions: real hour24 water/overlap/caps and
actual source height-adjusted Kcb must be retained and verified. No post-result
retuning is permitted. Machine-readable source selection records this adoption;
complete thermal/canopy/source mapping and executable scientific input pair
remain pending.

Finite-precision division-bound correction from the same adviser: for rounded
`z=fl(a/b)`, use `b(z)+(B_a+(abs(z)+b(z))*B_b)/(abs(b)-B_b)` with positive
denominator margin and outward-rounded bound arithmetic. Other adopted
operation reconstruction and unchanged physical closure requirements stand.

### Draft output growth semantics — observed defect

Ran arithmetic inspection of the engineering V5 sinks; Static source trace in
`growth.rs:compute_equation_diagnostics` and `native_daily_sink.rs` confirms the
field called `daily_biomass_increment_kg_m2` emits unregulated potential growth.
Day1 reports0.000354309578776796kg/m² while actual biomass difference is
0.00034607750797434333kg/m²; multiplying by REG reconstructs the latter to
floating roundoff. Day2 has the same issue. Retained
[runs/v3-material-exact/growth-field-diagnostic.json](runs/v3-material-exact/growth-field-diagnostic.json).
Final V5 must distinguish potential production, applied REG and actual state
increment (and any senescence transfer separately). This is an accepted output
correction under C2/C8, not physiological acceptance of the rejected probe.

### Second-hour reassessment — 2026-12-19T06:30:38.651086+00:00

Conservatively charged active attempt2.0441h, remaining5.9559h;
cumulative recovery55.2608h. No pure-wait exclusions, no allowance reset.
Concurrent author/adviser/reviewer effort is charged once; separate service
usage remains unobserved. Conservative hard stop remains12:28UTC; final2h
remain reserved for qualification fixes, full correctness and disposition.

Functional evidence now includes an actual two-day engineering V3 execution,
with material/prestate/hourly/closure sequence corrections. Its forcing is not
scientifically qualified. Accepted blockers include complete T/P/N/root/buried
custody, public biological provenance, complete V5 semantics/readback/restart,
source-based atmospheric conversion and frozen comparison, independent physical
reconstruction, mutation/rollback controls and full critical regression.
A new radiation-unit mismatch in V3 is under source review: existing shared
`.02092*rad` equation is legacy Langley-based despite a historical `_mj_m2`
field name. Engineering V3 supplied converted MJ and understated growth; the
proposed PAI.50 bound used that same mismatch and is NOT adopted. Correct source
unit conversion and a new analytical canopy bound precede scientific execution.

Decision: continue bounded execution. The completed NG50/NP24 canonical draft
is under same-reviewer correctness inspection; authority placement passed both
reviewers but actual text is not yet adopted. Finish concrete authority fixes,
then source-bound biology/atmospheric producer and complete material custody.
No original scientific acceptance, protected behavior or deployment claim is
waived by engineering progress. No commit or push is yet qualified.

### Radiation correction and external boundary adoption

Static adviser/source verification confirms the shared growth field is a
historical name alias: the existing legacy runner supplies `forcing.rad_ly`
(`direct_publication/day_input_and_helpers/00d_authority_runtime_impl.rs:1529`),
matching pinned `grow.for:437` and `.02092*radly`. Principal authorizes the narrow
V3-only bridge from truthful MJ/day to Ly by division by.04184; do not alter the
shared multiplier or unrelated existing callers. Correct supplied MJ values are
16.81968/25.27136. The first engineering input also had a0.002MJ day-one typo.
Day-one source PAR should be about2.419637614MJ/m². Unit-discriminator and
raw-Ly equivalence tests are required, with existing legacy behavior preserved.

The adviser's earlier PAI.50 bound is withdrawn. Correct raw-Ly source equations
with REG1/HI0 bound LAI by.583825067/.794304235 across two days. Principal adopts
fixed external PAI1.0 for the controlled daily-mean boundary. The source-derived
water contrast remains analytically feasible; actual native snapshots still
decide acceptance. No new scientific trajectory has run.

The external scenario is explicitly ASSUMED_FOR_EXECUTION: fixed opaque mosaic
cover.20 from source initial cover; ground SW receives.80 of source daily
solar energy, split equally VIS/NIR and all diffuse; air uses source daily mean,
dewpoint-derived humidity, elevation-derived pressure and source wind3.7m/s at
10m. Prescribed neutral displacement0/roughness.01m is an idealized boundary,
not measured crop geometry. Sky longwave is constructed from source PMET Rbo
and blackbody reference temperatures; an externally isothermal black canopy
supplies its.20 fraction. Full formulas/provenance are retained in
[artifacts/input-selection.json](artifacts/input-selection.json). Reject invalid
irradiance, never clamp. Use identical forcing bytes across arms and retain
unattenuated above-canopy radiation for PMET. This scenario preserves specified
daily energy, not diurnal or leaf-energy dynamics; it makes no empirical wheat
microclimate claim. Generated bytes and complete initial-state/source mapping
must be frozen before scientific execution.

### Canonical draft review and simpler arithmetic acceptance

Static same-reviewer correctness at06:30:31UTC, scoped diff SHA256
`5b548a99350678a393092b55c29d22f2aab24da34bd13380bbb6915e90122b38`;
Ran exact-base comparison confirms RESIDUE has no diff. Complementary QA also
inspected the complete draft and whitespace. Neither adopts the current text.
Accepted blockers: FACT incorrectly applied to all pools instead of standing
only; ambiguous/missing operation order and bounds; conflicting G/rill-I
symbols and dry ownership; incomplete exact root/buried and WCF equations;
nonnegative material L mislabeled signed; radiation-unit bridge; complete
cross-contract chronology; modeled-cold-start/no-history custody; closed V5
and checkpoint field/type grammar; explicit A0/A1/A3; and current metadata
that could imply adoption despite ready-for-review prose. The same author is
correcting these, with all C3–C8 obligations retained.

Principal replaces the proposed generic uncertainty-tree machinery with exact
fixed-order replay plus existing physical closure. The same correctness reviewer
explicitly accepts this as satisfying C5 without weaker acceptance. This
supersedes earlier Badd/Bmul/Bdiv/B(d) proposals before any reliance/adoption.
Retain canonical binary operands f/g, source T/P/N, all floor/FACT operations,
weighted geometry, Q/H and signed residuals. Independently reconstruct them from
authenticated prestate; compare retained results bitwise and link prior custody.
Residuals must telescope across days/restart, never reset, become N, physical
flux, or compensating heat. Pin math implementation identity if restore
re-evaluates transcendentals bitwise. Reject positive P/x/g whose product
underflows to zero. Apply unchanged uncancelled mass1e-9+1e-8*sum_abs and
energy1e-6+1e-8*sum_abs guards after the operation-level proof. Independent
high-precision vectors check transcendental accuracy but are not runtime error
bounds. No arbitrary stored residual may authenticate itself or excuse a change.

### Third authority review and source correction — 2026-12-19T06:58:58.347666+00:00

Static: independent correctness `/root/correctness` reviewed NG/NP scoped diff
SHA256 `1e1a5f8d19d5fb9ebaa2e05e4a339a881c473e4e1fd53dc317a0f2c8246931f6`.
Independent `/root/qa` rechecked the same draft. Neither adopts it. Both
confirmed RESIDUE remains exact base; the single radiation bridge is now
correctly specified. Accepted remaining blockers, with attribution:

- Correctness: standing FACT multiplies T but not independent P/N, incorrectly
  losing numerical transfer; flat recurrence/weighted loss is missing; root and
  buried recurrence lacks Tpost, complete factors and replay/underflow custody.
- Correctness: material grammar lacks full pre/post T/P/N and operation operands,
  cohort/source IDs, separate root/buried exports, and valid step cardinalities.
  Both reviewers: SourceId references N without defining a layer count.
- Correctness: source width normalization must apply its .15/rspace defaults
  only for nonpositive width; preserve valid positive source width before cap.
- Correctness: PMET needs complete actual source atmospheric operands and an
  authenticated crop association, not hardcoded fixture selection. QA: bind the
  atmospheric day/support/area/run to the same V3 day and management source.
- Correctness: preserve or explicitly digest the existing RunBinding object;
  constrain committed/consumed records to true; native remains a read-only dry
  geometry cache, never a replacement dry-material owner.
- QA: independently replayed residuals require explicit binary64 bit equality;
  ordinary whole-column closure cannot substitute for operation-level proof.

These are text blockers separate from still-open implementation acceptance.
The principal confirms the baseline decomp.for factor/temperature/water equations
and conditional infile width normalization. A fresh bounded authority author
prepares an exact corrective patch as an artifact while the sole Rust writer
implements C1 under existing growth authority; canonical files remain frozen
until that source unit completes. Prior author is idle. Same reviewers will
verify fixes, not a fresh acceptance wave.

The previous Rust writer completed only the V3 MJ-to-Ly conversion and a reported
cargo check, then returned without C1 or negative tests. That unit is incomplete;
write ownership was revoked and reassigned to `/root/biology_sealing` for the
complete source-bound producer plus focused tests. No compile-only success is
reported as workflow qualification.

Prospective input mapping is now recorded in `artifacts/input-selection.json`:
use the existing controlled native fixture's generic mineral thermal/hydraulic
parameters on four .05m cells, with the already selected water contrast. Initialize
all temperatures at the first daily source mean (286.5 K), dry litter water zero,
no ice; physical litter geometry remains parser-derived at cropland density30.
Soil caloric inventory explicitly excludes separately tracked buried/dead-root
material. These are modeled cold-start assumptions, not p4.sol-derived or observed
site parameters. Epoch is 1990-05-05, matching the source dates. No scientific
trajectory has run with this prescription. PMET sidecar row number2 is corrected
to informational line index; PMET mode follows sidecar presence.

Conservative charged attempt 2.5162h, remaining 5.4838h,
cumulative recovery 55.7329h. No pure-wait deductions; hard stop
12:28 UTC and final two-hour qualification reserve unchanged. Continue with
source sealing, corrected authority and functional delivery; no commit/push is
qualified yet.

### Static authority adoption and next source correction — 2026-12-19T07:22:35.543086+00:00

The proposed authority-correction.patch SHA256
`03bc7c3783c125db2241f0720ce69cd034a157f405f65a870f6930a9366369fe`
was rejected by principal and same correctness reviewer and NEVER applied:
it lost TOTAL-floor-to-N custody, moved FACT ahead of flat decay, mixed export
bases and replaced closed field types with incomplete prose. Principal wrote
precise replacement artifacts under artifacts/principal-authority/.

Static: both `/root/correctness` and `/root/qa` independently accepted material
section SHA256 `8731148e80247f04395fccc7f94641132dc5a4e02c88c4cbdc9dcf749b593c8b`.
They verified actual five-pool ordering, independent T/P/N, floor-to-N and
standing-only FACT, weighted flat loss/heat, separate root/buried mass exports,
exact replay/history and unchanged physical closure. Primary wire review found
five joins needing correction: positive-canopy Request substitution, evolved WCF
operands, signed Q daily energy equation, parsed PLTOL and a named versioned
first-midnight extension. Both same reviewers accepted corrected wire SHA256
`6e1425c18ab43319af45863834cb803a2cceb1ee12d22fe5f76e7f94f8c2440b`.

Principal integrated the exact text into NG50/NP24 and adopted static authority,
with approved/active metadata and explicit runtime/source/default HOLD. Dry
ownership alias is corrected; RESIDUE remains exact base. Same correctness
review verified canonical slices equal both accepted artifacts (apart from a
section-separator blank line) and accepted integration. No engineering result
or earlier premature implementation is retroactively qualified. V3 restart is
bounded to D0/first midnight, with actual sealed stress and post-material
parameters; old V1/V2 requirements and bytes remain intact.

Ran: both contract exposure/unit lints and whitespace PASS. First A0 failed
because decomposition.rs lacked a current binding. Added one exact source-path
binding to NG50 and the existing whole-orchestrator A1 target in the established
admission map; no planner or TESTGATE execution/machinery change. Corrected A0:
ADMITTED (48 contracts,17 science surfaces), authority SHA256
`6aa149111446e2ea278e27bc9df2bf97fc965a94910ddedddab7455c77c37524`.
Source anti-evasion PASS; auth11 required-suite guards 3/3 PASS. Raw evidence
is artifacts/validation/adopted-authority/. These are pre-material checks,
not full critical-increment qualification.

C1 corrected code snapshot: crate diff SHA256
`ba7d90abff18a4d542749b9457969a30314eac555839dee470d6ce170232cd36` at
artifacts/validation/c1-sealing/source-reviewed.patch. Author reports 2 runner
focused tests and the earlier missing-receipt test passed. Corrected runner
raw output is under c1-sealing/raw; focused-checks.log is narrative, not raw.
Mechanical compile-time input moved to tests/fixtures/native_supplied with an
engineering-only label; preserved rejected run input is unchanged. Full receipt
equality, day0/committed-state guards, non-Clone consumed token and truthful MJ
conversion inside the source producer are verified improvements.

Independent `/root/correctness` still rejects C1 on three HIGH findings:
(1) context/slot/crop and ActionNone are hardcoded rather than selected from
actual management class/schedule; (2) same-date altered weather/hydraulic soil
depth can mint a token admitted with the original packet; (3) V3 common day
ordinal/date/epoch chronology is not fully qualified and supplied ordinal is
discarded. Existing tests do not exercise those counterexamples. Sole writer
/root/biology_sealing is correcting complete source-day admission, source
context/action selection and immutable weather/packet custody with targeted
negative tests, then the adopted source PMET producer. Material, V5 and restart
runtime remain pending. No scientific comparison trajectory has run.

Conservative attempt 2.9099h, remaining 5.0901h, cumulative recovery
56.1266h; no wait deductions, hard stop12:28UTC and finaltwo-hour
qualification reserve unchanged. Continue functional delivery and independent
correction; no commit/push is qualified yet.

### Source completion and prospective inputs — 2026-12-19T07:47:50.759224+00:00

Runtime/scientific acceptance remain HOLD. Sole source writer is now
`/root/source_completion`; prior writers are idle with write ownership revoked.
Author reports Gregorian source-year selection, common header/date/ordinal
checks and weather-to-packet binding, four focused tests passed; then raw
sidecar PMET wire/producer and digest/duplicate/crop-substitution negatives,
five focused tests passed. Raw logs: `artifacts/validation/v3-source-completion/`.
Same-reviewer fix verification remains pending. Private frame-owned all-days
custody and reuse of established pure PMET equations remain the current unit;
a partial status or compile does not complete it.

Ran: principal executed both independent QA reference scripts with actual
command/stdout/stderr/exit captures `artifacts/validation/*.executed.*`, exit0.
Source reference SHA256
`1625040cce52570b37f4b2513ced10da4cdb81d9945a23bb3f967a805ccbcd60`
has no blockers and matches all external-boundary operands. QA withdrew the
earlier stress blocker after correcting source extraction to btemp3/otemp15;
rejected extraction remains preserved, no experiment inputs retuned. Golden
SHA256 `96390af49fa90950fa2cfad989983976337f71225a4c30fae4899889cb7679de`
distinguishes valid two-day receiver closure from corrupt history and standalone
nonexact geometry examples. Principal rejected the earlier arbitrary history.

Principal generated prospective inputs/limited and inputs/sufficient with
`artifacts/generate-scientific-inputs.py`; exact hashes are in
`artifacts/scientific-input-generation.json`. Sources are hash-verified, daily
forcing/crop data identical between arms; four .05m cells, soil/litter286.5K,
dry litter and initial liquid theta .06 versus .25. Source-derived litter
geometry remains a declaration requiring parser confirmation. Generic boundary
albedo/emissivity are modeled fixture assumptions. Independent `/root/qa` is
checking actual input construction. No scientific trajectory has run.

Static advice from `/root/material_authority` confirms NG50 is not implemented:
prototype lacks standalone T, root/buried pools/history, derives N by subtraction,
floors P, uses standing TFC without rainfall and caller/two-cell WCF, and assumes
exact geometry round-trip. Replace native-only operator/source genesis while
preserving legacy TOTAL; reuse actual pre-material inventory and signed-Q
closure path. This advice is not independent acceptance review.

Fetched origin/main equals local base44f07f194e4905eba2d18ee423701b548e5ce2ac.
No commit/push. Charged attempt 3.3308h, remaining 4.6692h, cumulative
recovery 56.5475h. No wait deductions, hard stop12:28UTC and final
two-hour qualification reserve unchanged.

Independent `/root/qa` accepted prospective input construction (static only):
full manifest hashes, complete source bytes, identical forcing/crop, four-cell
total/above-residual water and FC/UL projection. Parser/runtime geometry custody
still pending. Parent found the new PMET preflight incorrectly required equal
management name and sidecar key, contrary to explicit Whe_27068→WHEAT mapping;
author corrected this and is adding true positive coverage. This first defect
is preserved, not hidden by changing source names. `/root/correctness` is
checking remaining all-days and PMET custody failures while implementation
continues. Writer progress messages are not stop instructions or completion.

### Implementation cadence correction — 2026-12-19 07:52 UTC

Repeated partial source-unit returns did not finish authorized work. Principal
reassessed and narrowed the next author deliverable to one completed shared
pure PMET extraction/reuse with exact arithmetic and focused tests (08:05
internal deadline). Remaining private PMET sealing, parsed crop association and
all-day joins stay current obligations, not deferred acceptance. Independent
correctness live cut 07:50:31Z, scoped diff
`609c3b16716105a7060fd4fb3b314c97842d723dac71d9646c98f510b42c98ae`,
found batch installation missing (subsequently author reports fixed), swappable
PMET/PLTOL, unjoined parsed crop name, incomplete later-day identity/support/action
qualification and duplicated drifting PMET arithmetic. No tests run by reviewer
on moving cut; same-reviewer fix verification remains required.
`/root/material_delivery` is preparing the next adopted material implementation
read-only; source_completion remains the sole source writer.

Source completion repeatedly returned incomplete even after narrowing the unit.
Principal revoked its write ownership and assigned fresh `/root/pmet_finish`
sole ownership of finishing the shared atmospheric PMET producer, removing
both duplicate blocks and running meaningful focused checks. Material author
remains read-only and ready; no overlapping source writers.

Independent QA source genesis is now reconstructed and executed by principal:
`artifacts/validation/qa-material-genesis-reference.json`, SHA256
`6606726a6e784ec90bd77e02a1fa40f9cb0b1aa4c99a44e5a503b41d433de0b6`;
actual command/stdout/stderr/exit in matching `.executed.*`, exit0. Raw spacing0
and width0/rtyp1 normalize to spacing1,width.15,weight.85; cf5.40026,FACT.99,
both rates.0085. Canonical initial pools standing0,rill/ridge
.041320890348651676,buried.1,root.4. Source rho30 gives depth
.0013773630116217226 bit-identical to generated inputs, Rprojection0.
This resolves static input geometry consistency; runtime source custody and
scientific trajectories remain HOLD. Updated input hashes49c3a06a...4d33 and
d74409a8...ec91 only add explicit WB14 fixture provenance and identify the
zero-mass rain receipt's280K as an inert caloric convention; physical operands
unchanged. QA verified the new manifest.

### Shared PMET component completed — 2026-12-19T08:08:09.655466+00:00

`/root/pmet_finish` completed the single canonical atmospheric producer used by
ordinary PMET and supplied V3; duplicate runner equations removed. Result retains
pressure/vapor/net radiation/radpot/RH/wind/ETo/Kcb; canonical zero-root/LAI branch
preserved. Author reports check PASS, two producer vector/domain/zero-branch
tests PASS, existing ordinary PMET CQR PASS, two V3 PMET nextest tests PASS.
Raw evidence under `artifacts/validation/pmet-finish/`. First runner filter
selected zero tests (not evidence); corrected selected tests passed. First
orchestrator compile failure was missing weather field in a legacy fixture,
corrected. Broader nextest compile still exposes calendar/weather fields missing
in native_public_packet fixtures. Principal rejects author's 'unrelated' label:
these compile defects originate in this package and stay current obligations.

Same author retains sole source ownership for complete immutable PMET/source
batch custody, parsed crop association and all-day request/receipt/WB14/canopy/
source-action/domain qualification, with actual negative-before-mutation tests
and the remaining compile fixture repairs (08:35 internal deadline). Material
author remains ready/read-only. No scientific trajectory has run.

QA's trajectory consumer initially checked shape/predicates only; parent required
continued numerical reconstruction. Its prior-Ws contrast bug and JSON-spelling
'bit' comparison were corrected. QA now reconstructs source growth/PMET/uptake,
and is resolving independent pre-transport donor-temperature reconstruction
from actual hourly conductive operands, then material and full gross closure.
No missing donor value may be invented or read back from the same Plant-H
quantity being checked. Runtime oracle remains NOT RUN until actual V5 exists.

Charged attempt 3.6693h, remaining 4.3307h, cumulative recovery 56.8860h.
No wait deductions or budget renewal. Hard stop12:28UTC, finaltwo-hour reserve.

C1 first partial correction introduced two regressions caught by principal:
management name compared to crunit (WeppWillSet) rather than metadata.name;
batch equality incorrectly required invariant daily dewpoint/wind. Author fixed
both and added real frozen limited/sufficient header plus initial-frame positive
qualification. Ran: focused cargo/lib and corrected nextest PASS; attempted
compound nextest filter selected0 and exited4, retained, not acceptance evidence.
Raw artifacts/validation/c1-custody/. This is input/frame admission, NOT a
scientific trajectory. Next bounded unit binds all source PMET/evidence and
parsed PLTOL to private daily batch and consumed biology seal, with tampering
rejection. Complete request/receipt/WB14 later-day joins remain after that.

QA oracle first '--self-check' only read known values/expected-reject strings,
not validator replay. Principal executed it (exit0 retained in
qa-trajectory-self-check.executed.*) but rejected it as meaningful test evidence.
Parent also found absent initial-genesis/environment binding, physical tolerance
enforcement and whole-run endpoint aggregation; false bitwise comparisons from
noncanonical f64 order and nominal-versus-actual growth rounding need correction.
QA is correcting its own oracle before any trajectory acceptance. No scientific
claim rests on the incomplete script.

### Four-hour checkpoint — 2026-12-19T08:28:21.538050+00:00

Scientific two-day functional delivery remains unmet. Earlier two engineering
days used rejected forcing and are not substituted for this acceptance. The
first ordinary failures and corrected engineering receipt-chain failures remain
under runs/v3-first and runs/v3-material-exact. Current substantive bottleneck
is unimplemented NG50 five-pool material physics/history, followed by full V5,
restart and transactional qualification. Principal changes sequencing now:
collect frozen focused source tests, then prioritize the adopted material
operator/first authentic source run, while keeping outstanding all-day identity
joins and comprehensive PMET mutation tests as current pre-qualification
obligations. No acceptance, source, forcing, tolerance or budget is relaxed.

Repeated partial author returns were not accepted as delivery. Source PMET
now uses one atmospheric equation implementation, source batch→prepare→packet
custody, rehashed/reparsed coefficients, canonical count+five-field sidecar and
actual source-name mapping. The unauthorized four-field fixture fallback was
removed; historical run bytes preserved. Same primary reviewer accepted valid
input math/zero-root branch but found old error-order/taxonomy and duplicated
production/test parser defects. Author removed test-only parser and restored
ordinary guards; final parent tests are running, not presumed green. Fifth CSV
label is canonical, not an invalid extra; reviewer was asked to correct that
counterexample to a sixth field.

Frozen component snapshot/evidence is artifacts/validation/source-custody-parent-r1:
base+source.patch and SHA plus untracked-build-inputs.tar.gz/JSON preserve all
seven untracked compile/input assets, including true source inputs and current
engineering test fixture. Source author is paused. Parent directly ran nextest
orchestrator PMET:29/29 PASS; runner V3/frozen-input suite still collecting.
This is component evidence only, not full critical-increment qualification.

Independent QA oracle corrections now include prior-ACTUAL SWU recurrence,
source overlap, latent-offset donor heat reconstructed from hourly thermal
operands, source genesis/five-pool replay, actual underflow rejection and
first/last-state whole-run gross closure. Parent's corrected component selfcheck
exit0 is artifacts/validation/qa-trajectory-self-check-r2.executed.* with script
SHA70963291641bb5e9c13821a3bc3db7c0b90d8c248799f7c22d22d1b224792600.
Still NOT RUN against any actual scientific V5 trajectory.

One-shot comparison harness artifacts/validation/run_scientific.py is prepared
and --help smoke check passed. It preserves binary/source/input/raw timing and
first failure in a fresh candidate directory, no retry or tuning; actual run
remains NOT RUN. Binary copies are local recovery artifacts, not Git additions.

Charged attempt 4.0060h, remaining 3.9940h; cumulative recovery 57.2227h.
No wait deductions or extension. Hard stop12:28UTC and finaltwo-hour reserve
remain. No commit/push is qualified yet.

Parent frozen component execution completed:29 orchestrator PMET and26 runner
V3/frozen-input tests PASS (runner74.215s,2 slow), source diff unchanged.
Exact commands, logs, exit codes, sourcediff and seven untracked build inputs
are preserved under source-custody-parent-r1. Neither zero-test selections nor
earlier moving-cut checks substitute for this evidence.
At08:29UTC source ownership transferred to `/root/material_delivery` for unitA:
exact native five-pool pure transition, typed retained operations and independent
golden tests, preserving legacy TOTAL; immediate next unitB integrates private
genesis, actual four-cell WCF, native event geometry/heat and ordered history.
`/root/pmet_finish` is idle/read-only. No scientific trajectory yet.

Same `/root/correctness` verified frozen source fixes: original PMET guard
order/taxonomy, exact valid arithmetic, removed test-only four-field adapter,
strict count+five-field production parsing and installer hash/reparse/bit checks,
private batch→prepare→consumed PMET/packet binding. Its initial High finding on
permissive private header was narrowed after principal reachability challenge:
malformed sidecars fail strict factory/installer before a frame escapes or any
day executes. No execution/publication bypass was demonstrated by that example.
Reclassified Medium duplication/test-semantics defect, to consolidate with
remaining all-day request/receipt/WB14 checks. Original finding and correction
are both retained; no additional PMET bypass found in that bounded review.

`/root/publication_delivery` completed read-only preflight for unitC full adopted
V5/strict reader and unitD first-midnight trusted restart/late fault/retry. It
remains idle/read-only until material delivery completes. Required source/evidence
exposure, positive-canopy common envelope, material history and Q-once closure
are explicit integration obligations; no minimal prototype output will qualify.

At08:39UTC material unitA author reports7 focused tests PASS after principal
rejected the initial floor-order implementation and self-replay-only test proof.
Correction computes Tfloor=max(Tdec,1e-5) before F=Tfloor-Tdec, retains private
initial pools/history, and checks independent golden subfloor-rill bits and
omitted-prefix rejection. Same correctness reviewer is reviewing this bounded
unit; source writer proceeds immediately with unitB actual native integration.
No runtime material acceptance follows merely from a pure-operator test.
Publication writer is idle after read-only preflight, awaiting exclusive ownership.

Parent prepared artifacts/validation/compare_vegetated_restart.py, with --help
smoke check only. It will reuse the first successful frozen uninterrupted pair,
obtain trust from external checkpoint-ready receipts, execute fresh-process
stop/resume, compare exact daily bytes and preserved prefix, and reject completed
replay without file mutation. Actual restart remains NOT RUN. Scientific source
inputs remain frozen; neither forcing nor acceptance predicates changed.

Same primary UnitA Static review froze decomposition SHA
ad326f108090bdfa58ffa898aa205f028d9d108370aa4dcb5ff916dc10eea7bd.
It accepts bounded displayed operator math, but runtime source genesis remains
High/open; exact bit replay (+0/-0), finite split-residual guard and independently
bound history operands require correction. Author has these findings. Claimed
7-test raw logs were not located; they remain reported, not parent-verified.

Parent prepared check_v3_admission.py with23 negative input mutations. It requires
both successful frozen positive arms before running, preserves typed stderr and
checks no published prefix survives later-day admission rejection. It is not
proof of pre-mutation rejection; corresponding unit evidence and typed-reason
review remain required. Only --list/--help ran.

Independent trajectory oracle had further holes caught by principal: arbitrary
positive growth could pass, potential demand/final stress lacked independent
reconstruction, source sidecar/initial biology and WCF/native-state joins were
incomplete, and some closure scales canceled or double-counted operands. QA
corrected several in SHA7ce71dc8 cut and retained the earlier script, but returned
a claimed missing legacy storage/interception evidence gap. Principal rejected
that claim: native_pmet::pmet_demand uses actual native Ar/TAW/root-domain operands,
not legacy ET evaporation storage. QA is continuing correct native demand and
source-derived initial biology reconstruction. No trajectory acceptance relies
on any incomplete oracle cut. Scientific workflow remains NOT RUN.

Parent verified UnitA raw rerun evidence:7/7 PASS, retained prior2-failure run.
Command sidecar records requested delivery target and wrapper-banner default;
the banner precedes inner-shell export and alone cannot identify Cargo's actual
environment. B progress-3 explicitly prints the inner delivery target and passes
8/8 focused tests. These are moving component cuts, not frozen full qualification.
Repeated partial author returns remain progress only; principal narrowed B into
B2 native geometry/heat/receiver transaction and B3 authenticated source/full
history, with exclusive source ownership retained. Parent also caught initial
width-default cap and Mflat==Md assumptions that reject valid nonexact projections;
corrections remain required before B completion.

Independent oracle now uses the actual native Ar/TAW/RAW/Ks PMET route and all
nine source-derived initial biology values, including hia=0 and interception
biomass=vdmt from the primary surface constructor/defaults. Parent executed its
selfcheck at SHA f7707f6df4ecaba4e84f67a04872a849352e46b6c0f617080bfd71d421a583a6,
exit0, raw artifacts/validation/qa-trajectory-self-check-r3.executed.*.
This proves only the stated reference selfcheck; actual V5 trajectories remain
NOT RUN and all runtime/scientific acceptance remains HOLD.

At08:59UTC, B's actual native WCF boundary became a named scientific blocker.
Native consumer retains W/I and thermal geometry; legacy frost-front depth is
not a native state variable. The existing material adviser identified the
canonical phase-based availability projection and a concrete adapter mismatch:
anchored/capped residual accessors return source R0 where the scratch projection
requires actual Ra=min(L0,R0). The proposed bounded clarification is retained in
artifacts/principal-authority/native-wcf-clarification.md, under independent
review, not yet adopted. It retains actual native water/ice, immutable source
geometry/R0, exact source WCF arithmetic and a separately reported roundoff
residual. No frost-front inference, water correction or tolerance relaxation.
The sole writer continues authenticated genesis/history during this review.
Protected dry/snow bytes remain mandatory; no golden replacement is authorized
if the adapter correction exposes a compatibility consequence.

The reference oracle required a further principal correction for tuple signed-
zero comparisons and source-weather independence. Corrected SHA
64d36d65c3e7c468fc674b1654a6ee7fe29a6f9e5937a7b840e6301f9f312b50
now checks exact integer identities, tuple float bits, source-bound dated weather
and sidecar bytes, and additional growth/native-demand helper selfchecks. Parent
ran --self-check exit0 with raw qa-trajectory-self-check-r4.executed.*. Actual V5
trajectory evidence remains NOT RUN.

NG51/NP25 WCF clarification is adopted static authority after independent
correctness acceptance and QA acceptance with the incorporated signed-zero
condition: reject diagnostic bit substitution, not a legitimately recomputed
signed zero. Reviewed proposal and adopted text/digests are retained under
artifacts/principal-authority/native-wcf-*. Both contracts' strict binding and
unit checks passed (native-wcf-authority raw evidence); final full admission and
runtime implementation validation remain pending. Protected bytes stay binding.

Material author repeatedly returned incomplete increments, including an immediate
final without implementing the unblocked native-WCF task. Principal revoked
`/root/material_delivery` write ownership and assigned `/root/native_material_finish`
as sole source writer with a concrete complete integration/test return condition.
Existing source/evidence is preserved. Scope is actual native WCF, authenticated
source genesis/full dated immutable history and focused rollback/negative tests;
publication writer remains read-only. This changes execution approach, not the
objective, authority, source inputs, acceptance or owner ceiling.

QA verified the integrated NG51/NP25 clarification against the accepted proposal
and updated its independent WCF replay from actual pre_native liquid and frozen
input R0, retaining actual ice and the new diagnostic without forced round-trip
identity. Parent ran the new helper selfcheck exit0 at script SHA
b883b8cdbc3a7512271303f885c618e29e3290e9bb05cc149156421db2463149;
raw qa-trajectory-self-check-r5.executed.*. No scientific trajectory yet.
Same correctness reviewer is checking the current source-genesis and native
receiver transaction while the fresh sole writer completes WCF/history.

Current A0 check initially failed because the newly extracted shared atmospheric
PMET helper in direct_runtime/evapotranspiration.rs had no current exact-path SC
binding. Principal added only that exact path to adopted SC-NATIVEGROUND-001's
existing atmospheric/native PMET authority and existing whole-orchestrator A1,
CRITICAL classification; no planner, suite obligation or solver policy changed.
SC-EVAP's broader draft lifecycle was not silently promoted. Ordinary ET math,
guard-order compatibility and focused/full regression obligations remain.
A0 rerun admitted48 contracts/20 surfaces, authority digest
30d4bbaddd4f5515f71a16c01fd7c3c18403780e258bfcce16a80be6cf2ff66c.
Raw failure and correction are native-wcf-authority/admission*; this moving-cut
admission is not terminal source/full-regression evidence. JSON formatting was
kept scoped to the two intended exact-path additions (66 added lines total).

Same correctness reviewer froze current inherited B source at09:08:09. It
verified bitwise receipt-derived seed binding, source T=P/N=0/standing0,
canonical native dz/Md/Cd/Q, W/I preservation, closure before native commit and
three distinct zero-capable receiver IDs. Remaining blockers sent to fresh writer:
internal material helper advances source history before native event validation
(the enclosing public day wrapper still provides rollback), flat receiver needs
its own typed signed-enthalpy field, genesis lacks source SHA/OFE/index/imodel/CF,
and cumulative root/buried custody fields are not maintained. No missing Q flux
was alleged: Q currently exists separately in the report. Full WCF/history and
publication remain unqualified rather than presumed completed.

At09:14:38 same primary review verified actual native pre-material phase reads,
no packet theta/frozen use, separate ice and staged source/native material commit.
It confirmed principal findings: retained WCF above_residual_liquid_m mistakenly
held Ra instead of st, and packet-applied R0/FC0/UL0 were not yet privately bound
before material. It added explicit finite-scale requirements. Fresh writer reports
these corrected with focused rerun, pending same-review confirmation. The helper
PASS is not full history/rollback or source-specific trajectory acceptance.

Principal staged only the seven intended compile/input/reference assets plus a
package-local .gitignore. Local executable recovery copies and __pycache__ remain
excluded from Git; binaries are preserved locally, not deleted. No source commit
or remote push has occurred, and qualification remains HOLD.

At this checkpoint principal freezes the current physical implementation for its
first actual limited/sufficient-input CLI execution before continuing schema work.
Rationale: discover ordinary workflow failures promptly rather than postpone all
functional feedback until full V5/history/restart serialization is written.
Current minimal output and incomplete history/restart remain explicit blockers;
this is development evidence only, never acceptance of the final publication.
Writer is paused, build/source/index/command custody is captured under
artifacts/validation/native-physical-build-r1; raw scientific-input execution will
be retained under a new runs/native-physical-r1 directory. Inputs are unchanged.

### First actual-input functional result — 2026-12-19T09:18:43Z

Ran: both unchanged frozen scientific inputs completed two days through the real
CLI, exit0. Build source diff SHA3f88439b001dfa2e528c275de8b58ed22825d3af3da25f9a322566fdeeaa9b03
and binary SHA08530e462bafc74d8d10ca479adbbf26a7f47465471781c95ed6acdcaac15025
are retained in native-physical-build-r1 and runs/native-physical-r1; build and
execution source/binary freezes passed. This is a new functional result using
the actual selected sources, not the earlier rejected-forcing engineering runs.

Reported scalar behavior (pending independent complete reconstruction): both
arms day1 actual biomass delta0.008272434616765592 kg/m2. Limited final Ws
0.17877188200088326 carries into day2 REG; sufficient Ws=1. Day2 actual biomass
deltas are0.0026603359005473795 versus0.014091434237926519 kg/m2, matching the
predeclared direction. Limited Ep is0.015101890242969733 and0.01871251788405193mm;
sufficient Ep is0.8372506945835445 and1.4609758449591929mm. Raw source/output
and development-comparison.json are retained. GNU time reports limited0.23s
wall/0.22s user CPU, sufficient0.54s wall/0.53s user CPU (both two-day whole runs).
System CPU rounds to0.00s at tool precision. These are bounded candidate costs,
not deployment-target qualification.

The emitted schema is still the rejected minimal prototype; per-layer uptake,
full hourly closure, all9 seed, material history, strict readback and V3 trusted
restart/fault tests are NOT established by these outputs. No package acceptance
or commit/push follows. QA independently reproduced available growth/REG scalars
from the frozen source exactly (qa-native-physical-r1-partial-reconstruction.json,
SHAd1ae257311658e54e80a1343aef5d492e4a4467edecdaaa1179d45fdee13b286),
but could not reconstruct native uptake/stress/heat without full V5 operands.
The full oracle continues to reject this prototype; no forcing was retuned.

Ran: dry and96-clock snow controls on the same frozen binary passed uninterrupted,
fresh-process stop/resume, exact daily bytes/preserved day1 and completed replay
rejection. All four protected daily files match retained qualified baseline bytes.
Raw native-physical-control-driver-r1 and native-physical-controls-r1 artifacts
are retained. This is candidate compatibility evidence; final changed renderer/
restart source must still preserve those bytes on the qualified candidate.

Same primary reviewer confirmed the latest st/finite fix but found day0 source
refs still came from mutable public lane layers. Writer resumed with explicit
private factory-bound reference custody and reports it implemented, compiler
check only so far. Complete immutable material genesis/history and associated
negative tests remain in progress; soft handoff target09:40, absolute12:28 ceiling
unchanged. No forcing, tolerance, acceptance or protected-byte target changed.

Ran: full qa-trajectory-reference.py against arrays of the actual prototype
outputs rejects with exit1 for missing V5 required root records. Raw command,
input arrays, script digest and expected-rejection assertion are retained under
native-physical-full-oracle-rejection. This is a consumer-requirement failure,
not public V5 reader acceptance or an excuse to relax the grammar.

Genesis extraction clarification to writer: NP25 imodel=1 is the explicitly
selected continuous execution mode, NOT parser imngmt. The independent genesis
reference already records that distinction. Initial source index comes from the
selected OFE initial_ref; CF is the parsed residue plant canopy_line[4], already
used by InitialSeedProjection.residue_cover_factor. Raw management SHA must be
retained through a qualified source constructor rather than invented from the
parsed AST or accepted without matching source bytes. This is source plumbing
within adopted authority, not a new physics decision.

### Five-hour checkpoint — 2026-12-19T09:28:30Z

Charged attempt5.0083h, remaining2.9917h; cumulative recovery58.2250h.
No wait deductions/rollover/extension. Hard stop12:28UTC remains; final two-hour
reserve begins10:28. Unlike the four-hour checkpoint, a new real-input functional
result now exists: both two-day arms completed, predicted scalar response matches
independent source replay, and protected dry/snow bytes/restart pass on the same
frozen candidate. Full scientific/output acceptance remains HOLD.

Remaining critical path is complete material evidence/history, full V5/strict
reader/all-day joins, V3 first-midnight trusted restart/fault/retry, then complete
frozen validation/reviewer fixes/exact-commit qualification/push. No scientific
predicate or source is deferred or replaced. Source writer is continuing the
history unit after implementing genesis and raw-text management hash/reparse
binding; dedicated corruption/rollback tests remain required. Publication writer
is ready for exclusive handoff. Evidence/source remain recoverable at each pause.

Same-review genesis/provenance findings remain tracked: raw-source binding could
not rely on AST PartialEq (+0/-0 aliases) while retaining a prior AST; private
hydraulic refs must be installed before public frame escape; newly retained
initial index/CF must participate in source comparison; required raw root/buried
and density operands must exist. Writer reports reparsed raw-source state/AST
retention, expanded bitwise seed comparison/raw operands, and constructor-time
qualified V3 installation. Focused constructor test passes; dedicated mutation
and same-review verification remain pending. Internal Rust field names/extra
fields are not themselves closed-wire violations; final NP25 serialization must
use its exact grammar without dropping scientific operands.

Full dated history now retains actual source transition operations without rerun,
source day identity/weather/rain and native event evidence, with private cursor
and immutable inventory access. Typed flat heat receiver and remaining retained
factors/negative tests are the current B completion task. Publication author is
performing a final read-only API check before exclusive source handoff.

### Material handoff and demand-stage correction — 2026-12-19T09:40Z

Static: retained flat material provenance now explicitly names ridge and rill;
WCF has a public immutable snapshot including original residual reference and
projection residual. Dedicated post-constructor mutation/history/failure tests
remain pending; compile and existing custody tests do not close those obligations.
The same primary reviewer is verifying the source-binding and constructor fixes.
Publication remains the next exclusive source writer after this bounded handoff.

Static: root and publication author independently inspected native PMET chronology.
Demand is selected after ingress/percolation but before pore cap, drainage/lateral
and top saturation. LayerUptakeV5 correctly represents the subsequent pre-SWU
state. The current independent oracle incorrectly feeds that later state directly
into demand reconstruction. This is a verification defect, not an accepted source
change: retain distinct internal stage evidence and reconstruct the demand stage
from the published gross hydraulic chronology. The same QA reviewer owns the
correction; no forcing, schema exception or acceptance tolerance is changed.

Same primary review, 09:40 source snapshot: verified raw-text rehash/strict reparse
and replacement of retained AST/state; qualified constructor installs authenticated
seed/R0/genesis before public escape; initial source index/CF participate in bitwise
authentication; raw root/buried/density retained; post-install references private.
Verified tentative five-pool advance/native-consume-before-commit, outer-day rollback,
ridge/rill flat provenance and native enforcement of three distinct replay-safe
receiver IDs including zero mass. No wire/restart approval. Reviewer identified a
missing-field orchestrator test fixture; writer corrected it and added mutations,
but actual current-hash execution remains pending. Runner-only tests compile the
orchestrator as a dependency, so their PASS does not prove its cfg(test) target.
Required remaining evidence: raw-source alias replacement, post-return lane tamper,
two-day contiguous history and post-material downstream rollback.

Ran: pre-publication formatting check exits1 (raw pre-publication-fmt.*); formatting
is assigned to the active writer. Git fetch at09:43 succeeds; origin/main remains
44f07f194 with zero divergence. This is preflight, not remote publication.

### Exclusive publication handoff — 2026-12-19T09:44:25Z

Source ownership transfers from native_material_finish (revoked) to
publication_delivery for the remaining constructor regression, full V5 and V3
restart/failure delivery. The former writer repeatedly returned incomplete test
increments. Its new tamper experiment failed and was removed; root required
restoration of meaningful regression evidence rather than deletion for suite PASS.
Raw dedicated-tamper.stderr/exit retain the failure.

The former writer diagnosed wrong constructor geometry, initially repeated as a
provisional blocker. Root inspection corrects that inference: the failing test
uses v3_wheat_fixture, which loads the rejected engineering fixture with two
0.1m layers. It is inherently outside NG51's four 0.05m cells. Actual frozen
inputs have four 0.05m layers; initial_frame_v3 copies their hydraulics into lane
constructor inputs and the core constructor retains those layers. The observed
geometry error therefore does not establish a defect in the scientific-input
constructor. New author must execute the frozen positive path and source-tamper
variants before changing the implementation. No failed test is converted to PASS.
Same QA is correcting independent demand-stage reconstruction in parallel.

Ran: a new later-day admission negative on the retained 09:18 frozen binary
08530e462bafc74d8d10ca479adbbf26a7f47465471781c95ed6acdcaac15025
failed the required preflight predicate. Changing day2 request24 provider rejects
with CLIHILL-E-021 native_ground_day_input.provider_area only after day1 JSON and
manifest were published. Harness stopped at this first failure (1 of23 planned);
raw input/argv/binary identity/stderr/file inventory are under
artifacts/validation/native-physical-admission-baseline-r1. This is new failing
workflow evidence for C all-day admission, not terminal-candidate validation.

Ran: new restart baseline on the same frozen085 binary also FAILS. The CLI
accepts --supplied-native-stop-after-commit and exits0 but publishes both days,
emits no external checkpoint receipt and creates no restart checkpoint. The
comparison harness stops at its missing unique trusted-receipt assertion; no
resume was attempted. Raw command/result/stdout/stderr/daily files are retained
under native-physical-restart-baseline-r1. The V3 flag path must be implemented;
these are development outputs, not qualified restart results.

Same QA corrected the PMET-stage oracle: reverse only NativePoreCap, tile/lateral
and top-saturation transfers after the demand stage; keep ingress/percolation in
the demand anchor; independently prove pre-SWU custody and use immutable source
R0. This bounded checker requires zero soil/transport phase changes and unchanged
ice, accepting either signed numerical zero. Phase-active evidence fails closed.
A parent spot-check caught an invalid exact-bit unit round-trip assertion; QA
replaced arithmetic reconstruction equality with the already adopted physical
mass bound, retaining exact-copy comparisons where required. Nonzero intervening
transfers and a non-roundtripping representable debit are covered in self-check.
PMET line_index2 is now source-bound. No input or tolerance was retuned.

Ran: parent self-check r6 exits0 with unchanged script SHA
fcaf90a3894f6892b22b78901708162087fddb6f1a9683d65fc48efa419f61ab;
raw exact command/stdout/stderr/exit retained as qa-trajectory-self-check-r6.executed.*.
This is checker self-verification only; full V5 runtime reconstruction is pending.
Ran: publication A0 preflight passes48contracts/21science surfaces, authority SHA
f7236ad2a7db0553afa74b855374701e83999a91c38625fa989290e405b6f6cf;
terminal changed source must rerun this check.

### Same-review C admission findings and writer reassignment — 09:53UTC

Static: the primary reviewer found four HIGH omissions in the new admission leaf
(contract4534fd16, suppliedcc64f4d3, runfile42fde575): vegetated boundary omitted
neutral=true; request PAI/canopy did not join the enclosing day until packet time;
WB14 preflight omitted tile/lineage/provenance/scalar domains; receipt uniqueness
was only per-day. A medium issue retained V1 error-field names in the public V3
validator. V1 zero-PAI/neutral/no-canopy guards remain intact. Focused provider
negative PASS does not close these distinct later-day paths. All accepted findings
are assigned for correction and same-review verification; add zero-publication
regressions for neutral, canopy, WB14 and cross-day receipt replay.

The prior publication writer completed only admission and repeatedly returned
without the explicitly authorized result/API refactor. It is interrupted/revoked.
Fresh-context implementer publication_finish now owns the single source-write
slot for these corrections, full V5/strict reader and V3 restart/fault delivery.
This changes execution approach, not acceptance, source or budget. Target fullV5
10:20 and restart10:45 leaves terminal qualification time before12:28 hard stop.
Primary and QA reviewer identities are unchanged.

Same primary clarification before final candidate measurement: NP15 makes receipt
and interval IDs globally unique, not the raw receiver_lineage string. “Swapped/
recycled lineage” requires exact source-envelope-to-native-projection parity.
Two prospective CLI negatives incorrectly treating repeated raw lineage as illegal
were removed; typed packet lineage substitution still requires rejection against
its unchanged envelope. The strengthened harness now has31 canonical cases
(including new neutral, canopy declaration, WB14 and cross-day receipt cases).
No executed failure was reclassified, and no source input or tolerance changed.

Ran: parent QA oracle self-check r7 exits0, unchanged SHA
5091eef737862a61dfe483d95b75554ad169233af080d8ff7167f1a2a9b26d7c.
The same reviewer added both days' exact post-Bio9/final-Ws/successor-date seeds,
two positive rooted-layer withdrawals per day, exact-zero senescence and retained
material-history prefix. Corrupted day3 date/state and one-layer uptake are
actually rejected by the checker self-test. Actual full V5 reconstruction remains
pending; the script still reports conservative evidence limits.

### Publication operand checkpoint — 2026-12-19T10:11:02Z

Same primary verified C0 scientific fixes (neutral=true, bitwise canopy joins,
WB14 full guards and run-wide receipt/interval uniqueness). Public V3 error-field
taxonomy was the remaining finding and is now reported corrected by the author,
pending same-review verification. Earlier six-test evidence predates some edits;
author reports a new current six-test PASS after the operand bundle.

The genuine positive-canopy envelope, qualified weather/initial biology receipt,
raw PMET source including line index/label/provenance, exact atmospheric result
and actual hour24 audit are retained in the result. Root/primary inspection
caught an audit using immutable postthermal liquid instead of actual pre-SWU
liquid; fixed to the working post-prefix state before debit. A second finding
required all N layers rather than only rooted layers; author added zero tails
without changing source uptake arithmetic or inventing zero Plant edges. Actual
positive Plant egress mass/H/endpoint views are exposed. Same reviewer is verifying
this bundle; new dedicated audit mutation/zero-tail tests remain evidence gaps.

Same QA corrected replay of dynamic ULplant=phi*d-min(L,R0), while the wire retains
source R0/FC0/UL0; unrooted and zero-demand entries replay as zero. Parent self-check
r8 exits0 with unchanged script SHA
4fc814e6e36b62acb6dc64008b19123c9bf09b60d14bcc3e0f6ca181b7b35181.
Actual V5 runtime reconstruction remains pending. Writer now owns full common
renderer/strict V5 reader, then checkpoint/restart. Target fullV5 by10:25; ceiling
12:28 unchanged. No qualified commit/push or acceptance waiver.

Execution correction at10:13:24UTC: publication_finish returned again without
extracting the explicitly authorized common accumulator, describing the required
~220-line refactor as a blocker. Root revoked that source grant and assigned
sink_common_extract a narrowly bounded mechanical extraction with unchanged
arithmetic/V1 serialization and focused output checks. This is not an authority
or permission blocker. The completed metadata/audit/source changes are preserved.
The full V5 renderer/reader and V3 restart remain unimplemented; repeated internal
checkpoints do not satisfy delivery or renew the eight-hour allowance.

Ran: sink_common_extract completed the common accumulator extraction, with
runner check,15output native_daily tests, edition2024 formatting and diff check
PASS. Raw evidence is artifacts/validation/sink-common-extract/20261219T101616Z.
The V1 wrapper keeps its real plant-free declaration, origin check and final
serialization; no V5 record was emitted in this mechanical leaf. Final protected
bytes must still be exercised on the eventual candidate. The same writer now
owns the full V5 serializer using this helper.

Same primary C1 review verified all-N stage-correct uptake, immutable source
R0/FC0/UL0, observational getters, V3 error taxonomy, and plant_egress reading
validated external credits. HIGH remains: runner PMET converter publishes row
enumeration rather than the fourth-field informational index; core's separate
parser does not bind new index/label/management metadata. Source strings are
declared provenance, not derivable from sidecar; production validates their
grammar and sealed equality already includes them. Reviewer withdrew a claimed
post-seal provenance-string forgery and unauthorized empty-label rejection.
Canonical empty labels remain valid and must be preserved exactly.
Numeric weather custody still uses PartialEq, allowing signed-zero aliases
despite its bitwise claim; correct to exact numeric representation comparison.
All accepted fixes and dedicated parser/audit mutation tests remain assigned.

Read-only restart API preparation found no new authority blocker. Reuse the
existing V2 runner atomic transaction/envelope/marker and publication recovery
with separate V3 schemas; retain external checkpoint-ready-v1 digest receipt.
Core needs a separate opaque V3 codec beside existing V2 export/restore, carrying
consumer bytes, post-material parameters, private material/source/history/IDs,
Bio9/Ws and cursor. Restore must requalify every source day, verify the committed
V5 prefix, then install authenticated state without executing or republishing
day0. Existing first-midnight helpers provide canonical consumer/cursor checks.
No V1/V2 checkpoint or protected-byte changes are authorized.

### Six-hour checkpoint — 2026-12-19T10:28:47Z

Charged attempt6.0131h, remaining1.9869h; cumulative recovery59.2298h.
No wait deductions or extension. Hard stop12:28UTC remains. The final two-hour
reserve has begun while implementation is still incomplete. Functional evidence
remains the two successful frozen-input arms on08530e46, with independently
replayed growth scalars and matching protected dry/snow outputs on that binary.
There is still no complete V5 candidate or V3 restart, so full acceptance HOLD.

Current writer has extracted the common accumulator, retained actual material
factors/phases/post-event parameters, and written vegetation JSON helpers. Root
inspection corrected malformed PMET source/provenance shape, radiation units,
weather key set, required SHA, misplaced seed and invented witness ID. The
cold-start source date still needs correction to the initial epoch on later days;
QA is adding an independent source-custody predicate. Q-flat initially entered
after V1 closure validation; author moved it before finite/tolerance checks.
Full material JSON mapping is now the active bounded leaf, followed by root
assembly/strict reader, V3 restart and frozen qualification. No criterion is
waived to fit the reserve and no qualified commit/push has occurred.

### Full V5 integration — 2026-12-19T10:40Z

Ran: common renderer root assembly and four coordinating corrections compile
with output cargo check exit0 (`artifacts/validation/root-wire-integration-r1`).
InitialBiology date now comes from the cold-start epoch, historical material
identity uses inherited DayIdentity, before projection residual is Md minus
physical flat mass, and Plant credit totals come from retained actual receivers
with debit parity checked. Full signed Q enters common closure before checks.
Same primary reviewer is checking these joins. The writer added canonical
schema/version5 dispatch and the closed root key set; nested strict validation
and meaningful malformed-output tests remain incomplete, not a complete reader.
Root has frozen production writes for a release candidate and the first fullV5
scientific pair. No acceptance from compilation alone.

Ran: independent oracle self-check r9 exit0 on unchanged SHA
01140af3b1393511100ea80c352dad42823a153e9e5139ba2fd4887a6f148378,
including cold-start provenance/date/binding predicates; actual runtime replay
still pending. Hard stop12:28UTC and full restart/validation obligations remain.

Ran: full V5 scientific pair at10:41UTC exits0 for both arms on binary
92bb1f5d6800cfe0f6fc8b042b11d507767dfa6c510791efce86021f9c9605ab,
base44f07f19 plus diff76c23d69b7e3cc72daa14b5e0a2ac2a6e780bce8dcb49508c8ce9e91dd4f0e7f.
Build/run source equality and input/binary custody are retained in
`artifacts/validation/native-full-v5-build-r1/build.json` and
`runs/native-full-v5-r1/execution.json`. This is full output development evidence;
strict nested reader and restart are not complete. Root initially invoked the
oracle with directories rather than JSON arrays; that execution error is retained.
Corrected input collection binds all four daily hashes in
`artifacts/validation/native-full-v5-reconstruction-r1/execution.json`; oracle
then rejects phase-active PMET reconstruction. QA is diagnosing the retained
operand proof, with no tolerance/forcing change authorized by this failure.

Ran: actual all-day CLI admission suite passes26 cases, then FAILS case27,
day2 negative radiation. Typed CLIHILL-E-021 rejects growth.radiation_mj_m2
only after publishing day1 sink/manifest. Raw `native-full-v5-admission-r1`
retains this failure. All growth-weather source domains must be qualified before
mutation; the remaining four grammar cases did not run. This is an accepted
implementation defect, not a harness failure or waived requirement.

Static: same primary review verifies root date/identity/projection sign and
Q exactly once before closure with abs(Q) once in scale. Accepted remaining
findings: per-layer Plant credit bijection/mass bits is not enforced by aggregate
parity; flat source IDs must use rill,ridge order; core PMET metadata/crop binding
and numeric bitwise source/weather joins remain incomplete. Dedicated negatives
remain required. Writer sink_common_extract returned repeated partial reader
checks and then an unsupported “within this turn” limit. Its write grant is
revoked; publication_delivery owns the remaining reader/correction/restart work.
The owner hard stop remains12:28UTC, no changed acceptance or extension.

Ran: fullV5 candidate92bb protected control driver and exact historical-byte
comparison both exit0 (`native-full-v5-control-driver-r1`,
`native-full-v5-controls-r1`). Dry and96-clock snow uninterrupted/stop/freshresume
match daily bytes, preserve day1, complete, and reject replay. All four daily
files also match the prior qualified baselines. This verifies shared-renderer
compatibility on this frozen candidate; later shared/restart edits need affected
rechecks. Whole two-day vegetated costs are limited0.24s wall/0.23user CPU and
sufficient0.55s wall/0.54user CPU; two positive rooted-layer withdrawals/day and
May7 next seeds are present. These timings are not older deployment acceptance.

QA actual fullV5 reconstruction now distinguishes zero-ice warm phase state from
transport ledger cancellation terms (maximum7.105427357601002e-15kg); existing
physical closure bounds classify those terms, no kernel tolerance change.
Plant enthalpy replay passes existing numerical comparison after retaining the
correct operation-stage operands. A real metadata mismatch then blocks:
`decomposition.rs` retains input FACT0.99 for every operation although only
standing multiplication uses it. NP25 requires nonstanding applied FACT1. The
writer must fix retained operator metadata and tests. Diagnostic modified copies
may locate further problems but cannot qualify runtime outputs; original rejection
and exact source remain preserved. No source forcing or physics retuning.

Diagnostic-only full traversal at10:48:30UTC: changing only nonstanding FACT
metadata to1 and flat source-ID order in copies produces oracle exit0. Exact
copy/source hashes and mutations live in
`native-full-v5-reconstruction-r1-diagnostic-fact-id-only/manifest.json`;
parent-run stdout/stderr/json close the missing raw-output evidence gap.
Oracle SHA58d1a7a0498f224b261ba6401eb314d4aea89a1eeabfd17d48b0626eab1b8d94.
No modified-copy acceptance: original actual records remain FAIL and require a
corrected binary run. QA corrected a shadowed local variable that had overwritten
the biomass contrast value during uptake iteration; actual correct contrast is
.008272434616765592 day1, limited day2 .0026603359005473795 versus sufficient
.014091434237926519.

Same primary targeted review accepts phase/heat/water scientific mechanism for
these four diagnostic copies: all pre/post soil ice +0, minimum T286.5K,
only hour24 transport phase cancellation <=7.105e-15kg, actual hour24 edges
Plant only, donor caloric replay includes LF+cwΔT and reconstructs thermal-post
T from preH/water/solidcapacity plus conductive faces. No physical phase defect
is masked in selected records. Before actual-run reliance, fix oracle missing
N-cardinality checks, non-finite guards and bitwise Q/crossdayWs comparisons;
replace stale conservative status with precise executed scope. These accepted
fail-closed gaps are assigned to QA, with same-primary fix verification.

Same-primary oracle fix verification ACCEPTED at SHA
377fc217ef337691aad533fb2ef924ba772845ecb6af1d34af7764961260cd5e.
Pre/post liquid finite checks, exact-N for every phase/pre/post vector, all11
malformed stage negatives and actual-helper signed-zero Q/Ws negatives are
verified. Reviewer ran self-check and diagnostic copies, both exit0. Root copied
and byte-verified the reviewer's temporary raw logs to durable
`artifacts/validation/oracle-fixverify-r1`; the temporary path is not custody.
This accepts the bounded independent checker mechanism, not corrected runtime,
strict public reader, restart or whole package. Original92bb records still fail
FACT with the hardened oracle. Added `reconstruct_candidate.py` collects/hashes
actual unmodified V5 bytes and invokes this oracle; its executed old-candidate
check reproduces the expected FACT rejection, with no record repair.

### Readback review and integrating correction — 2026-12-19T11:01Z

Static: primary review of reader5dc0b0b7 keeps HIGH HOLD. Added nested helpers
are partial, not full strict admission: inherited Binding/DayIdentity/requests/
receipts/states/Authoritative/Diagnostics/hourly edges/WB14/residual closure,
material recursive operations/WCF/projection/receivers/history continuity,
source hash/canonical sidecar reparse/coldstart joins, bitwise seeds and Plant
uptake/edge/closure joins remain incomplete. One corrected-fixture positive and
one negative radiation test cannot establish these obligations. Writer reports
N derived from parameter vectors and positive-domain checks corrected; no claim
that the reader is complete. V3 restart remains absent. Principal prioritizes
source-admission correction and functional restart next while retaining all
reader acceptance obligations; this is sequencing, not deferral or waiver.

Root took the sole write slot for small output corrections. Added a Plant-credit
bijection guard: ordered all-N audit indices, finite/nonnegative actuals,
exactly one actual same-layer credit for each positive uptake, bitwise kg/m2
conversion, canonical donor/receiver, finite heat and no zero-uptake edges.
Renderer uses actual credit donor/receiver/H. Retained operator now supplies
nonstanding FACT1; renderer rejects inconsistent retained metadata and publishes
it unchanged. Flat source IDs are direct rill,ridge, with no posthoc JSON repair.
Ran focused guard test1/1 PASS with missing/duplicate/unmatched/out-of-range,
one-ULP mass, forged donor, NaN heat and zero-edge negatives. Raw durable logs
are `root-output-correction-r2/test.*`. Same-primary verification accepts the
renderer fixes at outputaa923e44/decompositiondf1b91b5; minor extra receiver/index
mutation coverage remains available. Reader HOLD is unaffected. Root froze
source for corrected fullV5 build, affected lint and real pair/reconstruction.

### Actual full-V5 independent reconstruction — 2026-12-19T11:04Z

Ran: both frozen arms exit0 on corrected binary
f1f12dd7b47136771c631ec8dd5d1e480fb9962f966f9f0679ae4be860844931,
base44f07f19 plus source diff
28173d056b0074fefb106c45d146f74f346a23f2769977fa241ca64d67332b6f.
Build/source/run equality retained in `native-full-v5-build-r2/build.json` and
`runs/native-full-v5-r2/execution.json`. Focused reader1/1 and material1/1 pass;
root recaptured durable raw evidence because writer had only terminal sessions.
Affected strict clippy FAIL18 current orchestrator warnings/errors; raw
`native-full-v5-build-r2/clippy.stderr` remains blocking. No midpoint arithmetic
rewrite is authorized merely to appease lint; preserve canonical math order.

Ran: `reconstruct_candidate.py` on these unmodified actual outputs exits0,
with all four daily hashes, source/binary identity and unchanged independent
oracle377fc217 bound in `native-full-v5-reconstruction-r2/execution.json`.
Structural/growth/PMET/SWU/Plant caloric/material/daily+whole-run closure and
exact all-nine seeds pass. Day1 actual biomass increment .008272434616765592;
limited day2 .0026603359005473795 versus sufficient .014091434237926519.
This is the first actual full-output reconstruction pass, distinct from the
prior rejected originals and diagnostic copies. Same QA is checking bounded
scientific disposition. Strict reader, admission, restart/fault/retry, full
regression and lint remain unmet; no qualified commit/push.

Production/build lease returned to publication_delivery for sourcequalification:
reuse canonical strict pmetpara parser, bind retained index/label/crop and all
numeric representations, validate every growth source day before mutation.
Then V3 checkpoint/restart is the functional critical path. Root frozen build
lease has ended. Owner ceiling and unchanged source inputs remain binding.

Same QA bounded scientific checkpoint PASS for unmodifiedr2, raw
`qa-native-full-v5-r2-scientific-review.rawresult`. Largest daily energy
residual6.593418873102053e-7J/m2 at scale~7.436e7; material residuals
<=3.18e-18kg/m2 and4.84e-14J/m2. Limited Ws .17877188200088326 then
.17378376159635545; sufficientWs1. Actual transpiration limited
1.5101890242969733e-5/1.871251788405193e-5m, sufficient
.0008372506945835445/.0014609758449591929m. Bounded trajectory acceptance
explicitly excludes source qualification, reader, restart/fault/retry, lint and
entire-package completion.

Prepared a detached frozen validation worktree at
`/workdir/openWEPP-vegetated-r2-validation` from base44f07f19 plus the retained
r2 binary patch. Reconstructed diff byte-compares equal and SHA28173d05 matches
build/run. The mutable development tree stays on main; no branch created or
switched. Frozen regression will use a separate target; tools/dev/heavy has a
host-wide lock, so start is queued after the writer's source-qualification checks.
Root owns this generated snapshot/cache until regression evidence is collected;
base+patch already provide verified recovery. Do not mutate a running snapshot.

Frozen regression first attempt FAIL101 before tests: the new reader test embeds
`runs/native-full-v5-r1/limited/native-days/2026121801/lane-000/day-1.json`, an
untracked compile-time input omitted from the r2 source patch. This is a source
packaging/custody gap, not numerical divergence. Exact bytes were already retained
and hash-bound as4dbc0d03e9d990ac88ac6c7d448118049dacc0378ff497459dfe6769832d4646.
Root copied these unchanged bytes to the frozen tree and staged the exact file
in both trees. `native-full-v5-build-r2/compile-input-correction.json` records
recovery as base+originalpatch+fixture; original captured-diff equality did not
by itself prove complete compile-input custody. No source or output byte was
repaired. Validation scripts now explicitly guard this additional build input.
Retained initial failure at `frozen-r2-full-correctness`; corrected complete-input
regression runs in `frozen-r2-full-correctness-with-fixture`, with its own source
identity including the fixture. Frozen test results do not qualify later source
admission or restart edits.

Execution decision: publication_delivery implemented source qualifiers but again
returned from D after identifying expected private serialization APIs rather than
implementing them. Its write grant is revoked. Fresh implementer v3_restart_codec
owns the concrete private material export/restore and V3 codec/runner integration,
with source-only work while root holds the host-heavy regression lock. No new
scientific blocker was established. Remaining allowance/hardstop unchanged.

Frozen full run starts3133tests/224binaries, retaining existing42test/5binary
skips. It has reported an infrastructure failure in unchanged assurance test
`paths_symlinks_and_special_entries_fail_closed`: UnixListener bind exceeds
SUN_LEN because Nix's repo-derived TMPDIR plus the fixture suffix is too long.
The running suite continues no-fail-fast; this FAIL remains visible and is not
converted to a pass. Future full batches now prospectively allocate private short
TMPDIR via mktemp; source/solver/acceptance are unchanged. After the current run,
a focused rerun with short TMPDIR will test this infrastructure diagnosis; full
current-source correctness is still required. Raw stderr identifies the actual
path-length failure before the assurance production assertion.

### Seven-hour checkpoint — 2026-12-19T11:28:11Z

Charged attempt7.0031h; remaining0.9969h; cumulative recovery60.2198h.
No wait deductions or extension. Hard stop12:28UTC. Bounded scientific actual
r2 checkpoint PASS stands, but the implementation is NOT QUALIFIED. Full frozen
r2 suite is still running and has three failures: long TMPDIR Unix socket;
management-receipt error precedence in V3 preparation; DirectDayFrame15664bytes
exceeds the recorded15600byte bound. The latter two are substantive regressions,
not infrastructure. Preserve the bound and typed guards; no test/target waiver.
QA is locating minimal fixes. Full current-source validation remains required.

Root applied the18 prior lint corrections as small coordinating edits: read-only
weather/seed/biology arguments now borrowed with known calls updated, checked
rtyp conversion and WCF index conversion, clone_from, fully-qualified Digest,
and local reasoned allowances for canonical names/transaction length/PMET arity.
The manual-midpoint exception is local to rbo and preserves source fourth-power
sum/division; no equation reordered. Rustfmt/diff-check PASS; sameQA static review
finds changes minimal/behavior-preserving. Cargo/lint execution remains pending
behind the full regression host lock. Root returned sole source lease to
v3_restart_codec at11:24.

D work now includes canonical private material recurrence bytes, nested grammar
and replay negatives, plus owner export DTO with genesis/hydrefs/IDs. Full dated
DirectNativeMaterialDay/event serialization/restore is still incomplete, as are
NativeVegetatedMidnightV3 and runner stop/resume. Private native-ground DTO
conversion helpers are an available crate-local implementation route, not a
scientific authority blocker. Preserve exact history; no omitted history or day0
reexecution permitted. Core qualifier now also checks receipt crop, source-year/
DOY, same run association and consecutive Gregorian dates; review/execution of
latest fixes remains pending. Reader's known high-severity gaps persist.

The frozen suite later reports many runner/output failures with ENOSPC: /tmp is
503GB/full while /workdir has463GB free. Its own generated scratch tree is25GB;
prior occupancy was not measured, so causal attribution beyond filesystem
exhaustion is UNESTABLISHED. Do not delete unrelated temporary work. Future
batches use short private `/workdir/owv3.XXXXXX` scratch, preserving both disk
capacity and SUN_LEN. Root's private validation scratch may be moved/preserved
only after the job and children finish. Initial checkpoint-ready absence under
this pressure is not silently classified as a code regression; retain raw output
and rerun the affected workflow in the corrected environment.

Same QA found the V3 management test failure is guard precedence: receipt lookup
must precede absent batch lookup, preserving every guard. For frame-size recovery,
retain the exact pre-hourly material event in the already boxed native owner,
then transfer to final inventory only after receipts succeed; do not fabricate
an early inventory or reconstruct/drop material history. Remove the day-frame
duplicate, measure actual layout, and preserve15600bytes. These fixes are assigned
to the sole D writer. Root's quality changes have sameQA static acceptance but
still need compiler/lint execution.

### Frozen regression disposition and recovery preparation — 11:40 UTC

Ran: frozen r2 full correctness ended exit 100 after 3,133 tests. Independent
QA (`/root/qa`) preserved JUnit, stderr and hashes under
`artifacts/validation/qa-frozen-r2-full-regression-audit/`. It classified all
103 failures: 99 have direct ENOSPC evidence, one SUN_LEN socket bind failure,
two known code regressions, and one unresolved missing checkpoint-ready receipt
in `supplied_v2_subprocess_abort_preserves_prefix_and_resumes_without_replay`.
The latter block has no environmental error evidence; it remains HIGH until a
focused rerun diagnoses it. The child-abort subtest passed. The separate frozen
D8 restart failure explicitly reports ENOSPC. Existing 42 test / five binary
profile exclusions were not changed. This failed run is never a qualifying
PASS, including after focused corrections. Its source freeze check passed;
it does not validate later source admission, lint or codec changes.

The implementer has the host build lease and is correcting compiler errors,
receipt guard ordering and the frame-size regression. Nix startup itself also
needs an outer short `/workdir` TMPDIR while `/tmp` is full, in addition to the
inner Cargo/test export. No unrelated scratch was deleted. The root-owned frozen
validation scratch remains at its recorded path pending scoped retention review;
all regression logs and JUnit needed for this disposition are durable in the
package. Main and frozen Cargo targets and the package Nix pin remain retained
for unfinished verification; release requires reviewed recovery and no live use.

Root is preparing verified base-plus-patch recovery without activating unfinished
implementation. `artifacts/validation/capture_recovery.py` captures actual changed
source, contracts, impact mapping, fixtures, frozen inputs and the embedded raw
reader fixture; it refuses uncaptured new build inputs and verifies exact bytes
by applying to an isolated Git index. It will run after writer freeze. An
independent primary review is checking evidence-only publication scope. Such a
publication, if accepted, preserves the bounded scientific result and the full
HOLD record; it is not qualification or deployment of the unfinished Rust change.
User authorization to commit and push qualified work remains in force. No commit
or push has yet occurred. Original 12:28 UTC ceiling remains unchanged.

### Bounded delivery decision — 2026-12-19T11:45:49Z

Charged attempt 7.2970 h; remaining 0.7030 h; cumulative recovery 60.5137 h.
No wait deductions. The receipt-order regression now passes its one focused
test. Frame layout first improved only 15,664 to 15,656 bytes (FAIL retained),
then boxing the real optional ET compute shadow payload gave 15,480 bytes and
PASS under the unchanged 15,600-byte bound. These are focused results, not full
correctness. The previously unexplained protected V2 checkpoint test is running
with adequate short-path scratch; its result remains pending.

The sole implementer estimates at least two to three focused engineering hours
for complete trusted V3 restart: full dated event/report/state codec, validated
owner restoration, outer wrapper/context, transactional runner split/resume and
fresh-process/fault tests. This is not credible inside the remaining allowance.
Principal decision: stop elaborating unused restart DTOs, preserve the partial
work, prioritize concrete regression correction and current-source validation,
and freeze around 11:55 UTC for disposition before the original 12:28 ceiling.
The estimate is not authorization for a new window. Strict V5 and restart remain
unmet acceptance; no scope reduction or qualified implementation claim.

Primary advance handoff review identified recovery coverage and staging risks.
The recovery script now captures every changed tracked implementation path
outside the explicit evidence-only set, including root source and tools; scans
new source/build inputs; checks literal embedded inputs independently of ignore
rules; and rejects ignored source or newly added nonliteral include macros.
The two active test-fixture additions already staged will be preserved separately
and kept out of an evidence-only commit. Resume uses the recorded old base plus
patch, followed by the committed evidence subtree; a separate isolated-index
verification will prove that overlay preserves every captured build-input hash.
Complete command/time/exit receipts and final independent checks remain required.

### Final candidate and validation freeze — 11:49 UTC

Ran: release build at 11:46:38–11:47:52 UTC passed with unchanged before/after
source diff. Binary SHA `a06ac1d54dd6e403a86539da763884eb7f4a067c5bcef0e31abb318edf812b1b`.
`runs/native-final-candidate-r3` retains the exact binary locally and both frozen
arms; CLI exits 0. Its complete run diff SHA is
`27e8d756c01e5ed67ac99ec81239eec697bc43602cf17411aba9ece983b4542d`.
Actual admission rerun `artifacts/validation/native-final-admission-r3` passes
31/31 canonical negative cases, all typed failure exits with zero daily files or
manifests. This is publication rejection evidence; it does not replace every
requested direct-core mutation test. Actual unmodified r3 records pass the
independent oracle in `native-final-reconstruction-r3`. All four daily hashes
are exactly those of accepted r2. No oracle, input or runtime output was repaired.

The previously unresolved V2 checkpoint test passes in adequate short scratch
(11:43:44–11:45:54 UTC, 105.14 s test time). Material codec tests pass 2/2 at
11:46:06–08. These results close those focused failures only; trusted V3 restart
is still unimplemented. The temporary NativePmetPlan boxing experiment was
reverted; only the actual frame-owned optional ET shadow allocation is retained.

Ran: exact current implementation recovery captured at 11:49:06–07 UTC,
`artifacts/validation/terminal-source-capture/`, exit 0. Base44f07f194 plus patch
`a1ec788b44d6ca16d61f5f014d5e3304022c4906ce9652c4fee11b52354f3125`
reconstructs tree `913a0803b33019c9fa0887d5475aeb0a59ce838b`. Independent primary
verified all 34 changed file hashes and 45 embedded dependencies with zero
mismatches. Original reviews and correction history are preserved in
`primary-evidence-handoff-review.rawresult`. Only literal dependencies and the
explicitly resolved CARGO_MANIFEST_DIR concat form are accepted; unresolved
forms fail closed. This is recovery verification, not compilation or acceptance.

Source and build lease ended. Root starts strict workspace Clippy then current
full profile under `terminal-current-validation`, with a short private workdir
scratch. Clippy exits101: seven distinct diagnostics (four unused partial-codec
groups, needless pass-by-value, bool-to-int conversion, manual saturating
arithmetic). No blanket suppression was added. Full run starts3,135tests across
224binaries, with unchanged42test/fivebinary exclusions. It is still running.
Static gates: whitespace/anti PASS; both contracts' exposure/unit checks PASS.
A0 FAIL names missing current SC binding on the mechanically boxed fixture in
`src/tests/tests_mod/direct_runtime_r4pqz.rs`. First formatting attempt was blocked
before execution by the development-entry target lease. The separate read-only
fmt-r2 executed and found two formatting diffs; accompanying default-/tmp mkdir
warnings are also retained. No frozen source was edited during these checks.

Publication isolation supersedes the proposed unstage/restage choreography.
A detached checkout at `/workdir/openWEPP-vegetated-evidence-publication` starts
at origin/main44f07f194; no branch created or switched. Only `.gitattributes`,
`docs/ROADMAP.md` and the nonignored package subtree will be copied with exact
inventory comparison and committed there. Development HEAD, source and staged
fixture blob/mode identities remain untouched (`publication-isolation/plan.json`).
No active Rust, contracts, impact-map or test-fixture changes enter that commit.
Post-commit scope, clean package status, and old-base-plus-patch/evidence-overlay
verification are required before pushing. Later receipts use the same allowlist.
This preserves qualified evidence and explicitly unqualified source as a patch;
it does not activate or qualify the unfinished implementation.

### Independent final-source review and remaining delivery work

Static: same primary reviewer `/root/correctness` accepts the bounded receipt
precedence, pending-event transaction timing, ET shadow boxing and core date/
source guard. Its original findings and exact source/receipt identities are in
`artifacts/validation/primary-focused-regression-review.rawresult`. Inventory
failure returns before pending-event clear, and the outer candidate snapshot
provides rollback; direct forced-failure evidence is still missing. No scientific
arithmetic change was found in shadow boxing. This does not qualify the package.

Two MEDIUM findings remain: the duplicate manual PMET reparse in core rejects
canonical strict sidecars containing blank lines; the duplicate runner calendar
successor uses unchecked `prior_calendar.year + 1`, permitting overflow/panic
instead of typed rejection at the integer boundary. The frozen scientific input
does not exercise these cases. Missing direct-core negatives include repeated/
skipped dates, leap/year rollover, forged source year/DOY, later-day sidecar/crop
substitution, and forced material-inventory failure with exact rollback. Preserve
canonical parser semantics and typed failure when correcting them; no secondary
parser or overflow default should become authority.

Continuation must first deliver the full trusted V3 first-midnight stop/resume
path with exact retained dated material history, native state/cursor, plant seed,
stress and source binding. It must prove fresh-process byte/state parity without
D0 reexecution, late hydraulic and publication/final-manifest fault rollback,
exactly one retry, and completed-replay rejection. Strict V5 readback must close
all inherited/nested grammar, bitwise source/seed/date joins, material replay,
Plant mass/heat bijection and real closure obligations already identified in
prior review. Correct the source findings and remaining A0/format/lint failures;
run missing negatives, protected controls and terminal correctness/authority
checks on the reconciled implementation before any active source commit.
No acceptance is waived and no new time window is authorized by this record.

Publication plan has independent static acceptance. The copier verifies exact
source/destination file sets, each byte hash and mode, and its receipt bytes;
the postcommit verifier checks every copied blob in the actual commit before
base-plus-patch/evidence-overlay reconstruction. Actual copy, commit, overlay,
remote-parent and push receipts are still required. Both publication commits
will be restricted to the evidence allowlist in the detached checkout; local
unqualified source and staged fixtures remain untouched. Candidate executable
copies and the package Nix pin remain local custody, not claimed remote binaries.

### Release capture correction — independently verified

The writer's r3 release-build patch used bare `git diff` and omitted eight
already-staged new assets. That patch alone is incomplete and is not the resume
archive. `terminal-source-capture/build-recovery-comparison.json` records the
correction without changing historical evidence: all 26 overlapping implementation
blobs exactly match terminal recovery; the three build-only files are documentary;
all eight omitted assets exactly match prior complete frozen-r2 capture
`9cfbb60c4cec584790ab816b19a07284aafc9b77ec8be34291a03aaed1f310e5`.
The actual r3 run's before/after diff against HEAD includes staged inputs and
matches all 34 terminal recovery blobs. Same primary reviewer independently
reconstructed and verified these joins, with zero mismatches. Complete recovery
remains base44f07f194 plus patcha1ec788/tree913a0803 and committed evidence.
Future build captures must include staged new inputs; unchanged bare diff alone
never proves complete build-input custody.

No further source edits follow the 11:49 freeze. The exact 34-file implementation
patch is the continuation artifact, including its documented unfinished codec,
source findings and red gates. Preserve the failed frozen-r2 regression and all
compiler/lint/A0/format failures alongside later successes. Full-profile tests
can establish their executed predicates but cannot close missing restart/reader
acceptance or substitute for unexecuted direct negatives and doctests.

## Terminal disposition — implementation HOLD; evidence-only publication

Ran: current-source full correctness PASS, exit0, 3,135/3,135 tests, zero failures,
42 existing skips, nine slow tests, 1,362.831 s test time. Nextest run
`339ee298-1072-4754-ac7b-fc0e7ccab0e5`; raw streams and exact command/time receipt
are in `artifacts/validation/terminal-current-validation/`. At 12:14:28 UTC the
post-run source check again matched patcha1ec788 and every retained file/dependency
hash, with zero drift. No source changed during compilation or execution.
Independent QA accepts the final JUnit/counts in `qa-terminal-full`: 3,135 tests,
zero failures/errors; auth11 3, land-surface energy 11, joint native enthalpy 3,
and snow terminal enthalpy 3 all pass. These required targets were actually run
inside the full profile; no redundant separate invocation is claimed. JUnit SHA
`029b22779a3902a2662d988fcc37ba91be3eecaff6397f2014277474fabba4b7`.
The actual emitted path was `target/nextest/full/junit.xml`, not the initially
requested cache-relative path; the provenance correction is recorded.
The earlier frozen-r2 FAIL103 remains historical FAIL, not retroactively relabeled.
The successful rerun used adequate short `/workdir` scratch and the documented
receipt/layout fixes.

This is not full package delivery. The two-day scientific checkpoint and all31
CLI admission negatives pass; full existing regression passes. Strict V5 reader,
trusted V3 restart/fault/retry, two MEDIUM source findings, direct mutation/rollback
negatives, A0 binding, formatting and strict lint remain open as recorded above.
Doctests and terminal assurance-generation verification were not run on this cut.
Seven distinct lint diagnostics were reported before compilation stopped; that
is not exhaustive downstream lint clearance. Scientific acceptance, typed guards,
existing test exclusions and the 15,600-byte layout bound were not weakened.
No active implementation is qualified for commit, push or deployment.

Principal disposition: publish only the independently reviewed scientific evidence,
complete failed/successful validation history and exact recoverable unfinished
source patch. The isolated publication checkout contains no active Rust, canonical
contract, impact-map or test-fixture changes. The candidate executable remains
local; the remote handoff will contain reproducible source/inputs and evidence,
not an enabled vegetated runtime. Postcommit inventory/scope/overlay checks and
remote availability must pass before a publication claim. User commit/push
permission is carried; no additional execution window is inferred.

Effort checkpoint 12:14:28 UTC: 7.7744 active attempt hours, 0.2256 h remaining,
60.9911 cumulative recovery hours including the prior53.2167. Overlap charged
once, no wait deduction, original hard stop12:28UTC. Remaining time is reserved
for independent evidence disposition and authorized publication, not further
unfinished solver/restart elaboration.

Retention owner is the package principal/continuation executor. Keep the current
and prior scientific binaries at their recorded local run paths, the two validation
targets, development/frozen source checkouts, and Nix pin
`native-vegetated-hillslope-20261218` (environment8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49)
while this unfinished experiment requires reproduction. Source recovery is the
recorded base plus complete patch and all embedded assets, verified independently.
Release cache/binary/source copies only after their exact recovery obligations and
live users are reviewed under the storage standard; no unrelated scratch was
removed. The evidence-only checkout may be retired once its clean committed tree
and remote availability are verified and retained receipts are copied durably.

### Evidence publication and recoverable pause — 2026-12-19T12:19:37Z

Ran: evidence-only commit `d3df2121235b268b77e6edc2a6ff2bf25205cbf5`
was independently approved, pushed non-force to origin/main and verified by
remote ref readback. Parent was44f07f194 immediately before push. All1,077 changed
paths are restricted to `.gitattributes`, `docs/ROADMAP.md` and this package.
All1,076 inventory blobs match the actual commit, the publication checkout was
clean, and old-base-plus-patch with the committed evidence overlay reconstructs
`398966ee7eeb796ebc3761d47e7a25439a776d7c` with all implementation/dependency
hashes intact. Raw copy, scope, commit, verifier and push receipts plus the
original independent verdict are retained in `artifacts/publication-custody/`.
No new LFS-backed artifact is introduced by this evidence scope. Exact candidate
binaries remain explicitly local custody; no remote binary claim is made.

Local development HEAD remains44f07f194, source patcha1ec788 is unchanged, and
both staged test-fixture blob/mode identities remain exactly preserved. This
intentional local/remote distinction avoids staging or activating unfinished
implementation. The detached publication checkout owns only documentary commits.
A fresh recovery uses base44f07f194 plus `terminal-source-capture/recovery/implementation.patch`,
then overlays the evidence paths from d3df21212; this exact combination was tested
in an isolated index. Do not apply the overlapping patch directly atop the new
remote evidence commit. Local continuation already has the recovered source.

At first remote publication: 7.8603 active attempt hours, 61.0770 cumulative
recovery hours, 0.1397 h remaining under the original ceiling. No implementation
qualification, scope waiver or new execution window. A final evidence-only
follow-up preserves these publication receipts and repeats allowlist, clean-tree,
committed-blob, overlay and remote checks; its final receipt is retained locally
to avoid an endless chain of self-recording commits. The package remains HOLD.
