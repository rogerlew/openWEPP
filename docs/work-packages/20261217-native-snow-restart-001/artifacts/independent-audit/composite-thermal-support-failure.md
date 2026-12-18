# Independent composite-thermal support failure

Status: **RAN — BLOCKED, no forcing or physics change proposed.**

Input `two-day-modeled-v2.json` SHA-256
`d8b9a3a554e513ba73308418f36c455d3ee9c6601af65e7865cc8e7f4b6d4012`
passed independent V2 binding and all-96-clock radiation admission. The
input-only carried-state reference propagated its own day-one state in both
10-s and 3-s arms; it never read a checkpoint, runtime frame, CLI output, or
publication file.

Both arms accepted clocks 10--51 and rejected clock 52:

```text
PhaseUnsupported: clock 52: ValueError: composite thermal domain
```

The retained composite predicate is:

```text
0 < cover <= 0.1
1 < covered_mass_kg_m2 <= 11
265 <= snow_temperature_k < TF
265 <= litter_temperature_k <= 320
```

Only the strict lower covered-mass bound fails:

| Arm | covered mass (kg m^-2) | cover | snow T (K) | litter T (K) | LW down (W m^-2) |
| --- | ---: | ---: | ---: | ---: |
| 10 s | 0.9999892404239288 | 0.019367890952278866 | 269.69917864567077 | 274.13373281346713 | 221.7 |
| 3 s | 0.9999966242029712 | 0.019367890952278866 | 269.6991786185006 | 274.13373322894273 | 221.7 |

All temperature and cover tests pass. The last accepted clock (51) has
absolute tile snow `0.02035088571133243 kg m^-2`,
`f=0.019367890952278866`, and covered mass
`1.0507538358965152 kg m^-2` in the 10-s arm. There is no rain, drainage, or
root withdrawal in the independent hydraulic witness.

This is an existing low-mass optical/thermal support boundary, not evidence of
a restart defect. No alternate forcing, clipping, support expansion, or physics
change was selected. A future supported-prefix restart test may reuse the
frozen protocol/reference only after its independently admissible physical
input is frozen.

Evidence: `two-day-carried-reference-domain.json` (SHA-256
`297ea2a852ea99a29f1e1eadaf26e863c4ea286b3c1f516676a58f7e7d17ecef`).
