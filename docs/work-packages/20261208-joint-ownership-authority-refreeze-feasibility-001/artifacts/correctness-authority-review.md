# Independent correctness/authority review — joint native core checkpoint

Reviewer: `/root/joint_correctness` (correctness/authority); independent of the
scientific adviser and canonical author. Review base:
`e683bea450a268e48f74c139f8aaf021dbb438bd`. Snapshot reviewed 2026-12-08:
SC-VEGETATION v6 `5d1c626c...bee8`, SC-LANDSURFACEENERGY v3
`4cb83239...150`, SC-SNOWENERGY v14 `73498b53...2a0`, SC-SNOWFREEZE
v139 `ba8095dd...763`, WATBAL v189 `f7bb1bca...0b5`, plus the current
RESIDUE/EVAP/SED amendments and two changed authority tests.

Evidence class: **Static + Ran**. Static inspection covered the actual diff,
canonical dependencies, retained primary papers and package evidence. Ran
evidence consists of independent, read-only numerical calculations described
below. The author-reported focused 20-test result was inspected as supplied; I
did not count it as reviewer-run evidence. No production source is changed by
this review.

## Findings

### HIGH — no constitutive soil/frost or hydrologic energy receiver exists

SC-LANDSURFACEENERGY lines 397-404 defines an equal/opposite conductive scalar
and names soil/frost the thermal/phase mutator. SC-SNOWFREEZE lines 3982-3988
only says that owner supplies `T1,k1,dz1`, accepts the scalar and “retains its
own thermal/frost law.” Neither amendment defines the receiving control-volume
state, its material enthalpy relative to the selected ice-at-`Tf` reference,
the update from `G*dt`, the resulting phase/temperature map, or the coupled
trial equation that returns the next `T1`. Existing SC-SOIL does not supply
that missing thermal state/law, and the retained frost/front authority is not
mapped to this new energy control volume. Equal/opposite scalar bookkeeping is
therefore insufficient to establish physical closure or an implementable
receiver.

The same gap is exposed by advected litter water. SC-LANDSURFACEENERGY lines
414-417 and SC-WATBAL lines 720-733 pass `F*h_l(T_l)` to a hydrology owner that
has no admitted material-energy state. Under the selected convention,
`h_l(Tf)=Lf=333600 J kg^-1`; a 1 kg m^-2 liquid receipt at `Tf` is therefore
333600 J m^-2. Treating that total enthalpy as an ordinary heat increment
creates spurious fusion-reference heating, while discarding it violates the
named material-energy ledger. Closure requires a canonical receiver state on
the same material reference (or an explicit, mass-balanced reference
transformation) and exact update/phase equations. Receipt labels and a caloric
ID do not provide that constitutive law.

### HIGH — native precipitation enthalpy has no canonical producer law

SC-SNOWENERGY lines 1099-1104 says native precipitation operands carry their
“actual receipt enthalpy,” but the reviewed contracts do not define who
produces that enthalpy, the rain/snow phase and temperature used, its caloric
model ID/reference, or the equations mapping a precipitation amount to `H`.
SC-VEGETATION lines 936-940 consumes `P_snow` and routes intercepted material,
but likewise gives no precipitation receipt construction. A downstream rule
that forbids recalculation cannot replace the missing upstream constitutive
law. This blocks a complete snow/canopy energy balance and must be closed with
explicit producer equations, domains, lineage and receiver mappings.

### HIGH — mixed-phase capacity overflow is internally contradictory

SC-LANDSURFACEENERGY lines 414-417 first defines total excess
`D=max(W+I-B,0)`, says liquid drains first and remaining solid is sent to the
ground-solid owner, then states that hydrology partitions liquid `D` as
`D=F_inf+F_runoff`. WATBAL v189 instead introduces `D_l`, confirming that the
same `D` cannot denote both total and liquid excess. The authority does not
define `D_l=min(W,D)`, `D_i=D-D_l`, the exact committed residual state, or the
separate `D_l*h_l(T_l)` and `D_i*h_i(T_l)` debits/receipts. An all-ice
over-capacity state demonstrates the contradiction: total `D>0` while liquid
`D_l=0`. The current text can route solid mass into infiltration or lose/
duplicate phase enthalpy. Exact phase split, transaction chronology and
independent mass/enthalpy closure are required.

### HIGH — dry store-empty dew/frost onset is silently omitted

