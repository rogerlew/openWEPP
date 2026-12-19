# Continuation-2 scientific owner proof and production-comparison review

Reviewer: `/root/correctness`, independent of the calculation author and production implementer.

Scope: the frozen V5 independent scientific owner reconstruction indexed by
`artifacts/continuation-2/scientific-owner-proof/RESULT-INDEX.md` and the frozen
R5/V6 production diagnostic indexed by
`artifacts/continuation-2/production-comparison/RESULT-INDEX.md`. This is an
evidence and mapping review, not SC47 implementation, production qualification,
or package acceptance.

**Static:** inspected SC-NATIVEGROUND-001 revision 47, the V5 reconstructor,
validator, epoch-fold source and retained results, source restrictions and
identities, comparison V6 protocol/source/identities, and both complete result
files. Source SHA-256 identities match the retained execution records:
`reconstruct_v5.py` `15ac46bc...f42df42`, `validate_v5.py`
`806b091c...a3112`, `epoch_folds_v1.py` `cbf69f40...7878b`, and
`compare_v6.py` `83aae1c8...d6d4cb`.

**Ran:** read-only Python checks over the retained JSON confirmed 927 V5 records
and 96 history rows per arm; the exact clock-52 segment order; 21,515 unique
comparison paths per arm; identical unit-class cardinalities; one numerical
failure, five explicit missing requirements, and one schema failure per arm; all
frozen comparison and source-restriction file hashes; zero internal-pair residual;
and the recorded per-record/period residual maxima. I did not rebuild a
trajectory or run Cargo. QA independently ran the supplied frozen V5 replay and
all 34 poisons in `artifacts/review-qa/v5-replay-qa`, as recorded in
`artifacts/review-qa/continuation-2-reference-review.md`.

## Findings

1. **High, expected production blocker — R5 does not satisfy SC47 owner-energy
   publication and correctly remains FAIL.** In both arms the sole failing mapped
   coordinate is `clock52/forbidden_common_contact`: actual
   `3572.9020554991625 J m^-2`, required zero, against the unchanged
   `1e-6 J m^-2` energy predicate. The comparator separately reports absent
   merge and retirement receipts, incompatible joint-versus-ordinary-litter
   ownership, absent root-authoritative owner totals, and absent complete
   owner/system period folds. It does not synthesize zero or infer any of these
   fields. This matches SC47's prohibition on positive-duration common contact
   and requirement for ordered merge/retirement custody. R5 therefore provides
   useful mapped-physics evidence only and cannot be relabeled as production
   qualification. Locations: `production-comparison/compare_v6.py:122-136`,
   `production-comparison/r5-v6/arm10.json`,
   `production-comparison/r5-v6/arm3.json`, and SC-NATIVEGROUND-001:2895-2900,
   2979-3026.

No blocking finding was found in the bounded V5 independent-owner proof or in
the V6 diagnostic's representation of its explicitly limited scope.

## Mathematical and raw-mapping verification

- V5 retains separate `snow`, `litter`, `joint.H`, and ten soil owners. Each row
  evaluates `post - pre - sum(original signed terms)` ownerwise, checks internal
  pairs before system closure, and forms gross scales from absolute endpoints
  and original operands. Day-one, day-two, and two-day folds repeat the endpoint
  telescope from original terms rather than summing local residuals
  (`scientific-owner-proof/reconstruct_v5.py:28-69`). The largest retained
  owner-period energy residual is `2.848556331924712e-7 J m^-2`, below the fixed
  `1e-6 J m^-2` limit; mass and time predicates remain `1e-9 kg m^-2` and
  `1e-6 s`.
- Projection signs match SC47: litter-to-snow heat is positive to snow and
  negative to litter, while meltwater enthalpy is negative to snow and positive
  to litter. Merge transfers projected snow/litter H into `joint.H` without
  external energy. Joint melt/freeze are material-internal, not joint-energy
  receipts. Retirement transfers `joint.H` once to ordinary litter at exact S=0
  (`reconstruct_v5.py:160-188`). The normalized clock-52 order is exactly
  `resolved`, `projection`, `joint_ingress`, `joint`, `retirement`, `bare`.
- Soil faces use one independently integrated raw face with opposite signs in
  its adjacent owners (`reconstruct_v5.py:72-76`). This is not two independent
  face measurements, but ownerwise endpoint equations constrain both receiving
  stores. V6 independently compares the owner debit to the reference and then
  requires the production receiver credit to be its exact opposite; therefore
  the receiver check is not sufficient alone but is not tautological in the
  combined field map (`production-comparison/compare_v6.py:37-45,109-118`).
