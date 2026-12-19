# Revision-46 fixed-step vector (frozen before execution)

Scope: three analytical/controller-adjacent unit vectors only.

Initial litter is free frozen water: `M=I=0.2 kg m^-2`, `W=0`, `T=272 K`.
The top soil is all-liquid at `280 K`; it is intentionally not stationary.
Air is `272 K`, shortwave is zero, and longwave is initialized from
`sigma*272^4 + Ktop*(272-280)/epsilon`, with
`Ktop=2.964604580553614 W m^-2 K^-1`. The temperature perturbations are
exactly `-1e-6 K` and `+1e-6 K`; compare the two one-fixed-step litter/soil
temperature vectors in maximum norm, not enthalpy or adaptive meshes.

Humidity is selected strictly inside the ice-certificate interval by its
arithmetic midpoint. This vector tests certificate geometry and the analytical
matrix; it is not asserted to have zero vapor or to select the production
zero-vapor support. The support vector remains the separate exact-zero-vapor
controller test.

Use `Cd=d_l*rho_l*c_l`, `C_f=Cd+2106*M`,
`C_s=d_1*c_s`, `A_s=rho*c_p*g`, and
`Rmax=4*epsilon*sigma*320^3`. The supported ceiling is
`0.5*Cd/(Ktop+A_s+Rmax)`. Matrix checks allow `1e-12` arithmetic roundoff:
nonnegative entries and each row sum at most `1+1e-12`. The above-ceiling
counterexample uses `next_up(ceiling)` analytically only; it must not alter a
production controller limit.
