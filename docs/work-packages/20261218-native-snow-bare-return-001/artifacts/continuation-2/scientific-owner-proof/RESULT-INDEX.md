# Independent full96 scientific reconstruction

Ran: final `reconstruct_v5.py`, `validate_v5.py`, and `epoch_folds_v1.py`, all exit 0. Calculation-author output; independent correctness and QA review remains required.

- `v5.arm10.json` and `v5.arm3.json`: 927 normalized records each, all 96 clocks/history rows, explicit snow/litter/ten-soil M/W/I/H and joint energy ownership, signed original increments, per-record closures, and day1/day2/two-day endpoint-store folds.
- `epoch-folds.result.json`: 11 applicable epoch/period folds per arm, including separate owners, joint time, ordinary litter and both ownership transactions. Recomputed from boundary stores and original terms.
- `v5-validation.results.json`: 34 actual poisoned-input executions, all rejected. 32 fail reconstruction/structural checks; two equal-directional net-cancellation cases fail individual gross comparison against the unchanged independent reference. Transaction duplication/omission cases enter the normalized record validator because raw files have no transaction-list field.
- `execution-results.json`: actual commands, exits, source hashes, counts and period residuals. Largest owner-period energy residual is 2.849e-7 J/m²; fixed mass/energy/time limits remain 1e-9 kg/m², 1e-6 J/m², 1e-6 s.
- `v5.premeasurement.json`, `v5-validation.premeasurement.json`, `epoch-folds.premeasurement.json`: source/input/protocol identities. `source-restrictions.identity.json` and `source_restrictions.md` give source-enforced warm/no-flow/phase restrictions, lineage, structural-zero reasons and limits.

Raw independent R16 and R20 trajectories were reused; no production outputs/checkpoint seeds were read, no production edits or Cargo jobs were performed, and no R21 replay was launched. Prefix end-time labeling is explicitly normalized from source; event52 uses its actual vector rather than stale litter-column H. Earlier calculation snapshots remain development evidence; v5 is final.

Soil pairing uses one shared raw face with opposite owner signs, not independently measured duplicate receiver records. Source custody/restrictions are distinct from executed conservation. No calculation-author PASS substitutes for independent acceptance or later production comparison.

## Reviewer rerun without overwriting frozen results

From `/workdir/openWEPP-ecohydrology-reset`, choose a NEW reviewer-owned directory:

```bash
.venv/bin/python docs/work-packages/20261218-native-snow-bare-return-001/artifacts/continuation-2/scientific-owner-proof/replay_frozen_v5.py --out /absolute/reviewer-owned/new-v5-replay-directory
```

The wrapper refuses an existing output directory, imports frozen sources with their original raw-input paths, redirects outputs, and snapshots unchanged sources in the new directory. It runs both reconstructions, all 34 actual poison cases, and both arms' epoch folds. The wrapper itself is supplied for reviewer execution and was not run by the calculation author; the three underlying workflow commands were executed separately, as recorded. `source_restrictions.md` requires static source review in addition to this execution.
