# Correctness review targets for authority review

Static: these are review targets, not an independent review outcome.

- Confirm every closure reconstruction uses actual uncancelled source operands,
  not a net-flux residual or adaptive error scale.
- Confirm floor, soil, interface, and system mass/enthalpy predicates use
  `1e-9 kg m^-2 + 1e-8 sum_abs_mass` and
  `1e-6 J m^-2 + 1e-8 sum_abs_energy` independently of practical LTE.
- Confirm bare and external-canopy boundaries keep distinct caller provenance,
  signs, and no implicit C3/canopy state.
- Confirm full-thickness litter/top-soil interface versus half-cell internal
  soil faces, all-layer CFL, and the named-only 900-s override of v31's 60-s
  proposal cap.
- Confirm vectors exhaust adaptive acceptance/rejection, CFL/event cap,
  unsupported rain/snow/overflow, duplicated lineage, inversion failure, and
  atomic rollback; next interval must consume paired litter/soil poststate.
- Confirm thin thermal snow remains a non-executable hold until optical,
  vapor-history, and geometry dependencies close.

## Independent direct-A0 governance decision

Static: reviewed ADR-0043, testing-and-gate-strategy section 14, the planner
retirement package, `tools/release/authority-policy/README.md`, and
`check_science_contract_admission.sh`. No policy, contract, source, or test was
modified or executed by this reviewer.

### HIGH — a scoped binding inside draft LSE/SOIL is not admitted A0 authority

The admission checker was deliberately retained as a direct A0 owner; it is not
retired TESTGATE/planner machinery. Its live inputs are explicitly direct-
authority data despite retaining historical ADR-0039 schema names. It requires
each changed science contract and every contract mapped to changed science source
to be `approved`/`active`. Calling its rejection observational would bypass a
current direct requirement. Promoting all of LSE/SOIL would instead falsely admit
their unrelated unresolved snow, C3/ET, hydrology, and activation scope.

The minimal legitimate route is:

1. Restore this package's LSE/SOIL draft amendments and move the complete selected
   slice into a self-contained `SC-NATIVEGROUND-001` for only
   `OPENWEPP_NATIVE_GROUND_V1`.
2. Include the relevant primary equations, units/domains, persistent litter and
   finite-soil state, boundary lineage/signs, uncancelled A0 ledgers/tolerances,
   face geometry, controller/events/rollback, error precedence, and exclusions
   in that contract. Draft LSE/SOIL may be provenance, not unresolved normative
   dependencies. Omit held thin snow, full C3/ET, hydrology receiving, default
   activation, and whole-OFE claims.
3. Dual-review, disposition, verify, and promote only this bounded contract and
   registry row to `approved`/`active`. Active science authority for a default-off
   regime is not production activation.
4. Add atomic exact-path bindings and a native-ground A1 definition to the live
   direct-authority inputs. This extends current direct mapping, not frozen
   planner machinery. Bind applicable registered A3 suites and retain direct
   constitutive vectors/independent reconstruction.
5. Require a successful direct admission check plus the manually selected
   A0/A1/A3 evidence before dependent code.

**Verdict: HOLD BEFORE DEPENDENT CODE pending this bounded contract admission.**
A wrapper that merely cites draft equations is insufficient; changing the
checker to accept sub-file lifecycle would be a separate governance package.

## SC-NATIVEGROUND-001 admission review, revision 1

Evidence class: **Static**. Reviewed the complete 116-line contract and corrected
draft protocol. No model, test, or result-bearing command was run.

### Findings

#### HIGH — the central litter vapor/state law is absent

The contract gives saturation formulas and vapor enthalpy but no phase-specific
mass-flux equation, liquid/ice availability and dew correction, phase selection,
positive withdrawal priority/exhaustion event, negative condensation/deposition
handling, shared litter capacity, or exact `W/I/H` advance. The retained selected
science already defines these joins; prose that vapor “exports” or “imports” does
not uniquely determine a trial or its event chronology. Exact litter inversion
and seed ties are likewise hidden behind “wet-store phase intervals.”

#### HIGH — the soil receiver is not self-contained admitted authority

