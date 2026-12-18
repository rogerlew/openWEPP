# Independent correctness review: canonical-Euler r13 reference

Review date: 2026-12-17. Scope is the frozen canonical-Euler bare prefix,
the r13 low-support full48 reference, and the two post-run producer alias
comparisons. This is reviewer evidence, not production or science authority.

## Findings

1. **High — exact full48 execution custody is not frozen before result.**
   `may-low-f010-pre-run.json` freezes the wrapper at
   `66a4192d4a8945ef9cba384e5c784e54b3f6d8cc35a0cb383a07d621a99822fa`,
   r13 core at
   `c48b879e6def72480e5e051373a75ecc3baa7f8fa252384306df36f04fdaa015`,
   and a different bare result at
   `3c52ca7ba68034aaddd934dca8e7cb95712f6c3b2d77172c89804b83173c7801`.
   The completed full48 result instead self-identifies driver
   `e980d9cb702c290b2c9090a1e2e9435bec232259a85dc6749b2e2f05fdf0b3c9`
   and bare result
   `c1ad5876bf12f30ce9ac7edfac76eb59b46a1d507f5d08014d8bc7fdde98dd24`.
   The executed driver still exists at the self-identified hash, and the two
   changes relative to the frozen core retain detailed accepted rows and fix
   only the post-run clock-35 diagnostic lookup. Nevertheless, a result-time
   self-manifest does not establish immutable pre-execution custody. Freeze
   the exact driver, wrapper, bare result, dependencies, inputs, and assets,
   then rerun before using r13 as qualification evidence.

2. **Medium — the retained alias files do not durably prove all claimed
   components.** `compare_r13_bare_ledgers.py` hard-codes
   `zero_branches=true`; it does not derive those values from the retained
   half-step operands, compare post-owner states, or serialize the closure
   scales. `compare_r13_full_coordinates.py` excludes all phase rows even
   though the ordinary phase-integral comparison omits ground LW/SW/sensible,
   face 0, internal faces, and age moment. Its age-moment suffix test assigns
   the dimensionally wrong `1e-6` energy limit rather than an age-coordinate
   limit derived from the canonical `1e-9 day` criterion. Its `unmapped`
   message also says face 0 and age are unavailable after the script has
   mapped both. Regenerate the comparisons from raw operands with direct zero
   assertions, signed owner/post-state checks, uncancelled scales, phase ground
   and face/age aliases, and the canonical age limit. The independent checks
   below found no numerical breach, so this finding concerns durable evidence,
   not a detected physics disagreement.

## Static verification

- `canonical-euler-bare-prefix-freeze-r13.json` SHA256
  `8c5925c18d3413769f0ae418f5d29c6125f5dad1618b0d1eeb4840bf897dc37b`
  was frozen before the bare result. It binds control
  `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75`,
  raw V1 basis
  `183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`,
  canonical oracle
  `1080a873e0e8a6c36cee9ac6e9f516211c3c73717ad1ed199a53aa57ea138a97`,
  and physical RHS
  `acb8acecdcab4eaa6446c272f770a06bd55df08473a5f11bb54ab1b9f5d06d2e`.
- The oracle implements one coarse Euler step and two chronological equal
  half-steps from an immutable start, accepts the fine result only, checks
  state and every named external component LTE, applies the all-owner CFL,
  halves/replays rejected support, and enforces the 900 s, 1e-9 s, and 64
  rejection limits. Every coarse and fine stage checks finite post-state,
  litter thermal support, and thawed-soil inversion before it can be carried.
- Both the physical RHS replacement and the independently retained
  directional ledger use the same Rust-compatible square-square Planck
  grouping, `sigma * ((T*T)*(T*T))`.
- The two occupied labels are initialized independently and run through the
  same canonical default controller. The separate 10 s and 3 s convergence
  paths never seed either occupied arm.
