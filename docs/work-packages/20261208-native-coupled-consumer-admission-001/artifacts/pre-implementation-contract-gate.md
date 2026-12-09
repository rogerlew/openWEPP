# Pre-implementation contract gate

Static: authority cut for `SC-NATIVEGROUND-001` / `OPENWEPP_NATIVE_GROUND_V1`, source base
`d167f2fa74c023729ed0f325b732a52468b1d4a5` plus this package diff.

## Admitted slice

`SC-NATIVEGROUND-001` v1 admits only a default-off,
rain-free, snow-free litter-to-real-finite-volume-soil consumer. It receives
explicit SW/LW/sensible/vapor forcing and state; it has no prescribed net heat,
compatibility-state alias, full C3/ET, whole-OFE, snow, or default-activation
claim. Soil hydrology-layer mass stays fixed absent a separately supported
receipt. A real runner call must persist poststate; a receipt/no-op report is
not a consumer.

## Frozen scientific predicates before implementation

- Branch order: terminal packet reject, positive/resolved snow reject, then
  native snow-free ground.
- Top interface uses full litter plus full top-soil resistance; internal soil
  faces use the v31 half-cell resistance.
- Adaptive admission: proposal at most 900 s, then CFL/forcing/event limited;
  minimum 1e-9 s, 64 rejections; LTE `1e-3 kg m^-2`, `1 J m^-2`, relative
  `1e-2`.
- Independent floor, soil, interface, and system closure uses uncancelled
  source operands: `1e-9 kg m^-2 + 1e-8 sum_abs_mass` and
  `1e-6 J m^-2 + 1e-8 sum_abs_energy`. LTE tolerances do not alter these.
- Invalid domain, missing/duplicate interval lineage, unsupported canopy,
  rain/snow/overflow, inversion failure, event-localization failure, and
  nonconvergence roll back litter, every soil layer, and caller state.

## Selected direct gates

1. Contract test `land_surface_energy_balance_authority_contract` verifies
   selected equations, exclusions, errors, unit API, soil receiver, and
   registry lifecycle row.
2. `tools/release/check_unit_registry.sh` validates registry and focused
   clippy. The registry requires `AreaMass`, `AreaEnergy`, and explicit Kelvin;
   Celsius crosses only through named conversion.
3. The retained direct check `bash tools/release/check_science_contract_admission.sh
   --base-ref d167f2fa74c023729ed0f325b732a52468b1d4a5 --worktree` must report
   A0_ADMITTED for the approved/active bounded contract and current atomic
   source/A1 mappings. It is not an observational check or the retired planner.
4. Before solver code, canonical review and contract-derived assertions bind
   closure, bare/external-canopy provenance, conduction, adaptive/event order,
   rollback and consumer obligations. Actual runtime vectors and independent
   output reconstruction run after implementation and remain mandatory before
   package closure; preimplementation text tests do not claim those executions.

## Remaining authority holds

Thin-snow common-node thermal composition remains non-executable pending its
finite optical absorption/transmission, vapor-cover history, and resolved
geometry joins. Full C3/ET and release cost qualification remain separate.
