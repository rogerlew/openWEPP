# May final review responses

## /root/may_review

Static + Ran final-cut verification.

Findings:

- No new findings.
- All 17 entries in `artifacts/may/source.sha256` match the live source.
- Validator split is behavior-preserving; the full frame, day, WB/PT witnesses, and all 24 frozen forcing rows remain exact-bound.
- BEI and critical impact-map bindings correctly include `may_point.txt`.
- Revision 29 clarification matches implementation and does not promote the embedded comparison data into physics inputs.

Ran against `artifacts/may/arrival.json`:

- 770 accepted steps.
- Water residual: `0`.
- Whole energy residual: approximately `2.96e-8 J/m²`.
- Maximum hourly energy residual: `4.623e-8 J/m²`.
- Paired-face residual: `0`.
- Cover fraction and history reconstruct exactly.
- All five actual hydraulic poststates equal their thermal poststates.
- `arrival.json` is byte-identical to `/tmp/owp-rme/first.json`.

No builds or Rust tests run per assignment. Final correctness/authority approval; no blocker.

## /root/may_qa

## Findings

- No remaining blocking QA finding in the finalized May-prefix scope.
- **Non-blocking debt — `rme_plant_free.rs:1128`:** the new publication test uses a PID-derived temporary directory; a prior interrupted test can leave that path behind. A unique tempdir helper would improve retry ergonomics.

## Ran evidence

- `source.sha256` verifies cleanly against the final reviewed source set.
- Re-ran corrected `audit.py` on `arrival.json`: zero water residual; heat residual `2.9594961148404764e-08 J/m²`; seven mutations rejected.
- Inspected `may.log`: linked caller, CLI, worker, EIO rollback/no output, retry, duplicate-publication preservation, source/selector tamper negatives all passed.
- Inspected `lint.log`: workspace clippy with `-D warnings` passed.
- Inspected `focused.log`: 10/10 relevant tests passed, including the new selector publication/negative test.
- The automated test verifies invalid forcing yields no outputs; successful selector execution emits only the prefix JSON plus manifest, sets `completed_day=false`, `end_s=18000`, and has no native daily result.
- The retained NOAA extrema replay remains matched as previously reported.

## Remaining evidence

Full-profile and June gate evidence is not present in the reviewed May final artifact set; per parent direction, it remains for parent recording and is not represented as complete here.

QA pass for the finalized May runner authentication, prefix publication, negative controls, artifact audit, and lint/test evidence.
