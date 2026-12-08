# Native vegetation and snow/energy release domain and coupled feasibility

Status: HOLD — diagnostic assessment executed and independently reviewed;
release-domain readiness and coupled feasibility remain unresolved.
Execution authorized 2026-12-08. Prepared 2026-12-08.
Source base: `76a364c6ae605bc472cfc682c90eac6c63ea071e` on `main`.

## Objective and owner direction

Complete roadmap milestone 1 (release domain and ownership specification) and
milestone 2 (coupled computational feasibility assessment) in one maintained
record. The release must make native vegetation and snow/energy the default
owners in a functional hillslope model feeding a functional watershed model.
Baseline-only operation, configured GSI alone, and evaluation-only snow energy
do not meet that endpoint. Broader ecohydrology extensions are deferred, but
physics and transfers required by the adopted owner contracts are not optional.

The owner subsequently instructed “execute the work-package,” authorizing A–D
and the isolated experiments below. Production activation and milestones 3–8
remain successor scope. Execution intent is diagnostic feasibility implementation
and authority/input readiness assessment, not calibration or production repair.

## Performance target and current evidence

Deployable speed is a prerequisite. Keep this table updated with measured cost,
estimated cost, uncertainty, evidence limits and remaining gap during execution.

| Required scope | Adopted ceiling | Current evidence and gap |
| --- | --- | --- |
| Native ET | 250 us CPU, included in completed-day accounting | Replacement cost unmeasured. |
| Representative 10+-OFE long-run average | 500 us CPU / 550 us wall per completed OFE-day | Replacement integrated cost unmeasured. |
| Strictly frozen / mixed / transition | 750 / 1500 / 2500 us CPU per OFE-day | Replacement integrated costs unmeasured. SNOW-S1 synthetic refreeze control alone takes median 88.406 ms wall; current evaluator requires cost reduction before adoption. This is not a qualified release OFE-day measurement. |
| 10-OFE century | 182.625 s CPU / 210 s wall | No replacement whole-run measurement; projection must include scheduling and I/O. |
| Scaling | T10/T1 <= 12; T19/T10 <= 2.2 | Replacement scaling unmeasured. |
| Memory | RSS <= 128 MiB + 16 MiB per OFE | Replacement persistent and temporary allocation costs unmeasured. |

All additional scope-specific limits in
[incremental delivery](../../specifications/ecohydrology-incremental-delivery.md)
remain binding; day, season and century conventions are distinct. No separate
watershed budget is invented: identify adopted watershed targets if available,
otherwise expose routing/I/O cost and the missing release acceptance decision.

Retained baseline evidence: selected p313, one OFE, 2191 complete days; five
measured processes averaged 39.96147877681424 us CPU/day and ranged
41.58868734516112–46.09681909035896 us wall/day. Peak child RSS 101.875 MiB was
launch-inclusive, not isolated engine RSS. The numerical source was
`e2569c675250c9018f9a111936fc91e0bbe637f7`; subsequent main adoption retained it.
The adopted operational source passed 2535 tests, with 38 skipped. See the
[R0 record](../20261126-reset-baseline-qualification-001/package.md), final
repair-source cost results and main-adoption disposition. This is a bounded
opt-in compatibility-era reference, not native-owner cost or scalable headroom.
Do not subtract its timing from the ceiling and label the remainder available
until replacement/shared work and measurement bases are reconciled.

## Scope and protected boundaries

In scope on execution:

- Inspect current contracts, runtime owners, retained evidence and authentic
  input availability; define the minimum contract-complete release domain.
- Specify state, units, temporal ordering, real receiving consumers, failure,
  restart and atomic commit/rollback boundaries for both owners together.
- Assess authoritative parameter and forcing availability, including wind and
  aerodynamic exposure provenance; distinguish scientific validity from data
  readiness and demonstration-only assumptions.
- Construct isolated, non-production feasibility probes of already-authorized
  equations and existing primitives where needed. Include coupled work counts,
  convergence/adaptation costs, transfer overhead, allocation and receiving work.
- Measure and reconstruct the probes; produce a conservative cost envelope,
  explicit unknowns and a bounded next implementation recommendation.
- Fix in-scope probe, measurement and reconstruction defects through review.

Excluded: production kernel/selector/publication changes; canonical scientific
amendments or lifecycle promotion; calibration; new solver families, surrogate
physics or relaxed tolerances; resumption of archived C3 experiments; automatic
restoration of archived-main code; full deployment/campaign qualification;
p61/p102 campaign dispatch; dependency upgrades and general cleanup. A needed
production defect repair or authority amendment is a named successor, not an
unrecorded expansion of this feasibility package.

Initial write set: this package and its necessary `artifacts/` and isolated
`probes/` descendants, plus `../active.md`. Probe sources must not become a
production dependency. Read nearest instructions before adding executable code.
Keep one narrative here; raw inputs, commands, tables and receipts may be
separate artifacts. Preserve unrelated work and existing campaign allowances.

## Authority and provenance

Package statements are specifications and evidence, not replacement physics
authority. Read affected canonical sections, equations, constants, guards and
dependencies before each probe. Primary entry points:

- [SC-VEGETATION-001](../../specifications/science-contracts/contracts/SC-VEGETATION-001.md):
  `OPENWEPP_C3_WOODY_V1` indivisible constitutive stack; ownership, state,
  producer/consumer obligations and atomic cutover. Required radiation,
  FvCB–Medlyn gas exchange, leaf energy, hydraulics, interception and vegetation
  C/N dynamics cannot be replaced by GSI or omitted to meet a timing goal.
- [SC-SNOWENERGY-001](../../specifications/science-contracts/contracts/SC-SNOWENERGY-001.md):
  target energy/mass control volume, bounded vapor/latent exchange, terminal
  enthalpy and receiving-surface chronology; GAP-011/012/013. Current CoE
  production and evaluation mechanics do not establish target implementation.
- [SC-LANDSURFACEENERGY-001](../../specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md)
  and [SC-SNOWFREEZE-001](../../specifications/science-contracts/contracts/SC-SNOWFREEZE-001.md):
  energy ownership, snow-free receiving surface and winter/frozen consumers.
- [SC-PLANT-001](../../specifications/science-contracts/contracts/SC-PLANT-001.md),
  [SC-EVAP-001](../../specifications/science-contracts/contracts/SC-EVAP-001.md),
  [SC-RESIDUE-001](../../specifications/science-contracts/contracts/SC-RESIDUE-001.md),
  [SC-BIOGEOCHEM-001](../../specifications/science-contracts/contracts/SC-BIOGEOCHEM-001.md)
  and [SC-WATBAL-001](../../specifications/science-contracts/contracts/SC-WATBAL-001.md):
  retained consumers, root/layer extraction, litter/C/N and water accounting.
  Follow PERC, SUBHYD, RUNOFFPART, SED and ROUTE at affected receiving boundaries.

Baseline provenance remains `/workdir/wepp-forest_260430_baseline` at
`dac3c950d8b16cc73774bf5ce2e7e11f80baac70` unless canonical authority supersedes
it. Archived main `dfd0926b53a5479cbd4a4def42b41d53f3b14b5a` is evidence only.
Use the testing strategy, kernel preparation, science-obligations and bounded
execution standards for triggered requirements. Frozen TESTGATE/gate-planner
tooling has no prospective role.

## Internal checkpoints and deliverables

### A. Release domain and ownership specification — milestone 1

Produce a concrete matrix covering supported vegetation classes, soils,
management, climate/forcing, OFE geometry and watershed configurations. Separate
required release coverage, intentionally unsupported domains and optional later
extensions. Include snow-free, strictly frozen covered, mixed-phase and
terminal/thaw-refreeze regimes; do not silently shrink release to snow-free.

