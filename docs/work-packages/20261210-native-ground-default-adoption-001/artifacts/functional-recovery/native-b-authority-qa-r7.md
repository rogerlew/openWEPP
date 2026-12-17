# B authority — secondary QA r6/r7 consolidation and ordinary wire review

**Static review only.** This rechecks the r6 consolidation and the r7 V1/V2
ordinary-input join. The r5 affected-scope QA PASS is reused for authority not
changed here. No build, trajectory, or implementation test was run by this
reviewer.

## Findings

### HIGH — absent-native ordinary runs are inadvertently forbidden

`SC-NATIVEPARAM-001.md:406` says an ordinary TOML run has **exactly one** of
`supplied_native_ground_v1` and `supplied_native_ground_v2`. This contradicts
the unchanged V1 admission statement at `:145-146`: an ordinary run *may* carry
one V1 value and otherwise keeps its legacy/default selection. It would reject
every ordinary run without either pointer, rather than preserving default-off
legacy behavior.

Require an explicit three-way rule: neither pointer preserves existing legacy
selection; exactly one pointer selects its matching wire; both pointers reject
before owner construction/mutation. Retain the V1 byte/schema rule and V2
version/schema crossover rejection.

### MEDIUM — revision-16 disposition conflicts with its adopted binding status

`SC-NATIVEPARAM-001.md:1003` records revision 16 as “Drafted”, while the
revision body is in an approved/active contract and its BEI row (`:983`) says
`active`, `unpromoted-binding`, and `dual-review-complete`, with “static
authority adopted.” This is material because the r6 consolidation deliberately
avoids promoting globally draft contracts. Align the change log to the bounded
adopted-static disposition, retaining every explicit hold (no observation,
numerical/implementation qualification, full B, or default).

## Confirmed in this scope

- The three globally draft contracts are byte-identical to `bdb97a2ff`; only
  NativeGround, NativeParam, PrecipCaloric, and SnowCover remain changed. The
  r36 cold clause contains no dependency on the three reverted draft contracts.
- `SC-NATIVEGROUND-001` r36 keeps V1 literal-zero contact, V1 body/bytes and
  arithmetic separate from the closed V2 header-first body. V2's signed hourly
  contact is the ordered two-clock aggregate; the residual uses it once and the
  scale retains both absolute clock operands.
- Apart from the pointer selection finding, r7's V2 wire is recursively closed,
  requires `cold_support` and each `cold_snow`, binds support/site/run/day
  identity, requires the exact 48-clock chronological 1800-s bijection,
  preserves the warm V1 seed, and rejects crossover, custody, chronology,
  mutation, and failed-transaction cases before publication.

**Evidence inspected (author-provided):** r6/r7 admission and diff checks,
NativeGround r6 exposure/unit, and NativeParam r7 exposure/unit logs report
PASS. They do not detect the semantic legacy-pointer regression above.

## Verdict

**HOLD for the two findings above.** Once corrected, the r6 consolidation is
otherwise acceptable and r5's unchanged bounded findings may be reused. This
is not B implementation, trajectory, numerical qualification, security, or
default-adoption acceptance.
