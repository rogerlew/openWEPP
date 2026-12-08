# QA/evidence review — prefrozen fractional/thin-snow feasibility

Reviewer: `/root/joint_qa`, independent of the science adviser and diagnostic
implementer. Scope: cost-protocol reproducibility, custody, coverage/counting,
and truthfulness of the isolated-diagnostic claims. The correctness reviewer
owns physical equation/model selection.

Evidence class: **Static.** Inspected `package.md`, `science-selection.txt`,
`cost-mechanics.txt`, retained primary-source manifest, and reviewer-owned
reconstruction source/results. No timing, frozen campaign, diagnostic binary,
or result-bearing source has been accepted or executed.

## Findings

### High — no freezeable, count-resolved timing protocol exists yet

`package.md:129-134` declares five timing batches and a completed 86,400-s
transition-day normalizer, while `cost-mechanics.txt:164-182` leaves the
iteration count as `N` and specifies GNU `time`. The authorized protocol instead
requires five processes of 32 completed diagnostic days, Python `rusage` child
CPU plus separately reported internal wall, and a 2,500-us CPU transition-day
ceiling (not the representative 500-us mean). None of those exact process/day
counts, the Python driver/fields, warmup placement, or per-day state-reset and
completion conditions are frozen in a protocol artifact.

Before timing, freeze a machine-readable protocol that fixes: five independent
processes; exactly 32 successful 86,400-s transition days each; one excluded
warmup; zero partial/failed/rejected-day contribution to the denominator;
Python `resource.getrusage` user+system child CPU; internal monotonic loop wall;
launch-inclusive wall; RSS; per-day accepted/rejected/carrier counters; source,
input, toolchain, command and binary identities. Preserve the first failure.
The reporting rule must say that only CPU/32 is compared to 2,500 us; the
500/550-us representative comparison is descriptive only.

### High — proposed immutable-input shape cannot demonstrate the declared
coverage

`cost-mechanics.txt:89-112` allows exactly two input records
(`zero_store_control` and one `thin_cover_transition`) but requires four fixed
mathematical cases, while `science-selection.txt:24` additionally requires
cold-snow/warm-litter, cooling/refreeze/warming, vanishing/repeated
cancellation, two unequal-temperature remaps, bad-air-initialization poison,
and residual-heat-after-melt coverage. A single just-above/below-collapse
transition record cannot credibly encode and report that matrix without an
explicit scenario/timeline schema. This is a test-quality and provenance gap,
not an invitation to reduce coverage.

Freeze named, hashable input records (or one strict input file with named
scenario IDs) for every declared case, including the discriminating prior
zero-store replay and both sides of the collapse boundary. Require the stable
output to identify scenario ID, input fingerprint, completed seconds, and
separate snow/litter/soil mass, phase, enthalpy, cover/history, and source
consumption residuals. The timing fixture must identify which of those cases is
the transition day; correctness cases must not silently become timing inputs.

### Medium — custody design needs explicit exclusion of generated Python cache

The package currently contains
`artifacts/__pycache__/independent_reconstruction.cpython-312.pyc`. It is a
generated interpreter cache, not reproducible scientific evidence. Do not add
it to the frozen source/input/binary custody set; either leave it untracked or
remove it under normal generated-cache hygiene. Retain the source and results
instead (their current SHA-256 values are `9b0d…880c` and `5d93…0614`).

## Positive checks

- The selected scope truthfully labels prescribed heat/no canopy and omitted
  finite-depth optics, vapor history, resolved transport, and full chronology
  as diagnostic-only limitations. It makes no complete-model, OFE-day, or
  production claim.
- The transition-day comparison is correctly distinguished in package prose
  from the representative 500-us CPU mean. The error is only that the exact
  executable protocol has not yet frozen this distinction.
- The correctness reviewer’s rejection of the initial 4/5-test checkpoints is
  appropriate; those tests are not acceptance evidence.

## Verdict