- Directional vapor and phase operands remain separate. Incoming values enter
  their material/energy owner positively and outgoing values negatively; the
  common melt is paired only between snow ice and litter liquid. Soil melt and
  freeze are required zero only under the explicitly proven warm/all-liquid,
  no-flow source restriction. The evidence does not generalize that zero to a
  colder trajectory.
- The 34 poison executions cover rate, duration, area, chronology/history,
  face, phase/vapor, event, ownership-transfer, and period-boundary mutations.
  The two equal-direction net-cancellation poisons reach the separate normalized
  gross comparison and are rejected there, rather than being accepted by a
  closing net residual. Projection/retirement list poisons are accurately
  labeled normalized-record tests because the raw sources have no transaction
  list.

## Comparison completeness, normalization, and custody

- Each arm contains 21,515 comparison records with 21,515 distinct paths:
  12,868 mass/generic-scalar, 6,394 energy, 2,030 exact identity, 192 fraction,
  and 31 time coordinates. There is no duplicate-path overwrite or cardinality
  reduction. The fixed limits are energy `1e-6`, mass/generic scalar `1e-9`,
  fraction `1e-12`, time `1e-6`, and exact numeric identity; they agree with the
  hash-bound inherited closed-field predicates. No relative allowance is used.
- Prefix channels are summed only within the same named owner/channel; opposing
  directions remain distinct. Common-state H aliases are explicitly diagnostic
  and do not substitute for the missing joint owner records. Period channel
  comparisons sum original signed mapped channels and separately compare
  boundary-store deltas; they are not presented as the still-missing SC47
  authoritative owner/system fold.
- All 16 files in `source-restrictions.identity.json` and all 10 files in the V6
  frozen comparison identity match their recorded hashes. The independent
  reconstructor reads the original input, retained prefix/R16/event/projection
  sources and R20 reference tails, not R5 output or a production checkpoint.
  The comparator reads V5 as reference and R5 only as actual. Source digests are
  used for custody; physical poison rejection is by reconstruction or individual
  gross comparison.
- The largest passing R5 energy difference is
  `1.721782609820366e-7 J m^-2` (arm 3, two-day face 8); the largest passing time
  difference is `1.752823663991876e-9 s`. These are below unchanged predicates
  and are not used to mask the common-contact/schema failures.

## Residual risk and missing evidence

- A new frozen R6/SC47 mapping and actual R6 outputs must compare the required
  merge and retirement receipts, joint-owner balance, null/presence semantics,
  ordered transfer cardinality and identity, root-authoritative daily values,
  and complete clock/day/two-day owner and system equations. R5 cannot supply
  that evidence.
- SC47 implementation still needs independent red/poison evidence for missing,
  duplicate, reordered and canceling owner records and for nonzero common
  contact on the production reader/publication/restart paths. V5's derived
  normalized transaction poisons do not test an as-yet-unemitted production
  transaction list.
- V5 is bounded to its frozen source-restricted trajectories: warm all-liquid
  soil, the recorded no-flow/material regimes, and the retained R16/R20
  numerical sources. It proves accounting and mapping for those trajectories,
  not arbitrary cold-soil or active-flow behavior.

## Bounded verdict

**PASS for the V5 independent scientific owner reconstruction and for V6 as a
truthful, fail-closed diagnostic of R5. HOLD for production admission.** The
evidence independently supports all mapped state, gross phase/vapor/face,
history, identity and period-channel coordinates, while preserving the exact
known R5 failure. Production remains blocked until the SC47 schema and owner
periods are implemented and compared through a newly frozen mapping.

---

# R6 / revision 48 actual-production evidence follow-up

Reviewer: `/root/correctness` (same independent correctness reviewer)

Scope: only the newly executed R6 actual publication, revision-48 independent
reconstruction/comparison, poison execution, runtime and custody claims. The
previously accepted V5/V6 mathematics and mappings were not reopened. This is
not a review of the still-open cold-regime physical matrix, the remaining 13
regressions, or checkpoint/restart qualification.

## Findings

No blocking finding was found in the newly supplied R6/revision-48 evidence.
The evidence closes the prior R5 publication/accounting blocker for this actual
96-clock trajectory and its two independent reference arms. It does not close
the package-level holds listed below.

## Static and ran evidence

**Static:** I inspected the R6 run manifest, argv, cost, parent verification,
source/index freeze material, actual day-one/day-two publications, the frozen
revision-48 protocol and executable Python sources, both trajectory results,
the raw publication proof, and all 45 poison results. The new modules
`native_energy_v4.rs` and `native_energy_v4_typed.rs` are present in both the
retained index and source-freeze patches; the before/after untracked-input lists
are identical. The real common-node record publishes
`snow_sensible_j_m2 = 25.484643151513357`,
`litter_sensible_j_m2 = 5239.954967517228`, and
`sensible_j_m2 = 5265.439610668751`; the components sum to the total to binary
roundoff and the common ground ledger carries the opposite litter receiver
component.

