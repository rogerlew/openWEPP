# Proposed revision49: retired-event V4 checkpoint custody

Static proposal from `/root/cold_support_design`, adopted for independent
review by root. Not yet canonical or production permission. The current source
is frozen for R6 full validation; canonical transcription and gates follow that
freeze. No solver, forcing, tolerance or current-state representation changes.

For a committed V4 day, schema `openwepp.supplied-native-v2-restart`, wrapper
version2 retains every existing version1 custody field and appends exactly:
`v4_basis:BasisV4`, `common_node:CommonNodeStateV4`,
`event_clock_ids:[ClockIdentity;1..48]`, `clock_cursor:u64`.
Use explicit closed version-specific DTOs; dispatch by schema/version before
full deserialization, reject unknown versions/fields and require canonical
reserialization equality. Version1 remains byte-for-byte unchanged for a
committed non-V4 day. The inner consumer-checkpoint version does not change.

`common_node` is immutable historical evidence: the terminal state of the
last chronological common-node epoch in the committed day, at canonical S=0
retirement and before its bare remainder. It is neither a live joint owner
nor the midnight initialization state. Current simulation state remains
exclusively the canonical consumer checkpoint. Do not compare historical H
with midnight litter H or replay/install this event as present state.

`v4_basis` equals the committed day's common-node basis and every common-clock
basis. `event_clock_ids` are exactly that day's chronological common-clock
identities and equal its continuation IDs. `clock_cursor` is the next unconsumed
clock at the day boundary and equals both existing next_clock_ordinal and the
consumer cursor; it is not last-common-clock ordinal plus one. Metadata is
committed-day scoped, not new cumulative mutable event history.

Serialization derives these fields from immutable validated typed records.
Restore independently authenticates and fully validates the committed sink,
using newly requalified input parameters for both staged recovery and committed
prefix paths, before extracting expected metadata and terminal custody. The
transient expected witness binds the authenticated sink digest, all four fields
and its actual terminal ground/snow/cover custody. Direct validates the complete
witness, wrapper/sink version agreement, canonical restored current state and
all existing receipt, endpoint, asset, static-reference, profile and cursor
predicates before installing any owner or stress state. The sink's existing
energy scopes and ordered merge/retirement records are validated and bound by
its immutable bytes, not copied into a mutable second trajectory. Version1
paired with a V4 sink rejects for missing required custody.

Missing/foreign basis, changed historical or terminal state, nonzero historical
snow, absent retirement, missing/duplicated/reordered event IDs, changed cursor,
missing fresh parameters, wrapper downgrade, unknown fields or unsupported
version fail atomically. Existing immutable envelope/marker/transaction formats
may carry the checkpoint bytes/digest without a format change.

The existing `--supplied-native-resume` and
`--supplied-native-stop-after-commit` flags may be combined: authenticate and
restore first, execute/checkpoint the next previously unconsumed NONFINAL day,
then stop. Never stop at or reexecute the restored day. Existing digest,
replay, completed-run and final-day-checkpoint restrictions remain binding.
If only the final day remains, reject this stop request before executing or
mutating the resumed state; do not publish a completed-run checkpoint.

Required derived vectors: unchanged legacy checkpoint bytes; actual fresh-process
V4 resume and uninterrupted byte equivalence; both staged and committed recovery;
late failure/process-loss/orphan/retry/replay; each metadata and terminal-custody
poison above; combined flags on a valid nonfinal next day and final-day rejection.

Proposed INV-NATIVEGROUND-049: V4 restart binds immutable retired-event metadata
and validated present-state custody independently, with complete versioned
admission before mutation; historical joint state is never installed as current.
Production/restart qualification remains HOLD until execution and dual review.

The chained restart vector must also start from an actual V4 checkpoint A:
fresh resume+stop executes the next nonfinal day B and emits its own checkpoint;
another fresh process independently authenticates B and resumes final day C.
Compare exact B/C outputs with uninterrupted execution and prove A/B are not
reexecuted on the valid chain. Retain successor-B checkpoint/marker corruption
and completed-replay rejection with full file/state preservation. If B is
non-V4 its wrapper is version1 under the same symmetric version mapping.
This requires a separately named four-day mechanical fixture for the current
cohort (day2 is V4); it does not extend the frozen96-clock scientific claim.
