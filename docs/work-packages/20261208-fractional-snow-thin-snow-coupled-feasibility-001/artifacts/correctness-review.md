# Independent correctness review - fractional/thin-snow feasibility

Reviewer: `/root/joint_correctness`, independent of the science adviser and
diagnostic implementer. Evidence class: **Static + Ran**. This is a pre-freeze
checkpoint; the diagnostic source is not yet accepted for measurement.

## Findings

### HIGH - source/phase/cover chronology must close before any snow flux

The initial selection updated accumulation cover from incoming snowfall but did
not explicitly reconcile it after common-node phase equilibration. Warm litter
can melt all new labeled snow immediately. Independent poison: `0.01 kg m^-2`
snowfall produces accumulation cover `0.0009999996666668`, but the selected
caloric projection leaves exactly zero labeled snow. Retaining that fraction
would evaluate a snow surface with no snow and recreate the rejected zero-store
topology defect.

Fix verification, selection only: the appended premeasurement clarification now
defines `M_snow` exclusively as labeled snow ice `S`, applies source mass/H and
accumulation history, projects the common node, then reconciles cover from
surviving `S/Wmax` before flux. It resets cover/history atomically at exact
`S=0`, repeats reconciliation after exchange, and rolls back history on rejected
trials. The required full-step/two-half trajectory test is still pending in the
diagnostic.

### HIGH - current diagnostic checkpoint is not yet a valid experiment source

The first `probes/thin_snow_coupled_diagnostic.rs` checkpoint omits the selected
cover/history equations, precipitation mass/H, density/volume transition,
event/source chronology, entropy check and executable binary entry point. Its
base state also combines liquid and ice at `-2 C`; its claimed unequal-
temperature remap starts from one common temperature; the refinement test checks
only conserved total mass/H; and it substitutes free conductance `g=1.2` for
Napoly A10/A13 geometry. These are acknowledged first failures and block source
freeze or interpretation, not merely full-model admission. Same-reviewer fix
verification is pending the implementer's complete checkpoint.

### MEDIUM - overbroad cover-shape domain loses the advertised inverse

The original selection allowed arbitrary positive `N`. Independent calculation
found `N=0.26292725597251365`, `f=0.9931987703497442` maps to floating `R=1` and
back to `f=1`, absolute error `0.006801229650255758`. This is not an admissible
exact inverse.

Fix verified in the selection: CLM 2.8.3 gives
`N=200/min(10,sigma_topo)` for positive topographic standard deviation, hence
ordinary columns have `N>=20`; the diagnostic freezes `N=20` as
`ASSUMED_FOR_EXECUTION` and rejects `N<20`. A 20,000-case independent scan at
`N=20` has maximum inverse roundtrip error `2.220446049250313e-16`. OFE-scale
topographic representativeness remains unclaimed.

### MEDIUM - cost predicate initially used the wrong ceiling

The first cost note treated a local component above the representative
`500 us CPU / 550 us wall` mean as an immediate package failure. A single
transition cannot establish that representative multi-OFE mean. The corrected
protocol classifies the 86400-second fixture prospectively as a transition day,
uses the `2500 us CPU` transition ceiling for decisive negative necessary-
component evidence, reports the representative comparison without adjudicating
it, and treats any faster component only as conditional feasibility.

### MEDIUM - composition sources were initially outside the custody manifest

The new manifest initially retained only five CTSM Fortran sources although the
composition relies on Napoly Appendix A and Boone section 2.2. The corrected
`composition_sources` entries bind exact prior-package paths, hashes and retained
commit for both PDFs and the CLM snow/thermal documentation. Static inspection
confirmed Napoly A10/A13/A14 geometry, conductivity and finite litter capacity;
Boone defines the upper ground as soil or litter, separate fractional snow and
ground energy surfaces, and snow-ground interfacial heat transfer. The shared
unresolved node remains a declared composition/inference, not a verbatim Boone
equation.