For each state/flux record: current owner, target owner, authoritative symbol,
units, area/volume basis, time support, producer, real consumer, persistent state,
initialization, checkpoint/restart, commit/rollback, typed failure and retirement
condition for the displaced writer. Cover canopy versus ground stores, snow
exhaustion and remaining-substep time, bounded vapor mass/latent energy, soil
uptake, litter and C/N transfers, and hillslope-to-watershed water/sediment inputs.

Inventory admissible real trajectories and parameters with immutable identities,
coverage and forcing provenance. Assign data roles prospectively; this study is
DIAGNOSTIC_ONLY, not empirical calibration or independent validation. Record
`science_implementation_status`, `calibration_evidence_status` and
`identifiability_status` with applicable readiness obligations. Label synthetic
boundary vectors and ASSUMED_FOR_EXECUTION values separately from real inputs.

Acceptance: every required boundary is mapped; unresolved authority/input issues
have exact evidence, affected claims and a resolution action. A missing required
authority prevents an implementation-ready domain claim, even if the inventory
itself is complete. Do not solve scientific ambiguity by package-local policy.

### B. Freeze coupled measurement protocol

Before result-bearing execution, name exact sources, inputs, hardware/toolchain,
regime cases, controls, equations, independent reconstruction, work-count and
closure predicates, canonical tolerances, timing method and allowed repetitions.
Choose real trajectory windows covering all four regimes and synthetic vectors
only for named boundaries not represented there. Identify primitive, coupled
support and completed-day evidence separately. Do not call a repeated primitive
loop an OFE-day or extrapolate failed supports as completed simulation time.

Use one protocol campaign: for each named regime/implementation-control cell,
one correctness execution followed, only if correct, by five independent timing
processes on frozen sources. Define iterations/supports and required numerical
comparison pairs before launch. Permit one infrastructure-only replacement per
cell with the original failure retained; numerical failures are not timing
retries. In-scope probe corrections receive focused verification, a new source
identity and an explicit pre-run ledger update before affected cells repeat.
This is an orchestrator-managed allowance, not permission for indefinite tuning
or consumption of the separately frozen R0 campaign budget.

### C. Coupled feasibility assessment — milestone 2

Measure available authorized computations and necessary transfers. Include
accepted/rejected steps, nonlinear iterations, cold/mixed/terminal behavior and
allocation peaks. Validate outputs independently before accepting timings.
Account for displaced baseline costs, retained hydrology/erosion, new owners,
adapters, scheduling and I/O without overlap or hidden omissions.

Report CPU, wall and RSS separately; measured primitive/coupled cost, estimated
completed-day and whole-run cost, lower bounds, conservative envelopes, scaling
assumptions and unmeasured terms remain visibly distinct. Missing target code
may require an isolated authoritative probe; a cheap compatibility path or
lookup-table replay cannot stand in for its cost. Probe passes do not establish
production consumer, restart or release qualification.

Acceptance: all required regimes have supported cost evidence or an explicit
infeasibility/unresolved finding. An affirmative feasibility recommendation
requires bounded material cost terms, correctness of measured mechanisms and
a conservative projection within the adopted limits. A lower bound below budget
is insufficient. If the envelope exceeds budget, prioritize bounded in-scope
cost reduction; never omit required physics or loosen science acceptance.

### D. Reviewed decision and successor boundary

Produce one of: FEASIBLE_FOR_NEXT_IMPLEMENTATION, INFEASIBLE_WITHIN_BUDGET, or
UNRESOLVED with the exact missing authority/input/cost evidence. State milestone
1 readiness and milestone 2 feasibility separately. A completed negative study
can complete this assessment package; it cannot mark the release milestones
ready or authorize default activation. Unperformed required work is incomplete,
not a completed negative study.

For a positive decision, specify the next native snow-free implementation slice,
its full required physics, receiving consumers, tests and budget. Carry the
snow/frozen/mixed ownership design into it; do not leave it as a disconnected
future model. For a negative/unresolved decision, give the smallest actionable
resolution scope and remaining performance gap. Successor execution is separate.

## Execution, validation and review

Astra orchestrates through A–D once execution is requested; checkpoints are
internal, not routine owner permission stops. No owner time/token limit was
specified. Reassess after two unsuccessful correction cycles or 60 active
minutes, record a supported continue/reassign/escalate decision, and continue
in-scope work. Stop dependent work for missing/contradictory authority,
unavailable required inputs, or a necessary out-of-envelope production change;
continue independent useful work and retain recoverable evidence.

Use `tools/dev/develop` for compiled probes and `.venv/bin/python` for local
Python. Record exact commands, exits, actual counts, source/input/binary hashes
and raw evidence paths. Preserve frozen result-bearing sources/binaries outside
auto-cleaned temporary storage; record package-owned environment pins and their
release conditions when required. No new branches/worktrees are implied.

Scaffold validation: inspect both document diffs, local links and `git diff
--check`; no simulation tests for this documentation-only change. Execution
validation: contract-derived primitive/guard tests, independent numerical and
conservation reconstruction, measurement/control checks, units and applicable
A0/A1/A3 requirements selected directly before probes. Existing lifecycle HOLDs
remain genuine; do not waive them or run obsolete authority machinery to obtain
a desired label. Exact-diff validation follows the canonical testing strategy.
Full production regression and authentic p61/p102, multi-year watershed and
release qualification remain at their named integration/release successors;
this study changes no production behavior and cannot claim those passes.

Require two independent execution reviewers: correctness/scientific ownership
and QA/evidence/performance. Reviewers verify their own fixes; author/material
design adviser cannot count as independent. Review the actual scientific and
cost claims, not merely the presence of tables. No extra verifier wave required.

## Scaffold provenance (superseded by execution record below)

Static: scaffold prepared from current source, canonical ownership/cutover
requirements and retained R0 evidence. No new measurements or implementation.
Scaffold and locator are local working-tree changes; no new commit/push in this
task. Production and archived worktrees are unchanged.

Ran scaffold validation: local Markdown target check PASS for this record and
the locator; `git diff --check` PASS for tracked changes. New-file whitespace
check PASS. No model tests run for this documentation-only scaffold.

On execution, confirm source and instructions, begin checkpoint A with the
release domain/owner/forcing inventory, then freeze B before measurements.
Keep progress, review findings, corrections, run consumption and final
disposition in this record. Do not create a second maintained handoff.

## Execution record — checkpoint A (2026-12-08)

Static: source remains `76a364c6a`; starting modifications were this scaffold
and the active locator. Owner execution instruction supersedes scaffold-only
status. One implementer owns package-local probes/artifacts; Astra owns this
record and integration. No production writer is assigned. Required reviewers
will inspect the final evidence and their assigned scientific/cost claims.

### Release-domain specification

This is the minimum proposed release coverage derived from the owner's two
default-owner requirements and existing authority, not a declaration of current
support or new scientific applicability. Parameter values remain caller-supplied;
no forest label implies an admitted site-default physiology or initial state.