Frontmatter and `REF-NG-004` depend normatively on draft SC-SOIL v31, while the
thermal-property implementation is reduced to “the v31 `k_dry/ksat/Ke` law.” The
complete conductivity constants, saturation branches, and parameter/state
domains must be present in this approved contract. Draft SC references may remain
provenance, not missing normative equations.

#### HIGH — controller, event and A0 operators are underdetermined

The contract does not specify the exact first-order state equations and flux
evaluation point, coarse-versus-two-half comparison vector/scaled norm, exhaustive
event functions and coincident/tie priority, or the uncancelled operands in each
floor/layer/interface/system residual. Consequently two conforming implementations
could accept different trials, label different phase events, and nevertheless
claim the same invariant IDs.

### Protocol verification

The corrected draft now has the exact 20-cell matrix, seven-day/168-interval
unique expansion, deterministic seed-record requirement, litter capacity, zero
bottom flux and explicit zero rain/snow/terminal input; deliberately humid first
intervals with observed-import claims; pairwise `U`, primary-reference `E`, no
averaging and fail-closed classification; separate phase ledgers/event limits;
and a bare-only campaign claim with positive-PAI direct tests.

One wording correction remains: require exactly 20 **terminal** records, success
or typed failure, and require all 20 successes only for full numeric
classification. “Exactly 20 successful records” must not allow a failed cell and
its failure evidence to disappear.

### Verdict

**HOLD FOR CONTRACT CORRECTION.** The protocol is otherwise adequate to freeze
after the exact seed law is admitted. Solver code remains premature until all
three high findings are closed and independently verified.

## Same-reviewer verification of the 204-line corrected cut

Evidence class: **Static**, plus reviewer-artifact elementary calculations only.
No producer source, contract test, or result-bearing model was executed.

- Central litter vapor/capacity/inversion/update finding: **CLOSED**.
- Full soil constitutive/domain finding: **scientifically closed**. Before
  lifecycle promotion, remaining SC-SOIL-v31 references must be labeled
  provenance-only rather than normative consumer authority.
- Controller/event/A0 finding: **STILL OPEN**. Event labels and tie priority do
  not define signed event functions or whether localization precedes LTE across
  a regime discontinuity. The numbered transaction currently applies the norm
  before localization. Closure lists omit litter `delta W/I/H`, exact residual
  equations, and the derivation of gross melt/freeze from the pre-inversion to
  post-inversion phase displacement.

The same correction should close remaining input-domain ambiguity: bounded
albedo/emissivity and nonnegative radiation, positive litter material operands,
nonnegative/calorically consistent states, nonnegative PAI and exact log geometry.
`g_ground` must be computed, not also listed as a caller-supplied alternative.

Reviewer-owned independent equations now live in
`artifacts/independent_ground_reconstruction.py`. They intentionally do not
import producer code and have no raw adapter until the output schema freezes.
Executed:

```text
.venv/bin/python -m py_compile docs/work-packages/20261208-native-coupled-consumer-admission-001/artifacts/independent_ground_reconstruction.py
.venv/bin/python docs/work-packages/20261208-native-coupled-consumer-admission-001/artifacts/independent_ground_reconstruction.py --self-test
```

Result: `PASS`; four litter and three soil caloric round trips, dry suppression,
humid liquid/ice incoming-vapor signs, conductivity finiteness, and synthetic
uncancelled mass/energy closures passed.

Verification verdict: **HOLD** for the residual event/A0/domain correction.

## Final preimplementation authority verification

Evidence class: **Static**. Verified actual contract bytes at SHA-256
`ed6ad5b8e3fd7a2b1fe7f3cd2f860132e4ccfe5a8aa8c7b7940d5ba841b35e9e`.
No producer or result-bearing model was run.

All accepted scientific findings are closed. The bounded contract now supplies:

- complete litter vapor availability, phase ownership, capacity, material
  enthalpy, caloric inversion and conservative phase ledgers;
- self-contained finite-volume soil phase, conductivity, face and inversion
  equations, with earlier draft-contract references explicitly provenance-only;
- exact physical domains and computed-only ground conductance;
- signed litter and soil event functions, zero-event rearming, earliest/coincident
  event handling and localization/replay before LTE;
- exact coarse/two-half comparison fields and one canonical retry rule;
- explicit floor, layer, face and system residuals with uncancelled `sum_abs`
  operands; and
