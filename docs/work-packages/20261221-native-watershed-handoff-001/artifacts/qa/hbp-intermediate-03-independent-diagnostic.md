# H1 intermediate-03 independent diagnostic

Evidence class: **Ran QA oracle on explicitly invalid intermediate bytes**.
This is a negative diagnostic only; `retained-files.json` already states that
the artifact has invalid provenance and no frozen source cut/strict-reader
claim.

The first invocation supplied `hbp-comparison/case.run` as the descriptor and
rejected its header digest. This is retained as the first oracle error. Header
digest inspection identifies the actual descriptor as the copied
`handoff-comparison/handoff.json`; rerunning with that exact byte file then
rejects the canonical native context.

The emitted context is BTree/alphabetically ordered (first field
`created_utc`) rather than the authority's declaration order. It also writes
management `source_uri` as `#/lanes/...`, not the required
`/lanes/{lane_id}/vegetated/management_utf8`. The known hardcoded creation
receipt and receiver IDs remain invalid provenance independently of this first
canonical-context rejection.

The retained pair/erosion sources remain useful future operands, but this H1
must not be described as native-format, source-custody, parser, receiver, or
watershed acceptance.
