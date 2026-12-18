# First independent input-admission failure

Ran 2026-12-17 UTC against source base
`24e686d2e2de8bc19760a6ba7fdf8ca76c21c18d` and frozen candidate input
`inputs/two-day-modeled-v2.json`, SHA-256
`169e08387ef214ca15d75f08f11d4fdc9e5969f86251164fd3ac4be20aab0f6a`.

The lightweight chronology preflight passed, but the retained independent V2
input oracle rejected the candidate before any numerical trajectory or
production-state comparison:

```text
ValueError: WB14 day binding
native_b_daylight_oracle.py:924
```

Day two's enclosing `identity` correctly names ordinal 1 / 2024-05-02 /
86400--172800 s.  Its nested `wb14.identity` instead retains ordinal 0 /
2024-05-01 / 0--86400 s.  This is a real input-binding alias, not a numerical
or restart result.  No checkpoint, Direct frame, resumed output, or publication
file was read.  The preflight was strengthened to reject this nested alias
before a future reference run.

The corrected successor input (SHA-256
`b9d33316dfc9f381365fbaf77c2c5f6e2909a88a64c09fc28cd6438e7e7549a9`)
repairs both `wb14.identity` and `root_demand.identity`, but its final day-two
request has `forcing.terminal_packet=true`. The retained V2 oracle rejects it
under the same top-level `request forcing/boundary domain` guard because this
independent reference requires `terminal_packet=false`. The actual modeled
weather delta is diffuse visible shortwave `+0.1 W m^-2` at the final request;
it is not the reported `boundary_temperature_k -0.1 K` delta.

Disposition: **BLOCKED pending an authority-admitted modeled day-two input and
new digest**.

The succeeding candidate (SHA-256
`d5fab49612edf6e8a993b0a0e3389460f90a4af1d44e414393f34e44bd5c3058`)
passes the complete V2 structural/binding admission: 96 ordered clocks with a
continuous 47-to-48 midnight boundary. Its attempted independent trajectory
then fails before the first state integration. At day-two global clock 54
(`97200--99000 s`, hourly request 28), the input-only astronomical reconstruction
has daylight mask `(false,false)`, while supplied forcing has diffuse visible
shortwave `0.1 W m^-2`. The retained optical authority rejects this as
`OpticsError: shortwave without daylight`. The modeled +0.1 diffuse-VIS
perturbation was applied to nighttime as well as daylight requests. No physical
state, checkpoint, runtime output, or publication was consumed before failure.

An in-domain continuation must freeze a new source-qualified forcing sequence
whose nonzero shortwave is limited to astronomically daylight-supported
requests (or removes the perturbation). This audit does not choose or tune that
alternate sequence.
