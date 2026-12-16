Static + inspected supplied evidence — retained R1 fix verification

Reviewer: `/root/native_science_verify` (replacement independent correctness reviewer; not the original R1 reviewer)
Source base: `e4418297529203a1ac7443085ef63ce5b4c5830f`
Frozen candidate: all seven paths in `native-a-kernel-r2-freeze.sha256`; `sha256sum -c` passed during this review.
Execution: no Cargo command was run by this reviewer. I inspected the author-supplied `native-a-latehour-plant-nextest.log` (6 passed, 331 skipped) as supplied execution evidence.
Scope: retained findings from `native-a-kernel-science-r1.md` for the bounded supplied-native core join, plant-free qualification, area/public identity, cursor/time/error behavior, rollback and changed-forcing receiver proof. Ordinary CLI wiring, public sink, strict complete JSON admission and full-regression disposition remain outside this bounded verdict and pending.

## Findings

1. **High — the qualified declaration still does not bind the actual prior lane `Ws=1` before proposal.**

   Locations:

   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1572-1606`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs:2077-2107`
   - `crates/openwepp-hillslope-orchestrator/src/supplied_native_contract.rs:103-160`

   `QualifiedPlantFreeDay::try_new` checks that the declaration says `carried_ws_1=1`, but `run_supplied_native_daily_packet` never compares that declaration with `frame.lanes[0].plant_water_stress` before `seed_day_frame` and native hourly execution. The public join therefore accepts a valid token alongside an actual frame whose prior sealed stress is, for example, `0.5`. The post-run checks only prove that the new zero-demand result returned `final_ws=1`; they do not prove the mandatory prior state.

   This violates `INV-PLANT-045`, which requires initial and every committed day to carry sealed `Ws=1` atomically rather than reseed or merely declare it. Required fix: fail with the stable supplied-native typed domain error before `seed_day_frame` unless the actual lane `plant_water_stress` is bit-exact `1.0` and equals the qualified declaration. Add a public-API test that changes only the frame's prior `Ws`, retains an otherwise valid proof/packet, asserts the exact error field, and proves the complete frame unchanged.

