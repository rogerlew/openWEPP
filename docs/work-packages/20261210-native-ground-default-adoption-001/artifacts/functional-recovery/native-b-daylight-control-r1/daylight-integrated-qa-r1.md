# Secondary QA — ordinary daylight integrated increment

**Evidence class: Static.** I inspected source and supplied logs; I did not execute Cargo or a trajectory.

**Scope:** frozen Rust sources `resolved.rs` `57da7877c0dbc9e1e126d3d5ee21b8aa554037678330b7bfb1b40c88f60ddf24`, `solver.rs` `984ae3686cd1670bd66a76f07cb0f53d5dc6f0a3e79764563104d2da27eff34f`, `raw_optics.rs` `8da4955a9e4f1630dae916b71d112c18607bdd59fb4423e22bcb7c2ec16d5306`, `fixed256.rs` `06b7c08f898d5aa517a559d1b9b2fe52eda2d27afec91c3abc8b574cc37a61ba`, and `solar_slab.rs` `7a91af3b3b8e9ce3d727c78a1d68643d0964c3cf27daa009916e140a021a5a70`; plus the stated hash-bound Python evidence.  Prior backend/slab/reference component reviews are reused.

## Static findings

No blocking defect found in the integrated static cut.

- `propose_generic_cold_hour` validates two contiguous 1800-s clocks and their identities before geometry/preparation, operates on a cloned candidate, and seals IDs/state only after both clocks and thermal closure succeed.  `generic_cold_clock` allocates the geometry-owned four-group shortwave into its copied request and retains geometry, clock index, LW operand, and pre-carried fraction in `NativeGroundRadiationCustody`.
- `ColdSolarPrepared` binds finite nonnegative groups, finite qualified direct cosine when direct energy is present, cover `(0,.04]`, authenticated raw basis triples/NIR weights, and mass `[4,11]`.  Zero groups retain explicit zero preparation; no date/fixture selector or fallback is introduced.
- The solver consumes exactly the four prepared terms—snow SW, snow LW, litter SW change from bare, litter LW—and rejects non-finite values or a negative snow-SW operand.  Existing thermal, cadence, identity, and transaction gates remain structurally separate.
- Fixture custody is not merely decimal comparison: r5 JSON and scalar inputs are SHA-bound in tests, raw triples use bit identity, and prior reference testing supplies an independent mpmath path.  The restored original request rather than regenerated thermal identity avoids the earlier overwrite issue.

## Supplied execution evidence inspected

- `solar-prepare-finish-r9.log`: 24 focused tests passed (846 skipped).  Its earlier warnings are historical pre-join evidence, not a strict-lint claim.
- `daylight-join-r10-workspace-clippy.log`: workspace all-target clippy completes successfully.  I did not run Cargo.
- Python hashes match the supplied identities: oracle `6c0a222b…`, optics `2ab9a57d…`, selfcheck `76baaa0f…`, carried `83db336f…`.  Retained logs truthfully show two earlier environment/API failures and a later selfcheck PASS; the carried SW predicate records accepted-equal and three meaningful mutant rejections with `trajectory: NOT_RUN`.

## Required workflow evidence still missing

This static component readiness PASS is not workflow acceptance: the full-workspace regression/gates are running, and no full ordinary daylight day, original CLI result, or qualified trajectory result has been produced in this scope.  Those remain mandatory before any broader or default claim.

## Bounded verdict

**PASS — static readiness and focused-evidence QA only.**  The reviewed increment is fit to proceed to the pending workflow execution; no full-day, full-B, security, performance, or default-adoption acceptance is implied.

## Python oracle / carried-reference extension

**Static findings:** no blocking defect found in the assigned Python scope.

- `native_b_daylight_oracle.py` admits only a closed, SHA-bound input/output manifest; duplicate JSON keys, non-finite/bool numerics, wrong source/input/thermal/raw identities, and changed pre-result tolerance maps fail before calculation.  Its 35-state layout names the added `AGE=32`, `SNOW_SW=33`, and `LITTER_SW=34` coordinates and preserves the no-result-bearing posture until an output-bound case is supplied.
- `native_b_daylight_optics.py` imports the independently reviewed solar reference by SHA, validates raw basis identity and the 33 mass nodes, allocates each hourly four-group forcing once across the actual two-clock mask, and computes the raw 5-band/direct-diffuse receipts at 100 dps.  It rejects dark-clock SW, malformed masks, non-finite/negative forcing, nonpassive aggregate/interpolation, and invalid mass/cover/cosine rather than repairing them.
- The selfcheck exercises the 35-state bare RHS equivalence at zero SW, a positive real four-group response into the two new receiver slots, three real radiation classes (dark, sunrise, daylight), and seven concrete wire corruptions (hourly, clock allocation, mask, cosine, raw-source SHA, UTC day, and type).  These are predicate/receiver checks, not tuple-shape checks.
- The carried helper independently reconstructs the bare prefix from frozen right-endpoint input receipts and proves that seed mass, enthalpy, and every cover field agree before conditional occupied integration begins.  It then carries its own 35-state seed in each arm, refuses cache/step identity mismatches, uses first mass plus every P/F/-L operand for the gross fold, and fails its main process when either producer comparison or the frozen history/SW refinement predicate fails.  It does not relabel this conditional diagnostic as a producer qualification.

**Supplied execution evidence inspected:** the retained later selfcheck PASS records 35 states, three accepted radiation classes, and seven rejected mutations; earlier environment/API failures remain visibly retained.  The carried predicate selftest records equality acceptance plus swapped, doubled, and over-tolerance rejection, with `trajectory: NOT_RUN`.  I did not execute either script.

**Disposition:** PASS for this Python QA extension.  It does not close the separately missing output-bound full-day run, real CLI evidence, full-workspace gates, or trajectory/default qualification.