- immediate typed domain/conservation failure, with only LTE excess eligible for
  halving and replay.

The final undefined vapor-density operand is closed by
`rho=P/(287.05*T_boundary)`, consistently shared with sensible heat. No known
scientific authority ambiguity remains in the admitted snow-free/default-off
regime. Snow, full C3/ET, hydrology receiving, activation and whole-OFE claims
remain explicitly outside it.

Final preimplementation verdict: **PASS / SCIENTIFIC AUTHORITY ADMITTED FOR
DEPENDENT CONTRACT-DERIVED CODE**, contingent on completion of the separate
dual-review lifecycle and direct A0 mapping/check already owned by the parent.

## Coarse-estimator feasibility amendment verification

Evidence class: **Static**. Verified contract SHA-256
`4aa47cff3d047b27c856a9f0901936df9d8a8314c06a8587eef42d9255d71f83`.

The amendment is scientifically consistent with the admitted fine-only method.
Only the sequential two-half trajectory owns physical event identity and committed
chronology. A coarse-only raw-phase/capacity excursion is neither inverted nor
reported as a physical event; it produces a bounded support-feasibility rejection
from immutable state. Fine boundary evidence is inspected first, localized, and
both trajectories are recomputed on that support. LTE is evaluated only for a
complete admissible pair with no substituted or omitted coarse component.

The exception does not weaken typed guards: fine receiverless overflow remains
`NG-E-003`; invalid input, nonfinite arithmetic, failed inversion and closure
remain immediate typed failures. Coarse feasibility and LTE rejections share the
same 64-rejection/`1e-9 s` stop, so the clarification adds neither a fallback nor
an unbounded retry path. `NG-V009` directly covers the new distinction.

Amendment verdict: **PASS / NO SCIENTIFIC BLOCKER**.

## Early implementation increment review

Evidence class: **Static**. Reviewed the stable constitutive helpers, elementary
trial, CFL, closure and LTE in
`crates/openwepp-hillslope-orchestrator/src/native_ground.rs`. The in-progress
advance/event-commit state machine was excluded. No production command or source
edit was performed.

### Findings

#### HIGH — aggregate vapor energy nets opposing phase directions

At lines 549--586, the state update correctly uses the signed sum of liquid and
ice material enthalpy, but `vapor_energy_in/out` split that net afterward. The
phase ledgers separately split each direction. Murphy--Koop liquid and ice
saturation values are not bit-identical at `Tf`, so a mixed store can have one
phase outward while the other is inward. Net splitting then disagrees with valid
gross phase receipts and rejects the physical trial in closure. Split each phase's
signed enthalpy into gross incoming/outgoing first, sum by direction, and retain
their signed difference for the state update.

#### HIGH — derived poststate domain is not enforced

Lines 393--411 do not enforce the admitted 250--320 K litter domain. Lines
553--572 invert soil enthalpy but do not validate post-inversion `Sr<=1` and
conductivity. Cooling can therefore produce fixed-grid ice-expansion overflow and
return an invalid poststate, potentially only failing at the next flux evaluation.
Every derived litter/soil poststate must pass its complete domain before the
elementary trial returns.

#### HIGH — no complete pretrial state/forcing validator backs the primitives

The public state can carry calorically inconsistent `W/I/H/T`, while negative
PAI, unbounded optics/humidity, negative radiation, or out-of-domain temperature
can reach arithmetic unless a single complete pretrial guard is added. The
contract requires redundant state agreement before mutation. The final public
path must make the elementary trial reachable only after this validator, with the
contract's typed precedence.

#### MEDIUM — soil inversion uses the wrong residual scale

Lines 350--390 scale the residual by `abs(H_computed)+abs(H_target)` rather than
the uncancelled dry/ice/liquid caloric operands. Near sensible/fusion cancellation
this can reject a valid converged inverse. Use the contract's printed caloric
`sum_abs` operands.

#### MEDIUM — system residual omits signed internal pairs

Lines 931--978 put top/internal debit and credit terms in `sum_abs` but omit them
from the system residual. Per-face residuals may each pass while their accumulated
mismatch is invisible to the system check. Add every signed internal pair to the
system residual and include soil mass deltas/operands in system mass for exact
authority parity.