2. **High — the public `QualifiedPlantFreeDay` constructor still qualifies declarations that are not complete plant-free evidence, and its error is untyped.**

   Location: `crates/openwepp-hillslope-orchestrator/src/supplied_native_contract.rs:3-165`.

   The numerical state/operations/tissues/demand zeros, `management_transition=false`, `status="complete_zero"`, declared `Ws=1`, positive area and 86,400-second support are now checked. However, the public constructor still returns `Ok` for independently contract-invalid examples including:

   - `litter.unchanged=false` or empty litter material/geometry/dry-capacity source IDs;
   - `demand_witness.atmospheric_kind="bogus"` rather than `pmet|pt`;
   - empty/invalid declaration, litter or demand provenance fields;
   - a noncanonical binding calendar/epoch and a non-date `utc_date`, provided the support length is one day.

   Because every DTO field is publicly constructible and the `QualifiedPlantFreeDay` token is the core join's qualification boundary, eventual runner validation cannot make these public API bypasses safe. `try_new` also returns `Result<_, &'static str>` rather than the stable typed error taxonomy required at this production boundary.

   Required fix: make qualification enforce all core-relevant exact `PlantFreeDay` predicates from `INV-PLANT-045` (including litter, demand kind, binding/date/support and required provenance) and return a typed error with stable field/code. Add direct constructor tests for each invalid example above plus nonzero root, LAI, Ep, transpiration, withdrawal and each plant-export declaration field. The token itself should remain opaque after successful qualification.

3. **Medium — area custody is only partially repaired and the required non-unit-area/result proof is absent.**

   Locations:

   - `crates/openwepp-runner/src/hillslope/supplied_native.rs:603-636,1187-1333`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs:278-316,359-380`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1572-1606`
   - `tests/fixtures/native_supplied/two_days.json:5-11`

   The runner now initializes `lane.area_m2` from supplied input, and the join compares the proof's area bitwise with the lane. The public result now correctly reports supplied lane namespace `0`. Those portions fix the immediate hard-coded-area and lane-namespace defects.

   The remaining custody gap is that `DirectNativeGroundBinding` still carries no area and `DirectSuppliedNativeDailyResult` exposes no area. The only fixture remains `area_m2=1.0`, so it cannot distinguish the corrected projection from the former hard-coded default. A later sink cannot obtain its required area basis from this sealed result without rereading a parallel input surface.

   Required fix: retain the exact qualified supplied area in the sealed binding/result and expose a read-only result accessor. Change or add a fixture with a non-unit area and assert bit-exact equality across supplied binding, frame, committed result and both days. Also assert full public result identity for both days: `run_id=42`, `lane_id=0`, and the expected day index.

4. **Medium — required negative/error evidence is still weaker than the typed contracts.**

   Location: `crates/openwepp-runner/src/hillslope/supplied_native.rs:1171-1333`.

   The focused tests mostly use `is_err()` and therefore do not prove the stable `DirectDomainViolation { field: "supplied_native_v1.*" }` taxonomy introduced by the fix. They do not independently cover nonzero Ep/transpiration or a non-1 actual frame stress, and the identity assertion omits `run_id`. The partial-cursor test is behaviorally useful but likewise does not assert `supplied_native_v1.partial_cursor`.

   Required fix: match the exact variants/fields for plant proof, actual prior Ws, partial cursor, replay/day cursor and missing owner. Retain complete-frame equality for every preproposal/late failure.

## Verified retained R1 portions

- **Opaque numerical plant declaration and actual result:** the new token cannot be field-mutated after construction; it checks all enumerated numerical zero fields currently present. The join independently checks actual packet root depth and LAI before proposal, then checks actual final Ep, final Ws and all four plant-export debit/credit operands before commit. These repairs are valid but do not cure findings 1-2.
- **Checked chronology and join taxonomy:** the join derives completed days from an exact multiple-of-24 cursor, uses checked integer `86400*d`/successor arithmetic, rejects values beyond exact binary64 integer support, uses named `supplied_native_v1.*` `DirectDomainViolation` fields, and restores the frame on error. R1 finding 3 is corrected in this bounded join; constructor qualification remains separately untyped under finding 2.
- **Cursor access/evidence:** `NativeGroundConsumer::last_end_time_s` is now a public read-only accessor, matching the public cursor test need. Focused evidence checks 24/86,400 and 48/172,800, a one-hour partial cursor, replay rollback, and 24 positive accepted-piece counts.
- **Late-hour rollback is meaningful:** `DirectNativeGroundHourlyDayInput::validate_for_binding` validates identity, chronology and rain but does not preflight longwave. The injected NaN at request 23 therefore reaches `stage_rates` only after hours 0-22 have advanced the cloned day candidate. The asserted full-frame equality after failure is valid late-transaction rollback evidence, not merely packet-preflight rejection.
- **Changed forcing reaches a receiver result:** the comparison runs identical day 1 state, changes only day 2 hour-0 longwave, executes both candidates, and observes different sealed final native enthalpy. This is a retained receiver-state consequence rather than merely a projected-input assertion.
- **Public lane namespace:** committed supplied-native results now use `lane_id=0`, distinct from the internal one-based Direct OFE identifier.

## Residual risk and missing tests

- Full nested supplied JSON finite/domain/provenance/receipt/nullability and identifier admission is explicitly incomplete and was not accepted here.
- No ordinary CLI, native public sink/serialization, output atomicity, strict full admission, assurance/full-workspace corrected run, or A milestone evidence was reviewed or accepted.
- The public inventory accessors are currently limited to receipt count, accepted-piece counts and final enthalpy. That is sufficient for the focused core probes but not evidence that the required complete `NativeDailySinkV1` can be serialized without parallel/reconstructed ownership.
- The supplied focused log contains existing dead-code warnings and is not a warnings-denied terminal check; QA owns formatting/lint disposition.

**Bounded verdict: HOLD. Retained R1 findings on checked join chronology, public lane zero, late rollback, cursor progression and changed-forcing receiver effect are fixed, but findings 1-4 above prevent correctness acceptance of the supplied-native core. A and the ordinary native path remain unaccepted.**

## Preliminary correction continuation — not final verification

Static inspection of the in-progress, not-yet-frozen correction batch found that
actual prior `Ws`, a typed qualification error, Gregorian epoch/date/ordinal
linkage, non-unit `123.5 m2` fixture area, a public result-area accessor and
PT/PMET-kind matching had been added. I inspected the supplied
`native-a-r2-corrections-nextest.log` (6 passed, 331 skipped) and
`native-a-kernel-r2-fmt-after.log` (format check completed without reported
error); I did not run either command. The direct negative matrix and complete
NFC/provenance work were explicitly still in progress, so this checkpoint does
not accept or supersede the HOLD above.

### Additional blocking binding-continuity finding

The in-progress result stored only `{run_id,lane_id,day_index,area_m2,inventory}`,
while `DirectNativeGroundBinding` and `DirectNativeGroundInitialColumn` retained
only source/provider/tile/area string IDs. `DirectRunFrame.identity` and
`DirectLaneFrame.area_m2` are public. Consequently, after an accepted day a
caller could mutate frame run ID and/or area, provide a correspondingly changed
valid next-day declaration, and pass the join: the native owner retained no
immutable run/area/calendar/epoch source against which to detect the change.
Likewise, the join did not compare the qualified declaration's real UTC date
with `DirectPublicationDayInput.calendar`, and the sealed result dropped the
qualified plant declaration/full binding needed by the later sink.

Required correction: seal the complete supplied binding at supplied initial
column/owner construction; compare frame, packet and proof against that owner
binding on every day; retain the same full binding and qualified declaration
(including date/support) in the sealed result through read-only accessors; and
add day-two run/area/epoch/date mutation negatives. Merely adding a result area
field is insufficient because it does not protect owner continuity.

### Signed-zero authority adjudication

No canonical text located in `SC-PLANT-001#INV-PLANT-045` or
`SC-NATIVEPARAM-001#INV-NATIVEPARAM-013` requires positive-zero IEEE bits for
the new plant predicates. Their `:0` grammar is exact numeric zero; JSON numeric
zero includes `-0.0`. SC-NATIVEPARAM explicitly calls for bitwise equality only
on named existing static hydraulic checkpoint fields. Therefore the correct
plant rule is exact numeric equality with no tolerance or normalization while
preserving the raw declaration. A positive-zero-bit restriction would be an
unsupported narrowing. The separate prior `Ws=1` comparison remains properly
bit-exact. Signed zero is not retained as a finding.