SC-VEGETATION lines 954-985 gives dry stems zero latent flux and creates wet
phase fluxes only when a wet node exists; lines 882-889 reject `D<=0` only for
the dry-leaf Medlyn domain. A store-empty canopy can nevertheless solve a dry
stem/leaf temperature for which `qcan > qsat(Tsurface)`. In that state the
specified equations silently retain zero condensation/deposition instead of
creating liquid/ice or returning a typed unsupported error. This is outside
the admitted creation mechanics and must fail before/within every affected
trial, phase-specifically, unless a canonical dry-surface dew/frost nucleation
and new-store event law is admitted.

### MEDIUM — the executable input and equation surface is incomplete

SC-VEGETATION lines 930-939 and 976-980 newly consume `p_snow`,
`alpha_snow`, `u_above` and `z0g`; lines 899-928 consume ground SW/LW
boundary properties and temperatures. These are not reconciled into the
contract's exhaustive caller-required consumed-field inventory at lines
710-735, with exact units, domains, source/owner and missing-value behavior.
In particular, no canonical bound for `alpha_snow` appears. Murphy--Koop
Eq. 7/10 is cited at lines 968-974, but its coefficients and executable
formulae are not transcribed despite the amendment saying its displayed
equations, rather than package evidence, are canonical. The model is not
independently implementable from authority as written.

### MEDIUM — guard/error taxonomy and supersession records conflict

The existing guard table at SC-VEGETATION lines 519-543 assigns `VEG-E-064`
to nested-solve nonconvergence and `VEG-E-065` to missing C/N/configuration
state. Revision 6 reuses `VEG-E-064` for invalid pressure/saturation (lines
968-974) and `VEG-E-065` for a missing erosion mapping (lines 1010-1015), while
new `VEG-E-066..070` are not defined in that guard table. These are distinct
failure discriminants and must not alias one error code.

The binding/supersession surface is also stale: GAP-VEGETATION-005 still says
canopy-snow constitutive authority is absent (line 1045); the v6 Binding
Exposure Index has no v6 row (lines 1027-1036); GAP-LANDSURFACEENERGY-005 and
the “first safe” slice still require rejecting terminal/snow handoffs (lines
456-464) despite revision 3 claiming bounded authority. These conflicts make
the actual admitted domain indeterminate. Reconcile them without weakening
the remaining implementation/default/cutover holds.

### MEDIUM — wet-state solve wording contradicts the dynamic selection

SC-VEGETATION lines 954-966 correctly makes `Twet` a derived prognostic-store
temperature, not a quasi-steady Newton unknown. Lines 989-992 then say the
coupled trial “solves ... dry/wet nodes ... in one coupled system.” This can be
read to reinstate the rejected algebraic wet-temperature residual. The trial
definition must say explicitly which wet fluxes are evaluated from the
immutable derived `Twet`, which algebraic nodes are Newton unknowns, and when
`M,H` advance/reinversion occurs.

## Independent mathematical reconstruction

The following checks passed and support, but do not cure, the blockers above:

- 1001 canopy caloric branch/round-trip cases: maximum reconstructed
  mass/enthalpy absolute residual `4.6566e-10`; both `H=0` and `H=Lf*M`
  boundaries are continuous.
- 1001 litter caloric cases including `Cdry`: maximum residual
  `6.94e-18`.
- Unequal-stratum global sunlit path (`K=.6`, upper PAI 2 with leaf fraction
  1/2, lower leaf PAI 1): upper/lower global sunlit areas
  `0.5823381567/0.2264922062`; the prohibited lower-stratum restart gives
  `0.7519806065`.
- Independent RK4/shooting solution of a non-isothermal longwave BVP:
  integrated component receipt `-77.56225678065405 W m^-2`, boundary flux
  difference `-77.56225678065039 W m^-2`, residual `-3.67e-12 W m^-2`.
  The isothermal blackbody derivative is exactly zero at arithmetic precision.
- A common constant enthalpy-reference shift cancels exactly from the moist-air
  closure when `sum(E_j)=E_atm`.
- Litter/soil sign case (`Tl=278 K`, `T1=273 K`, `dt=60 s`) gives
  `G_l_to_soil=13.125 W m^-2` and equal/opposite internal sum `0 J m^-2`.

Primary-source inspection confirmed the Napoly litter capacity, conductivity,
humidity-factor and tipping-bucket forms, Boone canopy snow-cover fraction,
Essery interception/unloading equations and constants, Murphy--Koop phase
saturation equations, and Schoetter caloric constants. The contract's hybrid
selection must still state all executable parameters and ownership explicitly;
source custody does not fill omitted authority.

