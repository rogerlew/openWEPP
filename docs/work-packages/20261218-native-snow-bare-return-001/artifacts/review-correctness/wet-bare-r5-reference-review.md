# Correctness review: frozen wet-bare R5 independent reference

Reviewer: `/root/correctness`

Reviewed identities:

- `independent-audit/wet-bare-r5.source.py` SHA-256
  `da934832aa72380d8cb408cbbb16dc792123db7089cbab63e2e02cd1158fe296`
- `independent-audit/compare-wet-bare-r5.source.py` SHA-256
  `e1b73c003d0f7d969f54e0df4d0e6bed9f40d39b4f9d7fafc3b16698de004f20`

Scope: the post-r11-contact native wet-bare Euler controller and strict two-arm
comparison only. The accepted input-only 10 s/3 s contact mapping was not
reopened. This review does not accept production, V4, optics or restart.

## Findings

### High: snow-free sensible heat remains reduced by the retired cover fraction

`provider_for.rate` always forms `sensible_out` with `(1-cover)` at
`wet-bare-r5.source.py:164`. After exact S0, the adapter correctly switches its
phase factor to `f=0`, and radiation switches to the whole-tile bare floor
(`:143-146`, `:165`), but sensible heat remains multiplied by `0.9` for this
`cover=0.1` case. SC-NATIVEGROUND-001 lines 141-145 and the r45 bare return
require the ordinary bare rate over the whole tile after exhaustion. This error
is active throughout every positive-duration bare segment and invalidates the
R5 trajectory as a canonical production comparator.

### High: the active caloric event sequence skips warm-liquid to plateau entry

Candidate construction at `wet-bare-r5.source.py:245-249` has upward H=0 and
H-LfB crossings and a downward H=0 crossing, but no downward crossing of
`H-Lf*B`. It also tests only immutable start versus the final two-half state,
not the first fine-half endpoint, and has no `B_l-M_l` candidate. This conflicts
with SC lines 217-250: both fine halves own chronological physical crossings;
both equilibrium boundaries and capacity compete, with earliest/simultaneous
handling before LTE.

The omission is active in the retained run. `B=0.163384770119448`, so
`Lf*B` is about `54505.16 J m^-2`. Clock 57 ends warm at
`H=55105.12 J m^-2`; clock 58 then records only a later `liquid-to-ice` H=0
event. It necessarily crossed H-LfB first without localization/rate rebuild.
Clock 54 has the same warm-to-cold pattern. These R5 event ledgers and states
cannot be used for numerical-sensitivity interpretation.

### High: LTE omits every gross/component receipt and closure is only interval-net

Both event and ordinary admission compare only the state vector
(`wet-bare-r5.source.py:269-271`, `:289-292`). Coarse receipt `rc` is discarded,
and fine half rates are never assembled for coarse-versus-fine LTE. SC lines
252-255 and 369-375 require every separate external mass/energy component in
LTE, not just W/I/H and soil H.

After acceptance, the driver checks only `common_node_reference.closure` once
for the entire clock (`wet-bare-r5.source.py:339-358`). That helper checks net
system mass/energy plus aggregate radiation/sensible and soil divergence; it
does not reconstruct each accepted half-step's floor W/I/H, phase conversion,
each paired face, each soil phase, and separate directional external operands
as required by SC lines 388-418. Step errors can cancel within a clock. Passing
the present closures therefore cannot qualify the canonical controller.

### High: fresh CFL and support/rejection rules are not applied to every Euler piece

The outer proposal checks CFL only at `current` (`wet-bare-r5.source.py:230,
:239`). `fine_trial` executes the second half directly from its intermediate
state (`:234-237`) without checking fresh CFL; the same defect applies to every
localization replay. SC lines 235-265 and 1197-1204 require fresh CFL for coarse
and either fine half/internal piece.

