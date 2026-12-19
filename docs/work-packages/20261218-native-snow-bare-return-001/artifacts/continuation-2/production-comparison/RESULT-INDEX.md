# R5 production comparison diagnostic

Ran: `compare_v6.py` against both R5 native day JSON files and both independent v5 arms, exit1 as required. `r5-v6/frozen-input-source-identity.json` freezes the exact source/protocol/input identities before measurement; `r5-final-diagnostic-summary.json` records the executed command and quantitative result. Sources/results from previous mapping versions remain unchanged. V1's incorrect top-credit sign is historical failed mapping evidence; V2 onward use the inherited explicit negative-credit convention.

Both arms check21,515 coordinates across all96 clocks. Exactly one numerical mismatch remains in each arm: historical common contact3572.9020554991625 J/m², where no continuous contact may be invented. The old V4 schema separately fails missing merge/retirement custody. Largest other energy delta is1.722e-7 J/m²; largest time delta1.753e-9s. These mapped diagnostics do not qualify R5.

Checked scope includes:

- Full endpoint receipt equality and run binding against original supplied input; clock, proposal, thermal/request and next-clock history identities; f/A/D recurrence outputs.
- Snow mass/H, temperature/density/thickness/age at ordinary endpoints, phase onset, and resolved contact; clock52 pre-event age.
- Litter and all10 soil pre/post M/W/I/H and independently inverted temperatures, litter capacity classification, and explicit phase/face cardinalities.
- Prefix fine terms aggregated by same owner/channel; separate directional vapor, phase/material, radiation/sensible, snow contact, all faces and receiver pairs; phase timing/integrals; clock52 resolved/projection/common/bare timing and corresponding physical terms.
- Common material/all-soil event/S0 endpoint aliases and common face pairs. Alias comparisons do not legitimize the historical litter-energy ownership.
- Day1/day2/two-day original-channel gross folds and boundary-store deltas for snow/litter/all soil. Directions remain separate; no cached residual sums are used.

Explicit blocked scope for SC47/R6:

1. Actual emitted joint merge and S0 retirement receipts and their ownership equations.
2. Canonical joint-energy ownership replacing the old ordinary-litter alias and fake contact.
3. Root authoritative daily balances and complete owner/system period equations reconstructed from the new receipt schema. Current output's channel sums and endpoint deltas are diagnostic comparisons, not these missing equations.

R6 must receive a new frozen wire mapping before measurement; do not relabel this old-schema comparator as full acceptance. Its state/channel comparisons and immutable reference inputs are reusable. No production seeding, reference rerun, production edit or Cargo job occurred. Inherited executable per-field trajectory predicates are hash-bound to the original R16 phase-reference lineage; no relative allowance or tolerance relaxation was introduced.

For dependencies and exact prefix restoration, see `CUSTODY.md` and `dependency-custody.json`. v5+comparison execution uses only Python's standard library. The external prefix cache is reproducible from the existing tracked gzip, verified by actual streamed decompression/hash comparison; no unexplained numerical-provider cache is needed.
