# Native A kernel JOIN QA review R3

**Reviewer:** independent QA reviewer (`/root/native_qa`), same reviewer as
R1/R2.

**Scope:** terminal verification of the bounded core/helper correction only;
not ordinary CLI/default adoption, complete JSON admission, public sink/output,
or whole-A acceptance.

**Timing:** start unmeasured; terminal static verification
`2026-12-16T02:22:57Z`.

## Same-reviewer finding verification

All R2 correction findings are closed within this bounded scope:

- `core-finish-fmt-final.log` records passing `cargo fmt --all -- --check`;
  the supplied-packet executor and exports are locally formatted.
- The fixture and assertion use the real non-unit area `123.5 m2`.
- The direct packet has separate root-depth and LAI negatives, both asserting
  `supplied_native_v1.plant_free_binding` and unchanged caller frame.

The expanded runner test also asserts unchanged frames for missing owner,
partial cursor, prior-water-stress, replay, run/area/calendar anchor failures,
and hour-23 NaN failure. The final focused runner evidence reports 9 passed;
the paired RME anchor boundary evidence reports 1 passed. `diff --check` is
recorded passing.

**Frozen source:** all entries in `core-finish-source-freeze.sha256` match the
reviewed files. The source freeze intentionally predates the current Cargo.lock
hash because `serde_json` moved from `1.0.150` to `1.0.157` for the RustSec
parser fix.

## Remaining boundaries / dependency posture

The unconsumed ordinary decoder still emits dead-code warnings; terminal
clippy, cargo-deny, full regression, and strict-input checks remain obligations
of the later ordinary path and are not waived here. Current
`openwepp-hillslope-orchestrator/Cargo.toml` also contains `time` and
`unicode-normalization` additions for the strict parser work, outside this core
freeze; their dependency/gate disposition is not established by this review.
Inherited cargo-deny failures are not waived.

## Verdict

**PASS** for R1/R2 bounded core/helper corrections and their focused evidence.
No ordinary-A or model-output acceptance is claimed.

## Authority-impact metadata addendum

Reviewed `impact-map.json` additions only. The nine new exact-path entries are
all CRITICAL, retain the existing `hard-invariant-native-ground-runtime-v1`
gate definition, and bind the new proof/runner paths to SC-NATIVEPARAM-001,
SC-PLANT-001, and SC-NATIVEGROUND-001 as applicable. The existing frame,
executor, intake, and dependency surfaces are also bound to SC-NATIVEPARAM-001.
No existing map entry, A3 suite binding, or gate definition was weakened or
replaced. Unknown paths still escalate CRITICAL.

Ran evidence supplied for this narrow review: `core-a0-bindings-r2.log` reports
A0 admission, and `core-binding-antievasion.log` reports PASS. The required
suite test and full candidate remain outside this metadata review; no terminal
full claim follows from these checks.