| Axis | Required release coverage / explicit decision | Current readiness and boundary |
| --- | --- | --- |
| Vegetation | C3 woody evergreen and seasonal deciduous configurations with explicit tiles, strata, rooting and dated C/N state; exercise single and overlapping strata | SC-VEGETATION v5 admits equations/configuration but no replacement runtime. Generic recommended site profiles are prohibited (GAP013/018/022). C4/non-woody extension is outside this stack; do not silently route it through C3. |
| Water/energy regimes | Snow-free wet and dry/water-limited; strictly frozen covered; mixed liquid/ice; snow exhaustion, thaw/refreeze and seasonal transitions | These remain required; canopy-snow and receiving-surface authority gaps block applicable cases. Snow-free success cannot narrow the release. |
| Soil/root geometry | Explicit measured/authorized soil parameters, layer identities/potentials and accessible liquid/frozen fractions; heterogeneous layers and multiple competing strata | Soil/hydrology remains storage owner. Missing signed fin on unequal frozen cap cascades is a separate required producer gap, not replaceable with aggregate runoff. No inferred rooting profile from depth alone. |
| Management | This minimum native release specification excludes agricultural cropping and harvest/fire/tillage state transformations. It includes native seasonal turnover and exact-once litter/CWD transfer with explicit initial state. | Existing crop behavior is retained during development, not declared qualified by this package. Broad agricultural release claims need a separately adopted coverage extension. No undeclared disturbance. |
| Biogeochemistry | Required persistent mineral-N arbitration and litter/CWD receipt with explicit inventories and C/N/dry-matter operands; initial release-domain proposal explicitly selects soil transformations disabled | SC-BIOGEOCHEM v1 admits these transactions. Requests for mineralization/deposition/etc. fail BGC-E-040; no hidden replenishment. This domain cannot support nutrient-sustainable long-term ecosystem claims; those require the named transformation-authority successor even if a century timing run completes. |
| Climate | Versioned explicit forcing, phase, temporal support, units, wind/exposure provenance and required radiation inputs; polar-night cloud inference unsupported | Native aerodynamic v5 domain requires positive wind and admitted neutral geometry, not calm/nonneutral fallback. Snow longwave requires finite emissivities in [0,1], no clamp, and explicit daylight classification. No transferable meteorological envelope is yet validated (SNOWENERGY GAP006); passing guards is not site skill. Local historical climate lacks full deployed/exposure receipts. |
| Canopy radiation geometry | Required overlapping native strata; current snow-longwave authority limited to an equivalent homogeneous one-layer/random-orientation canopy and isotropic diffuse sky | Mapping native strata into that approximation is unresolved, not an authorized height/LAI average. Sparse discontinuous gaps/edges/trunks, terrain-obstructed sky and anisotropic diffuse claims are excluded by present snow authority. Joint admission is required where release topology exceeds it. |
| Hillslope geometry | Complete 1-, 10- and 19-OFE trajectories with heterogeneous layer/cover cases and actual downstream transfers | Current one-OFE p313 evidence is reference only. Domain admission and scaling remain unproved for replacement owners. |
| Watershed | Multiple hillslopes, a branching channel network and outlet; subsurface, runoff and sediment handoffs | Existing routing retained; target hillslope receiver proof is absent. Impoundments remain a named optional extension until release applications require them. No separate numerical watershed budget located in the adopted incremental-delivery table. |
| Public/default behavior | New owners selected for supported native release runs without experimental flags; explicit typed rejection outside scope | Cutover requires all named consumers and negative old-writer proof. Current PMET/GSI and CoE remain production owners during this study; no metadata-only activation. |

### Ownership, state and real-consumer specification

All target transfers carry immutable transaction/interval, area, owner, source
and receiver identities. Amounts are integrated over the explicit interval;
rates are integrated once. Ground-area and leaf-area operands are not aliases.
Snapshots are read-only until all owners validate candidates. A failed solve,
receipt or closure leaves every committed owner state unchanged. Restart must
restore all owners, pending-event chronology and configuration digests together;
the runtime serializer/transaction implementation is still missing.
Disambiguate canonical symbols at interfaces: `VEG.T_s` means transpiration
amount (kg/m2); `LSE.T_s` means surface temperature (K). No shared unqualified
field may serialize these two quantities.

| Boundary and canonical operands | Current writer/consumer | Target owner, state, units and temporal custody | Failure and displacement criterion |
| --- | --- | --- | --- |
| Topology/geometry/phenology: f_t, C_s, z_s, LAI_s, WAI_s | runner `native_forest_growth_state_for_build` writes aggregate DirectGrowthStateSurface for existing consumers | Vegetation; explicit dated geometry/phenology and live/standing pools, m and m2/m2 on declared ground basis. Initial config/state separately versioned. Exact tile union is admitted. | VEG-E-002/060; no inferred default state. Aggregate height/LAI and other reductions require field-specific authority (GAP007) before retiring GSI writers. |
| Radiation: Q_rad,k,j, PAR_s,c | climate/current canopy and snow demand paths | Native two-stream equations compute radiative transfer; LSE owns the recipient-specific Q_rad energy ledger/custody in J/m2 per interval. PAR is W/m2 leaf; snow/soil/litter consume their own receipts. | No duplicate energy owner or remainder assigned to a different recipient; INV021 and LSE042. Replace old operands only after direct consumer and independent radiation closure. |
| Canopy liquid: S_liq,s, P_liq,s, E_int,s, R_stem,s, R_drip,s | current interception biomass and WB15 liquid-input route | Vegetation stores kg/m2; liquid incident = storage change + evaporation + releases. Ground water/snow owners consume named releases during the same support. | VEG-E-012/032; separate wet-canopy latent debit. Old interception cannot continue debiting after cutover. |
| Canopy snow versus ground snow: S_snow,s | current ground snow/WINTER machinery; no target canopy-snow law | Vegetation owns intercepted snow; snow owner owns ground mass/thermal layers. Separate kg/m2 stores initialized explicitly, never shared. | INV022/GAP005: authority missing. Zeroing interception or passing snowfall through a forest without authority is not a release workaround. |
| Layer requests/finalization: D_s,l, A_W,s,l, F_W,s,l, A_l, W_comp,l | PMET seed -> WB17 surface ET -> WB19 -> SWU root uptake | Vegetation requests/re-solves; hydrology authorizes same-snapshot availability and alone debits layers. kg/m2 per layer/interval; actual T_s=sum F_W. Soil potential and frozen eligibility remain read-only inputs. | VEG-E-020/021/022/030; request >= authorization >= finalized >=0. Resolve new coupled order against existing daily/hourly phases before activation, not by duplicating SWU withdrawal. |
| Gas exchange/leaf energy/hydraulics: A_n, g_s, T_leaf, psi | GSI canopy plus agricultural PMET inputs are current, not the target equations | Native full FvCB–Medlyn, leaf energy and hydraulic solve; umol/m2 leaf/s, K, MPa, explicitly integrated carbon/water amounts. | Native PMET repartition prohibited by GAP023. Nonconvergence follows admitted solver response; no GSI/PMET fallback. All target components required despite any isolated probe. |
| Transpiration energy: VEG.T_s, Q_T,s, h_v | current ET withdrawals, no first-class target LSE consumer | Vegetation finalized water kg/m2 joins authority-tagged h_v J/kg with LSE: Q_T=-h_v*VEG.T_s J/m2 once. | VEG-E-031; LSE043. Native leaf lambda does not silently fill missing LSE constitutive authority. |
| Forest-floor evaporation: E_floor,j | current soil/residue evaporation and daily mass snapshot | Separate litter/mineral-soil/ponded-water owners supply actual evaporation and energy receipts, never residual canopy demand; kg/m2 per interval. | Need admitted ground-surface solve and component lineage; no borrowed PMET Ep/Es partition for native forest. |
| Ground snow mass/enthalpy/vapor and terminal event | CoE production melt; Stage3 evaluation result/trace, censored terminal payload | Target snow owner performs energy-driven melt/refreeze/retention with bounded vapor mass and matching latent energy; kg/m2 and J/m2. Preserve terminal event time and remaining interval. | SNOWENERGY GAP011/012; old CoE generator retired atomically. Existing evaluator is not downstream transfer proof. |
| Receiving surface: E_s, M_l, LSE.T_s; terminal liquid/energy/time | no DirectDayFrame target state or real LSE consumer | LSE would own J/m2, kg/m2, K and interval s; soil sees opposite ground flux; each advected mass has linked energy. Initial state and reference enthalpy must be authoritative. | LSE GAP001/002/003/005; current INV021 rejects schema-v8 terminal ingress. No complete solver, tolerances or terminal receiver may be invented here. |
| Persistent plant C/N and phenology: M_C,p, M_N,p, NSC_C, retranslocation/transfer pools; GPP, R_m, R_g | current runner growth state and direct R5 annual/perennial phases, GSI canopy and mass litter projection; no full target C/N owner | Vegetation owns all live/standing-dead display/storage/transfer tissue pools, unallocated C, retranslocated N and timed phenology phase; kg C/N per m2 and explicit phase seconds. Complete dated caller state initializes every pool. GPP, maintenance/growth respiration, allocation, turnover, retranslocation and mortality update candidates in canonical order; actual LAI=leaf_C*SLA, GSI only timing/activity. Restart preserves every pool, phase and digest. | INV068–071, VEG-E-032/065/003. Independent full C/N ledger; no negative-pool clamp or synthesized inventory. Retire legacy biomass/LAI/litter writers atomically only after actual receiving receipts and negative old-path proof. Costs include these updates, not only leaf gas exchange. |
| Persistent snow topology/density/cold content/settling | direct `stage3_solver.rs::initialize_stage3_persistent_state*` constructs evaluator state; existing snow layers and winter carry supply production state separately | Target snow owns layer identities/geometry/depth, density, ice/liquid, cold content/enthalpy and settling state plus detached liquid, interval cursor, terminal model, cumulative mass/energy and event time. Units m, kg/m3, kg/m2, J/m2 and s; explicit authoritative initial layers and versioned full restart, no restart from aggregate SWE alone. | Preserve mass/geometry/energy on layer collapse and terminal event; current schema/fingerprint validation is evaluator-only. Retirement of CoE/current snow carry requires complete target carry, restart/rollback and receiver proof. |
| N authorization: D_N, A_N, F_N; NH4/NO3 | no target biogeochemical runtime owner | BGC owns explicit kg N/m2 layer/species pools. Same-snapshot proportional authorization, final-use debit only; unused authorization remains stored. | BGC v1 exact transaction guards; no unmodeled replenishment, soil source/sink, or invented starting inventory. |
| Litter/CWD: L_DM,c, L_C,c, L_N,c | runner `direct_production_internal_litter_projection` -> residue cover/ET | Vegetation debits explicit donor pools; BGC/residue credits actual receiver classes once in kg dry matter/C/N per m2. Vegetation retains standing dead until transfer. | VEG-E-032 and BGC receiver guards; no C:N conversion alias, double count or compatibility pending litter. Canonical donor fractions required. |
| Hydrology, erosion and watershed publication | direct executor R4 spans -> R7 erosion/ledger -> runner outputs -> watershed dispatch | Retain these receiving owners. Expose aggregate fluxes only through admitted conversions, OFE area/width basis and time support; watershed consumes actual exported water and sediment. | Negative proof old ET/interception/melt/litter writers absent on target path; independent raw storage and outlet reconstruction. Publication reconciliation cannot substitute for physical closure. |