The rejection counter also accumulates for the whole interval and is never
reset after an accepted fine proposal (`:282-285`, `:297-300`), whereas the
authority counts consecutive proposal rejections and resets on acceptance.
Event-shortened LTE rejection at `:271-273` has no 64-rejection check. These are
controller-contract deviations even where the retained path happens to stay
below its starting-state CFL.

### High: own-phase raw support and phase-conversion receipts are not canonical

For bare steps, `euler_step` advances only net total mass and H, then calls
`native_bare_inverse` (`wet-bare-r5.source.py:202-210`). It never constructs
`W_raw=W+dt*q_lw` and `I_raw=I+dt*q_li`, so an outward phase withdrawal reaching
its positive starting store cannot return `WithdrawalSupportLimited` before
inversion as required by SC lines 202-215 and 267-291. It can instead borrow
through the equilibrium inverse.

The reported conversion rates are derived from `I_start-I_post` rather than
from post-inversion liquid versus raw liquid (`:210`). With nonzero ice vapor,
this labels ice vapor deposition/sublimation as freeze/melt. Canonical gross
conversion depends on raw phase masses, not net endpoint ice. The interval-net
closure checks only S+B and H, so it cannot detect the incorrect W/I labeling.
Require separate native W and I reconstruction from gross directional vapor and
phase operands before qualification.

The retained R5 bare ledgers happen to show zero liquid and ice vapor in every
clock, so this particular ledger error is dormant in these outputs; the source
still supplies no canonical withdrawal-support proof. The phase shares,
`theta_l/theta_i`, PMET availability branches and donor temperatures at
`:147-171` otherwise match the printed native law.

### Medium: comparator does not bind the protocol identity or history witness

`compare-wet-bare-r5.source.py` does not require exactly 44 rows, `cap_s=900`,
the intended distinct contact arms, equal input/contact/event/source identities,
or compare `next_clock_witness` (`:31-49`). Status happens to be emitted only
after the current driver completes all clocks, but the comparator itself can
accept differently bound or truncated externally supplied records. It also
cannot verify the driver's statement that history completion occurs once: the
driver performs no history transaction and hard-codes only
`history_replayed: false` (`wet-bare-r5.source.py:359-367`). Bind these protocol
fields and the required history/cover witness explicitly; do not infer them from
equal physical state.

## Static/Ran evidence and residual risk

- **Static:** inspected the two frozen sources, SC-NATIVEGROUND-001 lines
  125-418 and the applicable event-resolved CFL amendment, plus the retained R5
  outputs and comparison.
- **Ran by parent/reference worker; inspected, not rerun by this reviewer:**
  both arms exit 0 and contain 44 rows for clocks 52--95. Arm-10 output SHA-256
  is `687496489be8d129954dbcd604520404f55d4ceddb7e9fb72e3c961276c53761`;
  arm-3 is `7778ec006fff99f47512c05e2793783084f17d93c8f4596e2c0ad5dc8faac86b`.
  The comparison exits 1 (SHA-256
  `23750636e47b4d9a5df9eed7b2abd713ffa6047631430277b8bf9fc70034a526`),
  with 15 failures; first is clock 62 litter H delta
  `-5.340341886039823e-6 J m^-2` against `1e-6 J m^-2`.
- That FAIL must be preserved, but its magnitude is not interpretable as
  canonical discretization sensitivity until the active sensible/event defects
  and controller-evidence omissions above are corrected and both arms rerun.
- The current dry-capacity CFL numerator correction is consistent with SC line
  196. It does not cure the missing fresh intermediate-stage CFL checks.

## Verdict

**HOLD R5 as independent canonical-reference evidence.** The completed outputs
are useful failed diagnostics only. Correct active whole-tile sensible and event
chronology first, then close receipt LTE, per-piece CFL, raw-phase
support/conversion accounting, accepted-step closure and comparator bindings
without changing tolerances. Same-reviewer verification is required before
using a rerun to assess the 10 s/3 s difference.