**Preliminary continuation verdict: HOLD pending the accepted binding-continuity/result-custody correction, the declared unfinished qualification/negative matrix, and a new terminal freeze for same-reviewer verification.**

## Terminal frozen-core verification — `core-finish-source-freeze.sha256`

Static + inspected supplied execution evidence. I did not run Cargo. The four
Rust source hashes exactly match `core-finish-source-freeze.sha256`:

- `00_core_frames.rs`: `7122b996eedfcf94bd56d7964fc6f1396f7445f0f76b22170b170b8f8e952254`
- `03_executor.rs`: `1c9f02705e4c4d96b5687194a1101cd0a65127ae16a015dd1741eeb79fd5abcd`
- `supplied_native_contract.rs`: `aef52b81550174d2e237e169598baa8251d568a2c4d8fa8e964038101e5657c2`
- `supplied_native.rs`: `e378ba4498a6953f1d79e235fe1d87ee67a8cdd8cd13a3c535698175ff1a1d24`

The frozen `Cargo.lock` hash no longer matches because the principal is updating
`serde_json` for current parser advisories. Its current hash during this review
was `bbc99e852bf5341a4191a26633307d84d46420429ccadd37737e19c5c4316bc8`.
Corrected lock and full-regression evidence remain pending and are not represented
by this frozen-core verdict.

