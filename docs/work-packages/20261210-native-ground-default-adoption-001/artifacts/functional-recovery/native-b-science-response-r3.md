# Original adviser response

Source: `/root/native_b_science_direction`, final response received 2026-12-16.
The response text is retained below; Markdown table separators and hard-break whitespace are normalized. It is design advice, not independent acceptance.
The subsequent bilateral-domain correction follows after the original response.

**Static:** Inspected the r2 diff against `bdb97a2ff`, both review rounds, `capture.py`, optical reference implementations, snow-cover API, and native receipt/sink sources. **Ran:** read-only decoding of the retained NPZ/NetCDF arrays and hashing of a proposed binary encoding. No writes, builds or trajectory runs. This is proposed design authority, not independent acceptance.

The following replaces the erroneous r2 definitions. The frozen 24-hour control remains unchanged.

**1. Immutable raw basis**

Use one engine-owned binary asset with this exact preimage, concatenated without padding:

| Order | Encoding |
|---|---|
| 1 | ASCII `OPENWEPP_COLD_RAW_BASIS_V1` followed by one zero byte |
| 2 | 33 little-endian binary64 mass nodes |
| 3 | `[4336][2]` little-endian binary64 wavelength/weight pairs, row-major |
| 4 | `[4336][2][33][4]` little-endian binary64 thermal factors, row-major |
| 5 | `[2][5][3]` little-endian binary64 solar properties: direct then diffuse; bands 1–5; extinction, single-scattering albedo, asymmetry |
| 6 | `[2][4]` little-endian binary64 **unnormalized** NIR weights: direct then diffuse, bands 2–5 |

**Verified encoded length:** `9227603` bytes.
**Verified SHA-256:** `183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`.

The digest is external metadata, excluded from its preimage. Encoding preserves source binary64 values, including the stored mass nodes; it does not regenerate their bits using platform cosine.

Source bindings:

- `artifacts/resolved/thermal.npz`: SHA-256 `a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712`.
- `inputs/snicar/snicar_optics_5bnd_c090915.nc`: SHA-256 `a17f1b42616ce0b5c0534ccc0f92c33f0020db574bcc2888d326c7da6b69c305`.
- Retained `SnowSnicarMod.F90`: SHA-256 `b88800d933c158ee4416d397ead0c067dbb20c5bfab28ca835c73848a9836a7a`.

The thermal arrays are exactly the NPZ member payloads `mass.npy`, `nodes.npy`, `result.npy`, excluding NPY headers. All have dtype `<f8`, C ordering.

- Mass node \(j\): \(7.5+3.5\cos(j\pi/32)\), \(j=0,\ldots,32\), descending from 11 to 4 **kg m⁻² covered area**.
- `nodes[:,0]`: wavelength in **micrometres**; `nodes[:,1]`: integration weight in **micrometres**. These are Gauss quadrature samples spanning the prescribed 2.5–1000 µm integration intervals, not band endpoints.
- Thermal axis 1: angular refinement levels \(N\), \(2N\), where `resolved_transport.solve` uses \(N=\max(64,\mathrm{degree}/2+2)\) for each wavelength.
- Thermal channels, from `capture.py`, are dimensionless:
  \[
  a=(1-T-R)(1+0.04T/d),\quad b=0.96T/d,\quad
  c=0.96(1-T-R)/d,\quad a_{\rm integral}=A_{\rm integral}(1+0.04T/d),
  \quad d=1-0.04R.
  \]
  Here \(R,T\) are the face solutions; the fourth channel independently checks absorption. **None is a solar direct/diffuse channel.**

Solar extraction is exactly `dry_bands.optics`: variables `ext_cff_mss_ice_{drc,dfs}`, `ss_alb_ice_{drc,dfs}`, `asm_prm_ice_{drc,dfs}`, dimensions `(wvl,radius_um)=(5,1471)`, radius index **70**. Extinction units are m² kg⁻¹; the others are dimensionless.

NIR weights before normalization:

```text
direct:  .49352158521175 .18099494230665 .12094898498813 .20453448749347
diffuse: .58581507618433 .20156903770812 .10917889346386 .10343699264369
```

