Reviewer: `/root/native_qa`.

Original findings message:

> QA findings on frozen hashes (Ran): 1 HIGH sidecar malformed/missing required `sinks` takes general KeyError path => CLI exit 1 `FAIL: 'sinks'`, contrary to requirement missing/mismatched sidecar must make enhanced rain audit unavailable (exit 2); evidence parsing/subsequent sidecar shape access needs consistently mapped to AuditUnavailable. 2 MEDIUM checker accepts unknown fields in versioned accepted-piece sidecar (top and entry): CLI exited 0 with `unexpected` / `unexpected_entry`; not fail-closed/additionalProperties strict. Selfcheck PASS otherwise, including actual CLI missing-evidence exit2. Targeted control files in /tmp/native-qa-sidecar.3taXBy, no repo edits. Need fixes then I'll reverify.

Same-reviewer verification message:

> Same-reviewer verification PASS. Fixed checker hashes: reconstruct.py d3471a81a8e7ab0cd906c20c55b7a7d50e69fc4247417a3ff41d14e53539b678; selfcheck 1eefe5236e28bd4aeddecef2843c3c285378358e8271537fe4663ee196c5d70a. Ran selfcheck succeeds, including actual subprocess CLI exit 2 for missing sidecar, unknown top/entry/hour fields, null sinks, boolean count; strict schema/domain validation makes these AuditUnavailable. Prior HIGH/MEDIUM resolved; no remaining QA findings in assigned checker/sidecar scope. No model output or simulation was assessed.

Final response:

Findings (resolved)

- HIGH — `reconstruct.py`: malformed/missing sidecar fields previously exited `1` instead of audit-unavailable `2`.
- MEDIUM — `reconstruct.py`: unknown sidecar fields were previously accepted.

Same-reviewer verification: both are fixed. Strict sidecar shape/type/domain validation now maps malformed, missing, null, unknown, and boolean-count cases to `AUDIT UNAVAILABLE` exit `2`.

Non-blocking debt/follow-ups

- No actual native sink or simulation output exists; this validates manufactured accounting/evidence controls only.

QA pass: ran `reconstruct_selfcheck.py` successfully, including subprocess CLI controls. Source HEAD `e4418297529203a1ac7443085ef63ce5b4c5830f`; verification interval `2026-12-16T01:15:29Z–01:17:22Z`. Final hashes: `reconstruct.py` `d3471a81…e53539b678`; `reconstruct_selfcheck.py` `1eefe523…196c5d70a`.
