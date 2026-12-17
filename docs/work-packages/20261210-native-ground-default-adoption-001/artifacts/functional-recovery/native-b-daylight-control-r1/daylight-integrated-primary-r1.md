# Daylight integrated primary correctness review R1

Static review only. I did not run Cargo or a result-bearing trajectory. I inspected the frozen reference and Rust sources and supplied nontrajectory/focused evidence. This is not full-B, default-adoption, security, performance, or ordinary-workflow qualification.

Reviewed reference identities:

- `native_b_daylight_oracle.py` SHA-256 `6c0a222ba2a06072a9115126ab1dbd735f202e484a1b1e1ce9dbb4391915e52f`
- `native_b_daylight_optics.py` SHA-256 `2ab9a57d1029e026ee803e9dba971db83786ac6b601ea14fa0ff4014fa846fc2`
- `native_b_daylight_oracle_selfcheck.py` SHA-256 `76baaa0f040d6f3de11df82480373e682167980f461ad3bf8e1d03fc12cfe14e`
- `native_b_daylight_carried_delta_mass_r1.py` SHA-256 `83db336f37c87f1c1bf46caa94a2b8d71cc68ef1566ca396e8a29bc962bb9d0f`

Reviewed Rust identities:

- `native_ground/resolved.rs` SHA-256 `57da7877c0dbc9e1e126d3d5ee21b8aa554037678330b7bfb1b40c88f60ddf24`
- `native_ground/resolved/solver.rs` SHA-256 `984ae3686cd1670bd66a76f07cb0f53d5dc6f0a3e79764563104d2da27eff34f`
- `native_ground/resolved/raw_optics.rs` SHA-256 `8da4955a9e4f1630dae916b71d112c18607bdd59fb4423e22bcb7c2ec16d5306`
- `native_ground/resolved/fixed256.rs` SHA-256 `06b7c08f898d5aa517a559d1b9b2fe52eda2d27afec91c3abc8b574cc37a61ba`
- `native_ground/resolved/solar_slab.rs` SHA-256 `7a91af3b3b8e9ce3d727c78a1d68643d0964c3cf27daa009916e140a021a5a70`

## Findings

1. **HIGH — required independent four-operand reconstruction is incomplete.** `native_b_daylight_optics.py:67-91` collapses the occupied litter result directly to total `floor_net`, and `native_b_daylight_oracle.py:335-358,1844-1853` integrates and compares only that total litter shortwave. This can compare final published `q_sw`, but it does not independently retain the NG39 signed `litter_sw_change_from_bare_w_m2` operand or demonstrate the required `bare SW + signed delta` once-only handoff. The current radiation mutations exercise wire custody and aggregate receipts, not a doubled-bare or corrupted-delta predicate. The production Rust appears statically correct at `solver.rs:274-300,635-703`: it returns the four ordered operands and applies `r.qsw + change`, but NG39 explicitly requires independent four-operand reconstruction for qualification. Minimal correction: at mp100 retain snow, total litter, exact bare litter, and signed delta; require `total = bare + delta` before binary64 projection; retain the 35-state RHS with index 34 as total; reconstruct per-clock `bare_J = bare_W * 1800` and `delta_J = total_integral_J - bare_J`; compare published total to their once-only sum; and make a doubled-bare mutation fail that actual comparison predicate. A redundant integral state or producer instrumentation is not required.

2. **MEDIUM, nonblocking at this frozen cut — occupied request-identity focused evidence is missing.** The source fix is present: both `resolved.rs:1046-1064` and `resolved.rs:1182-1205` retain the original hourly `request.clone()` while the private cloned interval carries the thermal interval ID and allocated shortwave. The focused identity assertion at `resolved.rs:1979-1983` exercises only the bare branch, while the occupied positive-shortwave test at `resolved.rs:2293-2320` discards its records. The mandatory serialized CLI/oracle input join directly covers occupied custody, so this does not block static source readiness. Add the smallest durable occupied assertion when this source next opens rather than changing the frozen cut solely for optional focused duplication.

3. **LOW, nonblocking — GenericCold comments still describe a zero-shortwave-only regime.** `solver.rs:1050-1056` calls the entry a “zero-shortwave” clock and its lint reason names a zero-SW domain although NG39 and this source admit positive SW. Arithmetic and guards are unaffected. Correct the wording when the source next opens.

## Verified static behavior

