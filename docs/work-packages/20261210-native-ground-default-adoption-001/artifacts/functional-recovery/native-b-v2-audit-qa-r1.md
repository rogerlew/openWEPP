# Native B V2 daily contact-audit QA R1

**Static plus inspected Ran evidence.** Reviewed frozen daily-audit production in `00_core_frames.rs` SHA-256 `3a1981b57b16b45c5752b196a7e4762480ec88ee51fc11a8cc32a55e87235cb2`, executor join in `03_executor.rs` SHA-256 `3878420b88e77ea40ef750fd028922b394463dbbdd0b98228879dbadd6387e2c`, and visibility changes in `native_ground.rs` SHA-256 `dcf0a9261c9b3b661d440d23c949470757a3dcfc17df91a3b1e7d5fe9ae33089`. Inspected supplied focused PASS logs `native-b-v2-audit-v1guard-r1.log`, `native-b-v2-audit-negatives-r1.log`, `native-b-v2-audit-warm-r3.log`, and `native-b-v2-audit-occupied-r4.log`. I did not run Cargo or the frozen ordinary control.

## Findings

1. **HIGH — V1 daily energy arithmetic is no longer structurally exact** (`00_core_frames.rs:1518-1541`). The new shared fold assigns V1 `(snow_contact, snow_contact_scale) = (0.0, 0.0)` but always adds `+ snow_contact` in the V1 energy residual. Adding positive zero can change a signed-zero residual, contrary to the retained V1 literal-zero/arithmetic compatibility obligation. Keep the former V1 energy expression in a separate branch with no contact add; use the V2-only addition only after immutable V2 mode is established. Add a signed-zero V1 daily-audit regression in addition to the existing V1 no-cold-record guard.

## Static checks accepted

- V2 is selected only by private explicit audit mode plus exactly 48 immutable records and 96 nonzero/disjoint retained IDs; neither a contact flux nor an arbitrary ID can select V2. V1 rejects any retained cold custody.
- Per hour, the audit joins the two exact 1800-s global clocks to its retained request/thermal pre/post states, verifies sequential ordinal/support, finite signed contacts, bit-exact ordered aggregate equality with the hourly receipt, and independently applies `thermal_closure` to each half-clock. This prevents an opposing pair from hiding a malformed detailed record.
- The V2 daily fold applies the outgoing contact aggregate once and separately preserves both detailed absolute operands in scale. Its final finite/closure gate catches non-finite aggregate accumulation before commit. The lane transaction repeats V2 record proof and checks V2 mode against the committed owner run seal.
- The supplied negative test materially exercises missing, displaced, and contact-tampered records; supplied warm and occupied cases demonstrate that the audit reaches real runner/executor paths rather than only a JSON helper.

## Evidence still open

- The declared cancellation case, failed-audit frame atomicity, and full phase/gross mass-energy independent reconstruction have not run and are not accepted here.
- The frozen ordinary control is unrun; no actual trajectory, full B, lint, or default claim follows.

## Disposition

**HOLD** until the V1 expression is restored and signed-zero regression passes. All other statements are bounded static/inspected-log conclusions only.

---

## Same-review update — V1 split and audit completion evidence

**Static plus inspected Ran evidence.** Rechecked `00_core_frames.rs` at SHA-256 `cba18c02191e22014e2e338ceab6e830aa4ad8fd060560caaaed9d5f9e0abb80`, executor tests at `b72d74c69bf86ceeff66ed900f21b27a943f45700695927541a4cbb62481ea48`, and runner bridge test source at `e19e36ae8918115ecafbc453e05ce33b7752afe00f10c7ded532a1b3ea59cf8d`. Inspected PASS logs `native-b-v2-audit-opposite-positive-r1.log`, `native-b-v2-audit-atomic-r3.log`, `native-b-v2-audit-negatives-r2.log`, and `native-b-v2-audit-occupied-full-r4.log`. No Cargo was run by this reviewer.

### Verified

- The V1 baseline residual is now computed without a contact term; only the explicit V2 branch adds signed contact. The local residual is consumed solely by an absolute-value audit threshold and is not retained, branched on by sign, or serialized. A direct production accessor/test would expose an otherwise unobservable local. The scheduled frozen-build V1 byte golden is adequate external compatibility evidence; no instrumentation-only signed-zero test is required.
- The coherent opposite-contact test makes both altered half-clock thermal closures valid, retains a zero hourly aggregate, and accepts the V2 daily audit. It demonstrates the intended cancellation path. The V2 scale is an unobservable audit-local magnitude, but its static fold is exact `abs(c0)+abs(c1)` and the existing accepted sink regression already proves the same detailed-scale rule; no duplicate accessor is required.
- The late daily-audit failure test corrupts a final-hour retained receipt after candidate completion, receives the expected native conservation failure, proves caller frame equality with its pre-call snapshot, then proves retry equals an uninterrupted V2 control.
- The occupied bridge test independently reconstructs every thermal two-clock join and each retained gross/transport mass and enthalpy posting to the transported state. It explicitly proves thawed-soil phases and nonzero hydraulic liquid movement. It does **not** claim a thermal ice transition, melt, or refreeze.

### Updated disposition

**PASS for this bounded daily V2 contact-audit scope.** The original V1 hygiene finding is closed by the structural split and dataflow rationale. Frozen-build V1 byte golden, ordinary control execution, complete qualification vectors, full B, and default adoption remain outside this disposition.

---

## Same-review update — external V1 compatibility evidence

**Inspected Ran evidence.** Reviewed original-control custody in `native-b-original-cli-r1/execution.json` and `native-b-original-source-r1.json`, V1 ordinary regression result `native-b-v1-ordinary-regression-r1.log`, byte golden `native-b-v1-byte-golden-r1.json` (artifact SHA-256 `a57d0904080cd2cf4e45b55c1a40d5acf228b20c9e4165bab07b712a113e76f5`), and independent reconstruction log. The executing binary SHA-256 is `e7446f1f30a8eef7a58b0840e92cffc4b8e6cc2cc6e789f027cd22ee31ad1896`; its reconstructed 17-file source identity is bound by source manifest SHA-256 `5e92648017b1c8a6534a6c9399e217fba5425452b19f0ac93e4d89dd14981f14` and source diff SHA-256 `3e734e3fca13e4570ffa0c4b39eac34b4ba9cd242db7c934e3f2d681e886669a`.

### Verified

- The same binary completed the original ordinary V2 CLI control with exit 0, one V2 daily publication, and final manifest. This is functional workflow evidence only; its 56.397-second debug wall time is not deployable performance evidence.
- The same binary passed 21 ordinary V1 admission/publication cases. Its two produced day files are byte-equal to accepted R7 snapshots: day 1 SHA-256 `29fbe883be9bafd643b220ebd7d156e5ae4988ce923e0f7083e960bcc9fd8351`; day 2 SHA-256 `c97b57794cbf1a9968086b93943b208b28ad70dcd0e314a5336edc502bd69da0`.
- Independent reconstruction passed both V1 output days with reported mass/liquid/ice zero residual and energy residuals below their documented scales/limits. This closes the scheduled frozen-build V1 byte-golden compatibility evidence for the V1 arithmetic hygiene finding.

### Evidence boundary

The original numerical oracle remains running; full regression, qualification vectors, security/lint closure, full B, and default adoption remain unaccepted. The prior overwritten occupied-full-r4 wall-time record is not relied upon; only its current retained run is referenced where needed.
