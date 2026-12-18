# Predeclared second binding: existing qualified dry plant-free V2 control

Status: **PREDECLARED BEFORE COPYING OR EXECUTION.**

Candidate source is the retained, already completed two-day V2 functional
control:

```text
docs/work-packages/20261217-native-phase-publication-001/artifacts/functional-r7/r3/input.json
SHA-256: 6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47
```

It is a genuinely distinct binding from the blocked May snow case: run ID
`2026121701`, source/provider/tile/area `source/provider/tile/area`, UTC
2026-01-01 through 2026-01-02, and area `123.5 m2`. It is supplied-native V2,
two consecutive days, dry/plant-free, with zero hourly rain and zero hourly
ground-snow forcing. Its one sealed dry-snow endpoint is at global clock 94,
not in the first-day restart prefix.

This is an existing retained functional control, not a new meteorological
scenario, observation claim, snow tuning, or physics extension. Its explicit
input provenance is `synthetic://native-a` / `declared_assumption`; it is
therefore suitable only for restart mechanics and binding/transaction evidence,
not empirical weather validation. Historical functional evidence records a
complete exit (`0`) and two native daily files for this exact input at
`../20261217-native-phase-publication-001/artifacts/functional-r7/results.json`.

Proposed materialization is a byte-preserving copy into
`inputs/in-domain-control/` by the implementation writer, accompanied by a
new runfile that names only that copied input and separate output roots. Before
running, verify the copied input hash above, run the complete V2 admission,
and require a fresh uninterrupted/two-process restart comparison. The
independent audit does not use a production checkpoint as reference state.
