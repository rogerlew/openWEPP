# R9 and full-96 independent-reference correctness review

Reviewer: `/root/correctness` (independent correctness review). Scope was the frozen R9 wet/bare controller and its retained two-arm results, the warm-phase crossing regression, and the full-96 assembler/results. This is not production acceptance.

Static: inspected `wet-bare-r9.source.py` SHA-256 `73ee213e9b42f1b8ee09a14e58a902b3bd36aa22631515d0e2e8c8474c13b2fe`, `compare-wet-bare-r9.source.py` SHA-256 `041b9f6fdd0116a747d9046dd60da6675904c5a66d50740df30ad875afc47264`, `warm_wet_phase_crossing_regression.py` SHA-256 `65dc5ceeff1289333ec4252d3d5e987edc70ef21282c58509822c8b3b03c5832`, `assemble_full96_reference.py` SHA-256 `1b869f167dd440b548ee4c41119b2db9767937ca26e3d7e036d3050ceebd03ed`, their primary inputs, retained arm outputs, comparison output, commands, and exit records.

Ran: recomputed the stated source/result hashes; reran the frozen R9 comparator against the retained arms, which exited 0 with `PASS`, 44 rows per arm, and zero physical/protocol failures. Inspected both clock-54 traces: each contains chronological `warm-to-plateau` and `liquid-to-ice` localized events with distinct two-half closures and sub-`1e-6 s` cross-arm event-time differences. A direct run of the warm-crossing helper was attempted but was NOT RUN successfully: the repository `.venv` could not load NumPy (`libstdc++.so.6` outside the dev shell, then `libz.so.1` inside it). No retained helper output/exit artifact was present.

## Findings

### High — the full-96 `PASS` does not calculate daily or two-day conservation

`artifacts/independent-audit/assemble_full96_reference.py:13-19,35-40` recursively finds fields whose names contain `residual`, takes maxima of already-computed per-row residuals, and defines `two_day_uncancelled_closure` as the maximum of those two daily maxima. It never reconstructs either day's mass/energy balance from global initial/final owner stores and summed gross external operands, and it never reconstructs the two-day balance by telescoping the stores and gross receipts. Consequently `full96-r9-arm10.json` SHA-256 `43f645fb659537186877eec7df8ed4bad45409d24d80a6c7772c8e50a5034b73` and `full96-r9-arm3.json` SHA-256 `3b22745ad1491c34b867817ae905b98dd99a6c9427c68fa57a567ad8e97e0308` cannot truthfully report `status:"PASS"`, `daily_uncancelled_closure`, or `two_day_uncancelled_closure`. They are diagnostic chronology summaries until an operand-based reconstruction exists.

Required correction: independently sum each retained gross external mass/energy operand, telescope every required initial/final owner store for each day and the two-day interval, preserve phase/directional operands rather than mining field names, and apply the declared absolute/relative closure predicates to those reconstructed residuals. Preserve the current outputs as failed/diagnostic evidence rather than relabeling them retrospectively.

### High — the assembler does not establish 0..95 state/history custody or a full-run arm comparison

`assemble_full96_reference.py:22-33` checks only tail status/cardinality, ordinal ranges, selected local residual fields, and positivity of `contact_melt + common_melt`; it does not:

- require an accepted status/schema/control identity for the prefix and contact inputs (the loaded `contact-event-r45-r11.raw.json` currently has top-level `status:"REFERENCE_FAILURE"` and `numerical_agreement:"PENDING_PRODUCER_TRACE"`);
- verify exact terminal/pre joins at r13 clock 9 to r11 clock 10, every r11 row, r11 clock 51 through the contact projection/common-node seed, or every R9 tail row/terminal witness;
- bind the common control/forcing and expected frozen source identities across all three segments;
- reconstruct History A or prove D52 is committed once and becomes clock-53 prior drainage. Lines 30-33 merely compute two scalars and require `D52>0` and `D53==0`; they do not join those values to the history state/receipt transaction or exclude double transfer;
- compare assembled arm 10 and arm 3 over clocks 0..95. The verified frozen comparator covers only R9 clocks 52..95.

Chronology labels and recorded file hashes at lines 34 and 40 are not these custody checks. Required correction: fail closed on unaccepted segment status unless an explicitly authorized accepted subset and its predicates are bound; validate exact state, history, identity, and receipt joins; demonstrate contact plus finite-time melt enters D52 exactly once and D53 is the resulting next-clock history input; and run a frozen full-96 arm comparison over all physical states, receipts, events, and identities.

## Accepted bounded portion

No R9 controller blocker was found in the reviewed scope. `wet-bare-r9.source.py:320-335` evaluates actual rates, applies active-vapor precedence, rechecks the ordinary and direction-aware warm CFL before the Euler candidate, and only then applies the endpoint certificate. Lines 198-235 admit a genuine unchanged-mass warm crossing only as a certified candidate; lines 381-487 inspect both sequential fine halves, localize the earliest competing event from the immutable start, recheck full/two-half LTE and both half closures, and commit only the localized fine endpoint. Exact-boundary selection at lines 143-148 uses positive actual `Hdot`; cooling and quiescent starts do not enter the warm branch. Rain/no-ingress, capacity, withdrawal, soil, phase, finite-state, simultaneous-event, and closure guards remain present. The retained clock-54 traces corroborate the intended warm-to-plateau then liquid-to-ice chronology, and the unchanged strict tail comparator passes.

Residual evidence limitation: the crossing helper imports the mutable `wet_bare_continuation.py` at line 48 rather than the named frozen R9 file and contains no source-hash assertion. Those files matched at review time, but the helper's result was not retained and it probes `checked_step`, not the whole BOTH-half/localizer transaction. Retain a successful output/exit against the frozen source (or assert its hash before import) for durable regression custody. This does not invalidate the independently inspected completed R9 arm traces.

Verdict: R9 clocks 52..95 are bounded-method ready as independent reference evidence, subject to later production comparison. Full-96 lineage, History A custody, daily/two-day conservation, and full-run arm equivalence remain **HOLD** on the two high findings above; the current full-96 `PASS` artifacts are not acceptance evidence.
