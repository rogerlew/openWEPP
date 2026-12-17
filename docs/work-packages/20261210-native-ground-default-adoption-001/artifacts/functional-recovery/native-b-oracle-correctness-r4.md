Reviewer: native_recovery_correctness. Original same-reviewer R4 response.

Evidence class: **Static plus focused Python execution**. I reviewed oracle
SHA-256 `58297e25459b2f03d76d0e7d3ce25f35ea4c0b7815aee46429ed513a6ff9b39c`
and protocol SHA-256
`66a274de2ce879d798ab9f3e73c809794ef14d866741d8f733959ba178bcb23a`
against NativeGround 37, NativeParam 18, PrecipCaloric 5, and SnowCover 2. The
accepted byte-identical V1 audit/posting functions, H6 tail, and raw component
were reused without reopening. I did not run a producer or trajectory.

Verdict: **HOLD before the first result-bearing V2 measurement.**

## Findings

1. **HIGH — H1 remains open: NP18/PC5 receipt verification and zero-envelope
   semantics are not implemented.**

   `native_b_oracle.py:380-413` closes the dry receipt, checks binding,
   provenance shape, count totals, thresholds' signs, and bitwise source-H
   consistency. It never evaluates the PC5 residual, endpoint order/signs,
   supplied-T-selected dyadic path, earliest successful stop, exact terminal
   midpoint/width/residual, or the joint terminal thresholds. A structurally
   plausible but impossible witness is therefore accepted.

   **Ran:** I changed an actual frozen receipt to
   `evaluations=3, midpoint_evaluations=1, half_width_k=1e-12,
   absolute_residual_kg_m3=0` and `extract_v2_control` accepted the complete
   input. This is precisely the impossible one-midpoint case NP18 requires to
   reject.

   The input parser correctly admits a present zero-mass custody envelope with
   H=0 and null T/witness. However, `validate_v2_join:920-935` treats every
   present receipt on a bare clock as a positive arrival and requires non-null
   `post_snow`, so the authority-required zero envelope cannot survive the
   input/output join. It must remain present and identical in output while
   leaving snow absent, material/age unchanged, cover material fields unchanged,
   and only advancing the clock cursor canonically.

   Implement the bounded PC5 validator using shared canonical scalar operations,
   not a second root search, and add endpoint, impossible path/count/width,
   earlier-stop, altered residual/T/Ta/e_a/H, zero-envelope, null, and crossover
   controls to the oracle's focused evidence.

2. **HIGH — The claimed complete recursive preflight and input/output custody
   join still admit malformed or crossed authoritative data.**

   `closed_v2_input_sections:456-479` closes parameter/seed/hydraulic keys but
   does not validate most scalar/vector element types and authority domains.
   `extract_v2_control:711-734` does not enforce site latitude/longitude/
   elevation domains or literal timezone `UTC`. `caloric_provenance:372-377`
   accepts any nonempty humidity-convention string instead of the PC5 enum.

   **Ran:** complete input preflight accepted each of these independent
   corruptions: boolean `litter_depth_m`, boolean hydraulic-layer
   `conductivity_m_s`, support timezone `PST`, and caloric
   `humidity_convention="garbage"`.

   The sink parser now closes and validates requests, rain receipts, and
   plant-free output, but `run_v2:1527-1546` never requires those objects to
   equal the selected input day's requests, receipts, and plant-free record.
   Two independently valid but crossed forcing/custody envelopes can therefore
   drive different numerical and posting audits. The fixed-size
   `RadiationCustody.hourly_sw_w_m2` and `clock_sw_w_m2` arrays also lack exact
   four-element cardinality checks.

   Complete the NP18 scalar/vector/site domains during all-days preflight and
   make the selected SinkV2 non-lossy envelopes exactly equal their input-day
   sources before reconstruction. Add the four demonstrated input corruptions,
   crossed request/rain/plant records, and short/long radiation arrays to the
   focused negatives.

## Verified R3 corrections

- **H1 partial closure:** nested plant-free, WB14, root-demand, request, rain,
  cold-day/clock, support provenance, receipt keys, global endpoint IDs, sink
  envelopes, and cold top initial/final endpoints are now structurally checked.
  The retained 15-negative input check and seven-negative synthetic sink check
  passed when rerun, but do not cover the findings above.
- **Ground detail:** detailed litter and soil mass/phase/energy closures,
  two-clock state chronology, hourly hydraulic edge/transport transition,
  thermal gross joins, and next-hour continuation are present. I reran the
  bridge fixture: its nonzero internal edge/transport-phase positive and eleven
  corruption negatives passed.
- **Adjudicated bridge concern, withdrawn:** I additionally constructed a case
  that posted one external soil ingress both as an edge and as
  `HourlyLedger.liquid_in`; the bridge rejected it. Canonical source inspection
  showed that this was an invalid double posting, not a bridge defect.
  `NativeGroundLedger.liquid_in/out`, rain, drain, vapor/phase energy and the
  other ledger members are native-ground/litter thermal receipt operands
  (`native_ground.rs:3729-3746`) and `add` aggregates them across accepted
  thermal steps (`3783-3807`). The accepted audit posts those ledger fields to
  litter/global vapor/rain/drain custody, while hydraulic edges independently
  post soil. Requiring the hourly ledger to equal the two detailed GroundClock
  ledgers is therefore correct; the attempted ingress test is not evidence of a
  valid rejected record.
- **SW/geometry:** occupied request/radiation/published SW is bound to zero,
  carried fraction is bound to pre-cover, and bare nonzero SW remains admitted.
  The full-hour 4/s and 16/s NOAA path uses actual UTC/date, leap divisor,
  longitude, DOY-1 time fraction, two half-clock masks, and effective cosine. I
  reran the source-AST geometry control successfully.
- **RHS/prescription:** the `[250,320] K` air guard and
  `reference_height-displacement > momentum_roughness` log guard precede RHS
  arithmetic. The exact named h6--24 forcing/20-endpoint input check passed when
  rerun.
- **Daily closure:** combined mass/liquid/ice/energy uses
  `absolute + 1e-8*scale`; all absolute per-clock and snow-prefix guards remain.
  I reran four within-limit positives and four above-limit negatives
  successfully.

## Residual evidence limits

All executions above were synthetic/input-only focused checks under the pinned
Python environment. The first attempted geometry command used a wrong filename
and did not run; I corrected it to `native_b_oracle_geometry_selfcheck.py`, which
passed. No V2 result output or physical trajectory exists. This review does not
qualify numerical response, full B, or default adoption.