No defect was found in component signs, donor-temperature choice, top/internal
resistance geometry, dry-capacity CFL, litter phase branches, or the LTE state and
phase-resolved external-component vector.

Increment verdict: **HOLD FOR FIXES; event/advance implementation not yet
reviewed.**

## Event and advance-controller increment review

Evidence class: **Static**. Reviewed only `event_keys`, `fine_probe`,
`localize_boundary`, and `advance_native_ground`; the separately assigned five
primitive findings were excluded. No simulation or source edit was performed.

### Findings

#### HIGH — own-phase exhaustion has no admissible localized event endpoint

`elementary` returns a boundary outcome only after a raw liquid/ice margin is
negative. At the admissible exact-zero root it returns a complete trial, but
`event_keys` never records raw own-phase exhaustion. `localize_boundary` accepts
only a complete endpoint with a nonempty event vector. Thus an isolated liquid or
ice exhaustion becomes either boundary-limited or complete-and-eventless and
ends as `NG-E-004`; it cannot be committed as its canonical physical event.
Retain the bracketed boundary key/margin, construct and verify the zero-margin
endpoint without clamping, and attach that key. Separate liquid and ice exhaustion
tests must not rely on a coincident enthalpy transition.

#### MEDIUM — public simultaneous-event order violates canonical priority

Derived enum order places litter capacity before layer-specific soil equilibrium
events. Sorting trace keys by that order conflicts with the contract priority of
own-phase exhaustion, all equilibrium transitions, then capacity. Use an explicit
priority comparator with deterministic layer ordering.

#### MEDIUM — sub-minimum ordinary support can be accepted

The `1e-9 s` minimum is checked only after rejection and in localization. A
positive initial or final no-event support below the minimum can still execute if
`elapsed+h` advances. Enforce the admitted minimum before every trial.

#### MEDIUM — boundary ownership is inferred from error prose

`trial` matches exact error-message strings to identify liquid/ice/capacity
boundaries. A wording change can silently convert a physical boundary into guard
failure. Use a dedicated internal typed boundary outcome while retaining public
`NG-E-*` taxonomy.

Fine-only chronology, chronological half-step probing, reject cleanup, absolute
event time, trace neutrality, coarse-only support rejection and batch rollback
were otherwise consistent with authority.

Event-controller verdict: **HOLD FOR OWN-PHASE LOCALIZATION FIX**.

## Own-phase withdrawal authority correction and primitive fix verification

Evidence class: **Static**. Reviewed actual contract SHA-256
`46ab9029882deabcc20e669e8d47aa3ceaf8d834aedfe6509f2da47255abf815`
and source SHA-256
`0a0cf9bad81adb9e07bd6b6a03f71d0e953d857bdcaf4225625ad9c1dc79441e`.
The parent-reported 14-test run was not rerun by this reviewer.

### Authority correction

The correction is scientifically sound. For outward transfer,
`E_phase<=rho*g*phi_phase*h_phase*q_s`. As an own phase approaches zero,
ice availability vanishes quadratically. Liquid availability also vanishes
quadratically except at the limiting mixed capacity boundary, where
`theta_l=1` but `phi_l=W/B_l`, giving a linear bound. With the admitted bounded
temperature/forcing/conductance domain and positive capacity, outward flux is at
most linear in remaining own-phase mass; it does not produce finite-time
vapor-only exhaustion from positive storage. A forward-Euler withdrawal reaching
or exceeding that storage is therefore a support-limit failure, not a physical
event.

Applying that support rejection to coarse and fine independently, sharing the
existing rejection/minimum stop and publishing no event/receipt, preserves the
same solver and quadrature. Physical phase exhaustion through caloric conversion
remains owned by `H_l=0` and `H_l-Lf*M_l=0`. No clipping, phase borrowing, forced
empty state, or analytical replacement is introduced.

Authority-amendment verdict: **PASS**. This prospectively supersedes the earlier
raw-exhaustion localization requirement; it does not rewrite the historical HOLD.

### Primitive finding verification

- Gross phase-direction vapor energy: **CLOSED**, including a mixed-`Tf`
  opposing-direction test.
- Soil inversion uncancelled residual scale: **CLOSED**.
- System internal-pair and soil-mass operands: **CLOSED**.
- Derived poststate domain: **STILL OPEN**. `litter_inverse` remains unbounded to
  250--320 K, and post-soil inversion is returned without an `Sr`/conductivity
  guard.
