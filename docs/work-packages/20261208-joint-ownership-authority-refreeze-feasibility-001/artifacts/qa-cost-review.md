# QA/evidence review — v3 refreeze payload-elision cost probe

Reviewer: `/root/joint_qa`, independent of the candidate author and scientific adviser.

Scope: QA/evidence, custody, timing metric labels, and gate posture for the retained v3 diagnostic experiment only. This review does not assess the pending canonical authority amendments or repeat the correctness reviewer’s independent state/ledger/LTE reconstruction.

Evidence class: **Static**. Inspected `package.md`; v3 frozen protocol, source manifest, probe/harness, raw correctness/timing payloads, per-process measurement sidecars, timing summary, host metadata, retained candidate patch, and current Git state. No commands were executed that mutate source, artifacts, or configuration.

## Findings

No blocking QA/evidence finding for the bounded v3 negative experiment.

Low — `artifacts/refreeze-payload-elision-v3/source-manifest.json` is a `sha256sum` text manifest, not JSON. It is valid as a hash manifest (and its SHA-256 matches the frozen protocol), but the extension caused a JSON parser failure and obscures its role. Rename on the next evidence revision or document the intentional non-JSON format adjacent to its link; do not claim it is machine-readable JSON.

Low — The frozen protocol records the corrected v3 harness only as a SHA-256, whereas the text manifest records the earlier harness path. The retained `probes/run_refreeze_payload_pairs_v3.py` matches the protocol hash, so the campaign is reconstructable now, but the protocol should name the exact harness path and candidate-patch path in its next revision. This is a custody/ergonomics improvement, not a defect in the reported v3 result.

## Evidence checked

- `FROZEN_PROTOCOL.json` hashes match the retained baseline binary, candidate binary, source manifest, v3 harness, retained candidate patch, and interval reconstructor as claimed. The package base is the current `HEAD` (`e683bea450a268e48f74c139f8aaf021dbb438bd`); production files are restored rather than carrying the diagnostic patch.
- Five timing pairs alternate baseline/candidate order. Every pair exits zero and has the same non-clock SHA-256. The separate correctness baseline/candidate outputs and their per-process sidecars precede the five retained timing pairs in the stated protocol.
- The reported control API-wall medians reproduce from the raw in-process `control_ns` values: baseline 87.972025 ms and candidate 87.700027 ms. These are correctly kept separate from combined process child CPU: 89.822 ms baseline and 89.876 ms candidate. The latter includes event, control, guard, process startup/output work, and is therefore correctly not attributed to the control alone.
- The per-process `parent_launch_wall_ns` and `child_maxrss_kib` are retained but are not substituted for API-wall or primitive RSS. The package expressly labels the host/governor capture as post-measurement and makes no isolated RSS or deployability claim.
- The synthetic single-call probe is not a completed OFE-day or representative 10+ OFE workload. The package preserves the recorded deployable targets and explicitly states that this negative experiment establishes neither target recovery nor production readiness.

## Non-blocking debt/follow-ups

- Artifacts and candidate patch are presently untracked local files. Durable commit/publication custody remains required before package closure, as the package and correctness review already state.
- Current workspace evidence is a successful `cargo nextest list --workspace` compilation/listing only. Final canonical/source work still needs the applicable `fmt`, `clippy -D warnings`, test, deny, authority, and full-regression gates selected under the testing strategy; this experiment alone does not discharge them.
- Remove or clearly quarantine the zero-byte `*.state-reconstruction.json` files. They are not supporting evidence; the correctness review appropriately relies on its own reconstruction instead.

## QA pass statement

**PASS for the bounded v3 diagnostic negative experiment.** The evidence supports only: exact observed non-clock equality on the frozen synthetic cases and no material cost improvement under the separately labelled metrics. Overall package acceptance remains open pending canonical authority completion, final validation, both reviewers’ review of that changed scope, and durable custody.
