Static prospective protocol: SC49 authentic PRESENT terminal-snow checkpoint, 2026-12-19. Named scientific fixture preparation; no input mutation, Rust/Cargo, release execution or acceptance claim. Independent review and root authorization precede execution.

Base: `input/three-day-dry-restart-v2.json`, SHA256 `8c678a2daca2c4962a27ca59a9a6f32ebaf5445dc60e77f9721e0cdc23d1e3f8`. Preserve this file, all original96-clock scientific inputs, and their accepted outputs. Create a separately named input directory `input-three-day-midnight-snow/` and JSON `three-day-midnight-snow-custody-v2.json`; point that directory's copied case.run to the new basename and use run_name `native-v4-three-day-midnight-snow-custody`. All existing scientific/forcing/clock/binding fields remain identical. The sole JSON change is `/days/1/cold_snow/clocks/47/right_endpoint_dry_snow`, currently null, replaced by the object below. No third-day request, snow receipt, rain, support or parameter changes.

```json
{
  "area_id": "OFE-ground",
  "caloric_model_id": "EXTERNAL_DRY_SNOW_V1",
  "clock_ordinal": 95,
  "day_ordinal": 1,
  "end_epoch_s": 172800,
  "enthalpy_j_m2": -4872.391480642924,
  "mass_kg_m2": 1.0,
  "phase": "dry_snow_v1",
  "producer_profile": "EXTERNAL_HP_CALORIC_V1",
  "provenance": {
    "conversion_method": "prescribed direct vapor pressure; reuse admitted mass-independent HP temperature witness",
    "conversion_reference": "SC-PRECIPCALORIC-001; source three-day-dry-restart-v2.json clock9 witness; mechanical control, not observed midnight weather",
    "humidity_convention": "DirectVaporPressure",
    "source_identity": "sc49-mechanical-midnight-positive-snow-95",
    "support": "run:20240501:tile-slot:0:provider-slot:0:clock:95:end:172800:kg_m2_tile;ASSUMED_FOR_EXECUTION;SC49-midnight-custody-only",
    "units": "Pa"
  },
  "provider_id": "Saxton-Rawls-2006-Table-1-volume-gravel-random-inclusion-isotropic-v1",
  "receipt_id": "sc49-mechanical-midnight-positive-snow-95",
  "receiver_lineage": "sc49-mechanical-midnight-snow-material-95",
  "run_id": 20240501,
  "solver_witness": {
    "absolute_residual_kg_m3": 3.279117428978129e-13,
    "actual_vapor_pressure_pa": 361.63320359603375,
    "air_temperature_k": 273.7,
    "evaluations": 35,
    "half_width_k": 1.3475016658048844e-09,
    "midpoint_evaluations": 33
  },
  "source_id": "native-b-prescribed-20240501",
  "start_epoch_s": 171000,
  "temperature_k": 270.83642379836516,
  "tile_id": "RME-DouglasFir-NRP1-native-ground",
  "utc_date": "2024-05-02"
}
```

This is a prescribed external producer receipt for a mechanical custody experiment. Its1kg mass is fixed; temperature and solver witness are the already-admitted, mass-independent HP solution from original clock9. Its supplied H=-4872.391480642924J/m² is the external producer operation `1.0*(2106.0*(270.83642379836516-273.15))`, encoded as a fixed JSON operand. Do not calculate receiver H using native2100 or overwrite it on admission. The witness and provenance are explicit: it is not claimed to be observed May2 midnight weather or a new HP solve. Positive mass requires the entire non-null original witness; setting solver_witness null or inventing convergence fields is invalid.

The receipt carries clock95's interval171000–172800s and date2024-05-02. It is deposited only at172800 through `right_endpoint_dry_snow`; changing its start to172800 would violate exact clock custody. Unique receipt ID yields event_id96 through the existing ordinal+1 rule. No existing receipt/source identity is reused. Other run/source/provider/tile/area bindings remain the original complete values.

## Static admission and scope findings

