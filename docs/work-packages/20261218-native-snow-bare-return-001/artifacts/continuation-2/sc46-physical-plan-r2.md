Static proposal: SC46 Section B refinement for a genuine two-fresh-half tie, 2026-12-19. Named scientific preparation by /root/sc47_conservation_impl. No Rust edits, artifact Rust copy, or Cargo execution. R1 remains intact. Python source-backed binary64 arithmetic below is a prospective calculation, NOT production execution or independent acceptance.

## Why the fixed R1 coarse tie does not establish fine simultaneity

Using the R1 one-layer fixture (litter Tf-.01K, M_l=.2; soil Tf+1e-8K, M_s=20; shared canonical parameters/boundary), source-backed arithmetic gives coarse tc=.06039368807086405s and prescribed LW=905.6645766375203W/m². Two fresh Euler halves at that total duration give litter H=-.01679799614598565J/m² and soil H-Lf*M=.00048590078949928284J/m²: neither has reached its intended boundary.

The corresponding two-half endpoint root times, calculated with the same fixed forcing, are approximately .060423370357515695s for litter H=0 and .1207185879831904s for soil H=Lf*M. Their separation .06029521762567471s is far outside the canonical1e-6s localization width. Litter warming removes most of the second-half soil cooling. This is a mathematical/source-arithmetic prediction; preserve the first actual Rust failure when the original fixed fixture is executed. Do not call the R1 coarse tie a fine tie or quietly change its forcing.

## Equation-defined replacement, pending root authorization

Prescribe total h=1s, elementary half duration delta=.5s, initial litter temperature T0=Tf-d with nominal d=.01K, litter M=.2kg/m² and soil M=20kg/m². Air temperature equals T0. No SW, no rain, no drainage, no active vapor; use midpoint ice humidity and check its entire prefix band as R1 requires. Shared canonical parameters and boundary remain unchanged.

Let CL=Cd_l+CI*M_l=3421.2J/m²/K and CS=Cd_s+CW*M_s=194360J/m²/K. Let K be the actual frozen-litter/warm-soil top conductance, A=rho*cp*g the canonical sensible coefficient and R=epsilon*SIGMA. These are constant over both selected pieces: litter liquid is zero until the endpoint and soil is warm/all-liquid until the endpoint. Let r=delta*K/CS. Let y=T_l,half-Tf and x=T_s,start-Tf be unknown offsets.

The two soil Euler updates imply

    z = T_s,half-Tf = (1-r)*x-r*d
    0 = (1-r)*z+r*y
    x(y) = r*((1-r)*d-y)/(1-r)^2
    z(y) = -r*y/(1-r).

Thus any -d<y<0 gives x>0 and z>0: both elementary starts satisfy the selected regime, and only the second endpoint reaches the boundaries.

Write canonical litter rate at each start as

    F_l = epsilon*LW - R*T_l^4 - A*(T_l-Tair) - K*(T_l-T_s).

The desired first and second litter increments require F_l,0=CL*(y+d)/delta and F_l,1=-CL*y/delta. Eliminating the single constant radiative input gives one scalar equation:

    E(y) = CL/delta*(2*y+d)
           - R*((Tf+y)^4-(Tf-d)^4)
           - (A+K)*(y+d)
           - K*r*(d+x(y)) = 0.

This is an endpoint equation, not forcing search against solver pass/fail. The radiative input follows only after solving it:

    LW = [CL*(y+d)/delta + R*(Tf-d)^4 - K*(d+x)]/epsilon.

For the specified fixture E(-d)<0 and E(0)>0. Its derivative is

    E'(y)=2*CL/delta - 4*R*(Tf+y)^3 - (A+K)
          + K*r^2/(1-r)^2.

It is strictly positive throughout[-d,0] under the admitted bound; the prescribed h gives a large positive margin. Thus the physical midpoint is unique. A fixed-bracket scalar solve of this explicitly derived equation is a fixture-construction calculation, not an added production solver or a search for favorable test outcomes. Freeze its resulting inputs before Rust execution. The test itself can use the frozen constants and validate the equation/physical premisses rather than resolving them opportunistically.

