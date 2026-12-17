# Physical phase-reference primary review R6

**Evidence class: Static + supplied focused log.** I same-review verified only the R5 local closure findings on audit SHA-256 `3c36fb224bd9080b291377776221b509da0958cf650c5767a30a96078f20c8f9`, self-check `59d5a58c29d980f63c85301d4252843166ae0f4c476923b2500ca65e72b8b036`, and unchanged reference `ad8f3823bc9d4e8436b5bdcc8ca820d3ae42b2a0803b8662a84d223189e34476`. The supplied `r5-ground-phase-r1.log` reports PASS with trajectory `NOT_RUN`.

## Findings

No source blocker remains in the two localized R5 fixes.

## Same-review fix verification

- **Nullable top snow — CLOSED.** Initial and final V3 snow are independently admitted as null or validated as PhaseSnowStateV3. The self-check now sends both null endpoints through `_v3_inherited_top`, reaching the repaired branch.
- **Retained cold GroundClock local closure — CLOSED.** The litter equations match the accepted V2 reconstruction term-for-term:
  - total water includes liquid and ice ingress/egress, rain and native drain;
  - liquid includes liquid ingress/egress, rain/drain and `+melt-freeze`;
  - ice includes ice ingress/egress and `-melt+freeze`;
  - enthalpy preserves the canonical SW/LW/sensible/contact/top-face and phase-specific energy signs.
  Each soil layer preserves total water, applies opposing `melt-freeze` liquid/ice changes, and closes enthalpy against its two faces. Top/internal debit-credit pairing is exact. These equations are invoked for every retained `cold_v2` member.
- **Focused evidence — sufficient for the localized fix.** The accepted 48-clock cold fixture traverses the positive path, the nullable-top control reaches the formerly rejected branch, and a nonzero soil-melt corruption is rejected by the new phase closure. A dedicated litter liquid/ice corruption would improve diagnostic localization but is not required to establish a distinct remaining source defect in this bounded repair.

## Residual risk and verdict

The acknowledged mixed hourly request/rain joins, hydraulic-edge reconstruction, global daily/prefix folds and scales, executable dependency custody, authentic mixed producer output and physical trajectory remain open and unchanged.

**PASS for the R5 nullable/local-ground fixes; overall physical-reference qualification remains HOLD.** No full-May, full-B, security or default acceptance is granted.