- Complete pretrial domain/caloric validation: **STILL OPEN**. The new validator
  checks litter fields only for finiteness, not temperature, capacity, or caloric
  consistency; it also omits the upper humidity bound, boundary-temperature
  range, and full pressure/log geometry checks.

Primitive verification verdict: **HOLD for the two remaining domain fixes**.

### Current attributable disposition

The earlier raw-exhaustion **HOLD remains a truthful historical review outcome**.
Only its scientific classification is prospectively superseded by the accepted
SC-NATIVEGROUND `NG-V010` availability proof: vapor raw-withdrawal exhaustion is
a numerical support limit, not a physical event. This authority decision is
**PASS** and is not an implementation PASS.

Of the five primitive findings, findings 1, 4 and 5 are **CLOSED**; findings 2
and 3 are **OPEN**. Current implementation disposition therefore remains
**HOLD pending poststate-domain and complete pretrial-domain/caloric fixes, plus
the separately recorded event-controller medium fixes and verification**.

## Core repair verification after NG-V010

Evidence class: **Static**. Reviewed source SHA-256
`a13a5155c1d80d8d1d1300f4c7a21ee0b32dddc2e4f8f0cb12041248116e323a`.
The parent-reported 14-test run was not rerun.

The following are **CLOSED**: bounded litter post-inversion temperature, post-soil
`Sr`/conductivity guard, complete public-state caloric validation, forcing/domain
validation, typed internal trial failure, withdrawal-support handling on coarse
and fine trajectories, equilibrium-before-capacity priority, and the ordinary
`1e-9 s` minimum. Earlier primitive findings 1, 4 and 5 remain closed.

### Remaining findings

#### HIGH — soil phase masses are absent from LTE

The LTE vector compares each soil layer's constant total `M` and `H`, but not its
derived liquid `W` and ice `I`. Near a freezing transition, the relative energy
scale can admit a phase-mass difference larger than the declared mass tolerance
while total mass is identically equal. Derive coarse/fine soil `W/I` with the
canonical phase law and compare both under the mass profile.

#### MEDIUM — nonfinite transfer intermediates are not guarded at their owner

Neutral conductance validates `u*` but not `bare`, `Cs`, or final `g_ground`;
soil conductivity similarly returns unchecked `ksat`, `Ke`, and `k`. Extreme
finite positive operands can overflow or underflow. A nonfinite phase flux/raw
mass can then be mislabeled as withdrawal support or capacity rather than an
immediate typed arithmetic failure. Require finite/positive conductance and
conductivity intermediates/output and finite physical flux/face operands before
support-boundary classification.

Core-repair verdict: **HOLD for soil-phase LTE and nonfinite-intermediate guards;
not yet a campaign disposition**.

## Soil-phase LTE and arithmetic-guard fix review

Evidence class: **Static**. Reviewed the numerical implementation while focused
poison tests and unrelated public plumbing were still in progress; no tests were
rerun by this reviewer. The source changed in the test section during review;
the final observed whole-file SHA-256 was
`bd135fd87e4ad07d42790cdefc949b5e5485e88c0941643cafb7686220a24ded`.

The soil-phase LTE finding is **CLOSED statically**. `lte` is fallible, receives
the canonical parameters, derives coarse and fine liquid/ice mass with
`soil_phase` for every soil layer, and applies the declared mass profile to both
derived phase masses in addition to total mass and enthalpy.

The nonfinite-intermediate finding is structurally narrowed: finite/positive
checks now cover neutral conductance, soil conductivity, surface and vapor-mass
fluxes, and conductive faces before withdrawal/capacity feasibility
classification. One typed-taxonomy defect remains:

### MEDIUM — computed conductance arithmetic failure is labeled unsupported

`conductance` returns `NativeGroundError::Unsupported` (`NG-E-003`) when the
computed `u*`, bare coefficient, or final ground conductance is nonfinite or
nonpositive. Those are arithmetic failures from otherwise finite admissible
operands, not the contract's unsupported non-neutral/calm or missing-canopy
branches. They must immediately return the numerical/arithmetic guard route
(`NG-E-004`) without retry. The in-progress extreme-finite-input poison test
already expects `NativeGroundError::Numerical`, but regression evidence was not
yet available and the reviewed implementation did not satisfy that expectation.