- NP18 closed schema requires both nullable fields, positive T/witness, exact phase/profile/model labels, complete binding/clock IDs and exact caloric H bits. `validate_cold_receipt` in supplied_native_contract.rs enforces these identities; `admit_dry_snow_receipt` invokes the canonical meteorology witness verifier. Existing witness Ta273.7K/e361.63320359603375Pa and convergence metadata are unchanged; its verification is independent of mass.
- Full `DirectGenericColdRunInput::try_new` prequalifies all three days:48clocks/day, global IDs, right endpoints and admitted receipts. It does not integrate day3 or demand that midnight snow be absent. Existing header/common/forcing/support fields are unchanged. Static review identifies no input-prequalification barrier; actual prequalification is still required and any failure must be reported without tuning the fixture.
- `resolved::generic_cold_clock` bare branch first calls `consume_staged` for the unchanged clock, then `generic_dry_snow_arrival_store`, then completes cover and installs GenericCold occupied custody. Thus all thermal integration through clock95 remains the same. Ground hydrology/thermal operands should also remain unchanged; endpoint material, cover/history, snow energy accounting and publication bytes legitimately differ.
- After the historical S0 event, the unmodified source day2 terminal state is bare. New deposition has fraction tanh(.1)=.09966799462495582. With density100kg/m³, covered thickness is .1003331113225399m, below the .25m split threshold, so there is one upper snow store, no lower layer. Covered mass10.03331113225399kg/m² also lies in the existing generic single-layer range(1,11]. Source donor-specific H≈-4872.39J/kg is within the admitted native donor range and remains strictly negative. A1kg SWE cache roundtrip is admissible.
- The prior common-node S0 post state remains historical evidence and is expected to have snow_ice0. Actual terminal custody must now be PRESENT: terminal clock post_snow, cold_snow.final_snow, post_cover and occupied restart snapshot all derive from the positive endpoint. SC49 must authenticate these against the actual sink rather than treating historical S0 as terminal absence.

## Bounded release protocol after independent approval

1. Generate the separately named input with exactly the one JSON pointer replacement. Retain full source/base/diff, complete input and runfile SHA256, binary/source identity and commands. Confirm all other parsed JSON coordinates unchanged. Do not use a frozen scientific output directory.
2. Fresh release process: `--supplied-native-stop-after-commit` writes authentic day1 checkpoint. Its input binding hashes refer to this new whole-run JSON, so do not reuse the original dry-control checkpoint even though day1 physical operands are identical.
3. Fresh process: resume that day1 checkpoint with its actual hash AND `--supplied-native-stop-after-commit`. This executes unchanged day2 thermal history plus the final positive deposit and captures authentic V4 checkpoint A at next clock96, committed day ordinal1, interval2, next day index2 of3. Retain the entire run directory and all staged/visible checkpoint transaction artifacts, sink and marker bytes.
4. Verify V4 sink and checkpoint identity/hash/basis/history joins. Require historical common-node S0 plus terminal positive mass1/H as supplied, unique receipt identity on clock95/event96, GenericCold occupied custody, exact material/cover/cache equality with the terminal sink, and all original common-event IDs retained. Confirm unchanged ground trajectory/receipts against the dry control by independently enumerated operands, not whole-sink hashes. Expected snow/cover/accounting changes must be named.
5. Snapshot every run-directory file. Fresh process: resume A with its true checkpoint hash AND stop-after-commit. With only day3 remaining it must fully authenticate checkpoint, actual positive terminal snow and current input, then reject with `supplied_native_v2.restart_final_stop`. Require unchanged file inventory/hashes and absence of day3 execution/publication. For poison tests, checkpoint/receipt admission failures retain precedence over final-stop, using immutable copies of this authentic A.
6. Stop. Do NOT issue ordinary resume into day3 and do not run this input uninterrupted. This fixture establishes occupied-midnight authentication only, not a new day3 snow trajectory or extension of the accepted96-clock physics comparison.

The existing `capture_three_day_a.py` is not directly suitable: after final-stop rejection it unconditionally executes ordinary day3 resume. Make a separately named bounded capture harness that ends after step5; preserve the existing harness. Reuse its actual CLI argument conventions and hashing/capture mechanics. Direct/publisher tests can then consume the actual generated A/sink/marker bytes rather than a hand-edited positive-snow checkpoint.

No schema/physics extension is required by static inspection. Execution remains blocked on independent prospective review and root authorization, and an unexpected typed admission failure must be preserved as a scope finding rather than worked around by changing receipt or forcing.
