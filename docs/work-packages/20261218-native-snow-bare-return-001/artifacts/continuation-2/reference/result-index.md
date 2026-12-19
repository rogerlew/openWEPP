# Continuation-2 independent reference result index

Status: ready for independent review of the bounded evidence below; this is not production qualification.

## Frozen source lineage

| item | SHA-256 |
|---|---|
| restored executed R17 parent | `6c771070f27e13f7163e82cfb5e38e5e08fd71255fedb949097b4184e02bc9f6` |
| R20 revision-46 continuation | `c9d52e23cdcd1735f1fc35b1379abcb4f61ef836513f68d87c1474818a7d143d` |
| R20 full96 assembly R2 | `51e0f453d40c7a14cff0ae553f9eb263b31d8d0bfc021a26375ef45927928b79` |
| full96 chronology/owner validator | `13d85a8ba3e6eac6bea157641e0ac70772b28927cf1648703b4c1c8fb3de1b30` |
| owner-epoch validator R2 | `d8d644e8ccab693b210f685e638b37845a682497074e49713bf8a25bf3958be5` |
| raw-prefix-through-full-reconstruction R5 | `cb60c35263ea8529061df462a2ade44e061c8aacb994f005b31bfacf83bda1fb` |

R20 depends on retained R16 contact source
`4c16c38d3702174b3cfa9681a7644583898a952acb0cf19a46e3b38d8c6379fa`,
R16 owner raw capture `1e24aa4fdf91467c8d02c4fed81599663395a3d8527155811cb5b12d01abc4e5`,
and independent prefix
`c1ad5876bf12f30ce9ac7edfac76eb59b46a1d507f5d08014d8bc7fdde98dd24`.

## Executed outputs

- `r20-arm10.stdout` and `r20-arm3.stdout`: cap 900, 44 retained clocks 52--95,
  exit 0. `compare-r20-arms.source.py` PASSes strict state/time comparison.
- `full96-r20-r2-arm10.json` and `full96-r20-r2-arm3.json`: 98 raw lineage
  segments (96 clocks plus resolved/projection splits), day-one, day-two and
  two-day gross system folds. Maximum absolute fold residual is below `1e-9
  kg m^-2` and `1e-6 J m^-2` on both arms.
- `owner-epochs-r2.stdout`: PASS_OWNER_EPOCH_52_ONLY. It validates separate
  pre-contact, joint common-node, S=0 label handoff and bare epochs using
  uncancelled ledger fields and every common/bare soil face. `drainage_h` is
  retained as internal common-node melt, not exported energy.

## Same-path poisons

- chronology validator rejects skipped, duplicate and reordered clocks, stale
  history and cancelling owner energy;
- epoch validator rejects a duplicate zero-duration contact projection;
- R5 assigns each poisoned raw prefix copy to the assembler input itself;
  rate-as-total and wrong-area mutations make the full reconstruction HOLD.
  Prefix mass-component unit checks use `1e-9`; energy uses `1e-6`.

R18/R19, full96 assembly R1, owner-epoch R1, and raw-prefix R3/R4 are retained
failed predecessors; no executed source was overwritten.
