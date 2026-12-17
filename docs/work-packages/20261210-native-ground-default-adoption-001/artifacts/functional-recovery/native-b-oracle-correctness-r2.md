Reviewer: native_recovery_correctness. Original response.

Evidence class: **Static only**. I inspected the frozen oracle and protocol against
SC-NATIVEPARAM-001 revision 17 and SC-NATIVEGROUND-001 revision 37. I did not run
the self-check, a producer, or a result-bearing trajectory.

Verdict: **HOLD before the first result-bearing V2 measurement.**

**Reviewer correction:** My original response incorrectly read NativeParam
revision 17's `n==10` as ten days. It means ten soil layers across the native
parameter, seed, and hydraulic vectors. V2 permits one or more days. The finding
below is corrected accordingly; the multi-day all-days-preflight and global
ordinal requirements remain applicable.

## Findings

1. **HIGH — The result-bearing path executes synthetic corruption checks before
   reconstruction and cannot handle a valid multi-day V2 run.**

   - `native_b_oracle.py:418-437` collects clocks from every day, while
     `validate_v2_join` and `run_v2` require exactly 48 at lines 442-443 and
     1016-1017. Revision 17 permits one or more days and requires all supplied
     days to be preflighted. A valid multi-day input is therefore rejected rather
     than completely preflighted and then selecting the identity-bound comparison
     day. A valid one-day input is not rejected by this cardinality alone.
   - `run_v2` lines 979-1015 embeds the synthetic first-arrival and radiation
     negatives in the actual comparison path. It changes clock 0's poststate but
     does not change clock 1's prestate; the newly enforced snow/cover continuity
     therefore rejects the synthetic record before any actual integration. A
     fully corrected binding join would also reject its fabricated receipt.

   Move these synthetic cases to `selfcheck()` only. Select the frozen comparison
   day by its bound identity after completely preflighting every supplied day,
   while retaining the whole run for uniqueness, chronology, and custody checks.

2. **HIGH — H1 remains materially open: parsing is not recursively closed and
   input/output custody is not joined to the immutable run binding.**

   `extract_v2_control` lines 406-437 closes only the run and support outer maps.
   It does not close or validate `run_binding`, lane, initial, hydraulics,
   plant-free state, DayV2, requests, input clocks, site, raw-basis, or the exact
   provenance grammars. Raw custody checks only the digest, omitting the fixed
   basis ID and byte length; cover provenance is accepted as any nonempty map.
   The support site is not bound to the run provider/area and the frozen control's
   sigma is not bound to 25 m.

   `validate_v2_join` lines 440-517 has no run-binding or sink header argument.
   Consequently a consistently crossed input/output run can pass: run/source/
   external tile/provider/area/area_m2, sink day/date, receipt source and complete
   provenance, and output day identity are not compared to the enclosing binding.
   Numeric SnowCover slots `tile=0,provider=0` are not enforced. `ordinal` and
   receipt ordinals are compared to local `enumerate`, while revision 17 requires
   global `48*d+k`; second-day clock 48 is rejected. The output can therefore be
   wrong both by accepting foreign slot/binding combinations and by rejecting the
   required global chronology. Checked-u64 arithmetic, the combined interval-ID
   namespace, support/date equality, and exact initial/final cold endpoints are
   also absent.

   Required correction is one closed, binding-first V2 join: recursively validate
   the full RunV2/DayV2/SinkV2 grammar; bind support, day, request, receipt,
   radiation and output identities to the same immutable run/day; enforce slots
   0/0; use checked global ordinals and relative supports; and prove global ID and
   receipt uniqueness before numerical work.

3. **HIGH — H3 chronology improved, but the detailed ground/hydraulic chain and
   initial cover custody are still not established.**

   Lines 490-517 now enforce snow/cover post-to-pre carry and reconstruct a bare
   endpoint arrival, which closes part of the original finding. However the first
   pre-cover is not reconstructed from the required bare state, supplied sigma,
   provenance, and ordinal-0 cursor; `pre_cover.next_clock` is never required to
   equal the current clock; and the post cursor omits exact end support. The top
   cold initial/final states and covers are not equated to clock 0/47 endpoints.

   `v2_ground_fold` independently closes each detailed litter/soil receiver and
   checks the two contacts' hourly aggregate, but it does not establish detailed
   ground post/pre continuity or the authoritative sequencing in which the second
   thermal clock precedes exactly one hourly hydraulic transaction. The 48
   detailed states/ledgers are not joined to the corresponding 24 hourly
   pre/post states and once-only hydraulic edge/partition record. Rechecking a
   partition algebraically at lines 640-649 does not prove that it is the unique
   transaction following that clock pair.

   Add the exact revision-37 initial/cursor chain and the revision-36 48-to-24
   state/transaction join, including a negative for a duplicated, omitted, or
   displaced hourly hydraulic posting.