I inspected `core-finish-runner-final.log` (9 passed, 245 skipped),
`core-finish-orchestrator-final.log` (the exact supplied-anchor RME boundary test
passed, 785 skipped), `core-finish-fmt-final.log`, and
`core-finish-diff-check-final.log` as author/principal-supplied evidence.

### Finding

1. **High — the public core join does not preserve the initial litter source
   identity across consecutive supplied days.**

   Locations:

   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs:312-329,1905-1951`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1599-1660`
   - `crates/openwepp-hillslope-orchestrator/src/supplied_native_contract.rs:175-178`

   The qualified token correctly requires three nonempty printable-ASCII litter
   source IDs and `unchanged=true`, but the supplied owner anchors only `Binding`.
   The public daily join compares each day's `Binding` against that anchor and
   does not compare the day's litter material, geometry, or dry-capacity source
   IDs with the initial proof. A caller can therefore initialize through the
   public supplied constructor, then pass a separately qualified day-2 proof
   with a different nonempty litter source ID and reach proposal.

   This is a concrete public-core bypass, irrespective of the still-incomplete
   runner-wide admission. `SC-PLANT-001#INV-PLANT-045` requires litter to name
   unchanged material/geometry/dry-capacity source and rejects conflicting
   fields; `SC-NATIVEPARAM-001` Revision 15 makes management immutable for the
   supplied run and rejects changed parameter identity before proposal.

   Minimal correction: seal the initial three litter source IDs with the private
   supplied owner anchor, compare them before seeding/proposal on every day, and
   add a day-2 one-ID mutation test that asserts a stable supplied-native typed
   error and complete-frame equality. This requires equality to the initial
   labels, not prescribed label values. It does not require bit-binding signed
   zero fields or making the permitted daily PT/PMET witness kind immutable.

### Verified fixes from retained R1/R2 findings

- The join checks actual prior frame `Ws` bit-exactly against `1.0` and the
  qualified declaration before seeding; its negative test matches
  `supplied_native_v1.prior_ws` and proves the frame unchanged.
- `QualifiedPlantFreeDay` is opaque after a public typed constructor. It covers
  all state, operation, tissue and demand zero fields; management/status,
  litter-presence, provenance/NFC, PT/PMET kind, Gregorian date/epoch/ordinal,
  and exact support predicates. Numeric `-0.0` is accepted and preserved, as
  required by the exact-numeric-zero authority, while nonzero and NaN reject.
- The full supplied binding is privately anchored only by the initial supplied
  constructor and checked against frame/proof each day. The result retains the
  full qualified declaration behind a read-only accessor. Day-2 run, area and
  epoch mutations reject transactionally.
- Actual non-unit area `123.5 m2`, public `{run_id:42,lane_id:0,day_index}` and
  area custody are exercised. Actual packet root/LAI, final Ep/Ws, and all four
  Plant mass/energy export operands are checked.
- Cursor/day arithmetic uses checked integer construction and exact representable
  conversion. Missing owner, partial cursor, replay and prior-Ws failures have
  stable typed fields and full rollback evidence. The hour-23 NaN remains a real
  late transaction failure: longwave is not preflighted for all 24 hours, so
  hours 0--22 are proposed on the cloned candidate before failure and restoration.
- Supplied anchors are rejected at the RME midnight checkpoint and daily audit
  before callbacks. The May arrival/six/noon/sunrise/daylight entries share
  `may_prefix -> validate_may_inputs`; its full-frame equality against a freshly
  constructed unanchored RME frame also rejects an anchored supplied owner.