**Ran:** read-only hash, JSON and freeze inspections only; no Cargo, CLI, or
comparator was rerun by this reviewer. Every source and input currently matches
`r6-sc48-v1/premeasurement.json`. The retained evidence files hash to:
premeasurement `30466424a953d870f1a71a0ee3b5b7c02e0ca5c2e00f8d0015408c52771b3ed5`,
summary `950602ec90329965a69eaf52eaf1018f93f1c93270bc05d23b410ad1211541aa`,
raw proof `82c75fe3fb5d17aa11087dbdb239a9b4abd561ae0142c347de12ea7b64e9f209`,
poison protocol `d64aa178b0679b37d384674b9c1f3306a6f1e6544ae213457a10258db014e279`,
poison results `973d51c722b2cbeac0330471b269b5e35f89dfee5acaa9f8cea948f0c49a0181`,
arm 10 `b5156229fb84b32f986c0a5b41054067bf62ef5cdaaddb764d3beb919c61dbe1`,
and arm 3 `01a66321cffa9f37bf8947cde927e104c3ce82426983c26b470cf63b87a3e5a8`.

## Verification of the new claims

- The retained R6 CLI exited zero for 96 clocks in
  `artifacts/validation/v4-owner-accounting-candidate-r6`; measured cost is
  `20.858403723977972 s` wall and `20.751599 s` user CPU. Its source-freeze
  check exited zero. Day one retains the established exact golden SHA-256
  `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`;
  day two is
  `3a3e255fb6f12d6849ff2811b495091e5fa2d4fad2e3951571a2dfc3cb49090c`.
- The revision-48 audit consumes those actual production publications and the
  hash-bound independent V5 arms. It reconstructs original signed raw leaves,
  not advertised residuals, across 96 clocks, 48 hourly boundaries, each day,
  and the two-day period. It retains 1,605 owner leaves and the exactly two
  clock-52 custody transfers: merge residual
  `-7.275957614183426e-12 J m^-2` and retirement residual zero. The two-day
  system residual is `-1.8509646351749787e-7 J m^-2`; the largest listed soil
  owner residual magnitude is `1.8926248657180622e-7 J m^-2`, both within the
  unchanged canonical absolute-plus-relative bounds. Material folds and the
  revision-48 component/total scale rules pass at clock, hour, day and two-day
  scopes.
- Both independently seeded arms pass all 21,521 coordinates with no numerical,
  schema, or missing-field failure. Worst energy differences are
  `1.6500416677445173e-7 J m^-2` (arm 10) and
  `1.721782609820366e-7 J m^-2` (arm 3), against `1e-6 J m^-2`; worst time
  differences are below `1.8e-9 s` against `1e-6 s`. The coordinate increase
  from the accepted revision-47 comparison is accounted for by the new signed
  sensible fields and folds.
- All 45 mutations of copied actual R6 wire records are rejected by the same
  independent validator used for the passing baseline. They cover the inherited
  17 revision-47 cases plus all 19 common aliases, paired face/contact changes,
  missing/non-finite signed sensible components, a conflicting total, and
  opposing components with a stale uncancelled scale. Coordinated aggregate
  mutations therefore do not hide the corrupted primary operand. This is
  strong independent evidence about the emitted wire and equations; it is not
  a claim that the mutations were fed back through the Rust reader process.

## Residual risk and missing tests

- This is one source-restricted two-day forcing trajectory. It does not qualify
  the unexecuted cold physical boundary/crossing matrix or generalize its
  warm/all-liquid and zero-flow restrictions.
- The 13 named regressions and the exact V4 checkpoint/restart path remain
  required. The parent full validation batch was still running when this
  bounded review completed; its eventual result is not evidence inspected here.
- Poison rejection is by the independently frozen publication/reconstruction
  validator operating on copies of real R6 output. Direct production-reader
  fail-closed coverage remains a separate Rust-test obligation where the
  package requires it.

## Bounded verdict

**PASS for the R6 actual-production revision-48 publication, independent
clock/hour/day/two-day owner/material reconstruction, two reference-arm mapped
comparison, and actual-wire poison evidence in this bounded scope. Package and
production admission remain HOLD pending the explicitly retained cold-physics,
13-regression, full-campaign, and V4 checkpoint/restart obligations.**