Bounded fix-review verdict: **HOLD only for computed-conductance error taxonomy
and retained poison-test evidence; no campaign disposition**.

## Retained core-fix evidence verification

Evidence class: **Static + retained focused tests**. Reviewed source SHA-256
`173091bd57afce7a267d048c3ef2190f3d6d687abcb8172ea23755ce8a743d65`.
Retained `native-ground-focused-nextest.log` reports run
`9f1add5b-57a4-459e-942a-64c9d1938ef2`, 21/21 passed, and
`native-ground-focused-clippy.log` reports a successful focused Clippy build.
This reviewer did not rerun either command.

Soil liquid/ice LTE remains **CLOSED**. The focused poison directly changes the
derived phase projection while holding the stored total-water and enthalpy LTE
operands equal; it would cease rejecting if the new liquid/ice comparisons were
removed.

Nonfinite `u*`, bare coefficient and ground conductance now take the immediate
`NativeGroundError::Numerical` guard route. The other previously reviewed
conductivity, surface/vapor and face guards remain before feasibility
classification. One narrower error-taxonomy defect remains:

### MEDIUM — computed zero conductance remains mislabeled unsupported

The implementation still maps computed `u*<=0`, `bare<=0` or
`ground<=0` to `NativeGroundError::Unsupported`. For finite positive admitted
operands these mathematical quantities are positive; a computed zero is an
arithmetic underflow and belongs to the same immediate `NG-E-004` numerical
route as their nonfinite values. The unsupported route remains appropriate for
the separately tested non-neutral/calm input and missing canopy provenance.

The retained extreme-finite poison does not cover this distinction: its
`wind=1e100` leaves neutral conductance finite, then the later surface-flux
product becomes nonfinite and returns `Numerical`. Add a positive-underflow
conductance vector (or directly test the helper) and require `NG-E-004`.

Core disposition: **HOLD only for computed-zero conductance taxonomy and its
focused poison; no physical campaign disposition**.

## Final core fix and measurement-harness preflight

Evidence class: **Static + retained focused tests + reviewer-script self-test**.
Reviewed core SHA-256
`0948610278dc04a37a7f6113c3692ac732add027193d6267e033e3c191db1ffb`,
consumer SHA-256
`eba427d66621e1c3fdca297e1c802db15fceec9c3b1863e7ebc6092ad51c8347`,
and campaign-example SHA-256
`d8c0bd40736294bc2336bb5f628cb50aadbcff6a487e4d596dea9a5b36bee8c7`.
Retained `negative-matrix-first.log` reports 26/26 PASS, run
`cf4a0a90-7c23-4b04-bc30-f0f34fbb0c58`; retained campaign Clippy/build output
passes. This reviewer did not rerun Rust tests or execute a scientific campaign.

The computed-zero conductance finding is **CLOSED**. Nonfinite and nonpositive
computed `u*`, bare transfer coefficient and final ground conductance all take
the immediate `NG-E-004` numerical route, while actual non-neutral/calm input
and missing canopy provenance retain `NG-E-003`. The focused suite contains the
positive-subnormal-wind underflow regression. Soil W/I LTE and all earlier core
repairs remain closed.

The measurement harness exposes enough independent operands: canonical
pre/post litter and every soil W/I/H/T, exact interval forcing, separate
SW/LW/sensible/vapor and every face/interface receipt, separate phase mass and
energy ledgers, typed events, accepted support and persistent lineage. Absolute
hourly `completed_s` is correct. On a traced typed failure the harness now runs
the identical request trace-off, compares the exact typed error and complete
rollback of both consumers, and publishes the observed equivalence boolean;
it no longer claims unobserved failure-cell equivalence.

Reviewer-owned `independent_ground_reconstruction.py` SHA-256
`066af8f80c1e01cc4e3a367f2f7e28fb79aaa90474c5601b23dd2ef74bcf26c5`
now accepts JSONL or JSONL.gz and independently reconstructs:

- canonical litter and soil constitutive pre/post states;
- every accepted fine-step SW, LW, sensible, phase-resolved vapor, conductive
  face, conversion ledger, interface pair and litter/soil/system closure;