**HOLD for source/protocol freeze and timing.** The bounded std-only diagnostic
is an appropriate cost-first necessary-component screen once the two High
findings are resolved and same-reviewer verified. No result-bearing campaign
should run beforehand. This finding does not alter the prior negative cost
study or authorize a scientific/production model.

## Focused timing-protocol/runner fix verification

Evidence class: **Static.** Inspected prospective `timing-protocol.json` and
`artifacts/run_timing.py`; neither has executed and no binary/custody record is
accepted yet.

### Verified

The zero-warmup alternative is valid: each of five sequential processes runs
exactly 32 initialized diagnostic days, and launch/initialization CPU is
intentionally included in the same 32-day denominator. The protocol correctly
uses `RUSAGE_CHILDREN` user+system CPU, preserves internal and launch-inclusive
wall separately, freezes the 2,500-us transition CPU decision, and prohibits a
representative-mean decision from this one case. The runner verifies frozen
file hashes before/between/after processes, retains raw stdout/stderr before
raising process failure, and checks reported day count and 86,400 simulated
seconds.

### High — `artifacts/run_timing.py`: RSS and adaptive counters are not yet
measurement-grade

`ru_maxrss` from `RUSAGE_CHILDREN` is a high-water mark over children already
reaped by the driver, not an incremental value for the just-finished process.
The runner labels it `cumulative_children_peak_rss_kib`, but the protocol does
not freeze that semantics or a valid RSS decision/reporting rule. In addition,
the runner merely token-parses `accepted`, `rejected`, and `carrier`; it neither
requires them nor validates they are nonnegative integers, and its summary
omits them. A malformed binary can therefore produce timing PASS evidence
without the protocol-required controller/counter evidence.

Before execution, require exact named fields for internal wall and all three
counters, validate their integer/nonnegative domains, retain raw and per-day
normalized totals in each measurement and the summary, and explicitly report
RSS as either a process-scoped measurement or a *cumulative batch high-water*
(never a per-process sample). State how that value relates to the retained RSS
target. Keep the pending scenario/input-matrix finding above open until its
repair is independently checked.

## Focused verdict

**HOLD.** The count/CPU/wall mechanics are now sufficient in principle, but
counter/RSS semantics and the full named input matrix still prevent protocol
freeze or timing.

## Same-reviewer prefrozen source/protocol verification

Evidence class: **Static** source/matrix/runner/protocol comparison, plus
supplied focused validation. `focused-1` reports nine diagnostic tests passing;
`diagnostic-check.stdout` is a one-day functional output check, explicitly not
a timing sample or campaign evidence.

### Fix verification

- **Resolved:** `timing-protocol.json` freezes five sequential processes, 32
  completed 86,400-s days per process, zero warmup, startup-inclusive child
  CPU, and separate internal/process wall. The transition CPU ceiling remains
  2,500 us; representative CPU/wall figures are report-only.
- **Resolved:** `run_timing.py` requires and validates the three adaptive
  counters as nonnegative integers, requires positive accepts,
  `carrier == 3*(accepted + rejected)`, and requires each total to divide by
  32. It retains raw/per-day counters in measurements and summary. RSS is now
  explicitly a cumulative child high-water/batch maximum and is expressly not
  qualified against the full-model RSS target.
- **Resolved:** `scenario-matrix.json` maps nine named source tests, with
  units and diagnostic-only provenance, to the hard-coded source. Static
  comparison found no factual drift: the declared transition-day initial state,
  two forcing/source intervals, density `100`, `N=20`, finite dry-soil
  receiver, source donor `ci=2106`, representation threshold sides
  `0.999/1.001`, partial immediate-melt values, and the 1..1024 zero-store
  refinement sequence agree with `thin_snow_coupled_diagnostic.rs`.
- **Resolved:** reviewer scripts avoid generated bytecode; no `__pycache__`
  remains in the package artifact tree.

## Freeze-condition verification