Normalize each four-element vector by its own sum. VIS uses band 1 alone. Floor albedos are `[.10,.10,.18,.18]` in VIS-direct, VIS-diffuse, NIR-direct, NIR-diffuse order; emissivity is `.96`.

The ordinary input references this installed basis; it cannot supply replacement coefficients. `solar.npy`, `BOUNDARY`, `NIGHT_SKY`, `SUNRISE`, and `DAYLIGHT` are regression evidence, not admitted raw inputs.

**2. Solar support and numerical preparation**

Preserve the existing NOAA geometry and quadrature from `sunrise/optics.py` and `dry_boundary.direction`. Replace their hard-coded calendar/site constants with the explicitly supplied UTC calendar and site operands; retain the equations. Epochs and date must agree.

For each hour, sample at \(t_i=t_0+(i+1/2)/16\) seconds, \(i=0,\ldots,57599\). Evaluate \(u_i=\sin(\mathrm{elevation}(t_i))\). Only positive samples enter:

\[
\mu_{\rm eff}=\frac{\sum_{u_i>0}u_i^2}{\sum_{u_i>0}u_i}.
\]

Repeat at 4 samples/s and require absolute difference ≤`1e-8`. Use the **hourly** effective cosine for its illuminated clocks, matching the existing sunrise/daylight prescription.

For each of the two 1800-second clocks, determine whether it has positive sampled daylight. Let \(n\) be the number of illuminated clocks:

- `n=2`: each clock retains each original hourly group mean.
- `n=1`: dark clock receives zero; illuminated clock receives twice each original group mean.
- `n=0`: require all four hourly SW groups zero; no beam cosine is evaluated.
- Require each group’s two clock energies to reproduce its original hourly energy. No group redistribution.

This is an explicit clock-mean prescription, not an assertion of sub-clock irradiance. Reject disagreement between the 4/s and 16/s daylight classifications. **No midpoint-angle approximation, division of horizontal beam flux by cosine, or epsilon is used.** `boundary_response` takes horizontal beam irradiance directly.

Preparation uses the canonical delta-quadrature matrix and slab composition in `solar/slab.py::{response,join,boundary_response}`. For a concrete Rust numerical realization, I recommend adopting:

- 256-bit binary precision, round-to-nearest, for slab preparation and its checks;
- scale its matrix until infinity norm ≤1;
- compute its exponential by the fixed Taylor sum through degree 64;
- perform the existing transfer-to-boundary conversion and repeated slab doubling;
- preserve the positive-denominator, passivity, split-layer and integrated-versus-face checks;
- convert qualified nodal powers once to binary64 for the existing Chebyshev preparation/runtime.

This specifies one implementation of the existing matrix exponential, without a solver fallback. **It is a prospective numerical implementation choice requiring adoption and verification**, not an already tested Rust component. Preserve the existing high-precision reference checks; do not replace `1e-40` reference checks with binary64 checks.

For thermal projection use level 1 and retain level 0 for qualification. With spectral Planck exitance \(B_\lambda(T)\) in W m⁻² µm⁻¹, raw wavelength weights \(w_j\), \(f\) actual carried cover, and \(T_{\rm sky}=(LW/\sigma)^{1/4}\):

\[
Q_{s,LW}=f\sum_jw_j[a_j(B_{\rm sky}-B_s)+c_j(B_l-B_s)],
\]
\[
Q_{l,LW}=.96(LW-\sigma T_l^4)
 +f\sum_jw_j[(b_j-.96)(B_{\rm sky}-B_l)-c_j(B_l-B_s)].
\]

Do not restrict sky temperature to the emission-fit interval.

Retain revision-23 preparation: 33 mass extrema, 17 emission-temperature extrema spanning 265–320 K, subtraction of Planck at \(T_f\), mass/temperature Chebyshev transforms and Clenshaw evaluation. Retain mass degrees 0–20 for SW/sky and mass 0–12 × temperature 0–10 for emission. Preserve:

- alternating-node/interior refinement ≤`1e-4 W m⁻²`;
- angular refinement ≤`1e-6 W m⁻²`;
- independent absorption agreement ≤`1e-8 W m⁻²`;
- omitted coefficient absolute sum ≤`1e-12 W m⁻²` per column.

Apply qualification at the declared maximum cover `.04`; retain the separate omitted-wavelength energy bound. Failure rejects preparation—it does not trigger another approximation.

**3. Physical domain and cadence**

Occupied success requires:

- exactly one resolved dry volume;
- bulk density `100 kg m⁻³`, grain radius `100 µm`;
- \(0<f\le .04\), \(4\le S/f\le11\);
- \(H_s<0\), \(T_s=T_f+H_s/(2100S)\), \(265\le T_s<T_f\);
- dry litter: liquid=ice=0, \(265\le T_l\le320\), \(T_l\ge T_s\);
- thawed soil with zero soil ice, retaining native temperature/material/parameter guards;
- zero rain, retained snow liquid, drainage, refreeze and covered hydraulic transfers;
- qualified positive neutral wind and existing atmospheric bounds.

Thickness on the tile basis is \(S/100\); covered thickness is \(S/(100f)\). No zero-store division. Bare clocks use the existing bare owner.

Retain the canonical **1800-second source clock**, with RK4 adaptive step doubling inside it: initial proposal `1800/64`, maximum 60 seconds and soil CFL, minimum accepted support `1e-9 s`, 64 consecutive rejections, acceptance of the fine path, existing scaled discrepancy budgets. The two numerical half steps are not physical clocks. Delete all “two 900-second halves” language.

Retain gross frost/sublimation and donor-specific vapor heat. Physical vapor-sign changes use the existing localized crossing mechanism; unsupported additional crossings fail explicitly. Do not prescribe their occurrence by ordinal.

**4. Endpoint chronology and ownership**

Introduce an explicit proposal discriminator:

```text
SnowfallTiming = StartOfClock | RightEndpoint
```

The existing API remains `StartOfClock`. The ordinary cold adapter explicitly requests `RightEndpoint`, and completion must match that same timing. Add `INV-SNOWCOVER-006` / `SNOWCOVER-E-006` to the typed error list, branch table, guard map, producer/consumer obligations, tests and BEI.

For `RightEndpoint`:

1. Snapshot pre-clock material \(S_0,H_0\), cover/history and ground state.
2. Begin cover once with that **pre-clock** observation and the sealed endpoint P identity/amount. For null receipt use a unique clock-bound zero-snowfall identity and `P=0`.
3. Integrate the elapsed clock using **carried cover**, never the snowfall-updated proposal fraction.
4. Form surviving material from the integrated gross receipts.
5. At the endpoint add the supplied P and signed H exactly once. A zero-mass receipt must carry zero H and creates no snow.
6. Use the proposal’s updated fraction to validate post-deposit geometry. Complete cover once with the identical P identity/amount, actual post-deposit material, zero drainage and actual resolved frost-history receipt.
7. Atomically commit material, cover/history, cursor, retained receipts and enclosing hourly transaction.

An absent pre-clock uses `Absent,S=0`; a positive endpoint deposit can produce `ResolvedIceLiquid`. An absent-to-absent clock remains absent. Existing-snow mixing preserves mass and H; fresh material has zero age. The retained donor receipt is immutable evidence, **not additional storage**.

Static admission checks immutable inputs, receipt metadata, source integrity and chronology. It cannot check future \(S/f,T_s,T_l\). Candidate preparation checks those evolved values before every occupied solve and at the endpoint.

LSE precedence must say: **the native transaction evaluates exposed litter over \(1-f\), covered radiative exchange through the slab, shared litter storage, contact, and soil conduction exactly once.** Snow presence never suppresses the exposed fraction.

**5. Minimal closed V2 record**

Keep V1 serialization unchanged. Define V2 as the same **13 explicitly named top-level fields** already enumerated for V1, with `version:2`, plus required `cold_snow`. Reuse those exact nested V1 schemas—not unspecified `Hydraulic`, `Wb19` or receiver objects—with these V2 amendments:

