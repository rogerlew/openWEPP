# Independent two-day snow continuation protocol

Status: **FROZEN BEFORE MEASUREMENT** (2026-12-17 UTC).  This is an
input-derived numerical reconstruction, not a production-output audit and not
an acceptance review.

## Scope and independence

The reference consumes only the frozen supplied two-day physical inputs,
canonical contract constants, and the retained independent day-one reference
source.  It must reconstruct the first day's terminal state by propagating
from the two-day initial input.  It must not deserialize, import, or seed from
the runner's checkpoint, restored runtime state, direct frame, or resumed
publication output.  A day-one public result may be compared only after the
independent calculation is complete; it is not an initial condition.

The result-bearing day-two protocol starts from the independently carried
day-one terminal vector and uses the frozen May-2 supplied forcing/receipts.
It has two numerical arms (nominal 10-s and refined 3-s integration where the
canonical independent reference supports that split); a refinement result is a
numerical-support check, not a replacement physical model.  The calculation
will fail closed for a missing input identity, invalid/unsupported phase,
nonfinite field, receipt-order violation, or unclosed balance.

## Frozen comparisons and tolerances

1. Compare independently carried `snow mass S` (tile kg m^-2), `snow heat H`
   (tile J m^-2), `snow-cover f` (1), `snow-cover history A` (tile kg m^-2),
   litter/soil enthalpy (tile J m^-2), and all clock ordinals/receipt identities
   across 10-s versus 3-s arms.  Retain the canonical full-clock tolerance
   records from the copied/executed independent reference; do not infer a
   tolerance after observing a result.
2. Reconstruct every day-two receiver and material ledger independently:
   `ΔS = snowfall + condensation/frost - sublimation/evaporation - drainage`
   on its stated representation, snow/litter/soil energy with internal contact
   terms paired and cancelled only in the combined balance, and daily/two-day
   external-energy closure.  `A` is history, not snow material and is excluded
   from water balance.
3. Clock semantics: a physical clock is 1800 s.  For `RightEndpoint` snowfall,
   carry the pre-endpoint cover geometry over the elapsed exchange then credit
   the sealed receipt exactly once at its right endpoint.  No numerical substep
   may replay an interval, a snowfall receipt, or a history update.
4. Pass/fail is established from frozen absolute/relative tolerances carried in
   the reference's machine-readable result, all finite/domain/ordering checks,
   and exact ordered 96-clock lineage.  The audit does not use byte identity of
   restart output as a physical predicate.

## Required alias and cancellation mutations

Before observing the production comparison, rerun/check mutations that replace
one operand at a time: carried vs proposed `f`, history `A` as if material,
pre/post-endpoint receipt timing, `D_current` versus `D_prev`, tile versus
covered-area normalization, and snow/litter contact sign.  Each must alter a
nonzero expected coordinate or cause the intended guard/closure failure.  The
combined-energy closure also records its uncancelled snow and ground scales so
opposite signed errors cannot pass by cancellation.

## Authority and field roles

SC-SNOWCOVER-001 governs `S`, `f`, `A`, drainage/history order and restart
clock identity (notably INV-SNOWCOVER-001/002/003/005/006/007 and
OBL-SNOWCOVER-C-002).  The authoritative day-two input identity, field path,
units, area and receipt binding will be recorded in `field-lineage.md` once the
implementer freezes it.  Until then no scientific result is claimed.