- The daylight oracle is a localized extension of the accepted cold oracle: the accepted 33 coordinates remain unchanged, age stays at index 32, and snow/litter SW gross integrals occupy indices 33/34. The endpoint operation leaves those integrals untouched. Frozen DOP853 tolerances, 10-s/3-s refinement limits, mass/energy/history tolerances, cold RHS, PC5 checks, ground audit, and publication-fold logic are unchanged outside the localized solar additions.
- The reference imports the authenticated raw basis, uses the reviewed hash-pinned mp slab equations, keeps direct and diffuse raw triples/normalized NIR weights distinct, uses horizontal direct irradiance at the reconstructed effective cosine without cosine division, and uses diffuse incidence at `mu=1`. Exact hourly allocation and NOAA 4/s versus 16/s geometry are reconstructed from input binding/site/calendar rather than trusted from output.
- The carried helper is a localized adaptation of the accepted independently carried delta-mass helper: it runs separate 10-s and 3-s arms, never copies a producer terminal state between arms, retains the fixed first-mass gross fold and full cover/history carry, and adds the unchanged `1e-6 J m^-2` snow/litter SW refinement predicate. Its selfcheck is nontrajectory evidence only.
- The Rust path installs each half-clock allocation before both bare and occupied execution. It preserves the original hourly request in the immutable record while using a private thermal-interval clone for execution. Occupied preparation binds exact group bits, cover, longwave, and effective cosine; the solver applies snow SW once, bare litter SW plus signed occupied-minus-bare delta once, and both longwave operands once. Closure and publication retain snow SW and total litter `q_sw` separately. Candidate cloning preserves rollback if either half-clock fails.
- Previously accepted fixed-256, slab, raw getter, one-layer domain, spectral weighting, and component evidence were reused rather than reopened. Supplied logs report the current focused selection `16 PASS / 859 skipped`, strict workspace all-target Clippy PASS, and fmt PASS. These logs are inspected evidence, not commands I ran.

## Residual risk and missing execution

- No authentic daylight CLI, independent full oracle, independently carried 10-s/3-s pair, unchanged dark-control byte comparison, or full critical regression had run at this review point. Static/selfcheck evidence cannot substitute for those workflows.
- Full-B phase crossing/disappearance, default activation, security qualification, and performance acceptance remain outside this bounded review and HOLD.

## R1 verdict

**Rust static readiness: PASS** for the frozen integration cut, with findings 2 and 3 explicitly nonblocking and the mandatory authentic input join/full regression still pending.

**Reference readiness: HOLD** for the planned authentic comparison because finding 1 leaves required NG39 independent reconstruction incomplete. No static reference claim is converted into workflow acceptance.

## Same-review fix verification R2

Static verification only; no trajectory or Cargo command was run by this reviewer. The Rust identities above remain unchanged. Corrected reference identities are:

- `native_b_daylight_oracle.py` SHA-256 `11029f0831695e8d1bbaaddd548f93ae0166907694b997bfbaece55a76a53260`
- `native_b_daylight_optics.py` SHA-256 `a84e3ecf5d5659f6099d5c99953d151d222f2c426a82652431082a6b83341005`
- `native_b_daylight_oracle_selfcheck.py` SHA-256 `9a74a0cb89d52785c581df897fb5385d53ea252e83a470dbbed297e1ddd2325c`
- `native_b_daylight_carried_delta_mass_r1.py` SHA-256 `c5fa625f7ab719f90996f0ba451f5cc2a6488bf65af2513a1be43c03296bcfb8`

Finding 1 is closed:

- The mp100 optical reconstruction now retains snow total, occupied litter total, analytic bare litter, and signed occupied-minus-bare delta. Direct/diffuse VIS and separately normalized NIR weights remain distinct. At each authenticated mass node it constructs `delta = total - bare`, checks the local algebraic identity with the documented `1e-80` mp arithmetic roundoff bound, and requires all 33 bare values for each clock to be exactly identical before retaining one scalar. The `1e-80` bound is confined to this mp100 algebraic check; it is not a producer tolerance, physical acceptance limit, or replacement for the frozen `1e-6 J m^-2` comparison.
- The 35-state RHS is unchanged in meaning: index 33 integrates snow SW and index 34 integrates total occupied litter SW. The stage guard independently evaluates total, bare, and signed delta and checks their binary64 reconstruction; no redundant state, clipping, or normalization was introduced.
- `litter_component_diagnostics` requires the actual 21-gross vector, selects its final litter-SW element, reconstructs the clock-constant `bare_J = bare_W * 1800`, and obtains the signed delta with `math.fsum(total, -bare)`. The first correction's out-of-range index was rejected before trajectory; the frozen helper uses `gross_increment[-1]` and explicitly rejects a 20-element vector.
- `run_v2` uses the shared `gross_comparison_predicate` for each actual published gross. The nontrajectory control supplies a valid 21-gross vector and rejects a published litter total with bare absorption added a second time through that same predicate. Supplied `native-b-daylight-21gross-mapping-r1.log` reports accepted mapping, rejected bad cardinality, rejected double-bare gross, three accepted radiation cases, and seven rejected custody mutations. The repinned carried helper selfcheck retains equal acceptance and swapped/doubled/over-tolerance rejection. These are inspected nontrajectory checks, not a result-bearing comparison.

