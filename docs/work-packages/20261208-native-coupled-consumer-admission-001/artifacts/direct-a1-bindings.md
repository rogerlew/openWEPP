# Direct A1 bindings

Static: current source paths are `SC-NATIVEGROUND-001`,
`crates/openwepp-unit-boundary/src/lib.rs`, and
`crates/openwepp-sim-contract/src/units_mod/boundary_catalog.rs`.

| A1 invariant | Current direct assertion | Future exact path |
|---|---|---|
| NG-001 units/lineage | contract test + typed wrapper construction | `native_ground` request validator |
| NG-002 paired receipt/closure | contract test, uncancelled operand vectors | paired transaction/reconstructor |
| NG-003 branches | contract test poison vectors | branch selector |
| NG-004 canonical numerics | contract test algorithm assertions | step-doubling controller |
| NG-005 closure | contract test tolerance assertions | independent closure receipt |

Valid direct inputs are finite explicit bare or externally sourced canopy
forcing, positive neutral wind/roughness, declared full soil grid, unique
interval ID and source provenance. Positive PAI requires real consumer test;
missing provenance is a negative test.