Static source anchors: runner
`hillslope/direct_publication/day_input_and_helpers/00c_day_input_builder_impl.rs`
(`native_forest_growth_state_for_build`, Stage3 diagnostics),
`00d_authority_runtime_impl.rs` (`compute_seed`,
`direct_production_internal_litter_projection`), direct-runtime
`03_executor.rs::run_day_spans_hydrology_candidate`, and
`openwepp-cli-watershed.rs::execute_watershed_dispatch_with_frame` call site.
These name actual current consumers, not implemented target paths. Canonical
SC-VEGETATION algorithm steps 1–11, INV010–022/030–031 and obligations C001–005;
SC-BIOGEOCHEM algorithm steps 1–6; SC-LANDSURFACEENERGY variables/state and
INV014/020/021/022/042/043 bind the target rows.

### Authority boundary findings and disposition during execution

| ID | Evidence and consequence | In-envelope route / required next action |
| --- | --- | --- |
| A1 | LSE GAP001–003/006 explicitly lack a complete snow-free temperature/storage algorithm and joint constitutive families/tolerances. | Measure admitted component mechanics; do not build a guessed ground solver. Separate authority admission must define equations, domains, enthalpy reference and closures. |
| A2 | LSE GAP005/INV021 and SNOWENERGY GAP011 prohibit current terminal payload consumption; evaluation is censored. | Measure only admitted snow evaluation mechanics. Joint LSE/snow authority must admit real receiving surface, terminal remaining-time chronology and linked ledgers before target transition cost can be bounded. |
| A3 | VEGETATION GAP005/INV022 admits no canopy-snow law. | Retain snowy forest as required unresolved domain. Joint vegetation/snow/LSE authority is needed; canopy-free or zero-snow substitution cannot satisfy it. |
| A4 | VEGETATION GAP007 lacks reviewed field-specific compatibility reductions beyond tile-union cover. | Inventory real consumers; each needed geometry/flux adapter requires its own authority and negative old-path proof. Do not average height or borrow old LAI by convenience. |
| A5 | SNOWENERGY GAP013 records missing deployed/server/day/fill/version and two-sided aerodynamic exposure evidence. | Hash available local forcing as diagnostic evidence; preserve missing acquisition/exposure receipts. Historical manifest labels are not physical exposure validation. |
| A6 | Full native implementation absent but v5 constituent equations are admitted. | Continue isolated authoritative primitive probes. Absence of a production crate or empirical calibration alone is not a reason to stop those probes. |
| A7 | SNOWENERGY GAP003/006 and validity section: polar-night cloud producer absent; no universal meteorological envelope; equivalent homogeneous one-layer/isotropic canopy only. | Exclude polar-night inference, enforce no-clamp derived-emissivity guard and retain climate applicability unresolved. Joint authority must resolve native multiple-stratum-to-snow radiation compatibility; do not generalize the one-layer approximation. |

These are specific canonical authority boundaries, not new model defects.
Canonical amendments are explicitly excluded from this package. Independent
work on probes, input inventory and cost decomposition continues.

### Current consumer retirement map (static, not cutover evidence)

Paths below are relative to `crates/`; line locations refer to source base
`76a364c6a`. Candidate adapters are obligations, not admitted reduction laws.

| Operand and current consumer | Required replacement/retirement proof |
| --- | --- |
| Aggregate LAI/height/cover -> runner `openwepp-runner/src/hillslope/direct_publication/day_input_and_helpers/00d_authority_runtime_impl.rs::compute_seed`; orchestrator `direct_runtime/evapotranspiration.rs::DirectEvapotranspirationPmetComputeInputs::compute` (height/LAI expressions near 738) | Native leaf/wet/floor energy and finalized uptake replace agricultural PMET demand on the native branch. Poison old PMET canopy operands and prove target ET unchanged; prove no second SWU withdrawal. No field-average adapter can authorize PMET donation. |
| Cover/LAI/interception biomass -> runner `00c_day_input_builder_impl.rs:557` DirectCanopyInterceptionInputs -> `openwepp-hillslope-orchestrator/src/direct_runtime/runoff.rs::compute_direct_canopy_interception` and `direct_canopy_interception_plant_capacity_m` | Native interception must supply typed actual canopy storage/evaporation/releases to liquid ingress. Prove compatibility capacity/TLIVE cannot generate another interception debit. Old WB15 proof objects must not be reused to certify the new owner. |
| Cover -> runner `00c_day_input_builder_impl.rs:499` `snow_liquid_partition` -> `hydrology/support_helpers_mod/runoff_reconciliation.rs` snow-longwave input assembly near 738 | Resolve multi-stratum radiation/sky-view authority, preserve LSE recipient custody, then prove snow consumes accepted radiation receipts. Current aggregate cover and homogeneous one-layer longwave inputs cannot silently stand in for native topology. |
| Canopy height + residue depth -> runner `00c_day_input_builder_impl.rs:538` `frost_day_context`, thermal override at 553–554 | Authorize the field-specific thermal geometry interface and consume target canopy/residue state. Distinct-height poison vectors must expose a surviving old growth/PMET source. No current target reduction is claimed. |
| Cover/height -> `openwepp-hillslope-orchestrator/src/direct_runtime/erosion.rs:526–550` builds DirectWave1DailyState, then `record_erosion_daily_consumers` near 616 | Preserve erosion's ground-area/height meaning; admitted reduction plus real erosion receipts and negative old growth/PMET source proof. Multiple-stratum height reduction remains A4, not an arithmetic average. |
| Leaf-off material -> runner `00d_authority_runtime_impl.rs::direct_production_internal_litter_projection` -> residue state/cover -> ET daily cv and erosion cover consumers | Target donor C/N/dry matter and recipient receipts must replace compatibility pending-litter/biomass-loss writers exactly once. Test donor depletion, recipient increment and the subsequent actual ET/erosion reads. |
| Growth canopy publication -> runner `00c_day_input_builder_impl.rs:686` DirectPublicationDayInput.canopy_cover_fraction -> direct frame/publication | Cover's exact tile union is admitted, but complete target public-output lineage is NOT_IMPLEMENTED. Enumerate final emitted fields and reader semantics during implementation; no target serialization/readiness claim here. |
| Ground snow -> existing `snow_liquid_partition` authoritative result -> post-WINTER rainfall/interception, runoff and soil stores | Replace CoE authoritative melt with new snow receipts only after terminal receiving authority. Censored evaluator detached/terminal liquid stays pre-handoff snow/evaluation custody; it is not admitted surface water. |

