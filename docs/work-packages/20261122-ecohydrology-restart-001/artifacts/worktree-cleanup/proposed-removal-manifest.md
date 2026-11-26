# Proposed removal manifest — pending capture and review

This is a proposal only. No path in this document is authorized for removal
until the fresh capture's completed journals and restore proofs pass, a reviewer
approves the exact manifest, and the mutation operator repeats root-capable
process/lock and identity checks.

| Disposition | Exact scope | Conditions before mutation |
| --- | --- | --- |
| Retain | `/workdir/openWEPP`, including shared `.git` and `target` | Active cwd/shared Git and current source custody. Service bindings have moved to reset. |
| Retain | `/workdir/openWEPP-ecohydrology-reset` | Active reset writer. |
| Conditional candidate | `/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor` | Historical receipts bind a materialized-LFS source/backup, not yet an identified live consumer. Completed exact archive/restore and fresh no-user/no-lock/no-live-path-obligation checks permit retirement. |
| Conditional candidate | `/workdir/openWEPP-ecohydrology-restart` | Completed archive/restore proof of its complete tree and `.git` pointer; `target` is absent at current stat; fresh no-user/no-lock/no-reference checks; reviewer acceptance. |

The initial direction described 19 missing registrations. Fresh `git worktree
list --porcelain` shows **20**: the three `openwepp-v61-*` registrations are
included. Their exact current mapping is below. The final operator must restat
each listed administrative-directory device/inode/size/mtime before mutation.

| Absent worktree path | `.git/worktrees` admin | Current admin identity (`dev:inode:size:mtime`) |
| --- | --- | --- |
| `/tmp/openwepp-A-source04-reconstruct-3pE593/source` | `source` | `fc02:12476258:4096:1790657103` |
| `/tmp/openwepp-A-source04-reconstruct-emUn88qF/source` | `source1` | `fc02:12476260:4096:1790657103` |
| `/tmp/openwepp-c4-rust-review-4E1lHo` | `openwepp-c4-rust-review-4E1lHo` | `fc02:788000:4096:1790657103` |
| `/tmp/openwepp-c4-rust-review-QTe2Wr` | `openwepp-c4-rust-review-QTe2Wr` | `fc02:788001:4096:1790657103` |
| `/tmp/openwepp-child4-comparator-3ea08d81d-1787186203` | `openwepp-child4-comparator-3ea08d81d-1787186203` | `fc02:1576230:4096:1790657103` |
| `/tmp/openwepp-controlled-mechanisms-Hb6uS2/F` | `F` | `fc02:12476233:4096:1790657103` |
| `/tmp/openwepp-controlled-mechanisms-Hb6uS2/R` | `R` | `fc02:12476246:4096:1790657103` |
| `/tmp/openwepp-hotpath-jacobian-jmvOZh/A` | `A` | `fc02:12476290:4096:1790657103` |
| `/tmp/openwepp-hotpath-jacobian-jmvOZh/J` | `J1` | `fc02:12476301:4096:1790657103` |
| `/tmp/openwepp-native-physical-obs` | `openwepp-native-physical-obs` | `fc02:12476293:4096:1790657103` |
| `/tmp/openwepp-residual-jacobian-FC2T1v/J` | `J` | `fc02:12476278:4096:1790657103` |
| `/tmp/openwepp-stage3-support-representation-Q0so8k` | `openwepp-stage3-support-representation-Q0so8k` | `fc02:12476267:4096:1790657103` |
| `/tmp/openwepp-v10-cap-eval.gqCnWL` | `openwepp-v10-cap-eval.gqCnWL` | `fc02:788204:4096:1790657103` |
| `/tmp/openwepp-v31-on-head` | `openwepp-v31-on-head` | `fc02:12476174:4096:1790657103` |
| `/tmp/openwepp-v31-patch-replay` | `openwepp-v31-patch-replay` | `fc02:12476183:4096:1790657103` |
| `/tmp/openwepp-v31-patch-replay2` | `openwepp-v31-patch-replay2` | `fc02:12476185:4096:1790657103` |
| `/tmp/openwepp-v31-replay` | `openwepp-v31-replay` | `fc02:12476166:4096:1790657103` |
| `/tmp/openwepp-v61-candidate-cut` | `openwepp-v61-candidate-cut` | `fc02:12476210:4096:1790657103` |
| `/tmp/openwepp-v61-replay` | `openwepp-v61-replay` | `fc02:12476201:4096:1790657103` |
| `/tmp/openwepp-v61-reverse-cleanup` | `openwepp-v61-reverse-cleanup` | `fc02:12476221:4096:1790657103` |