## Residual risk and missing tests

The changed Rust tests are predominantly contract-string/version checks. They
do not numerically reject local sunlit-path restart, per-stratum pseudo-ground,
wrong longwave signs, caloric branch/reference aliases, dry dew/frost omission,
mixed-phase overflow aliasing, or a soil receiver that treats `Lf*m` as heat.
Before acceptance, add contract-derived reference calculations and poison
vectors for those cases, plus native precipitation phase/enthalpy production
and receiver-side soil/frost/infiltration energy closure. Full profile,
BEI/guard-map and registry reconciliation remains required. No runtime or
serialization behavior changed in this checkpoint, so runtime regression
evidence cannot compensate for missing canonical science.

## Verdict

**BLOCKED.** The caloric, global-radiation, litter-conduction sign and common-air
reference mathematics reviewed above are internally supportable. The package
cannot claim complete joint ownership/constitutive authority until the four
high-severity gaps and the implementability/taxonomy conflicts are corrected
and independently rechecked. No material-speed-win claim is made or implied;
the already accepted v3 cost experiment remains a bounded negative result.

## Same-reviewer final-HOLD fix verification

Reviewer: `/root/joint_correctness`, same independent correctness reviewer.
Evidence class: **Static + Ran**. Review base remains
`e683bea450a268e48f74c139f8aaf021dbb438bd`. This verification accepts only
the supported corrections below; it does not accept the unselected continuous
zero-ground-snow model, grant A0, or complete joint authority.

### Findings

#### HIGH — continuous zero-ground-snow physics remains unresolved, truthfully HOLD

The final draft does not define a physical snow-surface opportunity when snow
mass is absent. The adviser withdrew the source-first, binary-full-cover
proposal after the independent refinement poison showed nonconvergent support
topology. The canonical text now consistently prohibits source-first ordering,
epsilon mass, full-cover clipping and terminal phase projection and identifies
the missing fractional-cover/thin-snow thermal selection at
`SC-VEGETATION-001.md:1038,1078`,
`SC-LANDSURFACEENERGY-001.md:368-375,446-453,488-490`,
`SC-SNOWENERGY-001.md:1068-1076,1141-1142,1159-1161,1192`, and
`SC-SNOWFREEZE-001.md:3994-4003,4024-4026`. This is no longer a hidden or
misstated candidate: it is an explicit `AUTHORITY_MISSING` / `NON_PROMOTABLE`
blocker. No native implementation or activation may follow this package.

No additional material scientific misstatement remains in the supported
final-HOLD subset reviewed below.

### Accepted finding fixes and bounded corrections

- The missing soil/frost receiver is corrected by `SC-SOIL-001` v31: one
  hydrology grid owns mass, one native enthalpy state owns phase/temperature,
  the Niu--Yang inversion is monotone and bracketed, liquid movement carries
  upwind material enthalpy, old-front mutation is excluded, conductivity and
  both litter/soil CFL bounds are explicit, and fixed-grid `Sr>1` fails closed.
- The missing precipitation producer is corrected by `SC-CLIMATE-001` v24:
  phase temperature, mass, enthalpy, density, reference and lineage are sealed
  at the producer. The producer's broader `[250,Tf] K` snow domain is not a
  promise that every receiver accepts it; the snow adapter enforces the actual
  `2100/2106` intersection and rejects rather than normalizes unsupported
  receipts.
- Mixed-phase overflow now has exact `D_total`, `D_l=min(W,D_total)` and
  `D_i=D_total-D_l` ownership, with hydrology partitioning liquid only and
  solid routed to the snow/frost owner with actual enthalpy.
- Store-empty dry-leaf/stem condensation is now a typed unsupported dew/frost
  onset, not silent zero latent flux. The native input map, full Murphy--Koop
  equations, unique guard codes, BEI/gap records and dynamic-wet versus
  algebraic-dry wording are reconciled.
- Supported discrete snow receipt guards are explicit: initialization requires
  a genuine timestamped positive-mass packet; `H/m` is validated on the
  receiver/source-domain intersection; zero-mass negative enthalpy rejects;
  zero-mass zero enthalpy has no temperature; positive zero-mass energy is a
  separate thermal receiver; simultaneous geometry is additive volume; and
  continuous snowfall/unload is not silently lumped into a discrete creation.
