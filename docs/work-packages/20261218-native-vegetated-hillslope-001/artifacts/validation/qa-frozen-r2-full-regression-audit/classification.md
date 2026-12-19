# Independent QA classification: frozen r2 full regression

Static evidence review only; no test was rerun.

## Preserved inputs

- `frozen-r2.stderr` SHA-256: `9e0fc88bbfff969a4f90e895b60b8a603c69afc93300e1a431ad241316361fb2`
- `junit.xml` SHA-256: `0e08fb955738187ea39455c4fafbd4980d0e31c89003fdd1e56b2523454cc0db`
- JUnit declares 3,133 tests, 103 failures, and zero errors.

## Classification

| Classification | Count | Evidence |
| --- | ---: | --- |
| Demonstrated ENOSPC | 99 | Each failure's recorded panic contains `Os { code: 28, kind: StorageFull, message: "No space left on device" }` (including the late D8 checkpoint/retry test). |
| SUN_LEN environment limit | 1 | `paths_symlinks_and_special_entries_fail_closed` fails while binding a Unix socket: `path must be shorter than SUN_LEN`. |
| Known receipt-precedence regression | 1 | `supplied_native_v3_requires_retained_management_receipt_before_growth` fails its asserted retained-management receipt error precedence. |
| Known DirectDayFrame-size regression | 1 | `r7b_constructor_type_size_layout_is_bounded`: observed `DirectDayFrame=15664`, exceeding the existing 15,600-byte limit. |
| Unresolved | 1 | `supplied_v2_subprocess_abort_preserves_prefix_and_resumes_without_replay` panics at `supplied_native_runfile.rs:3046` on missing `checkpoint-ready receipt`. No ENOSPC/SUN_LEN condition appears in that test block; its child-abort subtest passed. |

The checkpoint-ready failure is deliberately not attributed to ENOSPC: the independent evidence above identifies an absent receipt after a successful child-abort subtest, while the distinct D8 restart test has an explicit ENOSPC write-stage failure and is in the 99 ENOSPC count.

## Required reruns

After the two known source corrections, rerun these focused filters in a short-target-path, space-available environment:

1. `paths_symlinks_and_special_entries_fail_closed` (SUN_LEN-safe target/temp path).
2. `supplied_native_v3_requires_retained_management_receipt_before_growth`.
3. `r7b_constructor_type_size_layout_is_bounded`.
4. `supplied_v2_subprocess_abort_preserves_prefix_and_resumes_without_replay` (unresolved checkpoint-ready absence).
5. `frozen_d8_checkpoint_resume_completes_actual96_and_rejects_replay` and `frozen_may_v2_direct_renderer_reader_and_retry_are_exact` after clearing ENOSPC, because the former demonstrably stopped in a publication-stage write and restart/fault coverage is required.

Then rerun the exact full correctness-with-fixture profile; this failed run is not package qualification evidence.