- exact hourly trace chaining, support, receipt aggregation and lineage;
- all-six-pair reference uncertainty, practical-versus-designated-reference
  error, the no-average `U<=0.2B` and `E+U<=B` endpoint/daily/prefix screens;
- observed event counts and exact chronology, while event-time accuracy remains
  observational and reference topology disagreement is `UNRESOLVED`.

Ran `.venv/bin/python -m py_compile .../independent_ground_reconstruction.py`
and `.venv/bin/python -O .../independent_ground_reconstruction.py --self-test`;
both passed. No raw campaign data existed, so the gzip/JSONL adapter itself has
not yet processed a producer record. Invoke it after freeze as:

` .venv/bin/python docs/work-packages/20261208-native-coupled-consumer-admission-001/artifacts/independent_ground_reconstruction.py --protocol <frozen-protocol.json> --raw <correctness.jsonl.gz> --output <independent-reconstruction.json> `

Premeasurement scientific verdict: **PASS TO FREEZE AND MEASURE** once custody
binds the reviewed harness/protocol. This is not physical-result, accuracy,
cost, or production-activation acceptance; those remain pending actual retained
records and independent reconstruction.

## Streaming continuation, retained-control reconstruction and v2 review

Evidence class: **Static + retained execution evidence + Ran independent
reconstruction**. The original frozen run was interrupted by its owner at 18 GB
RSS and exit130 after six complete schema-1 terminal records. Its valid gzip and
all completed records remain preserved; neither failure is relabeled. The later
streaming continuation produced four further complete successes before an
uncaught seed inversion stopped it, leaving exactly ten terminal cells (eight
successes, two typed failures) and ten missing. This is incomplete negative
evidence, not a matrix or accuracy result.

The infrastructure-only harness revision is scientifically equivalent. It
changes only serialization/storage from a cell-sized JSON value to ordered
`cell_start`, `interval_start`, individual `step`, `interval_end`, `cell_end`
records. It retains identical consumer calls, profiles, forcing, physical trace
objects, receipts, states, failure-equivalence predicates and terminal fields.
Per-record flushing makes interruption detectable. Frozen `completed-cells.json`
matches the six retained schema-1 terminals; the reviewer adapter rejects any
duplicate, missing, unterminated or noncontiguous combined cell. Infrastructure
continuation verdict: **PASS**; no new physical claim follows.

The reviewer adapter now parses schema-1 with `ijson` events and schema-2 one
line at a time, accepts repeated `--raw`, and retains only hourly endpoints,
receipts and event stubs after reconstructing each accepted fine step. Actual
control evidence is retained in `artifacts/independent-streaming-smoke.json`:
script SHA-256
`63a7ca6ccce7b180d7ec0f51605ae4632de982d41c409511ac65b04bc66e8e76`
reconstructed the retained dry/practical typed failure and all 581,580 accepted
half-steps/168 intervals of dry/ref_1e-06_60. It performed 52,933,750 comparisons,
with maximum normalized residual ratio `1.5796208170892494e-06`, maximum energy
difference `2.9802322387695312e-08 J m^-2`, zero maximum mass difference and
`5.684341886080802e-14 K` maximum temperature difference. Peak RSS was 22,744 KB;
exit was zero. This closes the bounded-memory/parser and retained-control
reconstruction check, not the missing-cell or full-matrix obligation.

The admitted v2 authority amendment is scientifically **PASS**. It defines the
exact candidate-mass litter and canonical soil 250/320 K enthalpy envelopes,
typed support halving on coarse/fine/localization under the shared budget,
hard outward boundary tendencies, no clipping/event fabrication, and cold
inversion requiring width and residual at one candidate. The added definitions
`Mdot=-(E_l+E_i)` and the phase-donor-resolved `Hdot` remove the only sign
ambiguity. No tolerance or physical law is relaxed.

Static implementation review of core SHA-256
`6ab183ba7bb7903a724f641af6d191384efe05f921c421139786aae1b65836d1`
verifies the cold inverse and thermal routing, but retains one blocker:

### HIGH — later-owner thermal-bound arithmetic can be concealed by support classification

