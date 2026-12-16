Static source clarification — **no useful canonical per-hour piece bound exists**

Review interval: `2026-12-16T01:07:13Z`–`2026-12-16T01:08:24Z`
No edits or runtime execution.

Evidence:

- `event_resolved_elementary_with_trace` initializes `piece_count=0` for each call: `native_ground.rs:3880-3890`.
- The 64-piece guard applies only within that call: `native_ground.rs:3923-3925`.
- Each accepted outer proposal executes two independent fine-half calls, each with a fresh counter: `native_ground.rs:4356-4408`.
- The outer hourly loop has no accepted-proposal counter or cap: `native_ground.rs:5391-5419,5680-5715`.
- The 64 rejection counter resets after every accepted proposal: `native_ground.rs:5680`.
- The only general progress floor is `h >= 1e-9 s`; combining that with 3600 seconds and two 64-piece fine calls yields a theoretical envelope on the order of `4.6e14` pieces. That is not a useful arithmetic audit bound.
- `accepted_steps` is initialized to one for each elementary accepted piece, added through receipt composition, and accumulated into the accepted hourly receipt: `native_ground.rs:3744,3804,5641-5642,5712`.

## Evidence-sidecar assessment

The proposed supplementary audit evidence is appropriate and does not require a physics or public-sink schema change.

Requirements:

- Record the actual final hourly `NativeGroundReceipt.accepted_steps` for each of the 24 intervals.
- Use a versioned evidence-only schema bound to source commit, exact sink SHA-256, run/lane/day identity, hour ordinal, and interval ID.
- Generate it from the successfully accepted hourly receipt; rejected coarse/fine proposals must not contribute.
- Keep it outside `NativeDailySinkV1`, outside the day commit-marker semantics, and outside runtime admission.
- Derive the rain receipt-to-ledger ULP allowance from this actual count with the documented division, multiplication, and receipt-addition operation count.
- Require exact zero ledger M/H for zero rain.
- Retain the existing `1e-6 J m^-2` vapor diagnostic bound.
- Missing, mismatched, or unbound sidecar evidence must make this enhanced independent rain audit unavailable, not alter or invalidate model physics by itself.

`accepted_steps` is sufficient for a conservative operation-count bound: it counts accepted elementary receipt leaves, and the accepted receipt composition adds those leaves without including rejected proposals. No per-hour “64” assumption is valid.
