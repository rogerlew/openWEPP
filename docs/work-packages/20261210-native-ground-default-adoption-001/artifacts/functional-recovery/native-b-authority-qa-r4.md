# B authority draft — secondary QA fix verification r4

**Static review only.** Same-reviewer verification against `bdb97a2ff`, the r3
record, and the frozen seven-contract r4 diff.  I inspected supplied r4
exposure/unit/diff evidence; no Rust build, cold trajectory, or independent raw
spectral/time calculation was run.

## Findings

No blocking finding in this bounded authority-fix scope.

**B-QA-8 verified fixed.** `NativeDailySinkV1` explicitly retains its adopted
13-key grammar, literal-zero `HourlyDiagnostic.snow_contact_out_j_m2`, V1
residual/scale arithmetic, bytes, and consumers.  Header-first dispatch selects
the V2-only body.  V2 defines `HourlyDiagnosticV2` with finite signed contact,
and its hourly aggregate is exactly the ordered sum of detailed
`cold_snow.clocks[2*h]` and `[2*h+1]` ground contacts.  The aggregate enters the
V2 ground residual/scale once; detailed contacts remain uncancelled in combined
scales.  Required V1 byte/schema and nonzero-contact rejection, V1/V2 crossover,
48-clock/24-hour join, and reconstruction tests are stated.

The r4 text also closes the prior schema/custody ambiguity sufficiently for this
static authority layer: V2 types are enumerable; raw-basis/source identity,
clock/request/receipt/cover/candidate-state chronology, tile-area units,
point-versus-covered mass, and V1-only hydraulic/WB reuse are explicit.  The
SnowCover endpoint clarification retains carried cover through elapsed exchange
and one endpoint credit.

**Evidence inspected (author-provided):** all seven r4 exposure checks PASS,
all seven unit checks PASS, and diff check PASS.

## Non-blocking follow-ups

The 256-bit nearest-even/Taylor-64 slab, reverse bilateral exchange vectors,
independent raw spectral/time reconstruction, actual-May/full-B transition
coverage, Rust implementation, security, and default qualification remain
required future work.  This review neither runs nor accepts them.

## Verdict

**Bounded QA PASS** for the r4 authority correction and V1/V2 schema separation
only.  No B implementation, trajectory, security, or default-adoption claim is
accepted.