## Same-review bare-SW / signed-delta fix verification

**Static:** accepted final hashes are oracle `11029f0831695e8d1bbaaddd548f93ae0166907694b997bfbaece55a76a53260`, optics `a84e3ecf5d5659f6099d5c99953d151d222f2c426a82652431082a6b83341005`, selfcheck `9a74a0cb89d52785c581df897fb5385d53ea252e83a470dbbed297e1ddd2325c`, and carried helper `c5fa625f7ab719f90996f0ba451f5cc2a6488bf65af2513a1be43c03296bcfb8`.  Rejected `09bed…` is not accepted.

The optics helper now produces `(snow,total-litter,bare-litter,signed-delta)` at mp100 and enforces the local `total == bare + delta` identity at `1e-80`.  Bare litter is asserted mass-independent across all 33 raw nodes and retained as an exact scalar, not interpolated.  The shared diagnostic correctly requires the 21-element gross map and reads the appended litter-SW element at `-1`/index 20; it preserves a reconstruction guard after the 1800-s bare conversion.  The full oracle uses that helper in its actual per-clock path.  The selfcheck covers a valid 21-element mapping, rejects a length-20 mapping, and retains the actual gross-comparison double-bare mutation; this is no longer a label-only test.

**Supplied execution evidence inspected:** `native-b-daylight-21gross-mapping-r1.log` records all stated accepted/rejected controls and `trajectory: NOT_RUN`; `native-b-daylight-carried-sw-predicate-r2.log` retains equality plus swapped/doubled/over-tolerance controls.  I did not execute them.

**Disposition:** PASS for this narrow correction.  Prior bounded QA remains applicable.  No trajectory, full-day, Rust-regression, or default conclusion follows.

## Same-review absent-snow predicate verification

**Static:** accepted oracle `3ac73ecc83a5f2cde833454bb663d5273b11bd8daff7fd771851f0bc0de72f09`, optics unchanged `a84e3ecf5d5659f6099d5c99953d151d222f2c426a82652431082a6b83341005`, selfcheck `a7d3ae3575433d8472379c98932b22b75f727f96034471e48094cdc63c381077`, carried `7ab0a33576af4b3b99dac1581c6a683ab4ac9d69e34039f34e8b59cad78adf7c`.

The correction is precise: absent snow now requires its own snow-SW receipt to be zero, while the independently audited ground `q_sw` remains permitted and separately nonnegative.  This matches the legitimate bare-ground daylight behavior and keeps absent radiation forbidden.  The output-side all-snow-flux-zero rule for an absent snow clock remains intact.  No acceptance predicate was broadened beyond the erroneous ground-SW equality.

**Supplied execution evidence inspected:** `native-b-daylight-absent-snow-sw-r2.log` records acceptance of actual bare-ground SW and rejection of a one-field absent-snow-SW mutation, alongside retained radiation, 21-map, and double-bare controls.  I did not execute it.

**Disposition:** PASS for the narrow predicate fix.  The prior pre-trajectory readiness disposition applies; corrected output comparison, trajectory, and default qualification remain unexecuted here.

## Same-review carried-wrapper scope fix verification

**Static:** carried wrapper `8d4f2762622dc56f1a0fbbdd299e3741fe033e83499532bcbb85f20b4352db6c` binds the previously accepted oracle `3ac73ecc…`.  Rejected `7ab…` and `1bf2…` wrappers are not accepted.

`comparison_record` now requires matching clock and scope, marks only the input-only bare prefix `NOT_APPLICABLE`, and marks occupied carried records `EVALUATED` with both SW fields mandatory.  The shared `failed_comparisons` reducer is used by both the actual main path and mixed-record selftest, so an occupied SW mismatch cannot be bypassed by a prefix record.  The selftest covers equal/mixed acceptance and meaningful missing-field, mismatched-scope, and 2e-6 occupied-SW corruption rejection.

**Supplied execution evidence inspected:** `native-b-daylight-carried-scope-r2.log` reports all stated controls PASS and `trajectory: NOT_RUN`.  I did not run Python.

**Disposition:** PASS for the bounded final wrapper correction.  It is ready for the one unchanged-output pair run; that trajectory/result and all broader qualification remain outside this review.

## Final bounded ordinary-prescribed-daylight disposition

**Evidence class: Static review of retained execution evidence.** I did not rerun the CLI, oracle, carried pair, Cargo, or gates.

The retained ordinary CLI record has exit 0 and a 8.726872054990963-s wall time.  The full independent oracle r3 has `result: PASS`; its execution record is exit 0 at the unchanged manifest SHA-256 `706a32464ed0ad73e9a017ca4d43ba133d379e1ee8aa0fd3850955c9f36680e1`.  The carried r4 result binds that same manifest, oracle `3ac73ecc…`, and wrapper `8d4f2762…`; both 48-clock arms report producer PASS with no failed predicates.  All 48 mixed records were compared; the worst history difference is `5.820766091346741e-11`, inside `1e-9`, and the recorded SW refinement controls pass.

The supplied gate record further reports full regression 2962 PASS / 40 skip and successful strict workspace clippy, fmt, auth11, docs, A0, exposure, units, and anti-evasion.  The cargo-deny 10 failure is explicitly retained as pre-existing security/dependency debt, not waived.

**Disposition:** **PASS — ordinary prescribed cold full-day with positive shortwave, bounded milestone only.**  This closes the review’s static/evidence requirements for that exact frozen source/output/manifest combination.  Retained failed r1 import, r2 predicate, and r3 pair-reduction attempts remain failures, not rewritten history.  No conclusion is made for full-B phase/refreeze/drain/disappearance, C-F, security, performance, broad deployment, or default adoption.
