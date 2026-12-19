# Revision-46 frozen behavioral vector (frozen before execution)

This replaces neither the retained r3 analytical evidence nor its protocol.

Use free frozen litter `M=I=0.2 kg m^-2`, `W=0`, litter `272 K`, and
all-liquid top soil `280 K`; air is `272 K`, shortwave is zero, and longwave
is `sigma*272^4+Ktop*(272-280)/epsilon`, where the fixture derives
`Ktop=[0.02/0.1+0.1/0.2]^-1=1.4285714285714286 W m^-2 K^-1`. Let `a` be the canonical availability
and choose humidity strictly inside `[a*qs_i(272), qs_i(272)]` by its midpoint.
Assert both canonical vapor rates are exactly zero at the original and each
`±1e-6 K` litter perturbation start.

Run the production `elementary` path, not an invented map: accept a common
fixed step `min(wet_thermal_step_limit, 0.25 s)` and compare the litter plus
every soil endpoint temperature in max norm. The perturbed pair must not grow
past its initial `2e-6 K` maximum distance, allowing `1e-12 K` arithmetic.

For the same unperturbed fixture, `elementary` must reject
`next_up(wet_thermal_step_limit)` as `NumericalSupportLimited`, while the
accepted fixed step remains admitted. Independently show the local litter
linear amplification coefficient crosses below zero only at a step strictly
above `2*C_f/(Ktop+A_s+Rlocal)`, with `C_f=Cd+2106*M` and
`Rlocal=4*epsilon*sigma*272^3`; this is analytical evidence only and never
overrides the production controller.
