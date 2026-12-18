# Independent fix verification: r15 reference and NG43 owner carry

Review date: 2026-12-17. This is a bounded reviewer record, not production or
science authority.

## Open findings

1. **High, evidence only — exact r15 full48 execution receipt is still
   missing.** The prospective freeze SHA256
   `55507f2a94f9ab818b14ae1f9cacfaff413ed0dda0244dd870d83acc0df1ea3f`
   binds 61 files before the result, and every retained file still matches.
   Frozen wrapper/low/core copies are byte-identical to the live sources. The
   result is `EXECUTED_48`, SHA256
   `9e15f4df375d154d6f7ee973823511a96c2d9cd9853a99551d7d9677e6588185`,
   and self-identifies the correct dependency hashes. The freeze records only
   a generic command, however, and no durable post-run receipt binds exact cwd,
   argv, exit status, pre-freeze hash, and output hash. Preserve the original
   tool record in such a receipt or perform one exact-argv rerun; no numerical
   or physics change is requested.

2. **Medium — r15 bare comparator still prints claims instead of checking
   signed pairs and closure scales.** In frozen
   `compare_bare_ledgers_r15.py`, both `signed_counterparts` values are literal
   `True`, and `closure_scales` is a prose string. The script does correctly
   derive all eight zero-operand maxima. Replace the literals with raw producer
   assertions and reconstruct every retained half-step residual and tolerance:
   owner rates are `[sw+lw-sensible-face0, face0-face1, ..., face8-face9,
   face9]`; uncancelled rate scales use corresponding absolute operand sums;
   residual is `(end-start)-(duration/2)*rate`; tolerance is
   `1e-6+1e-8*(abs(start)+abs(end)+(duration/2)*scale)`. Compare exactly to
   the serialized first/second arrays and make any zero/signed/scale mismatch
   an explicit failure. `start_s` is historically the accepted-piece end, so
   chronology should fold durations cumulatively rather than reinterpret that
   field.

## Static verification

- The r15 freeze binds the exact source-content hashes required by the output:
  wrapper `301a9b4d8a005b398965c20d0077d4962156a05d29c9025bbc48f54df97c3310`,
  low adapter `5337ff4592711a873024084c93e88505f18e6c563a68d29b3eec1cda06fc99bd`,
  core driver `e980d9cb702c290b2c9090a1e2e9435bec232259a85dc6749b2e2f05fdf0b3c9`,
  canonical bare input
  `c1ad5876bf12f30ce9ac7edfac76eb59b46a1d507f5d08014d8bc7fdde98dd24`,
  control `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`,
  V1 basis `183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`,
  low thermal `80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb`,
  actual-May solar `7aa109b1835bd1c74da154170c36cc7f50158138f4ee72c68cac25111939b8d0`,
  and diffuse solar
  `679c40e0aa648373c249f0cd930abe2355ed478d4e7746ee2dd36c9a2c03ad26`.
- The completed-coordinate comparator now maps cold and phase ground LW/SW,
  sensible, face 0, internal faces 1--9, and age moment. It uses an extensive
  age limit derived from `mass*1e-9 day`, reports no unmapped coordinate, and
  has no breach. Its retained output SHA256 is
  `8e05dab647548b4c0c98dfb9085680a559e67345d885f2203deb65cb63da6f3e`.
- NG43 owner sources reviewed at `native_ground.rs` SHA256
  `08d00893f059dc9baf955fdcf2042d8220ddf7e0d7624290f1993191f42bbbd5`
  and `03_executor.rs` SHA256
  `671c11262bfcbdc6f8842f04b87787c08665a77865bbfab266fe9e83626a86ea`.
  The test-only snapshot observes receipt mass/H, upper/lower mass/H, and the
  derived SWE cache as binary64 bits. It cannot normalize production state.
  The production seed seam unconditionally clones `lane.native_ground_owner`.
  The test compares every snapshot bit candidate-to-commit-to-next-day seed,
  asserts receipt `.00048` remains exact while SWE readback is one ULP higher,
  proves late rejected candidate atomicity, and compares retry with an
  uninterrupted control.
- The focused helper's post-construction day-count expansion is acceptable for
  this internal carry-seam proof: it admits the next seed index without
  inventing a second physical packet, and it does not alter the unconditional
  owner clone being tested. This evidence does not claim a full two-day
  constructor or second-day physics workflow. No constructor change is needed
  for the bounded NG43 carry claim.

## Ran verification

- Rehashed all 61 r15 pre-freeze entries: zero missing or mismatched files.
- Re-executed both frozen r15 comparator scripts. Outputs reproduced byte for
  byte: bare SHA256
  `23328463d1ed3062b48632cb76a5d4ddfa80b33791fd5d76b460280d4e62363d`
  and complete-coordinate SHA256
  `8e05dab647548b4c0c98dfb9085680a559e67345d885f2203deb65cb63da6f3e`.
- Supplied focused nextest evidence `de83...` passed the NG43 owner test before
  test-only lint refactoring. The final stable owner hashes were inspected
  statically; this reviewer did not run Cargo while another author owned the
  build lock. Final strict-Clippy/test execution remains a terminal gate.

## Bounded verdict

NG43 authoritative owner carry/readback is **PASS** for the bounded claim.
Reference numerical results and complete-coordinate fixes remain accepted from
the prior review, but r15 reference custody and the signed/scale comparator
claim remain open exactly as findings 1--2. Recheck only the new execution
receipt and calculated comparator fixes; no bare-oracle rerun is required.
