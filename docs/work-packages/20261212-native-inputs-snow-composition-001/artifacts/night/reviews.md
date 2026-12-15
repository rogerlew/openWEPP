# May occupied clock independent reviews

Ran and static. Final reviewer responses on the source.sha256 cut.
Full workspace execution by the principal is recorded separately in full.log.
The sky coefficient omission discussed below is separate from the physical
spectral truncation in tails.log.

## /root/nightreview

Ran/Static review against current `artifacts/night/source.sha256`.

Findings:

- No unresolved correctness or science-contract findings.
- The prior high-severity regression is fixed at `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs:34`: soil now requires `t > TF && ice == 0`, with exact-`TF` rejection and `next_up()` acceptance tests.
- The May custody path now uses the distinct `CompletedClockArrival` witness, preventing accidental admission into the June resolved path.
- Reference guard, binding-exposure rows, and May scope amendments are corrected. Error taxonomy remains coherent: invalid lineage/input, conservation, unsupported physical domain, and numerical failure retain distinct variants.
- No substantial duplicated physics was introduced; the implementation reuses the canonical resolved solver, rate evaluation, closure, and radiation machinery.

Verification:

- `source.sha256`: all listed files pass.
- Independent reference integration passed:
  - final snow `267.9927233219 K`
  - final litter `270.9949770207 K`
  - refinement difference `5.98e-10`
  - mass/receiver/full-column closures remain below `1e-9 kg m^-2` and `1e-6 J m^-2`
  - sublimation remains negative-vapor, contact remains positive, soil remains strictly thawed, and `Tl >= Ts` throughout.
- Independent fixed-step RK4 agreed with the DOP853 reference to approximately `3.4e-9`; the `1/32` initial trial leaves the supported stage domain while `1/64` remains valid.
- Independent sky projection agreed with generated coefficients to `1.7e-15`; omission tails remain below `1e-12`.
- Focused suite: 14/14 passed, including both June resolved regressions.
- Current strict scoped and workspace Clippy logs are clean.
- Recorded authority, thermal, Stage-0, documentation, assurance-generation, CLI, supervisor, retry, late-failure, and negative-control gates pass.
- Runtime audit reports approximately `1.97e-9 J m^-2` heat closure and `3.83e-17 kg m^-2` maximum mass discrepancy.

Residual risk and missing evidence:

- Exact-head full-workspace correctness regression is not recorded in `artifacts/night/gates.log`; it remains required before package closure.
- I did not independently rebuild Rust because the shared target was in use; Rust execution claims above are verified from the frozen-source logs.
- No empirical calibration was required for this bounded model experiment.

Approved for full regression. No remaining source or scientific blocker on the frozen cut.

## /root/nightqa

Same-reviewer verification — Static/Ran:

- Prior strict-lint blocker resolved. [lint.log](/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/night/lint.log) records green workspace `clippy --workspace --all-targets -- -D warnings`. The targeted refactor extracts `segment_rates` and uses distinct names; focused lint is also green.

- Prior custody blocker resolved. Both [source.sha256](/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/night/source.sha256) and [inputs.sha256](/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/night/inputs.sha256) exist and verified successfully against the current source/input/evidence set. No duplicate or missing manifest paths found. `frozen.sh` now has its required pre/post tamper controls.

- [focused.log](/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/night/focused.log) is green: 14/14, including cold-clock, custody, CLI selector/publication, and existing June controls. [gates.log](/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/night/gates.log) is green through lint, CLI/worker, authority, thermal, and Stage 0 checks.

No remaining QA source or evidence blocker found. Final disposition remains contingent on the in-progress exact-head terminal/full suite and its retained successful result; I did not run builds.
