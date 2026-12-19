# Revision-46 binary64 crossing regression (frozen before execution)

Use the reviewer witness unchanged: `h=13.447940328218861 s`, soil water
`0.16338477017481454 kg m^-2`, soil boundary `Lf*M`, start enthalpy
`10040454.549439758 J m^-2`, and candidate enthalpy
`-6456473.0324682863 J m^-2`. The affine crossing time is
`8.1403310314630843 s`; ordinary multiply/divide reconstruction gives
`54505.159330314025 J m^-2`, below the exact boundary by about
`4.1036400943994522e-9 J m^-2`.

Expected behavior: the certificate uses the exact mathematical boundary for
the crossing owner only, admits its prefix as provisional event evidence, and
does not mutate candidate state, receipt, elapsed time, or event ownership.
Top/deeper candidates use distinct earliest crossing times and a tie. Fine
and localizer assertions exercise existing controller paths; no production
tolerance or phase projection is changed.