Reviewer correction record: initial A review identified missing persistent C/N
and snow-state rows, ambiguous Q_rad custody/T_s naming, unspecified management
and BGC scope, incomplete climate-envelope limits and missing consumer detail.
The rows above and corrected ownership/domain tables address these findings;
input inventory expansion and reviewer verification remain pending.

### Cost accounting and readiness obligations

The target completed-day cost is the sum of retained hydrology/erosion work,
native radiation/interception, Stage A coupled gas/leaf-energy/hydraulics,
same-snapshot arbitration, Stage C capped re-solve, growth/N/material transfers,
ground/snow/frost energy and water solves, terminal-event receiving work,
commit/restart/publication, and amortized scheduling/I/O. Count these across
actual accepted and rejected temporal supports, tiles/strata, sunlit/shaded
classes, layers and OFEs. Do not count existing ET/GSI/CoE work as both retained
and displaced; identify its removal before applying any baseline subtraction.
The reference p313 scalar alone supplies no such partition.

| Cost family | Evidence class at checkpoint A | Missing bound |
| --- | --- | --- |
| Existing selected baseline completed day | Retained measured 39.96 us CPU/OFE-day, one OFE | Exact retained/displaced decomposition and multi-OFE scaling |
| Native C3 constitutive mechanics | Admitted equations; isolated probe work being prepared | Full nested solve, per-regime invocation/adaptation/rejection counts |
| Native radiation, wet surface, hydraulics, growth and N | Required by v5, not replaced by a single leaf-function timing | Coupled execution, sharing opportunities, configuration/layer/stratum bounds |
| Snow exchange/enthalpy evaluation | Existing primitive/evaluation code available | Production mass/energy owner and actual terminal recipient |
| Ground/forest-floor receiving surface | Required constitutive authority incomplete | No justified numerical upper envelope until A1/A2 resolved |
| Canopy snow and compatibility reductions | Missing target authority | No justified numerical upper envelope until A3/A4 resolved |
| Storage, arbitration, receipts, rollback and I/O | Boundary equations partly admitted; target runtime absent | Actual transaction sizes, committed/rejected work and whole-run memory/scaling |
| Watershed dispatch/output | Existing baseline code; no replacement integration run | Native hillslope output consumption and routing/I/O projection |

No estimate of zero is assigned to an unmeasured term. The unknown ground,
canopy-snow and full-coupling costs prevent an affirmative deployment envelope
even if every measured primitive is inexpensive. Conversely, an isolated
unoptimized primitive exceeding a budget does not alone prove every admissible
implementation infeasible; preserve the measured implementation and cost basis.

Readiness scope is an assessment, not a claim of calibration readiness. Full
native target: `science_implementation_status=NOT_IMPLEMENTED`,
`calibration_evidence_status=NOT_CALIBRATION_READY`,
`identifiability_status=NOT_ASSESSED`. Required LSE/canopy-snow families:
`science_implementation_status=AUTHORITY_MISSING`,
`calibration_evidence_status=NOT_CALIBRATION_READY`,
`identifiability_status=NOT_ASSESSED`. Existing snow evaluation is implemented
only as an evaluator; that label does not transfer to the replacement owner.

| Science-contract-spec readiness obligation | Target assessment | Evidence / rationale and action |
| --- | --- | --- |
| Typed/enumerable parameter surface | BLOCKED | Vegetation v5 lists exact fields/domains; complete target validator/runtime absent and LSE parameters not fully admitted. Implement admitted schema; obtain A1–A4 authority separately. |
| Observation operator with units/scale | BLOCKED | No complete target operator or jointly compatible native initial-state observations; SC-VEGETATION calibration section/GAP022. Define operator before empirical claims. |
| Deterministic candidate execution | BLOCKED | Full coupled target absent; isolated primitive determinism cannot satisfy this row. |
| Objective reconstruction | NOT_APPLICABLE | This diagnostic feasibility study fits no objective; any later calibration must independently define/reconstruct it. |
| Sensitivity analysis | BLOCKED | Full candidate and observation operator unavailable; primitive parameter perturbations cannot establish target sensitivity. |
| Identifiability/confounding analysis | BLOCKED | SC-VEGETATION explicitly NOT_ASSESSED; no claim from comparator agreement or timing. |
| Boundary, saturation and failure reporting | BLOCKED | Probe checks can cover their own boundaries; target interfaces/terminal surface remain missing. |
| Equifinality/uncertainty retention | NOT_APPLICABLE | No parameter fitting/distribution inference here; cost uncertainty and missing terms remain explicit. |
| Synthetic recovery | NOT_APPLICABLE | No inverse problem/observation objective is executed; forward arithmetic vectors are not recovery. |
| Additional-data inventory | PASS (inventory only) | 33 existing files hash-verified; required missing/unverified domain inputs explicitly listed below. This does not admit them as a complete target dataset. |

Required BLOCKED readiness rows prevent target readiness and retain package
HOLD unless resolved within authority. Finishing a diagnostic assessment is
reported separately from acceptance of either release milestone. No empirical
data deficiency blocks the admitted primitive implementation work.

### Internal reassessment: probe evidence custody

The first exploratory C3 execution occurred before final source/protocol freeze
and included timing output. It is retained but INVALID_FOR_ACCEPTANCE. A second
v2 correctness/five-process batch used a separate rebuilt binary and unchanged
four numerical vectors, but review found inaccurate relative command paths in
the protocol, an unfinished input inventory and incomplete machine receipts.
Those results are provisional, not accepted frozen-campaign evidence. No
scientific thresholds were relaxed and no production source changed.

Astra decision: continue in scope by finishing the immutable inventory and an
executable exact-cwd measurement/comparison harness first. Preserve original
attempts and source/binary identities. Freeze the corrected protocol and Oi
identity input predicate before any necessary v3 correctness/five-process
repeat. This is a custody/method correction, not a numerical tuning retry or
renewal of the R0 campaign allowance. No result-blind numerical-design claim is
possible after observed vectors. Snow remains preflight-only until exact
mechanism, inputs, commands, timing and acceptance are fixed.