- The continuation computes both arms from the input control, authenticated
  assets, and canonical bare result. It reads the producer GDB endpoint only
  after both computations and uses it only in a `DIAGNOSTIC_ONLY_NOT_SEED`
  field; no producer state enters the reference evolution.

## Ran verification

- Re-executed both post-run comparison scripts to temporary outputs; their
  bytes reproduced retained results exactly:
  `r13-bare-ledger-comparison.json` SHA256
  `0529e6813bc2230d3b55b519d7db13fc35039a77c44ddf954f9eba2fd7ff4df6`
  and `r13-gross-coordinate-comparison.json` SHA256
  `a217f497c8ef9366ff84d4048680354b00fe9c16e18ee1d65f61697b60d7cf5b`.
  Their scripts hash to
  `d4cb79efc57eb64bcf82b528f49926497da1078d06709f4f2dcb11ef3acc0dd7`
  and
  `4d3c18e7c3959511d5b05b10250435123f92d996d51898b36a4df323451b0e73`.
- Independently reconstructed all 784 accepted bare step-pairs. Every
  serialized first/second-half signed owner residual and two-sided
  `1e-6 + 1e-8*sum_abs` tolerance reproduced exactly (maximum discrepancy
  `0.0`), as did every serialized external-component LTE indication. Every
  row folded chronologically to exactly 1800 s.
- Directly inspected every retained fine-half operand. Vapor energy/mass in
  and out, rain energy/mass in, and drain energy/mass out were all exactly
  zero; every selected vapor margin was nonnegative. This closes the
  hard-coded `zero_branches` claim for this result, though not in the supplied
  comparator itself.
- Reconstructed 2,352 recorded pre/mid/post states. Litter temperature ranged
  `272.7079696654783..282.0 K`; soil temperature ranged
  `277.24..280.23029033601955 K`; no finite, litter-domain, thawed-soil, or
  ice guard failed.
- Compared the bare post litter and every soil owner against producer r8 for
  both arms and clocks 0--9: all signed differences were exactly zero. The
  chronological gross bare aliases had no `1e-6 J m-2` breach; the largest
  retained difference was `1.1641532182693481e-10 J m-2`.
- Independently mapped all 22 retained cold coordinates for clocks 10--33 and
  all 22 phase coordinates for clocks 34--47, including face 0, faces 1--9,
  and extensive age moment. There were no fixed-limit breaches in either arm.
  Across phase clocks, the largest energy-coordinate difference was
  `7.579728844575584e-9 J m-2` and the largest age-moment difference was
  `3.1138286393783687e-16 kg day m-2`.
- The retained full48 comparison
  `may-low-f010-canonical-euler-r13-r8-comparison.json` SHA256
  `a7a27fd35c62b1d32ef46351b7a1ebbd918ebd457158e6e7065b8338cbc0e7b8`
  compares 38 occupied rows in each arm, with no endpoint, post-state,
  phase-integral, or event-time fixed-limit breach. Maximum phase timing
  differences are `7.37543359718984e-12 s` (arm 10) and
  `6.468781066359952e-11 s` (arm 3). The producer output is SHA256
  `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.
- The completed r13 reference SHA256 is
  `9e15f4df375d154d6f7ee973823511a96c2d9cd9853a99551d7d9677e6588185`.
  Its own clock-35 diagnostic differs from the retained producer operand by
  only `-8.326672684688674e-17 kg m-2`, so the earlier approximately
  `2.47e-9 kg m-2` DOP853-reference discrepancy is resolved by comparison to
  the authority-required discrete Euler contract. Qualification remains
  blocked by finding 1, not by that superseded continuum-oracle discrepancy.

## Bounded verdict

The canonical-Euler arithmetic, full48 numerical agreement, events, endpoints,
and raw component mappings pass this bounded review. Do not yet label the r13
reference qualified: exact pre-run custody and durable complete alias evidence
remain open as specified above. Earlier diagnostic artifacts remain diagnostic
and should not be rewritten or relabeled.