**Resolved:** `experiment-custody.json` now binds 12 exact file identities:
source, compiled binary, scenario matrix, timing protocol, runner, toolchain,
host, primary-source manifest, and the `tools/dev`/canonical Nix inputs. Static
SHA-256 recomputation matches every listed value. Its build and timing commands
use the corrected `tools/dev/nix-toolchain` path; the earlier preparation-path
failure preceded custody creation and no measurement occurred. The runner hashes
this complete list before, between, and after processes.

## Prefreeze verdict

**APPROVED FOR FREEZE.** The source/protocol/custody cut has meaningful
isolated-component coverage and truthful
limits, but it remains diagnostic-only: no complete-model, representative
OFE-day, or production claim is authorized. Timing evidence and same-reviewer
post-run verification remain required.

## Controller correction and regenerated-custody verification

Evidence class: **Static + Ran (supplied, inspected).** The supplied
`controller-fixed` focused command reports 9/9 tests PASS; no timing directory
or timing result exists.

### Verified

- The matrix now accurately calls the phase-test operands target enthalpies;
  its freezing fixture separately states initial enthalpy and the actual
  `-133440 J m^-2` change. This is a label correction, not a changed fixture or
  scientific result.
- The fixed source acceptance controller compares the specified phase masses,
  snow/litter/soil enthalpies, external/source cumulative mass and enthalpy,
  persistent fraction, `Wmax`, and cumulative covered heat. The protocol
  carries the corresponding operand list and tolerances, including the
  dimensionally stated `K*mass_abs` fraction tolerance.
- Negative/nonfinite source-rate and geometry/heat guards are reflected in
  both source tests and the scenario matrix. The source’s dormant zero-rate
  temperature guard is likewise represented.
- Regenerated custody pins the revised source, binary, scenario matrix, and
  protocol while retaining the same 12-file coverage and unchanged 5×32
  timing budget. Static hashes in the custody record agree with this review
  cut.

## Updated freeze verdict

**APPROVED FOR FREEZE, reaffirmed.** The correction was completed before any
measurement and preserves the diagnostic-only scope. Same-reviewer review of
the five-process timing evidence remains required before any cost disposition.

## Same-reviewer final timing evidence verification

Evidence class: **Ran (supplied, independently inspected).** I inspected all
five raw stdout/stderr and measurement records, timing summary, driver logs,
and recomputed the frozen custody hashes. I did not rerun the campaign.

### Findings

No QA/evidence defect found in the frozen timing execution. All five processes
exit zero and each reports exactly 32 completed 86,400-s diagnostic days. The
raw child CPU deltas divided by 32 reproduce every recorded per-day CPU value;
the median is **79,652.59375 us**. Internal wall is separately measured, with
median **79,629.36928125 us** per day; launch-inclusive process wall remains
separate in every measurement record.

All processes have identical normalized non-clock output. Their raw stdout
differs only in the expected `internal_wall_ns` field. Each has 2,096,384
accepted and 2,081,216 rejected trials, with 12,532,800 carrier evaluations:
exactly `3 * (accepted + rejected)` and divisible by 32. The summary retains
raw and per-day counts, the cumulative-child RSS high-water (20,296 KiB), and
its explicitly non-representative RSS qualification.

Static recomputation verifies all 12 frozen custody hashes after timing. The
median launch-inclusive CPU is **31.861×** the frozen 2,500-us transition
ceiling, so `MISSES_TRANSITION_CEILING` is the correct necessary-component
cost classification.

## Final QA verdict

**COMPLETE — negative isolated component cost study accepted.** The frozen
transition diagnostic decisively misses its 2,500-us CPU ceiling. This result
does **not** compare speedup with the prior approximately-89-ms different
fixture, establish representative 500/550-us multi-OFE performance, qualify a
completed OFE day/full model/RSS target, or authorize canonical science,
production, or default activation. The scientific composition remains subject
to the independent correctness review and its stated limits.