- `HourlyDiagnostic.snow_contact_out_j_m2` is finite signed, rather than literal zero.
- Ground energy residual includes that signed outward contact debit; its scale includes its absolute value.
- The existing authoritative/diagnostic fields continue to describe **ground only**.
- `cold_snow.combined_residuals` describes ground plus snow.

Use:

```text
cold_snow = {
  control: "ASSUMED_FOR_EXECUTION",
  raw_basis_sha256: string,
  initial_snow: SnowState|null,
  final_snow: SnowState|null,
  initial_cover: Cover,
  final_cover: Cover,
  clocks: [Clock;48],
  snow_residuals: Residuals,
  combined_residuals: Residuals
}
```

`Residuals` is exactly the existing eight-field V1 residual/scale schema.

```text
SnowState = {
  mass_kg_m2, enthalpy_j_m2, temperature_k,
  thickness_m, density_kg_m3, age_days
}
```

All fields are finite numbers. Present state requires positive mass and the physical domain above; absence is `null`, independently at each endpoint. No donor mass appears in this state.

```text
Cover = {
  fraction, history_kg_m2, prior_drainage_kg_m2,
  shape_exponent, sigma_topo_m,
  next_clock: ClockIdentity
}
ClockIdentity = {
  tile:u64, provider:u64, ordinal:u64,
  exact_start_seconds:u64, exact_end_seconds:u64
}
```

These map directly to `SnowCoverState`, `SnowCoverSiteIdentity` and `SnowCoverClockIdentity`.

```text
Clock = {
  identity: ClockIdentity,
  request_interval_id:u64,
  thermal_interval_id:u64,
  cover_proposal_id:u64,
  pre_snow:SnowState|null, post_snow:SnowState|null,
  pre_cover:Cover, post_cover:Cover,
  endpoint_receipt:DrySnowReceipt|null,
  ground:GroundClock,
  snow:SnowFlux,
  radiation:RadiationCustody|null
}
```

`DrySnowReceipt` retains the corrected producer/model identities and the **complete existing caloric receipt provenance**, including humidity convention, conversion method/reference, source identity, support and literal Pa units. Do not use an undefined `provenance` object.

`GroundClock` has exactly:

```text
pre_state:ColumnState, post_state:ColumnState,
ledger:HourlyLedger,
top_litter_debit_j_m2, top_soil_credit_j_m2,
internal_owner_debits_j_m2:[number;n-1],
internal_receiver_credits_j_m2:[number;n-1],
soil_melt_kg_m2:[number;n], soil_freeze_kg_m2:[number;n],
snow_contact_out_j_m2
```

`ColumnState` and `HourlyLedger` are the exact V1 definitions. Clock state is thermal state; the second clock’s thermal poststate precedes the existing hourly hydraulic transaction. Retain its existing hourly edge/partition records and validate that transition before the next clock.

```text
SnowFlux = {
  frost_kg_m2, sublimation_kg_m2,
  vapor_in_j_m2, vapor_out_j_m2,
  sw_j_m2, lw_j_m2, sensible_in_j_m2,
  contact_in_j_m2
}
```

These map directly to `NativeGroundNightReport`. Frost/sublimation and directional vapor energies are nonnegative in this domain; SW/LW/sensible/contact retain their signed receiver convention. Absent clocks contain zeros.

```text
RadiationCustody = {
  raw_basis_sha256,
  latitude_deg, longitude_deg,
  utc_year:u32, utc_day_of_year:u16, hour_start_epoch_s:u64,
  daylight_clock_mask:[bool;2],
  effective_cosine:number|null,
  hourly_sw_w_m2:[number;4],
  clock_sw_w_m2:[number;4],
  lw_down_w_m2:number,
  carried_fraction:number
}
```

It is null iff pre-clock snow is absent. Its input values must equal the containing request, site, calendar, clock and pre-cover. Material properties are fixed by the raw basis/domain. The prepared outputs are the named `SnowFlux` and ground ledger radiation integrals. Independent raw-basis/time integration starts from the published prestate and compares those outputs. **No opaque response ID or digest replaces these operands.**

