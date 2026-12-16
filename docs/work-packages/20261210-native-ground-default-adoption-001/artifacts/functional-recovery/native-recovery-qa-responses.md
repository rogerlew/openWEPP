# Native-recovery secondary QA custody record

This is the secondary QA review record recovered after the outage.  It preserves
the scope and disposition of the reviewer turns that preceded this file.  Older
entries are explicitly reconstructed from retained reviewer conversation context
and evidence identities, not represented as verbatim transcripts.  They do not
expand any bounded PASS into package, A, or default-adoption qualification.

## Core envelope and executor — reconstructed

**Scope:** `supplied_native_contract.rs`, `03_executor.rs`, sealed result
snapshots, and phase/receipt behavior.

**Disposition:** bounded QA fix verification PASS; no full A claim.

The reviewed fixes were strict serde admission, globally unique receipt IDs,
foreign-envelope rejection, post-success clone isolation, canonical hourly-phase
equality, and a genuine late-hour rollback witness.  The review found the fixes
in the actual source and focused evidence sufficient for that bounded surface.
It did not require an invented external authenticated input source: the adopted
authority admits source-owned supplied declarations and the runner retains raw
file custody separately.

## Sink serializer and independent checker — reconstructed

**Scope:** `native_daily_sink.rs`, serializer helper guards, and the independent
reconstruction checker.

**Disposition:** bounded QA PASS after named corrections; no physics or A claim.

Serializer review initially held on reachable categorical negative paths and
helper guard coverage.  Follow-up evidence covered PAI/canopy/management/neutral
rollback, deterministic bytes, absence of accepted-step telemetry, helper
nonfinite/missing-endpoint typed failures, and mass/energy/liquid/ice/ingress/
floor-drift closure failures.  The remaining ice-only case was fixed at source
identity `869f158ec07dc83505acb6543efc3c4dca3bdd3cfd1def9bbe0636b7f0b54a1f`:
the focused output evidence exercised ice drift while total/liquid/enthalpy
remained unchanged, returning the ice closure class.  Production math was not
changed in that correction.

Independent audit correction: early real rain/dry audits retained one-ULP REDs
caused by Python 3.12 `sum` differing from Rust's ordered `+=`.  QA approved
only replacement of exact aggregate expectations with an explicit ordered
binary64 fold, retaining `math.fsum` for physical closure, scales, and thresholds.
The self-check included a discriminator (`[1e16, 1, -1e16]`), nested-versus-flat
order control, and frozen rain/dry values.  Corrected checker identity was
`3dd459a364cb45d4643237aedf11b83d6b5b16c9178a75c1d3159357f489faa0`; its
self-check identity was
`7e9165af173db0b6aa03675596c5ae3d1b07158c0b0615872c8884a714df6d3f`.
The retained corrected self-check and both real two-day audits passed.  This is
parity/audit verification, not an independent physics reimplementation.

## Publisher and admission metadata — reconstructed

**Scope:** native day publication, consumer/public error boundary, impact-map
bindings, and ordinary admission evidence.

**Disposition:** bounded QA PASS for verified fixes; no global qualification.

Publisher review required a serializer-shaped, real fixture rather than only
sparse synthetic header vectors.  The follow-up publisher source identity
`8c783ed1f6a7eed36de1f6ebc42248e4784275839622b772911ff579f057a865` added
`fixture -> DirectFrameExecutor -> render_native_daily_sink -> publish_native_day`
coverage with exact top-level sink keys and binding.  Its serial and parallel
focused runs were 12/12.  This review also accepted typed preservation of primary
and cleanup publication causes at the public `SinkCommit` boundary while retaining
the stable E020 class.

The ordinary impact-map review found two missing distinct `errors.rs` bindings;
the author added `supplied-native-error-ground` and
`supplied-native-error-plant`, and the A0 r3 evidence passed.  Existing dispatch
coverage was confirmed as exact-path coverage rather than duplicated.  The review
did not claim a contemporaneous required-suite rerun where the supplied evidence
predated new map entries.

## Final manifest, consumer mutation, and forcing — reconstructed

**Scope:** ordinary supplied-native runfile/publication path, raw input custody,
final-manifest transaction, late failures, and forcing causality evidence.

**Disposition:** named consumer findings closed; no full/default claim.

The review found that direct final-manifest creation could leave a partial final
file after write failure and that reading an existing final manifest followed a
symlink.  It required atomic staging/create-only regular-file installation,
identity-safe cleanup, and retry coverage.  It also required strict full
provenance comparison, not checksum-map-only comparison; source rechecks after
candidate execution and before final manifest; and a day-two late-publication
failure/retry witness preserving day one.

