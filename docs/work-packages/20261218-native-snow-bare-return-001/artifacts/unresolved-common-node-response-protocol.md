# Ordinary unresolved common-node response protocol

Frozen before the capture. This is qualification evidence only; it does not
admit a production response.

The response is a distinct covered-mass `m in [0,1] kg m^-2` finite-slab
basis. It must use the reviewed `resolved_transport.solve` generator through
the retained low-support capture, with `transport.MASS=0.4*m` because that
solver's slab calculation divides its internal mass coordinate by `0.4`.
The full canonical Chebyshev nodes and interpolation degree remain those of
the generator. Independent sampled checks are `m={0,.03125,.0625,.125,.25,
.5,.75,1}`, plus dense interior points.

For every actual forcing/cover preparation, retain primitive R/T and the four
shortwave groups/directions. Check finite passive transport, `0<=R,T` and
`R+T<=1`; at `m=0` the response is exactly bare, while `m=1` is the one-sided
unresolved finite slab. Tile accounting is the CTSM affine composition
`f*covered+(1-f)*bare` from `SurfaceAlbedoMod.F90:659--660`, not a bare proxy.
Longwave uses the independently reconstructed common-temperature factors
`eps_s=(1-R-T)*(1+.04*T/(1-.04*R))` and `eps_l=.96*T/(1-.04*R)`; retain
separate covered and bare-complement terms. The spectral/error allocation is
`1e-6 J m^-2 / 1800 s = 5.555555555555556e-10 W m^-2` for each applicable
snow/litter receiver, with canonical angular/frequency/refinement and omitted
coefficient checks plus independent capture-vs-preparation reconstruction.

The common node carries `H=Hl+Hs`, `S,B,W,I`, and capacities from
SC-NATIVEGROUND-001 revision 19. It uses dry-ice vapor over `f`, native litter
availability over `1-f`, immediate melt drainage, snow-first melt and
litter-first freezing. Its time controller labels cooling/refreezing as
litter ice; it records directional vapor, radiation, phase, soil face and
receiver operands. No resolved V1/V2 optical evaluation is permitted at
`m<=1`, and no snow-history receipt is fabricated by refreezing. Every owner
closes at `1e-9 kg m^-2` and `1e-6 J m^-2`.