4. **MEDIUM — H2's gross mapping is now present, but complete comparison evidence
   is still missing.**

   Lines 1037-1071 correctly compare all nineteen stored gross increments and an
   absolute cumulative discrepancy; the ground sensible sign is correctly
   converted from inward RHS to outward ledger convention. Refinement still
   compares a derived mean age (`coarse[-1]/coarse[0]`) rather than the carried
   extensive age moment required by the protocol, and uses a hard-coded tolerance
   instead of a frozen quantity-specific refinement tolerance. Published snow SW
   and detailed litter SW are not required to be zero: `assert_dark_radiation`
   only checks radiation custody arrays, so a nonzero published SW operand can be
   balanced and accepted in this zero-SW control.

   Compare the extensive age moment directly under a frozen refinement tolerance,
   and bind every published SW integral to the zero request/radiation forcing.

5. **MEDIUM — H5 remains open for RHS fail-closed domains, calendar custody, and
   quantity-specific tolerances.**

   `forcing_from_v2` lines 524-546 converts arrays and evaluates logarithms,
   powers, conductivity, resistance and `snow_mass/cover` without complete finite
   and physical-domain preflight. Missing guards include positive/finite pressure,
   temperature, reference-height minus displacement, roughnesses, material
   capacities/conductivities/resistances, layer depth/porosity/solid properties,
   and positive occupied cover. Invalid input can reach NumPy as NaN/Inf or a
   runtime warning instead of a closed unsupported-domain error.

   `assert_dark_radiation` lines 929-961 ignores `utc_year`, uses elapsed seconds
   modulo 24 without adding `Binding.epoch_utc`, and never derives/compares the
   DayIdentity date. It therefore does not prove the NOAA geometry's relative
   epoch/calendar custody. Geometric daylight with prescribed zero SW remains
   valid; the correction is to bind the actual mask and effective cosine to the
   run epoch, site, DayIdentity date and relative clock, while continuing to reject
   any nonzero SW pending the separate solar oracle.

   Finally, lines 1052-1053 reuse `mass_kg_m2` tolerance for dimensionless cover
   fraction/shape, metre-valued sigma, and mass-valued history/drainage. Freeze
   quantity-specific comparison/refinement tolerances (or exact identities where
   required), and reject missing/unknown tolerance fields. `fold_v2_day` also uses
   only hard absolute combined limits at lines 660-664 instead of retaining the
   required scale-dependent daily check as an additional predicate.

## Verified corrections and residual risk

- The independent signed longwave equations and donor-specific vapor convention
  remain consistent in this scope.
- The nineteen gross-integral mapping, per-clock/prefix gross discrepancies, and
  the inward-RHS/outward-ledger sensible conversion are present.
- Cross-clock snow/cover carry, bare right-endpoint arrival reconstruction,
  derived snow temperature, absent-clock snow zeros, and receipt equality were
  added, but they do not close the binding and ground-transaction findings above.
- H4's daily snow scale now uses the global day endpoints once plus uncancelled
  clock operands, and an absolute snow prefix fold is present. Its correctness is
  still contingent on the missing top-level endpoint/binding chain.
- H6 is reused as closed by the separately reviewed raw-tail r3 evidence and was
  not reopened here.
- The accepted adapted V1 audit body was reused unchanged and was not re-reviewed.

The protocol still cites NativeGround revision 36 and NativeParam revision 16;
the frozen implementation depends on the adopted revision-37/revision-17
identity, cover, daily-scale, and wire obligations and must name those authorities.
No actual V2 fixture/output exists, so this review is not trajectory, full-B, or
default qualification.

Reviewed hashes:

- Oracle: `128eb119e618fb76ec029713033c430df1ac9aadce67b7758afc813335a38d40`
- Protocol: `a3dffde9d34617f2051f9e087a18daf024d2ddf37e952ca8134a3472153e5392`