The verified consumer freeze reported runfile
`2801738bf65fb6c2921c98e5af94244d00d53e3e8de16b7c4b7a834a28f00087`, publisher
`ab5ece4e6e1070575a6587d5c17a838a3ddb40a2147d6033c8c78ebaf2b3e837`, supplied
adapter `6e51b252d49c09f4521419f2115ff0d74b441d132ae156737ed530e5cfc95128`, and
errors `29f790974c00d52089b403bbc229aaa221606b1022f7d7dda54f6733342be3ff`.
`native-consumer-mutation-day2.log` reported 40/40.  Tests covered post-day-one
raw JSON/runfile mutation, post-final-candidate JSON mutation, pre-final-manifest
runfile mutation, Binding failure/no later output/prior-byte preservation, exact
restore-and-retry, late day-two manifest SinkCommit with no orphan stage, and
retry equivalence to uninterrupted output.

Forcing evidence was corrected to prove a sole day-two/hour-zero longwave change,
raw-payload equality after reversing that one path, exact request echo, day-one
byte identity, and changed day-two request and `q_lw`.  Frozen protocol identity
was recorded as `05d6e8...`; run `ordinary-forcing-evidence-r1` on debug binary
`9e375b...` passed.  It observed `lw 310 -> 320` and day-two `q_lw`
`-120724.59843989521 -> -89292.01671407651`; both independent two-day audits
passed.  This establishes bounded input/output causality, not independent
physical-model validation.

## Lint cleanup — retained disposition text from the immediately preceding QA turn

**Static:** no blocking findings.

- Core/output hashes matched the frozen identities.  The
  `checked_mul(...).is_none_or(...)` guard fails closed on overflow; it introduces
  no fallback, saturation, or default.
- `#[must_use]` additions are accessor-only.  The output tuple alias is internal,
  and inspected edge/audit code preserves ordered collection and validation
  sequence.
- Allows are localized to contract-shaped schemas, audit transactions, exact
  binary64/identity predicates, or test matrices; no blanket lint suppression was
  found.
- Runner hashes matched `f53229…`, `26d4e9…`, and `835436…`. Calendar conversion
  is checked; cast-precision allows retain the documented Direct-boundary
  projection, while preflight retains integer chronology/custody checks. Error
  mapping and test hooks do not alter production ordering or raw-snapshot checks.

**Ran evidence inspected (author-provided logs):** retained initial core/output
Clippy REDs; clean final crate logs; qualified core rerun 6/6; output discovery
30/30 and serializer integration 1/1; runner r2 retained 25-error RED, clean
rerun, and final selected tests 40/40.

**Non-blocking terminal evidence gap:** that bounded packet did not include
`cargo deny`, full workspace/doc-test completion, or a command-bearing final
workspace fmt/clippy transcript beyond clean rerun output.  These are terminal
qualification evidence, not a cleanup defect.

**Verdict:** QA PASS for lint-cleanup scope only; no global A/default claim.

## Consumer lint and authority-set correction r2 — retained final verification

**Identity/scope:** `crates/openwepp-runner/src/hillslope/supplied_native.rs`
`e2cc64547aa4c302ab5c5300703aba453d6f0d8fe9c6e1c8dd84bd379c630bf7` and
`tests/integration/advisory_linter_authority_contract.rs`
`dae8188462a3b7d6a77eeeaeeb74de3ec4dbb324ad1afa6b87369e2424d10b02`.

**Static:** PASS.  The lint remediation is test-only (test-local `Digest` import,
semicolons, and exact per-test `float_cmp`/transaction allowances with reasons).
It leaves admission predicate order, raw-input custody, and production execution
unchanged.  The authority contract asserts exact sorted contract sets rather than
subset membership: both Direct core/executor paths retain NativeGround,
NativeParam, WAT5, and Plant; the runner execution-and-output path carries that
same full set; and the pre-existing runner and plant-free entries retain their
respective required exact sets.  This is non-evasive because surplus, missing, or
duplicate bindings fail equality.

**Ran evidence inspected (author-provided):** retained initial r1 lint failure;
`native-consumer-corrections-r1-runner-r2.log` 40/40 PASS,
`-authority-r2.log` 7/7 PASS, `-auth11-r2.log` 3/3 PASS, anti-evasion PASS,
workspace strict-Clippy PASS, fmt PASS, and diff-check PASS.

**Verdict:** bounded QA PASS for these correction-only files.  The earlier full
production run is reusable for unchanged production code, but this review does
not relabel its one stale exact-map assertion as a pass and does not claim global
or default qualification.  Security and remaining terminal qualification remain
open.