`elementary` checks integrated candidate finiteness, but returns withdrawal or
capacity support before computing the fixed-mass soil enthalpy bounds. It then
returns on the litter or first soil thermal excursion before evaluating
later-owner bound arithmetic. This violates the admitted rule that one owner's
support excursion cannot conceal another owner's arithmetic failure. Precompute
and finite-check every fixed-mass soil bound before any support return. Do not
interpret a litter envelope while raw W/I is withdrawal-limited or mass exceeds
capacity; only after those litter checks pass should its candidate-M bounds be
computed, followed by thermal classification using all applicable validated
bounds. Add a poison in which litter is withdrawal-limited while a later soil
bound is nonfinite. Also retain an actual
`advance` regression showing the formerly failing realistic dry first interval
completes through shared halving without a thermal event.

Retained v2 focused tests report 24/24 PASS and two-crate Clippy PASS, but do not
exercise that precedence. V2 implementation/practical-cost-screen disposition:
**HOLD for the all-owner bound-finiteness precedence fix and focused regressions**.

## V2 all-owner precedence fix verification

Evidence class: **Static + retained focused tests**. Reviewed core SHA-256
`7c1fd23d7ce1d5fedf0ba083530940f36039a61ad23d68bd81b34004c37ad79a`.
Retained `v2-precedence-native-ground-nextest.log` reports 34/34 PASS, run
`f555659d-55cd-4bfc-b9e0-5c866430c9d2`; retained two-crate Clippy passes. This
reviewer did not rerun Rust tests.

The all-owner precedence finding is **CLOSED**. Candidate integrated terms and H
remain finite-guarded first. Every fixed-admissible-M soil bound is then computed
and finite-checked before any soft return. V010 withdrawal and receiverless
capacity retain their canonical outcomes without interpreting an inadmissible
litter candidate. Only afterward are admissible candidate-M litter bounds
validated, followed by litter and all-soil thermal classification. Thus neither
withdrawal nor an earlier owner excursion can conceal later soil arithmetic.

Both required poisons are present: later-soil bound overflow takes the hard
numerical route despite an earlier litter thermal excursion and despite earlier
withdrawal support. The exact dry-warm protocol first interval now advances the
real three-layer public path for 3600 s, produces no thermal event, and has exact
trace-on/off state and receipt equality. The cold width+residual inverse and
coarse/fine/localization shared-halving tests remain intact.

Core v2 verdict: **PASS; scientifically ready for the bounded practical cost
screen after the separately owned harness initialization-failure reporting fix
and refreshed frozen build/custody**. This is not full-matrix, cost-budget or
production-activation acceptance.

## Conditional-envelope clarification and initialization non-run schema

Evidence class: **Static + Ran reviewer-tool guards**. Contract SHA-256
`1d95a69e90ce943ae55cc8e7e210b19d15991f159399dc0ff95b983a660ccb04`
now states the conditional ordering explicitly: all fixed-M soil bounds precede
soft returns; the litter envelope applies only when raw W/I are nonnegative and
candidate M is within capacity; ineligible candidates retain V010/capacity;
eligible litter bounds precede all thermal classification. This codifies the
already reviewed implementation and introduces no equation, threshold, event,
precision or physical process change.

Harness SHA-256
`07523226ab70996919810f11f5176d38dc0b5495f3ee4cb15d331557c941b6d2`
now serializes native initialization failures for every unskipped profile as
`seed:null`, zero intervals/support, explicit `stage:initialization`, and
`trace_equivalence=false` with `NOT_RUN_INITIALIZATION_FAILED`. It publishes no
fabricated state or receipt and cannot truthfully enter a completed-day or
accuracy denominator.

Reviewer adapter SHA-256
`da8bba775fc70a7e1c6a586bd5d531deca12a0d5b29cd4de9daa400af6b61fe0`
accepts that explicit initialization non-run form while requiring exact zero
support, null interval identity, typed code/message, rollback marker and matching
start/end failure payloads. `py_compile`, optimized self-test and a direct
synthetic initialization-non-run guard all passed. Ordinary trajectory cells
still require observed trace equivalence; complete matrix and numerical screens
remain fail-closed.

Bounded practical-cost-screen readiness: **PASS after the parent's refreshed
binary/input custody**. Initialization non-runs are retained evidence, never
completed cost samples. Full corrective accuracy/cost disposition remains open.
