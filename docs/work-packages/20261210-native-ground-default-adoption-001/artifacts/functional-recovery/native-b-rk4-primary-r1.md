# GenericCold RK4 temporal-support diagnostic primary review r1

Reviewer: `native_recovery_correctness` (independent primary correctness).

**Static:** reviewed frozen `solver.rs`
`7bc83f158fa152413ed6f13cf52b5f58a8a2703baa6600a2fb420d815a0f27cb`
and `native_b_rk4_temporal_postprocess.py`
`0f293300838e1efeeb25294080892cd213ba41c71ba1428a2bea6432a55d7e17`.
I did not run Cargo or any diagnostic arm.

## Findings

### HIGH — the reconstructed clock-10 owner omits the occupied snow transaction

`original_clock_ten_seed` rebuilds the frozen ground state and cover but never
installs clock 10's non-null `pre_snow` as the owner's occupied GenericCold
event, and it does not restore that arrival's endpoint lineage. The frozen
output shows clock 9 creates snow and clock 10 starts occupied. As written,
clock 10 enters the bare branch; `raw_clock_report` then encounters a record
without an occupied report and aborts before the intended integration.

Reconstruct the exact frozen clock-10 snow mass, enthalpy, age/material state,
stage, carried cover, and prior arrival identity/receipt history. Before any
arm, prove the first proposal's pre-snow, pre-cover, pre-ground, and lineage
bit-match the frozen clock-10 seed. Do not copy later producer terminal states.

### HIGH — the raw schema loses arm identity and cannot validate three-arm output

Each printed array contains six records but neither its envelope nor
`Rk4RawClockReport` identifies the cap. The Python reader flattens all arrays,
so rows cannot be reliably assigned to `60`, `1800/2048`, or `1800/4096` s and
cannot prove six unique clocks per arm. Emit and validate an exact arm/cap
identity and reject anything other than three arms with clocks 10 through 15
exactly once.

### HIGH — no default-cap reproduction proves that the harness is faithful

The 60-s arm is not compared with the retained original producer clocks.
Require it to reproduce the frozen clock-10-through-15 state, cover, gross,
endpoint, and mesh-relevant outputs under the existing exact/quantity rules.
The known producer-versus-reference history failure must be reported as data,
not cause this baseline check to abort. Without this control, a malformed seed
or transaction path could create an apparently convergent three-arm result.

### HIGH — the postprocessor's reference and mass comparisons are incorrect or absent

For a positive endpoint clock, the script treats the reference row's current
`snow_mass_kg_m2` as the reference pre-mass. That field is the post-endpoint
mass; the pre-mass is the preceding clock's carried post-mass. The derived
amplification is therefore wrong. The script also derives values only against
the fine reference, merely copies the coarse reference, and emits
`M0+P+F-L` without comparing it with reported post-mass.

For every arm/clock, validate finite operands, reconstruct and check the mass
balance under the frozen mass limit, and calculate deltas against both carried
reference arms using each reference's actual prior carried state.

### MEDIUM — endpoint and inverse-cover decomposition are not auditable

The raw schema collapses Null and Zero into absent optional mass. Preserve the
endpoint seal kind and require strictly positive finite P for the inverse path.
For positive, uncapped updates, reconstruct both producer and reference
denominators from their own post-fraction and N, calculate the declared
constant-D mass contribution, and report the actual-minus-predicted remainder.
Use distinct null reasons for Null, Zero, no inverse update, or the canonical
history cap; do not silently return `None` for all of them.

### MEDIUM — reporter integrity and custody checks are missing

Reject missing/duplicate arms or clocks, nonfinite values, absent reference
clocks, unordered/missing accepted-support extrema, support exceeding its arm
cap, and mass reconstruction failure. Bind the report to hashes of the frozen
input/output, carried-reference log, solver, and postprocessor. Add focused
negative checks demonstrating those corruptions fail; Python compilation alone
does not establish a scientific diagnostic.

## Accepted portions and evidence limits

The cap override is test-only, GenericCold-only, thread-local, non-Send, and
restored on drop. The supplied scoped/nested/unwind/thread tests meaningfully
guard leakage. Support telemetry records the accepted coarse proposal `h`
rather than either accepted half-step, which matches the stated diagnostic.
The normal propose/bind/finish transaction is the correct path once the seed
and reporting defects are fixed. No production selector, tolerance, input,
oracle, or physics change is justified by this review.

## Disposition

**HOLD before the one-batch three-arm execution.** No result-bearing RK4 arm has
run. Any corrected run remains diagnostic-only and cannot qualify the producer,
trajectory, full B, performance, or default adoption.
