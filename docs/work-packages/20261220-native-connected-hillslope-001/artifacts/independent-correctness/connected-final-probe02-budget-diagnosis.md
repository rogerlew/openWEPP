# Probe02 strict-audit budget diagnosis

Evidence class: independent public-operand reconstruction; no simulator execution.

The retained strict audit failed only at day 2 `whole_hillslope_budget`. Recursive
bit comparison localized the sole differing leaf to
`final_storage.mass_kg`:

| value | decimal | binary64 bits |
|---|---:|---:|
| published | 11761.642776224951 | `0x40c6f8d2467dc868` |
| retained-auditor expectation | 11761.642776224953 | `0x40c6f8d2467dc869` |

All other budget leaves were bit-identical. The one-ULP difference originates in
the upper lane final-state water accumulation. The public final-state operands are:

| operand | decimal | binary64 bits |
|---|---:|---:|
| litter | 0.09741488883836474 | `0x3fb8f02ea1b449dc` |
| soil 0 | 15.866287427823693 | `0x402fbb8a0696e0a0` |
| soil 1 | 16.63985818317843 | `0x4030a3cdbef2d44f` |
| soil 2 | 15.593854134911059 | `0x402f300da6301322` |
| soil 3 | 13.149088997517405 | `0x402a4c5564a10fb5` |

The retained auditor evaluated `litter + (soil0 + soil1 + soil2 + soil3)`, yielding
upper density `61.34650363226895` (`0x404eac5a3b24452a`) and upper absolute mass
`6134.650363226895` (`0x40b7f6a67e345609`). The producer and semantic reader
evaluate `((((litter + soil0) + soil1) + soil2) + soil3)`, yielding upper density
`61.34650363226894` (`0x404eac5a3b244529`) and upper absolute mass
`6134.650363226894` (`0x40b7f6a67e345608`). The lower absolute mass is identical
under both orders: `5626.992412998058` (`0x40b5fafe0ec73ac9`). Sequential lane
addition therefore reproduces the published hillslope value exactly.

Adjudication: this is an auditor operation-order defect, not a production physics,
operand-selection, area-scaling, or publication defect. The public builder reads
the litter scalar and then accumulates each public soil-layer scalar in wire order;
the semantic reader reconstructs the same exact value. No tolerance is relaxed.
`connected-final-reconstruction-v2.py` changes only the independent storage
accumulation order and retains every other v1 audit operation.

Preserved evidence identities:

- retained v1 audit SHA-256: `8ed69e8816dd44942712aa05a15853613cfce14e610b9589aaa7828fe61c8843`
- retained failed log SHA-256: `744ce2e35cbfb7d17747c4b1760beeee46be56514d4d0c9e5be966e9d0b20ae5`
- day-2 public pair SHA-256: `2e884663dc80da77b221530cac0eade73bb52e999d76d60675b5aef4fc094112`