Reuse `DirectNativeHourlyReceiptSnapshot`, `NativeGroundReceipt`, `NativeGroundNightReport` and existing hourly hydraulic snapshots. No new hydrology writer or 48-element hourly-hydraulics fiction is needed.

**6. Exact balances and scales**

All mass/energy operands are tile-horizontal **kg m⁻² / J m⁻²**, integrated over the full physical clock. P/H are zero for null endpoint receipt.

For each snow clock:

\[
R_{s,M}=S_1-S_0-P-F+L,
\]
\[
R_{s,H}=H_1-H_0-H_P-V_{\rm in}+V_{\rm out}
-Q_{SW,s}-Q_{LW,s}-Q_{\rm sens,s}-C_s.
\]

Use the fields actually named above. There is no undefined `frost_H`.

Paired contact requires:

```text
snow.contact_in_j_m2 == ground.snow_contact_out_j_m2
```

Both use the same signed litter-to-snow orientation. The actual litter credit is its negative. Do not demand that these two identically oriented fields sum to zero.

For occupied dry litter:

\[
R_{l,H}=\Delta H_l-q_{SW,l}-q_{LW,l}
+\mathrm{sensible}_{ground}+C_s+\mathrm{top\_litter\_debit}.
\]

For soil layer \(i\), use the published signed conduction receipts:

\[
R_{i,H}=\Delta H_i+
(\text{outgoing owner debit})+
(\text{incoming receiver credit}).
\]

For layer 0 the incoming credit is `top_soil_credit`; bottom outward conduction is zero. Check each owner-debit/receiver-credit pair sums to zero. Ground mass and phase closure retain the existing ledger equations. Bare clocks retain all existing bare ledger terms.

Clock snow scales:

\[
S_{s,M}=|S_0|+|S_1|+|P|+|F|+|L|,
\]
\[
S_{s,H}=|H_0|+|H_1|+|H_P|+|V_{\rm in}|+|V_{\rm out}|
+|Q_{SW,s}|+|Q_{LW,s}|+|Q_{\rm sens,s}|+|C_s|.
\]

For every other receiver, its scale is endpoint magnitudes plus the absolute value of every independently published balance operand, before cancellation. Require absolute snow/litter/layer/clock and accumulated-prefix limits **1e-9 kg m⁻² and 1e-6 J m⁻²**.

Daily snow balances use day endpoints and summed clock fluxes. Snow liquid residual/scale are zero; snow ice residual/scale equal snow mass residual/scale. Daily combined residuals equal the independently reconstructed ground and snow residuals; combined scales add their uncancelled scales, retaining both sides of internal contact. Preserve the additional existing daily V1 relative-bound checks; they do not replace the stricter cold-prefix requirements.

**Remaining decision:** adopt the specified 256-bit slab-preparation realization or explicitly select another fully specified realization before implementation. Its Rust dependency/build cost and numerical qualification are unmeasured; I cannot call it verified execution. All other corrections above are grounded in the existing raw artifacts, equations and receipt structures. Full B—including phase/remap/refreeze/drainage/disappearance and nonzero covered hydraulics—remains unaccepted.

---

Subsequent adviser correction, original message:

Resolution: T_l>=T_s is a historical May qualification restriction, not a constitutive necessity. I carried it forward too conservatively in r3 §3; that conflicts with the adopted bilateral requirement and should be corrected. Evidence: NativeGround r23 finite-depth equations use independent Planck(T_s), Planck(T_l) on265–320K and reciprocal c(B_l−B_s); contact G=f(T_l−T_s)/positive series resistance. capture.py stores passive temperature-independent a,b,c; table.py qualifies the absolute B(320)−B(265) envelope. No material law requires T_l>=T_s. Remove that inequality (and radiation's exchange>=0 rejection) prospectively for ordinary cold support; preserve Ts265..Tf, dry litterTl265..320, mass/phase/soil guards. Require independent reverse-exchange qualification before ordinary acceptance: Tl<Ts, =, > with both sky directions; independently reconstruct raw spectral snow/floor contributions and paired signed contact, same interpolation/angular/face/omission and closure limits. No changes to frozen24h control. Sending same correction to writer.
