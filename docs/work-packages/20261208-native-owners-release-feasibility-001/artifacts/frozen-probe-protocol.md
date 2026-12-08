# Frozen probe protocol — pre-measurement

Status: v1 and v2 C3 results are retained but are respectively
`INVALID_FOR_ACCEPTANCE` and `PROVISIONAL_FOR_ACCEPTANCE`: their command/cwd or
custody receipt was insufficient. This v3 protocol is frozen before any v3
correctness or timing process. Snow is preflight-only until Astra accepts its
separate exact component protocol.

## Scope and claim limits

This protocol measures two isolated, already-authorized mechanisms. It cannot
measure a completed OFE-day, release-domain owner, receiving surface, restart,
or watershed path. It must not be used to price GSI as C3, a compatibility
path as a native owner, the experimental physics-bulk snowbench model, or any
archived C3 resumption.

The frozen candidate inputs and their immutable SHA-256 identities are in
`input-inventory.json`. Real snow candidates are the observed single-OFE
Sleepers W9 hardwood fixture and its observation/provenance records. The p313
set is retained only as a documented reference input; no p61/p102 campaign
fixture is selected.

## C3 leaf constitutive primitive

Source: `probes/c3_fvcb_medlyn_primitive.rs` and independent
`probes/c3_fvcb_medlyn_reconstruct.py`, compiled with `rustc -O` through
`tools/dev/develop`. The source uses only equation 3 and equation 4 of
`SC-VEGETATION-001#OPENWEPP_C3_WOODY_V1`, plus its fixed constants:

Frozen v3 source identities, input-manifest identities, exact command argv,
toolchain and host are recorded by
`probes/run_c3_v3_measurement.py` in `artifacts/results/c3-v3/summary.json`
before correctness. Its required working directory is the absolute repository
root `/workdir/openWEPP-ecohydrology-reset`; it derives the package paths from
its own location and rejects a non-PASS inventory validation. Frozen inputs are
both `artifacts/input-inventory.json` and
`artifacts/missing-release-domain-inputs.json`, whose SHA-256 values are in the
same pre-correctness ledger.

Exact v3 launch command (from that root):
`.venv/bin/python docs/work-packages/20261208-native-owners-release-feasibility-001/probes/run_c3_v3_measurement.py`.
It builds `artifacts/c3_fvcb_medlyn_primitive_v3` with
`tools/dev/develop rustc --edition=2021 -O` and records an `objdump -d
--demangle` receipt before measurement. Correctness runs the binary once then
the independent Python oracle. Only after that succeeds, five fresh child
processes execute the same binary. Each child has `wait4` `rusage` CPU/RSS
and the probe's monotonic in-loop nanoseconds retained separately. There is no
per-day normalization, wall-time substitute, or OFE-day claim.

- CLM5 FvCB `Ac`, `Aj`, `Ap`, electron-transport smaller root (`thetaJ=0.7`),
  co-limitation smaller roots (`0.98`, `0.95`), `Ag`, and `An`;
- positive-assimilation Medlyn potential conductance using fixed caller values
  `cs`, `Patm`, `D`, `g0`, and `g1`.

Each of four named, fixed `ASSUMED_FOR_EXECUTION` vectors—zero light,
Rubisco-limited, electron-limited, and co-limitation transition—runs as one
four-vector batch, repeated 100,000 times per process. The
probe will independently reproduce all seven outputs (`J, Ac, Aj, Ap, Ag, An,
gs_potential`) with a separate Python arithmetic implementation. Acceptance is
finite outputs, `J <= min(IPSII,Jmax)` within `1e-12` relative, `Ag <= Ac,Aj,Ap`
within `1e-12` relative, and Rust/Python values within `1e-12` relative or
`1e-10` absolute. These are diagnostic arithmetic-agreement bounds, not new
scientific closure tolerances. The oracle asserts for every vector that
`Oi == 0.20 * Patm` (20,265 Pa == 0.20 * 101,325 Pa); this is an input-identity
predicate, not a changed vector or tolerance. This does not test temperature response, `ci` Brent solve,
leaf energy, hydraulic fixed point, interception, carbon allocation, caller
configuration admission, or any consumer.

Timing follows one correctness process then, only on acceptance, five fresh
processes. Each reports child CPU/RSS from `wait4` separately from an in-loop
monotonic elapsed timer; the timing result is partial-work evidence, not a
lower bound or projection for an optimized future implementation. It is never
divided into OFE-days or extrapolated to native ET. The durable pre-run
disassembly receipt precedes correctness; source-level `black_box` remains
applied to each Case and output.

## Snow terminal enthalpy primitive

Source/control: current direct-runtime `persistent_accumulation_shadow_v1`
terminal-event path and its schema-v8 trace/reconstruction surfaces; no
production selector/default change. The exact entry point and invocation must
be resolved by a focused preflight compile/test from the frozen source before
the correctness process. The fixture is Sleepers W9 hardwood, selected only
for authentic historic forcing provenance—not as native vegetation input.

The four cells are classified prospectively from emitted trace fields, not
hand-labelled: snow-free (`snow absent` and no terminal payload), strictly
frozen covered (`start/end ice > 0`, no melt/event), mixed (`snow/rain or
deposition/refreeze plus positive ice`), and terminal (an emitted
`enthalpy_event_v1`). A cell without a trace witness is `UNAVAILABLE_INPUT`,
not replaced with synthetic forcing. The snow-free cell is a branch control;
the remaining cells measure only the evaluation primitive. Terminal liquid,
energy, and unevaluated time remain censored and must not be routed.

For each available cell, one correctness process precedes five fresh timing
processes. Independent reconstruction must verify: endpoint solid identity;
ice and total-water closures; `H=-Q_cc+L_f*m_l`; summed evaluated and
unevaluated seconds; accepted/rejected trial counts; bracket/error predicate;
and no terminal-recipient claim. Record CPU, wall, RSS, accepted/rejected
steps and bracket iterations. A timing output is accepted only with its
matching reconstruction; an infrastructure-only failure may be replaced once
with the failed record retained. Numerical/closure failure is not retried.

## Shared custody and environment

Before correctness runs, record `git rev-parse HEAD`, `git diff --binary`,
SHA-256 of probe source/binary, input inventory digest, `rustc -Vv`, host CPU,
kernel, governor if readable, command, and durable raw-log/result paths beneath
this package. Build/timing uses `tools/dev/develop`; retained result-bearing
binaries and logs stay under this package, never `/tmp`. Any source correction
receives a new digest and a renewed pre-run ledger; it invalidates only affected
cells. No source/protocol predicate changes are permitted after a result is
seen without Astra recording the reason and a new campaign identity.
