# Temporary cold-optics frontier probe — pre-execution protocol

Status: `PENDING independent root review`; no production Rust source was modified, built, or run by this diagnostic preparation.

## Purpose and bound

The ordinary full-May input (`full-may-control-v2.json`, SHA-256 `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`) reached GenericCold and failed at the generic optical-response conversion before output publication.  The ready patch records the first underlying `ColdRawOpticsError` and the immutable `ColdThermalPrepared::evaluate` operands; it also records the support start and the RK stage coordinate at the point the unchanged outer error is returned.

It does not alter arithmetic, predicates, tolerances, inputs, schemas, selectors, public interfaces, or a successful path.  `inspect_err` logs only the already-rejected `from_longwave` result, then `?` returns exactly that same error.  The solver match re-returns its received `Error` unchanged after error-only context logging.  This is temporary diagnostic instrumentation, not shippable behavior or an authority amendment.

## Exact source custody

Recorded source commit: `5b8a2c20af732f9cd0f3b49695cf6bce4fe7e587` (the release-binary source identity). At preparation, `HEAD` was that same commit and both target files had no worktree diff.  Baseline SHA-256 values are in `source-custody.sha256`.

The accepted old binary remains immutable: SHA-256 `b595d9a57615c308971b055ee0ad48535b71e5498debaedae44d52e356a4d10c`. It cannot expose this source-only probe and must not be relabeled as diagnostic evidence.

## Approved-on-review execution sequence

1. Confirm the two source hashes exactly match `source-custody.sha256` and that the target source paths remain clean. If either differs, stop; do not apply this patch onto drifted source.
2. Capture exact original bytes to a durable package-local custody directory before source application, then apply `temporary-cold-optics-probe.patch` with `git apply --check` followed by `git apply`. Keep the source diff unstaged and uncommitted.
3. Independently inspect the resulting diff against this patch. Build only the explicitly selected CLI target in the owner-controlled Cargo lease; record build command, binary path, SHA-256, and target source hashes.
4. Run exactly the unchanged recorded invocation semantics from `native-b-full-may-preimplementation-r2/execution.json`, but only in the fresh `native-b-full-may-frontier-r1/run/` directory: copy byte-identical `case.run` and `full-may-control-v2.json` there and direct output to that fresh directory's `output/`. Record the copied-file hashes and actual paths; do not write into the immutable r2 evidence directory. Redirect stdout/stderr to the new diagnostic result directory. Preserve the first stderr occurrence of both `NG-DIAG-COLD-OPTICS` and `NG-DIAG-COLD-OPTICS-CONTEXT`, the original terminal `NG-E-003` error, exit code, elapsed time, and proof of no output files.
5. Before any subsequent source activity, restore each target only from its captured exact bytes; hash each restored file and require equality with `source-custody.sha256`. Then prove `git diff --quiet -- <two target paths>`. Retain the capture, patch, command, logs, and restored-hash evidence under this directory.

No second run, correction, phase inference, or production change is authorized by this protocol. A missing raw error line means the failure was outside `ColdThermalPrepared::evaluate`; retain that result as such and do not infer a rejected optical domain.

## Expected diagnostic records

The first line identifies the actual typed rejection, e.g. `cold raw optical domain: snow temperature`, followed by the values (binary64 formatted):

```text
NG-DIAG-COLD-OPTICS rejection error=...; covered_mass_kg_m2=...; cover_fraction=...; snow_temperature_k=...; litter_temperature_k=...; lw_down_w_m2=...
NG-DIAG-COLD-OPTICS-CONTEXT error=generic cold optical response; interval_start_time_s=...; stage_fraction=...; stage_time_s=...
```

`stage_time_s = interval.start_time_s + stage_fraction * interval.duration_s`; `stage_fraction` is the existing `Clock::stage` normalized coordinate. These are report-only derived context, not a new clock or a solver input.
