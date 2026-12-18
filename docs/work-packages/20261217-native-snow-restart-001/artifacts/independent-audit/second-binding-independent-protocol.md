# Independent protocol: dry-control second binding

This protocol applies only to restart mechanics/binding evidence for
`inputs/in-domain-control/input.json`, SHA-256
`6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47`.
It is not empirical weather or snow-physics validation.

Before either production arm, the input must retain that digest, pass the V2
96-clock admission, and use the copied `case.run` SHA-256
`1374d4163104d724487ea36f48b7b5d85b170465337746a55009906e66b11146`.
Its declared independent predicates are:

1. The uninterrupted arm and stop-after-day-one/fresh-process-resume arm each
   consume the same immutable input, have separate publication roots, and
   complete both days.
2. The restart arm's day-one output/digest remains unchanged across resume.
   Day-two publication is produced exactly once; ordered clocks are 0--95.
3. Checkpoint and restored state are trust-boundary inputs for the restart arm,
   never seeds for an independent physical calculation. Any later physical
   reconstruction starts from supplied input and carries its own state.
4. The retained r3 source result is characterization evidence only. It cannot
   substitute for current source/binary execution or an independent review.

The scenario is intentionally dry/plant-free, has one existing day-two dry
snow endpoint at clock 94, and is distinct from the blocked May low-mass case.
Its synthetic declared-assumption provenance limits conclusions to transaction,
binding, and restart mechanics.