Correctness reviewer `/root/feasibility_correctness` verified the corrected A
ownership/domain/consumer mapping and the C3 subset equations. Reviewer
independent comparison found maximum relative disagreement 1.202e-15 and all
five v2 outputs identical to v2 correctness. Reviewer independently inspected
v2 disassembly and found arithmetic retained. This does not repair the missing
prospective custody: v2 remains provisional. Open findings are exact protocol
commands/receipts, expanded input inventory, explicit oxygen identity predicate
and an executable, non-overlapping snow measurement specification.

Work reassigned into bounded deliverables: `feasibility_impl` finishes only the
input inventory/validator; `measurement_impl` owns remaining probe source and
measurement artifacts. No overlapping source write set or nested delegation.
Both review roles will assess terminal artifacts before disposition.

Snow preflight reassessment: two Cargo manifest/isolation build failures were
retained, followed by a compiled/executed probe with insufficient emitted
operands for independent reconstruction. None is accepted SNOW-S1 evidence.
Astra directs continuation through harness/output/control-predicate correction,
source preservation, independent reconstruction and a new pre-run freeze.
These are in-envelope engineering corrections, not scientific failures or an
owner stop boundary. No tolerances or physical input values may be tuned to
obtain acceptance. The original four-regime trace proposal remains unexecuted;
the bounded synthetic terminal/refreeze component probe is a separately named
SNOW-S1 protocol, not a production fallback or a full-regime cost measurement.

### Input inventory result

Ran `.venv/bin/python docs/work-packages/20261208-native-owners-release-feasibility-001/probes/validate_input_inventory.py`
from the repository root: PASS, 33 hashes over three candidate families, also
independently rerun by Astra. Corrected the six cross-fixture base paths; the
original validator failure remains described in the correction history.
[Input inventory](artifacts/input-inventory.json) and
[missing-domain inventory](artifacts/missing-release-domain-inputs.json) are
DIAGNOSTIC_ONLY. `ABSENT` in the latter means not identified in the inspected
fixture families/current target runtime, not proof of absence from every
external archive. No calibration or independent-validation role is assigned.

| Available candidate / missing target input | Evidence limit and concrete next action |
| --- | --- |
| p313 baseline six-year input | Existing radiation-clamped compatibility fixture; retain only reference role, no new run and no native configuration claim. |
| Sleepers W9 hardwood historical climate/frost observations | Local bytes/provenance available, documented frost override retained. Extract admitted component inputs only; recover deployment/day/fill/version and exposure receipts before physical forcing claims. Historical frost observations do not constitute target parameter/state coverage. |
| Hubbard Brook native GSI seed and canopy observation corpus | Complete seed/corpus hashes available, but FITTED_OPERAND/uncalibrated aggregate canopy is not complete C3 state. Supply explicit schema-valid physiology, topology and dated elemental/root state before native execution. |
| 10/19-OFE native hillslopes, heterogeneous/overlapping strata and both evergreen/deciduous full configurations | No admitted target set identified. p102 is a two-OFE baseline campaign fixture and excluded here. Build caller-explicit target configuration/soil/layer/stratum sets after domain admission; do not repeat a single OFE and claim heterogeneous/scaling coverage. |
| Branching watershed target trajectory | Baseline watershed candidates exist but no native-owner admission. Select actual topology and geometry, bind each hillslope target configuration and output receiver before integrated runs. |
| BGC receiver inventories and complete native restart | No target-consistent native pool/receipt/restart set identified. Supply explicit mineral-N/litter/CWD inventories, complete vegetation pools and versioned coupled state; no inferred default inventory. |

This completes inventory coverage as a specification deliverable. Required
authority and target input readiness remain unresolved; milestone 1 is not
implementation-ready. Missing empirical calibration does not prevent explicit
caller-state diagnostic execution of already-authorized equations.

### C3 v3 partial-work measurement (correctness review accepted)

Ran the package-local `probes/run_c3_v3_measurement.py` harness after inventory
PASS, using `tools/dev/develop rustc --edition=2021 -O` and the fixed four
ASSUMED_FOR_EXECUTION vectors. [V3 receipt](artifacts/results/c3-v3/summary.json)
contains actual commands/cwd, frozen identities, toolchain, host, raw correctness
and five-process results. Rust/Python comparison checks 4 x 7 outputs, quadratic
inequalities and Oi=0.20*Patm; PASS. Optimized disassembly is retained for review.
This measures only fixed-temperature FvCB co-limitation and potential Medlyn
conductance; it has no ci root solve, leaf energy, radiation, hydraulics, actual
transpiration, growth, water/energy storage or receiving consumer.

Each process executes 100,000 four-vector batches (400,000 primitive
evaluations). Five launch-inclusive child CPU times were 21.426, 20.752,
21.440, 20.514 and 18.732 ms; parent launch-to-wait wall times ranged
18.981–21.780 ms; internal loop wall times ranged 18.168–20.570 ms. CPU comes
from `wait4` user+system usage, wall from monotonic clocks. Child maximum RSS
35,660 KiB is a launch-inclusive conservative high-water value potentially
including Python fork-before-exec memory, not isolated primitive memory.
No startup subtraction or completed-OFE-day/native-ET conversion is made.
The v3 harness computed identities in memory before correctness, then wrote
the summary after successful completion; the summary was not durably written
before the run. The pre-run protocol and retained harness establish ordering.
The host CPU model omitted by empty `uname.processor` was recovered statically
on the same host as Intel Core i7-13620H (family 6/model 186); this is a
post-measurement identity check, not a claim it was in the initial receipt.

Rust SHA `3ec753701a856c6f9db9c8e2cf4974e818e413a543435bee11c8287267d5ad1b`;
v3 oracle SHA `1c69f671ed2f6ab9f366d0649f200c86b5227b6fea4093a9876d19b2200b68cb`;
binary SHA `681dd49b672a40f858d137f70edcaa4d39672e6965ae303c067b540a48cb8101`.
The old v2 oracle was recovered exactly as
`probes/c3_fvcb_medlyn_reconstruct_v2.py` at its recorded `c79e50...72aec`
digest. V1/v2 remain invalid/provisional for acceptance despite recovered
source; v3 is the prospective measurement correction, not a retroactive repair
of their records. No vector or scientific acceptance threshold was tuned.
Correctness reviewer `/root/feasibility_correctness` independently verified all
seven recorded identities, exact five-output equality, retained arithmetic in
disassembly, oxygen identity and maximum relative oracle difference 1.202e-15.
Bounded PASS; no repeat timing requested. Reported RSS cannot be used for a
target-memory projection; it includes inherited harness high-water context.

### Independent QA/evidence/performance verification — 2026-12-08

Verifier: `/root/feasibility_qa`, independent of the package author and the
current measurement implementer. Scope: checkpoint-A inventory/domain evidence,
protocol/receipt custody, and feasibility-claim boundaries only; no production
or probe-source edits. This is an interim verification while v3 C3 and the
bounded snow preflight are pending.

Ran: from the repository root,
`.venv/bin/python docs/work-packages/20261208-native-owners-release-feasibility-001/probes/validate_input_inventory.py`, JSON parsing of both inventory files, and
`git diff --check`: PASS (exit 0). The validator independently recomputed the
33 listed hashes. Static source inspection also found the named current consumer
anchors (`native_forest_growth_state_for_build`,
`direct_production_internal_litter_projection`, `snow_liquid_partition`,
`compute_direct_canopy_interception`, and watershed-frame dispatch) at the
stated crate boundaries.

Finding QA-1 — **BLOCKING for any C3 v2/v3 timing or arithmetic acceptance:**
the current independent Python oracle digest is
`1c69f671ed2f6ab9f366d0649f200c86b5227b6fea4093a9876d19b2200b68cb`, whereas
both the v2 summary and frozen-v2 protocol record
`c79e50a88f47a41a45eaecbf28e163894a7d69d4bc90ea44c21091ddccc72aec`.
The Rust source (`3ec753…ad1b`) and retained v2 binary
(`681dd4…8101`) do match their v2 receipt, but the oracle identity does not.
Accordingly the retained v2 arithmetic/timing records remain
`INVALID_FOR_ACCEPTANCE`; they cannot support a feasibility, native-ET, or
completed-day claim. The exact v3 harness must freeze and receipt the actually
executed Rust source, oracle source, binary, commands/cwd, inventory digest and
five fresh-process logs before rerun; do not retrofit v2 identity.