### Residual risk and missing tests

- Add the initial/day litter-identity negative above and rerun the focused source
  freeze before bounded core acceptance.
- The corrected advisory lock hash and full-workspace regression are pending.
- Ordinary CLI selection/wiring, the public native sink/serialization and exact
  sink reconstruction, strict complete nested JSON admission, null/receipt
  identity coverage, and ordinary output atomicity remain explicitly outside
  this core review and unaccepted. Existing dead-code warnings are consistent
  with that unfinished wiring.
- This review does not accept Milestone A or the ordinary supplied-native path.

**Frozen bounded-core verdict: HOLD only for the initial-to-daily litter source
identity seam above. All earlier retained R1/R2 findings are otherwise fixed on
the exact four frozen Rust hashes.**

## Targeted litter-anchor fix verification

Static + inspected supplied execution evidence; no Cargo command was run by
this reviewer. The reviewed correction had these source hashes:

- `00_core_frames.rs`: `4bab53f674ad90aa77522b608b24feb983ebd85d0c08c90edd5a854a302b8987`
- `03_executor.rs`: `bcd21215d43230e95066ad59c348de1071d762f4857627111c8e57507edba299`
- `supplied_native_contract.rs`: `aef52b81550174d2e237e169598baa8251d568a2c4d8fa8e964038101e5657c2`
- `supplied_native.rs`: `4b971e1527aaf4b65bf338f6932af93f22592df4d32f864159de712f12dc9a93`

### Findings

No blocking findings remain in the bounded supplied-native core mechanism.

The sole terminal finding is closed:

- `DirectNativeGroundOwner` now privately retains the initial
  `{material_source_id, geometry_source_id, dry_capacity_source_id}` triple.
- The initial-only public supplied constructor passes the opaque qualified proof
  to the private seal operation. That operation installs the complete supplied
  binding and litter triple together; generic and RME/restart owner constructors
  explicitly retain neither anchor.
- `run_supplied_native_daily_packet` requires the private litter anchor and
  compares the exact three strings with the day's qualified declaration before
  cursor derivation, `seed_day_frame`, or hourly proposal. Missing or changed
  custody returns the stable
  `DirectDomainViolation { field: "supplied_native_v1.litter_anchor" }`.
- The focused two-day test changes only the valid day-2 geometry source ID,
  proves the declaration remains individually qualifiable, matches the exact
  typed error, asserts the complete frame unchanged, then executes the original
  day-2 proof successfully. This directly exercises the former public-API
  bypass without prescribing arbitrary label values or provenance restrictions.

The synthetic paired-RME anchor test remains coherent. Its test-only helper
sets only the supplied binding, but both RME midnight-scope and daily-audit
guards reject on the presence of that binding before any supplied litter-anchor
use. Production supplied construction always seals both anchors; production
generic/RME/restart construction leaves both absent.

I inspected `core-litter-anchor-focused.log` (9 passed, 245 skipped) and
`core-litter-rme-guard.log` (the paired RME guard test passed, 785 skipped) as
supplied evidence. `git diff --check` for the three affected Rust files also
completed without output during this review. Formatting PASS was supplied by
the principal; it was not rerun here.

### Residual risk and scope limits

- This acceptance carries forward the prior verified dispositions for actual
  prior `Ws`, complete opaque plant proof, full binding/area/result custody,
  signed numeric zero, chronology/error taxonomy, late-hour rollback, forcing
  receiver consequence, and all RME-only admission seams.
- Full terminal candidate disposition and ordinary CLI/default activation,
  strict complete JSON admission, public native sink/serialization, exact sink
  reconstruction, and ordinary output atomicity remain separate pending scope.
  No Milestone-A or ordinary-output acceptance is claimed here.

**Targeted bounded-core verdict: PASS. The litter identity continuity finding
is fixed, and no blocker remains in the reviewed supplied-native core
mechanism.**