## Independent reconstruction

Reviewer-owned `independent_reconstruction.py` and its byte-reproduced JSON
result independently check the selected equations rather than importing the
diagnostic. Results:

- 20,000 cover inverse cases at frozen `N=20`: max error
  `2.220446049250313e-16`.
- 40,000 phase-projection/equilibration cases: max enthalpy reconstruction
  error `1.862645149230957e-9 J m^-2`; minimum entropy gain
  `8.36788416336276e-11 J m^-2 K^-1`.
- As snow mass tends to zero, `f~kM` and tile snow heat capacity tends to zero;
  covered-patch depth tends to the finite `1/(k rho)=0.1 m` for the diagnostic
  `rho=100 kg m^-3`. The inverse history state diverges, so log-domain history,
  exact-zero reset and finite guards are required; no epsilon mass is licensed.
- Cover from labeled `S=0.1` is `0.3677090679`; incorrectly using joint
  `S+I+L=0.7` gives `0.8638315317`.
- Napoly geometry gives conductance `2.7350776778 W m^-2 K^-1` for the retained
  poison fixture, rejecting free `g=1.2`.
- Replacing a `260 K`, `0.25 kg m^-2` snow packet by `270 K` air initialization
  creates an unbalanced `5250 J m^-2` impulse.

Script SHA-256:
`9b0d3ebaa149f9cf5794ba335703902c02da885d376f6539a7f405d3869b880c`.
Result SHA-256:
`5d93ab7a9c0ab25c6e6069bf05d735392f37868ff2b597796caf68efb34f0614`.

## Residual risk and checkpoint verdict

The selected common-node/caloric/cover composition is scientifically coherent
enough for an isolated, prescribed-heat necessary-component diagnostic after the
implementation findings above are fixed. It is not complete production
authority: finite-depth optics, vapor-driven cover history, resolved snow
geometry/transport, coupled canopy chronology, caller topography provenance,
empirical validation and completed-OFE-day cost remain explicitly unqualified.

**Checkpoint: HOLD for experiment freeze.** Re-review the corrected diagnostic,
independently reconstruct its outputs and verify the frozen protocol before any
result-bearing timing. No production/A0 acceptance is granted.

## Same-reviewer executable verification

Evidence class: **Static + Ran.** The first complete executable cut had one
result-blocking controller defect: `agree` omitted persistent `f` and `wmax`.
Because accumulation by `tanh(K*a)` is partition-dependent and these states
control subsequent surface forcing, physical enthalpy alone did not control the
selected source/cover trajectory. A reviewer poison adding only those operands
changed the day from 279,444 to 378,768 carrier calls (+35.5%) and changed
external enthalpy by `-0.8582712366 J m^-2`, far beyond the retained norm. The
same cut also silently treated a negative continuous source rate as zero.

Fix verified in source SHA-256
`6435afb858de329436f030681a58acbe228f25c354c5666973d9dd848a59b0ff`:

- acceptance now includes `f` with absolute `K*MA=1e-10`, `wmax` with mass
  absolute `MA=1e-9 kg m^-2`, and the covered-surface heat ledger with
  `HA=1e-6 J m^-2`; all retain relative `1e-8`;
- carrier inputs are finite with positive geometry/capacities and nonnegative
  source rate; active source temperature is finite in `[250 K,Tf]`; dormant
  source temperature is intentionally not evaluated;
- negative/NaN/infinite source-rate and nonfinite property/forcing poisons are
  executable tests.

Reviewer execution independently rebuilt the exact retained binary SHA-256
`8fe548e992218bfb0a6f342a2434f7e4d9ce60a66bcecfd19fb0fa80793b2bfa`,
passed all 9 optimized warnings-denied tests, passed direct test Clippy with
warnings denied, reproduced all non-clock day output, and recomputed all 12
custody hashes. The corrected day has 391,650 carrier calls, 65,512 accepted
trials and 65,038 rejected trials.