Finding QA-2 — **BLOCKING for snow cost acceptance only:** the existing snow
section is intentionally preflight-only: it does not yet name an executable
entry point, invocation, trace witnesses, or a completed reconstruction receipt.
It therefore contributes no measured regime cost and must remain `NOT RUN` /
`UNAVAILABLE_INPUT` until the promised bounded protocol/probe supplies those
items. It must not be treated as a receiving-surface or terminal-transfer proof.

Finding QA-3 — **limit, not a defect in the inventory deliverable:** inventory
PASS establishes only that 33 selected local files match their recorded hashes.
It does not establish forcing/exposure provenance, complete native C3 caller
state, 10/19-OFE or branching-watershed coverage, BGC/restart inventories, or
release-domain admission. The missing-domain matrix correctly preserves these
as absent/unverified, so checkpoint A is a complete diagnostic inventory but
not implementation-ready.

No contrary evidence found in this scope. The package correctly keeps C3 as a
leaf constitutive primitive—not native ET or an OFE-day—and correctly retains
A1–A5 authority/input gaps and unmeasured coupled terms as bars to an
affirmative feasibility decision. Final verifier work remains: independently
execute/reconstruct the final v3 C3 and snow receipts, then assess any
conservative cost envelope and parent disposition.

#### QA addendum — v3 C3 receipt verification (2026-12-08)

Ran independently, without a new timing process: the v3 Python oracle against
the retained Rust correctness JSONL; the input-inventory validator; SHA-256
recomputation for probe, oracle, harness, binary, validator and both input
inventories; and a receipt-to-raw-log reconciliation. All passed. The current
artifact digests equal the summary values: probe `3ec753…ad1b`, oracle
`1c69f6…b68cb`, harness `3286ca…a249`, binary `681dd4…8101`, inventory
`7b7796…42b3`, missing-domain matrix `47a6b1…7dcd`, and validator
`5fd4e4…e15b`. The independent oracle accepted all recorded 4 x 7 outputs.

All five timing records have exit 0, exactly one retained
`in_loop_elapsed_ns` matching the summary, four printed result rows, and
`child_cpu_ns = child_user_cpu_ns + child_system_cpu_ns`. The retained
disassembly contains the probe main loop and scalar floating-point arithmetic
(`mulsd`, `divsd`, `sqrtsd`, `addsd`), so no evidence of total arithmetic-loop
elision was found. This resolves QA-1 **only for the prospective v3 C3
primitive receipt**. V1/v2 remain invalid/provisional and cannot be repaired
by this result.

Evidence limits remain material: the summary is persisted after completion,
not a durable pre-run ledger; the pre-frozen protocol plus retained harness are
the available ordering evidence. The recovered CPU model is post-measurement.
The 35,660-KiB `wait4` RSS is fork/exec launch-inclusive and cannot support a
primitive or target-memory projection. V3 measures 100,000 four-vector batches
per fresh process only; it is accepted as bounded C3 arithmetic/timing evidence,
not native ET, a completed OFE-day, coupled feasibility, or an affirmative
performance decision. Snow S1 remains `NOT RUN` in this verification.

#### QA addendum — SNOW-S1-v5 receipt verification (2026-12-08)

Ran independently, without a new timing process: the independent reconstruction
against correctness and each of the five raw timing JSON files; frozen-file and
dependency hash recomputation; frozen-protocol digest reconciliation; raw,
measurement and summary cross-checks; and receipt-exit inspection. All passed.
The eight frozen file hashes match current package artifacts, the
`dependency-source-hashes.json` manifest and its 319 listed crate-file hashes
match, and every build, format, inventory, dependency, production-diff,
correctness reconstruction and timing reconstruction receipt exited 0. The
retained production-diff stdout is empty.

All five samples have identical non-clock outputs to correctness and pass the
two-sided independent ice/liquid/energy/enthalpy/time/LTE accounting. The
terminal synthetic event is correctly classified as an event with 4.014669 s
evaluated and 3595.985331 s censored (not a receiving-surface transfer). The
synthetic refreeze control has a complete 86,400-s accounting path with 76,765
accepted and 33 rejected trials. Independently reconstructed medians are:
event 0.061946 ms internal wall; control 88.406440 ms internal wall; combined
child CPU 89.367 ms; launch-to-wait wall 89.609663 ms. Its 21,092-KiB RSS is
fork/exec inherited high-water only, not a target-memory measurement.

Verdict: **PASS for the stated synthetic component accounting and measurement
receipt; UNRESOLVED/HOLD for release feasibility.** This is not an authentic
release regime, native-owner integration, completed OFE-day, or watershed case.
It cannot resolve A1–A5, missing real domain inputs, receiving-surface/canopy
snow authority, or unmeasured coupled costs. Moreover, the currently measured
89.367-ms cold-control method needs bounded cost reduction before any adoption;
that conclusion does not authorize omitted physics, relaxed acceptance, or a
new science design.

## SNOW-S1 v5 execution and cost finding

Ran `probes/run_snow_s1_v5.py` from the repository root after correcting the
probe's emitted operands and independent oracle. The harness used
`tools/dev/develop cargo build --release --locked`, copied the resulting binary
to durable `artifacts/snow_s1_v5`, and wrote/fsynced
[the full freeze receipt](artifacts/results/snow-s1-v5/FROZEN_BEFORE_CORRECTNESS.json)
before the accepted correctness run. It binds exact commands/cwd, source,
manifest/lock, binary, oracle, harness, input inventories, every tracked crate
source hash, empty production diff, compiler and pre-run host CPU identity.
Source and dependency hashes are rechecked after the batch. Raw commands,
stdout/stderr, wait4 measurements and oracle outputs are retained beside
[the summary](artifacts/results/snow-s1-v5/summary.json).

This is a package-only adapter to the existing public
`Wb11HydrologyKernel::evaluate_stage3_persistent_day_with_terminal_event`, not
new snow physics. Inputs reproduce the existing terminal-exhaustion and
no-event-refreeze stress cases with explicit ASSUMED_FOR_EXECUTION values:
0.6 kg/m2 initial ice; warm event has 1000 MJ/m2 hourly radiation and no initial
liquid; cold control has 0.1 kg/m2 liquid and 50,000 J/m2 cold content. These
are not plausible site forcing, recovered W9 native initial state or empirical
validation. Inherited compatibility input fields do not become target owners.

Independent Python reconstruction checks finite, two-sided solid/liquid and
energy balances, sum of energy components, cold-content change, material
enthalpy H=-Qcc+Lf*liquid, event time, bracket/root, five-pair step-doubling
error, and cold-control ice/total-water accounting. Closure uses the stricter
fixed-case 1e-12 kg/m2 and 1e-6 J/m2 bounds; LTE separately uses canonical
1e-9 kg/m2 / 1e-6 J/m2 with relative 1e-8. The earlier v4 oracle's one-sided
mass check and conflation of test-vector/LTE tolerances with closure were
rejected; no acceptance is inherited from v1–v4. Original logs, v3/v4 source,
v4 oracle and the exact v4 binary remain preserved. All new checks were fixed
before v5 correctness; numerical input values and production equations did not
change. This is previously observed-vector verification, not result-blind
numerical design.