### R2 residual risk and verdict

Findings 2 and 3 remain explicitly nonblocking and unchanged. The authentic daylight CLI, full independent oracle, independently carried 10-s/3-s pair, unchanged dark-control byte comparison, and full critical regression still must run against the exact frozen sources; their outcomes cannot be inferred from these selfchecks.

**Bounded pre-execution verdict: PASS.** The corrected reference and unchanged Rust integration are statically ready for the package's prospectively frozen authentic workflows. This PASS closes the R1 reference blocker only; it does not claim a successful trajectory, full-B phase/disappearance support, default adoption, security qualification, or performance acceptance.

## Same-review checker correction R3

The first authentic daylight CLI completed successfully and produced the immutable sink used by this correction, but the R2 oracle stopped in pre-trajectory sink validation because it incorrectly required both snow SW and bare-ground SW to be zero whenever `pre_snow` was absent. This was a checker defect: NG39 retains ordinary bare-ground absorption before snow exists; only the nonexistent snow receiver must be zero. The producer was not rerun for this correction.

Corrected reference identities:

- `native_b_daylight_oracle.py` SHA-256 `3ac73ecc83a5f2cde833454bb663d5273b11bd8daff7fd771851f0bc0de72f09`
- `native_b_daylight_optics.py` SHA-256 `a84e3ecf5d5659f6099d5c99953d151d222f2c426a82652431082a6b83341005` (unchanged)
- `native_b_daylight_oracle_selfcheck.py` SHA-256 `a7d3ae3575433d8472379c98932b22b75f727f96034471e48094cdc63c381077`
- `native_b_daylight_carried_delta_mass_r1.py` SHA-256 `7ab0a33576af4b3b99dac1581c6a683ab4ac9d69e34039f34e8b59cad78adf7c`

Static fix verification PASS:

- `check_v2_cold_sink` still rejects negative snow or ground SW. When `pre_snow` is absent it now requires only `snow.sw_j_m2 == 0`; it does not exempt or bypass the existing ground ledger audits.
- The supplied nontrajectory check loads the actual immutable daylight sink, proves clock 0 has absent pre-snow and positive bare-ground `q_sw`, and passes the complete sink validator. A cloned sink with absent-snow `snow.sw_j_m2 = 1` rejects through that same validator. `native-b-daylight-absent-snow-sw-r2.log` reports both the accepted bare-ground case and rejected absent-snow receiver mutation alongside the retained mapping, double-bare, and radiation controls.
- The carried helper pins the corrected oracle hash. Optical equations, 35-state RHS, gross mapping, physical tolerances, integration tolerances, and producer bytes are unchanged.

**R3 verdict: PASS for reusing the immutable daylight output in the corrected full oracle and carried-reference workflows.** This is checker-fix acceptance, not acceptance of those result-bearing workflows before their successful completion.

## Same-review carried-wrapper correction R4

The corrected full oracle at SHA-256 `3ac73ecc83a5f2cde833454bb663d5273b11bd8daff7fd771851f0bc0de72f09` subsequently completed successfully on the immutable daylight output: 38 occupied clocks, zero failed predicates, and largest reported gross-energy difference `8.7894e-9 J m^-2`. The first carried-pair invocation completed both numerical arms but its final reduction incorrectly applied occupied SW fields to input-only bare-prefix records. No integration result was accepted from that failed reduction.

Final wrapper identity: `native_b_daylight_carried_delta_mass_r1.py` SHA-256 `8d4f2762622dc56f1a0fbbdd299e3741fe033e83499532bcbb85f20b4352db6c`. The two rejected intermediate wrappers are preserved separately at their prior hashes.

Static fix verification PASS:

- `comparison_record` first requires equal clock and scope. Bare-prefix rows retain mass, fraction, and frozen history comparisons and explicitly mark SW refinement `NOT_APPLICABLE`; occupied rows mark it `EVALUATED` and require both snow and litter SW fields through the unchanged `1e-6 J m^-2` predicate. Unknown/mismatched scope and missing occupied SW reject.
- `failed_comparisons` is the single final reduction used by both main and selfcheck. Its mixed bare/occupied control passes equal records and rejects an occupied litter-SW error of `2e-6 J m^-2`. This directly exercises the branch and reduction that previously raised `KeyError`, rather than only testing the component predicate.
- Oracle, manifest, producer output, integration equations, arm state carry, and all physical tolerances remain unchanged. Supplied `native-b-daylight-carried-scope-r2.log` and Python compilation pass; I inspected rather than ran them.

**R4 verdict: PASS to rerun only the final carried pair on the unchanged immutable output.** The successful full-oracle result can be reused. Ordinary-daylight scientific acceptance still depends on the corrected carried pair completing with no producer or refinement failures; this wrapper review does not predict that result.