- The initially omitted division domain was found in this verification and
  corrected in both owning contracts. `h_i=-Qcc_active/Mice_active` is now
  evaluated only for `Mice_active>0`; zero active ice has no ice temperature or
  vapor branch and positive active cold content is invalid. The joint test
  asserts both owners independently. The reviewer's first post-fix test run
  exposed a line-wrap/case-sensitive assertion; the test was narrowed to
  normalized prose for the complete guard phrase, and the same reviewer
  verified the correction.
- Canopy unloading uses the supported unload-only exponential
  `I=I0 exp(-kh)` and `I0[-expm1(-kh)]`; the former `min(I0,kI0h)` clip is
  forbidden, while actual exhaustion caused by other coupled losses is an
  event. Terminal snow material/unallocated energy, sublimation material versus
  thermal terms, rain-at-freezing, and native precipitation credit remain
  exactly-once operations.

### Reviewed identities

Final reviewed SHA-256 identities are:

- `SC-VEGETATION-001` `5cf75fa988439d24954858daf714e4c9bb57b22c0d2c1c5d560bbcfafb3351a0`
- `SC-LANDSURFACEENERGY-001` `c7203506c060a9b4df7df2b7cd2ed4539e0965bacbe1ef81cbff811540f288bd`
- `SC-SNOWENERGY-001` `dc8e17fdc9be146ca6a2b5aa614ab7485a03a5271a97766aec565282d64eedc5`
- `SC-SNOWFREEZE-001` `7f1d40324d46eaec235ef25a3ab5bbc7d6709391c7dd6c17765919a173627f20`
- `SC-SOIL-001` `e3d1c117f525ac4da28d2a175e5b8d4f15e76ad5e4f4824b7ce8aedbcd02a355`
- `SC-CLIMATE-001` `78d9f33a602b777d71527621c45022d0ded63d2693c243393e64a2a72263eacc`
- `SC-WATBAL-001` `9336649bb8f0d7bc4df8a869c4819632a68f906de6402e47ad73fbbd3041eb71`
- `SC-SUBHYD-001` `9716189531586dd6392347ef271cb6cef948da764b1f78286f7bb1c402b95784`
- `SC-EVAP-001` `ae494e1d3d3e0548e4fc84843a6582dfef81d0b493a334eec17eb26412386f91`
- `SC-RESIDUE-001` `ec203222ff08f1f81e773835d69d97dd43fe8b7c70b6f468656e1afe9151960b`
- `SC-SED-001` `f35a57001a893df67bcf7614600d927b76ec978f47259c00a6966b38953ad76b`
- registry `3216da29f760a2b404ca1fd34b00d66a8c5c6c9252dde329614836af527e5d60`
- joint test `ca912055621c57ac777d3ed7c133ed6a870adb9b90137bca036b928291fb4e54`

### Ran evidence

- Both reviewer reconstructions and the zero-store chronology script reproduced
  their retained JSON byte-for-byte. Result SHA-256 values were respectively
  `4d16ce...c2d0`, `47f2b8...e2a0a`, and `868c47...4fe`.
- The nine-binary focused command passed **54/54** tests after the final guard
  correction. A direct joint-plus-LSE rerun passed **8/8**.
- Scoped SC unit compliance passed all eleven affected contracts; after the
  last LSE/snow edits, the three changed contracts were rerun and passed.

These tests are contract guards and retained reconstruction execution, not a
production implementation or empirical validation claim. The independent
receiver calculations still demonstrate the one-kilogram liquid-at-`Tf`
reference case, monotone phase inversion, conductivity/CFL, precipitation and
vapor accounting, while the zero-store refinement remains the decisive poison
against the withdrawn model.

### Residual risk and verdict

No runtime physics was implemented. Full-profile/runtime admission cannot cure
the explicitly missing zero-snow constitutive model, and green string/profile
checks must not be reported as A0 closure. The new fractional-cover and
unresolved-snow/upper-ground thermal model requires a later canonical selection,
complete litter mapping, independent reconstruction and independent review.

**Final correctness disposition: HOLD / no A0 / joint authority incomplete.**
The original four high findings and three medium findings are fixed for the
bounded supported subset, and those fixes are accepted. The continuous
zero-ground-snow authority gap remains a blocking, truthfully declared model-
selection dependency. The v3 cost verdict is unchanged: the diagnostic
payload-elision candidate is fully recoverable and behavior-equivalent but
establishes no material speed win and is not adopted.
