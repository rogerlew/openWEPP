# Full-terminal r1 failure and test-only fix review

Static: reviewed the sole full-terminal-r1 failure and the correction against
the frozen r9 source patch and actual r9 V3 output. No Cargo command was run by
the reviewer while the validation target was owned.

## Findings

No blocker in the bounded test-only correction.

- `full-terminal-r1` remains a failed run: 3,011 passed, one failed and 41
  skipped. It cannot be relabeled or used as terminal PASS.
- The failed test assumed terminal ordinal 47 was a `cold_v2` member and searched
  `clock["cold"]["identity"]`. The actual frozen V3 day has 48 members and its
  last member is `phase_v3`, ordinal 47. The panic therefore occurred before
  the intended receipt-bit assertions; it is a test addressing error, not
  evidence of changed producer mass or enthalpy.
- Comparing the corrected file against the r9 frozen source patch shows exactly
  one semantic delta: the test selects `.last()`, asserts kind `phase_v3`,
  asserts `phase.identity.ordinal == 47`, and reads
  `phase.endpoint_receipt`. No production code or other test logic changed.
- `.last()` is adequately constrained here by the existing exact 48-member
  assertion plus the explicit terminal kind and ordinal assertions; it cannot
  silently accept an earlier phase receipt.
- Independent parsing of the retained r9 day confirms the selected receipt has
  mass binary64 bits `3f3f75104d551d69` (`0.00048 kg m^-2`) and enthalpy bits
  `bff770fcc97f1b78` (`-1.465084826560739 J m^-2`), exactly matching the test's
  expected operands.

## Source identity

The corrected test file `supplied_native_runfile.rs` has SHA-256
`903378221f585ee91fb6075b83f461c32dfb88e51ae93c48a9568f9ff4dba413`.
All production source hashes remain those reviewed for terminal r9. This review
does not approve the failed r1 run; strict quality/metadata and a fresh complete
full-workspace run at the corrected source remain required.