Ran: one accepted correctness process plus exactly five fresh measured
processes. Each process executes the exhaustion case and the refreeze control
once. Every non-clock output matches correctness exactly; independent
reconstruction passes for all six outputs. Event root width is
8.940696716308594e-7 s; maximum scaled LTE error is
1.673896032622734e-8. Maximum observed reconstruction residual magnitudes are
5.95635e-14 kg/m2 for control water/ice and 3.81988e-11 J/m2 for event energy.
These are accounting and existing-evaluator numerical checks, not an
independent constitutive flux oracle or a receiving-surface campaign.

| Measured work | Result across five processes | Limits |
| --- | --- | --- |
| Terminal event API call wall | 0.047182–0.069972 ms; median 0.061946 ms | Event evaluates 4.0146687627 s and censors 3595.9853312373 s of its 3600-s terminal hour; not a complete physical model day. |
| No-event refreeze control API call wall | 87.839198–96.147921 ms; median 88.406440 ms | Control covers 24 x 3600 s = 86400 s, refreezes 0.1 kg/m2, and accepts 76,765 trials with 33 rejected trials. No native vegetation, surface receiver or watershed is included. |
| Both calls, child CPU | 88.930–97.010 ms; median 89.367 ms | wait4 user+system CPU includes process launch; not separately attributed CPU for either case. |
| Both calls, launch wall | 89.228398–97.190309 ms; median 89.609663 ms | Includes launch; internal `loop_ns` also includes serialization and is not evaluator-only. Separate event/control clocks surround only their calls. |
| Child maximum RSS | 21,092 KiB | Launch/fork inherited high-water; no target-memory projection. |

**Cost decision:** this current evaluator is not a deployment candidate on the
measured refreeze stress path without cost reduction. Tens of milliseconds of
component work and 76,765 accepted trials are material against the adopted
sub-millisecond/millisecond completed-day budgets. Do not report a literal
release-budget failure ratio: this synthetic diagnostic is not an admitted
release trajectory and the CPU number combines two calls. It also cannot
prove every future authoritative implementation infeasible. It does establish
that cheap terminal-event timing alone cannot justify the slow retained cold
path or an affirmative target cost envelope.

In-envelope cost routes considered: release optimization was used; per-case
clocks remove launch/serialization as an explanation for the dominant control
cost; repeating fewer hours/steps would change required work; loosening LTE or
swapping a solver would change canonical authority; changing the production
integrator or restoring archived C3 is outside this envelope. A separately
adopted cost-reduction/algorithm feasibility scope must preserve canonical
acceptance and independent checks before this method is proposed for release.

## Terminal disposition

Decision: **UNRESOLVED / HOLD**, not FEASIBLE_FOR_NEXT_IMPLEMENTATION and not a
proof of universal INFEASIBLE_WITHIN_BUDGET. The diagnostic assessment is
executed; the two release milestones are not both accepted as ready.

| Deliverable | Disposition |
| --- | --- |
| Milestone 1 domain/ownership specification and input inventory | Completed diagnostic specification with explicit supported/unsupported proposal, actual consumers and exact missing authority/input boundaries. Implementation readiness HOLD: A1–A5/A7 and target state/configuration remain unresolved. |
| Milestone 2 component measurements | C3 v3 and SNOW-S1 v5 measured and independently reconstructed within stated subset scope. Frozen failures/provisional runs remain retained, not relabeled. |
| Milestone 2 coupled feasibility | UNRESOLVED: full material terms cannot be bounded from admitted authority; current snow refreeze evaluator also exhibits a concrete high-cost path. No completed native OFE-day, scaling or century estimate is defensible. |
| Snow-free complete target cell | BLOCKED: ground/floor LSE authority A1, reductions A4, full coupled native owner/input implementation absent. Leaf arithmetic is not this cell. |
| Strictly frozen complete target cell | BLOCKED: canopy-snow A3, ground/frost coupling, forcing A5/A7 and target initialization. Snow evaluator components do not qualify it. |
| Mixed complete target cell | BLOCKED: A1/A3 coupling and bounded mass/latent transfer, complete receiving ownership and inputs. Synthetic refreeze is a diagnostic, not this admitted case. |
| Transition/terminal complete target cell | BLOCKED: A2 explicitly prohibits target terminal receiving ingress under current authority; synthetic event leaves liquid/energy/time censored. |
| Full default activation, hillslope/watershed release and empirical claims | NOT RUN / not authorized in this package; current runtime remains unchanged. |

The next actionable scope is to **admit the missing coupled ground-surface and
snow-terminal receiving authority**, jointly resolving canopy snow and
multi-stratum-to-snow/legacy-consumer radiation/geometry where required. It must
specify equations, reference enthalpy, state, temporal chronology, guards,
closures and exact-one transactions in canonical contracts. In parallel, bind
explicit caller configuration/state and recover required forcing/exposure
receipts. Do not invent defaults or wait for empirical calibration before
implementing admitted mathematics.

Before resuming full native-owner implementation, require a bounded cost study
or correction for the measured refreeze trial explosion under the adopted
budgets. This is performance work on a named observed path, not a blanket
solver rewrite. Then repeat coupled feasibility on the admitted domain with
all material terms accounted; only an accepted outcome can recommend the
first integrated implementation slice. Production activation remains a later
reviewed default-path cutover, never a switch justified by these probes.

### Final review, validation and custody

Correctness `/root/feasibility_correctness` and QA
`/root/feasibility_qa` independently accepted the bounded v3 C3 and v5 snow
receipts and their final limits. Both reconstructed retained outputs without
rerunning timing campaigns. Correctness verified canonical closure/LTE/event
separation and all final identities; QA verified counts, commands, 319
crate-source hashes, timing arithmetic and the empty production diff. Their
finding-owned corrections are recorded above. The HOLD decision retains the
remaining scientific boundaries; review approval is not release readiness.
Where a reviewer informally called 89.367 ms the cold-control CPU cost, the
precise receipt is combined CPU for both calls; only the separate control wall
clock (median 88.406440 ms) is individually attributed.

Validation classification: isolated diagnostic probes plus documentation;
no production, contract, registry, fixture, tolerance or default changes.
Focused Rust compilation/format checks, Python compilation, independent
arithmetic/operand reconstructions, hash/custody checks and local documentation
checks apply. No full-workspace regression was rerun for these non-production
adapters. No A0 lifecycle admission or A3 constitutive promotion is claimed;
existing draft/HOLD posture remains. No authority-suite bindings or cohorts
changed, so source anti-evasion checks were not triggered by this diff.
The package checks do not stand in for future production A0/A1/A3 requirements.

Durable source, frozen binaries, input identities, independent checkers and
raw results remain in this package. Older C3 and snow attempts are retained
with nonacceptance dispositions. Numerical dependency source is unchanged at
`76a364c6ae605bc472cfc682c90eac6c63ea071e`; the v5 dependency hash manifest
preserves all 319 tracked crate-file identities. Nix toolchain/dependency locks
and exact commands are retained; no additional unfinished experiment requires
a package GC pin. Build-cache retention is not claimed as permanent custody;
result-bearing v3 C3, v4 provisional snow and v5 accepted snow binaries are
copied outside managed disposable targets. No production source, branch,
commit, push, release setting or archived source was modified by execution.
The assessment ended with the package and locator local and uncommitted.
The owner subsequently authorized committing and pushing this reviewed record,
its probes and retained evidence to `main`; publication is performed separately
from the scientific disposition and does not lift HOLD.

Ran terminal document link/whitespace validation and v5 frozen-identity recheck:
PASS. `git diff --check` PASS; production/tests/Cargo/CI/tools diff empty.
Only this package tree and the active locator are changed.

Publication preflight: staged source/document checks and frozen v5 identities
PASS. Full staged whitespace checking flags only verbatim `disassembly.stdout`,
`git-diff-binary.stdout` (C3 v3), and `cpuinfo.txt` (snow v5). Their original
whitespace is preserved as evidence; the staged check excluding exactly those
three raw captures passes. No source, predicate or measurement was changed.
