# Temporary cold-optics frontier probe primary review R1

Static review only. I did not apply the patch, build, run, or edit production source. Reviewed baseline commit `5b8a2c20af732f9cd0f3b49695cf6bce4fe7e587`, input SHA-256 `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`, baseline `solver.rs` SHA-256 `984ae3686cd1670bd66a76f07cb0f53d5dc6f0a3e79764563104d2da27eff34f`, baseline `raw_optics.rs` SHA-256 `8da4955a9e4f1630dae916b71d112c18607bdd59fb4423e22bcb7c2ec16d5306`, the protocol, and `temporary-cold-optics-probe.patch`.

## Findings

No blocking correctness finding was found in this error-only diagnostic.

## Verified diagnostic behavior

- In `ColdThermalPrepared::evaluate`, `inspect_err` observes only an already-failed `ColdThermalForcing::from_longwave` result. The following `?` propagates that same `ColdRawOpticsError`; success executes the same subsequent interpolation arithmetic without logging or altered operands.
- The raw diagnostic line prints the exact rejected inputs passed to `from_longwave`: covered mass, the immutable prepared cover fraction, snow temperature, litter temperature, and prepared downward longwave. Formatting to 17-digit scientific notation is report-only and sufficient to round-trip finite binary64 values.
- In `Clock::stage`, the match returns successful radiation operands unchanged. On error it prints context only for `Optics::GenericCold` and returns the received outer `Error` unchanged. It adds no retry, normalization, fallback, replacement error, guard bypass, or state mutation.
- `stage_fraction` is the existing normalized RK coordinate `x`. The reported `stage_time_s = interval.start_time_s + x * interval.duration_s` uses the immutable interval operands and does not enter solver state or control flow.
- The patch changes neither numerical constants/equations nor public types, serialization, error enums/messages, selectors, schemas, publication, or successful-path behavior. Its only externally observable change is diagnostic stderr on the known error path.
- Current target files are clean and match the recorded baseline hashes; `git apply --check` succeeds on this exact cut. The prior uninstrumented run already establishes exit 1 with the unchanged outer `NG-E-003 generic cold optical response` and no output files.

## Execution and custody limits

The protocol correctly requires package-local capture of exact original bytes before application, an unstaged/uncommitted patch, a single explicitly selected CLI build and same-input invocation, retention of both diagnostic lines plus the original terminal error/no-output proof, and immediate restoration from captured bytes with hash and clean-diff verification. A missing raw line must be reported as failure outside the probed conversion rather than interpreted as an optical-domain result.

The resulting values are diagnostic evidence only. They cannot qualify a trajectory, authorize a physics/domain/guard change, select a correction, or support a second run under this approval.

## Verdict

**PASS — approve exactly one diagnostic build/run under the written custody protocol, followed by mandatory exact source restoration.** Approval is limited to the unchanged 9a77 input and baseline 5b source with this exact patch. No production adoption or scientific acceptance is implied.

### Run-directory clarification

“Same-input invocation” does not require writing into the immutable `native-b-full-may-preimplementation-r2` evidence directory. The approved diagnostic must use a fresh package-local run/output directory containing byte-identical `case.run` and 9a77 input, while retaining the same CLI arguments' semantics and policy. Record the copied-file hashes and actual fresh paths in execution metadata. The original r2 logs, input copy, and empty-output evidence must remain untouched. This path substitution changes no model input or runtime behavior and is required to preserve prior evidence custody.

## Post-execution diagnostic verification

Inspected retained evidence only; I did not rerun the build or diagnostic.

### Findings

No blocker or false operand remains in the final diagnostic record. The earlier hand-transcribed `229` longwave value is not present in the accepted execution metadata; the final record correctly reproduces raw stderr's binary64 value as `229.9 W m^-2`. No rerun was used to make that metadata correction.

### Verified result and custody

- Exactly one fresh diagnostic invocation is recorded, exit 1, from `2026-12-17T13:12:04.532821602Z` through `13:12:09.773112440Z`. The fresh `case.run` SHA-256 `a2ebbbd73023d27fd8251c2056cd70439d799a0a818b80775fc82961ed78eaa0` and input SHA-256 `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75` exactly match the immutable preimplementation-r2 inputs. The original evidence directory was not used as the output target.
- The diagnostic binary SHA-256 is `d1321e1f6e9ee004433b70c4d1a93e9073d09e4ec6f85930ceae2054f0df7af8`. Build exit is zero; run exit is one; stdout and output inventories are empty. The terminal typed failure remains the original `NG-E-003 generic cold optical response` wrapped by CLIHILL-E-021.
- Raw stderr identifies the first rejected optical domain as `snow temperature` with covered mass `9.89067292231221629 kg m^-2`, cover fraction `0.00474607741132704319`, snow temperature `273.15003274246709 K`, litter temperature `280.700839781959701 K`, and downward longwave `229.900000000000006 W m^-2` (`229.9` in the execution JSON).
- Context is interval start `61200 s`, normalized RK stage coordinate `0.4693603515625`, and derived stage time `62044.8486328125 s`; the arithmetic identity `61200 + 0.4693603515625*1800` is exact at the recorded values.
- The instrumented hashes differ as expected during the diagnostic. Captured original files match the baseline custody hashes, restoration logs pass, current target hashes are again `984ae3686cd1670bd66a76f07cb0f53d5dc6f0a3e79764563104d2da27eff34f` and `8da4955a9e4f1630dae916b71d112c18607bdd59fb4423e22bcb7c2ec16d5306`, and the two target paths have a clean diff.

### Final diagnostic disposition

**PASS — the one-run diagnostic faithfully localizes the unchanged failure to the cold raw-optics snow-temperature domain at the recorded intermediate RK stage.** It does not establish phase onset, a terminal state, phase-transition timing, support for temperatures above the existing domain, or any appropriate correction. It supplies diagnostic operands only; production source is restored and no further run is authorized by this review.