Reviewer-owned `independent_diagnostic_reconstruction.py` reconstructs endpoint
operands without importing the Rust producer. Its retained result reports:

- mass residual `5.976150563996585e-13 kg m^-2`;
- expected/reported source H `-9.552816 / -9.552815999992202 J m^-2`;
- endpoint/reported surface H
  `-21130.787653185787 / -21130.787651276893 J m^-2`;
- endpoint/reported paired soil transfer
  `-113308.58680506935 / -113308.58680352288 J m^-2`;
- reconstructed joint-ledger residual `-3.6241544876247644e-7 J m^-2`;
- exact terminal cover/history and volume reconstruction;
- independent zero-store replay byte-numerically matches all emitted
  `n=1..1024` covered-support values and reaches zero at `n=1024`, versus the
  rejected binary poison's `5/6 s`.

Independent script SHA-256:
`9d7d8193f71dd9fe850fa4833851eb717acd3dcdee83d0b4e92d5796ca7e8dee`.
Result SHA-256:
`d9afd675908a89b55d53ff01bdceba4a96459a888cf44dea050770261b5502af`.

The scenario-matrix correction is correct: `-66720 J m^-2` is target absolute
enthalpy, while the initial value is `+66720 J m^-2`, so the implied increment
is `-133440 J m^-2`. Temporary page renderings were removed; hashed source PDFs
remain retained. The old `validation/test-clippy.stderr` is a superseded
pre-fix failure; the reviewer rerun passed, so replacing or clearly labeling
that stale log is evidence hygiene rather than a model/timing blocker.

**Executable verdict: APPROVED FOR RESULT-BEARING TIMING of this isolated
diagnostic.** This does not approve complete-model cost, finite-depth optics,
vapor history, resolved transport, canopy chronology, production authority or
A0.

## Post-timing verification and disposition

Evidence class: **Static + Ran calculations over retained results; no new model
run.** Inspected all five raw stdout/stderr pairs, measurement records and
`timing/summary.json` (SHA-256
`7cf58529681f1a23482d0d94995affd0cfd3c5efd5fa955fd5f32760fd06f12d`).
All five processes exited zero, all stderr files are empty, every process
completed 32 independently initialized 86,400-second component-days, and all
non-clock fields are identical. All 12 frozen custody hashes remain unchanged.

Independent arithmetic reproduces the five launch-inclusive CPU values
`[79652.59375, 79607.81250, 80745.65625, 79418.03125, 79702.21875] us/day`
and median `79652.59375 us/day`. The median internal wall is
`79629.36928125 us/day`. The CPU median is `31.8610375` times the frozen
`2500 us` transition ceiling, so `MISSES_TRANSITION_CEILING` is the correct
negative necessary-component disposition. It must not be softened by the
unqualified representative mean or by calling this an OFE-day measurement.

Each process reports 12,532,800 carrier evaluations, 2,096,384 accepted trials
and 2,081,216 rejected trials. Division by 32 exactly reproduces 391,650,
65,512 and 65,038 per day, and
`carrier = 3 * (accepted + rejected)` holds in every process. Thus the count is
proposed carrier evaluations (full plus two half carriers per adaptive trial),
not accepted steps, and the near-one rejected/accepted ratio is real evidence
that this first-order accuracy controller is the dominant numerical-cost
problem in the tested case.

**Final correctness disposition: scoped negative acceptance.** The corrected
diagnostic is numerically coherent and its campaign evidence is valid, but the
current first-order candidate is not deployable on cost. Prioritize bounded
numerical/controller cost work before expensive optics/canopy elaboration while
preserving the accepted state/ledger operands and tolerances. The result does
not show that fractional thin snow is scientifically infeasible, and it grants
no complete optics, vapor, resolved-snow, canopy, production, representative
OFE-day, release or A0 acceptance.