## Prospective numerical operands

Using the source's SIGMA, CI2106, CW4218, neutral conductance, warm k_soil and shared parameters:

- K=3.2182160319010458W/m²/K.
- A=103.6011965359982W/m²/K.
- r=8.27900810840977e-6.
- y=-.004959017081171437K.
- x=1.238471889443802e-7K.
- LW=351.50768227243583W/m².
- Initial wet ceiling about13.163160601477069s; all-layer conductive CFL about466.0967396629147s. The practical profile cap is900s. Recompute every actual fresh-half bound; these estimates are not substituted for production admission.

Source-order Python binary64 state seeding (canonical soil_phase warm formula; canonical frozen litter H) and fresh-rate updates produce:

    half1: litter H=-16.965789238072578 J/m²
           soil H-Lf*M=.007979662157595158 J/m²
           litter T=273.14504098291883 K
           soil T=273.15000004105605 K
    half2: litter H=+3.037214924006548e-11 J/m²
           soil H-Lf*M=+1.862645149230957e-9 J/m²
           litter T=Tf (canonical phase plateau)
           soil T=Tf (canonical warm inverse rounds to Tf).

The positive last soil H residual is NOT clipped to zero. event_keys uses the actual temperature crossing, including a Tf endpoint. The corresponding soil H root is about1.0000001018854203s versus litter H root .9999999999991123s, but the canonical temperature endpoint already registers the soil event at h=1. This distinction must remain explicit; do not invent a phase/energy tolerance or force equality of H roots.

A read-only reproduction of the existing event bisection decision (event iff litter H>=0 or canonical soil T<=Tf) gives the final bracket [.9999990463256836,1] after20 subdivisions. At its upper endpoint both physical event keys are present. This predicts actual fine/localizer grouping under existing binary64 semantics, not an imposed grouping tolerance. Rust must verify both keys; no source-level assertion may replace that verification.

## Required actual production verification

1. Preserve the executed original R1 fixture's failure before applying the authorized prospective replacement. Keep the old proposal and failure as evidence, not as passing coverage.
2. Rebuild H from canonical material maps using the frozen T/M inputs. Check finite/positive LW, zero vapor, no material flux, exact immutable start custody, wet/CFL/profile support for both pieces and actual practical LTE for coarse versus combined fine.
3. Compare elementary with elementary_with_rates at both starts, checking unchanged candidate and every receipt. Check closure separately for each half and the combined interval.
4. Require fine_probe(h=1) to produce both LitterFreezeTransition and SoilFreezeTransition{layer:0} on the actual second-half endpoint, in canonical litter-before-soil priority. Check both first-half interiors and the actual canonical final W/I; no clipping of H or W/I.
5. Require localize_boundary(upper=1) to produce both keys within its unchanged bracket logic and exactly match a fresh fine_probe at the returned duration. Record actual bracket/endpoints. If the binary64 implementation yields only one event, stop and report all operands; do not enlarge the upper support or modify LW until green.
6. Repeat None/Some canonical-zero-rain parity; no blanket rejection of adjacent phase changes. Preserve all R1 matrix obligations. The separate soil-first fixture, not this simultaneous zero-divergence endpoint, proves next-start cold-soil NotApplicable.

## Custody and limits

Only the uniquely derived midpoint equation was solved; there was no forcing-value sweep or test-success search. Python arithmetic does not replace Rust runtime evidence, actual canonical inverse behavior, receipt closure, LTE, or independent review. Nominal d=.01 is a fixed decimal input; canonical seed H uses the actual binary64 T0-Tf. The small resulting boundary residuals above are reported, not normalized.

For later causal RED/GREEN, if historical source APIs no longer compile, root authorizes an explicitly labeled isolated controlled revert of only the exact recovered pre-prefix/pre-rounding certificate function on the current dependency tree with byte-identical tests. Retain recovered-function provenance, patch, complete source/test hashes and commands. Never label that a full historical checkout, and never count compilation or typed-admission failure as RED.