## Final bounded scientific disposition R5

Static evidence inspection plus review of retained executed results; I did not rerun Cargo, the producer, or either numerical reference.

### Findings

No blocking correctness or scientific finding remains for the exact prescribed ordinary cold full-day positive-shortwave milestone bound below.

The two earlier nonblocking source findings remain unchanged: the focused occupied-request assertion is absent, although the authentic serialized input/output join covers that custody in this workflow, and two GenericCold comments still describe the former zero-shortwave regime. Neither changes arithmetic, identity, rollback, or the result evaluated here. They should be corrected at the next source opening but do not require another result-bearing run.

### Source, input, and output binding

- The comparison manifest SHA-256 is `706a32464ed0ad73e9a017ca4d43ba133d379e1ee8aa0fd3850955c9f36680e1`. It binds source commit `dbdfb0df7b3d7b085d1cb61e8f8579fdfa2ad87b`, source patch SHA-256 `f7b5f2308de9139305ff78ca3f38117f06e73648e9cc139e33c0ffb1dbea64d4`, daylight input SHA-256 `366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72`, and output SHA-256 `55fe76be14b1176d38f78c8711b6872565467587d7f9794c3df2d4d8b7a8deca`.
- The frozen release binary SHA-256 is `b595d9a57615c308971b055ee0ad48535b71e5498debaedae44d52e356a4d10c`. Its authentic daylight CLI completed with exit 0 in 8.726872054990963 seconds. The same binary reproduced the unchanged dark-control output byte-for-byte. These are workflow and regression observations, not deployment-performance qualification.
- Frozen source regression reports 2962 tests passed and 40 skipped; strict workspace all-target Clippy, formatting, auth11, documentation/doctests, A0, exposure, units, and anti-evasion checks passed. Cargo-deny still reports the ten inherited advisory/yanked findings, so security and release/default qualification remain blocked.

### Independent scientific results

- Full-oracle report `native-b-daylight-oracle-r3.json`, SHA-256 `ca95d2034de56690524d7fcb51fe3c8eecc4d860d93ac27419b5224541bfb63d`, completed with exit 0 against oracle SHA-256 `3ac73ecc83a5f2cde833454bb663d5273b11bd8daff7fd771851f0bc0de72f09` and the exact manifest above. All 38 occupied clocks passed with zero failed predicates. Maximum absolute differences were `5.204170427930421e-18 kg m^-2` for snow mass, `1.7053025658242404e-12 J m^-2` for snow enthalpy, `6.437450399132683e-19 kg m^-2` for gross mass, and `8.789356797933578e-9 J m^-2` for gross energy, inside the frozen limits.
- Independently carried report `native-b-daylight-carried-r4.json`, SHA-256 `e73608a049783c967784dd8784b40a4d4f6d440bcd4a97bbeb88bdc243c1c954`, completed with exit 0 using wrapper SHA-256 `8d4f2762622dc56f1a0fbbdd299e3741fe033e83499532bcbb85f20b4352db6c`, the same oracle, and the same manifest. Both 10-second and 3-second arms reported no producer-comparison failures. The maximum history difference was `5.820766091346741e-11 kg m^-2` against `1e-9`; maximum snow- and litter-shortwave refinement differences were `5.343281372915953e-12 J m^-2` and `1.862645149230957e-8 J m^-2` against `1e-6`.
- The carried report deliberately labels its isolated conditional diagnostic `qualification_result: NOT_ASSESSED`; this label is preserved. It is not treated as standalone workflow qualification. Its recorded history/refinement PASS and producer comparisons supply the independent carried-reference evidence when combined with the successful full oracle and authentic frozen producer workflow.
- Rejected invocation, predicate, mapping, and wrapper attempts remain retained as failure history. No failed result was relabeled as acceptance evidence and no input, producer output, equation, threshold, or tolerance changed after measurement.

### Residual risk and explicit HOLDs

This evidence covers one prescribed cold full day with the frozen ordinary positive-shortwave forcing and support. It does not establish phase crossing, melt/refreeze, drainage, snow disappearance, later full-B regimes, C-F, security, default activation, broad deployment, or whole-run/runtime-budget qualification. The observed 8.727-second CLI wall time is not a deployable runtime measurement. Those scopes remain HOLD.

### R5 verdict

**PASS — bounded scientific acceptance for the exact ordinary prescribed cold full-day positive-shortwave milestone.** The frozen producer, publication, independent full oracle, and independently carried 10-second/3-second references agree within the prospectively frozen predicates. This PASS is intentionally narrower than full-B or qualified default adoption and grants no waiver for the remaining security, performance, phase-transition, or downstream-regime gates.
