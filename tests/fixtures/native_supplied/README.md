# V3 engineering-forcing fixture

`v3_engineering_forcing.json` is a byte-preserved copy of the package's
`runs/v3-material-exact/input.json` (SHA-256
`6bd03cef8ab691ebdd9b63ad510f8c06e482ae99d12a6fa04c8284fc7466e581`).
It is a deterministic Rust unit-test input for V3 biology sealing only.

It is an engineering forcing case, not a scientific acceptance case: it does
not establish the package's crop/stress/material or calibration acceptance.
The original package run byte source remains retained unchanged.

## V5 internal-transfer hourly reader fixture

`v5_internal_transfer_hour.json` is the unmodified numeric/content extraction of
`diagnostics.hourly[0]` from the package's
`artifacts/continuation-1/internal-transfer-control-r2/native-days/2026121801/lane-000/day-1.json`.
Only JSON whitespace is reformatted. Fixture SHA-256:
`c6027cee39812db01212b7b433d49c1a5d388970ee5338b2e5dccd85e9734191`. Source daily SHA-256:
`9b08bea3a598958d8cfdfb17746d6ce36dac9dc9296f157da6a4c4ed3a117dfb`.

It tests V5 hourly output admission and rejection of compensated internal-edge
enthalpy changes. Units are explicit in field names (kg/m², J/m², K). The real
release producer binary SHA-256 is
`f879923fc7897cefc02a8bd24b36eae04ebfa9962b1cb0177cf68b39f079775d`; its input SHA-256 is
`b93edf044cf2b50b355421f88c0121b1ebbeeef930d72e337d0b2ecad017a7e5`.
The supplemental input sets uniform volumetric soil water to0.30 above field
capacity0.25, with canonical hydraulic caches; the scientific comparison inputs
remain unchanged. This is a producer/output-parser control, not observed data or
independent scientific acceptance. Full input, execution and output remain in the
package. The four-layer first hour contains three nonzero Percolation edges.
