# R17 cold-state stability review

**Disposition: HOLD qualification.** This review does not authorize a production, event-localizer, or tolerance change.

## Findings

### High — the canonical cold all-ice support has no bound for atmospheric thermal damping

Static: `SC-NATIVEGROUND-001.md:195-196` bounds an Euler piece only by incident conductive coupling, `h <= 0.5 min(Cdry_a/sum_incident K_ab)`. Production implements that conductive-only limit in `crates/openwepp-hillslope-orchestrator/src/native_ground.rs:3815-3843`, and the executed R17 reference implements the same canonical field map. The revision-45 sensible/radiative bound at `SC-NATIVEGROUND-001.md:330-340` is expressly limited to the certified warm, all-liquid, fixed-mass branch and makes no claim for phase change. Clock 55 is instead snow-free, all ice (`W=0`, `I=B=0.16338477017481454 kg m^-2`), zero vapor, and has no event.

Ran: read-only reconstruction from the retained clock-55 states and forcing gives effective cold litter capacity
`C = H/(T-Tf) = 2944.18832599 J m^-2 K^-1`. With `u*=0.2840969072 m s^-1`, `rho=1.0437795172 kg m^-3`, `g=0.08255897337 m s^-1`, the neutral sensible derivative is `rho*g*cp=86.5732097842 W m^-2 K^-1`; the longwave derivative at `Tf` is `4*0.96*sigma*Tf^3=4.4375838831 W m^-2 K^-1`. Even before top conduction, explicit Euler's absolute-stability ceiling is therefore approximately
`2C/(86.5732+4.43758)=64.70 s`; the 0.5-style monotonic bound analogous to the adopted warm support is approximately `16.17 s`. R17 accepted clock 55 in five pieces over 1800 s, so at least one accepted piece necessarily exceeds 64.70 s.

The retained independent arms agree through clock 54, then the seed is amplified at the event-free clock 55:

- litter `H`: `-4.3542059e-10 J m^-2` at clock 54 to `-6.3551220e-5 J m^-2` at clock 55 (about `145,954x`);
- top-soil `H`: `1.4901161e-8 J m^-2` at clock 54 to `2.0386651e-6 J m^-2` at clock 55 (about `136.8x`).

This is contract/source parity exposing a missing scientific support domain, not evidence that either implementation should be calibrated to the other. A subsequent authority package must define a bounded cold/frozen, zero-vapor thermal support (including applicability, positive-capacity proof, phase-boundary routing, typed support response, and coarse/both-fine/localization replay obligations), implement the same authority independently in production and the reference, and rerun both contact-seed arms plus production comparison. That expansion is outside this package's remaining authorized ceiling.

### Medium — the event localizer is not the first discrepancy and must not be changed from this evidence

Static: production `localize_boundary_with_trace` at `native_ground.rs:5200-5363` commits the actual adjacent-phase high endpoint after a bracket of at most `1e-6 s`; the executed reference uses the same policy. Neither path projects enthalpy onto an exact root.

Ran: both R17 arms report exactly the same clock-54 event times (`39.390582762853576 s` warm-to-plateau and `1278.541765714638 s` liquid-to-ice), and their clock-54 endpoint passes the strict comparison. Clock 55 has no event. The clock-56 event-time delta (`1.0759539677e-6 s`) is downstream of the already divergent clock-55 start. Changing the event bracket, root projection, or comparison tolerance would therefore address a symptom and is not authorized.

### Medium — executed-source custody is now exact; the post-run edit remains unexecuted

Ran: the exact executed R17 source was recovered byte-for-byte as `wet-bare-r17-executed-recovered.source.py`, SHA-256 `6c771070f27e13f7163e82cfb5e38e5e08fd71255fedb949097b4184e02bc9f6` (4201 bytes). It matches `wet-bare-r17.before.sha256` and the restored `independent-audit/wet-bare-r17-canonical-lte.source.py`. The separately retained post-run variant is SHA-256 `afdefd5a2771b658e0a88f103acd574351b8c761af27d20d2935058b2dad9155`; it was not the source that generated the retained results and must not be cited as executed evidence.

## Residual risk and missing evidence

The R17 arms exited successfully but their strict comparison correctly remains FAIL. Retained stdout hashes are arm10 `1f39dae2361905acd6c6243f754d92bca0b7685d8299b35e91d6578155dcc066`, arm3 `ef424ca6c3309adf74b7099a562a9e87c114453fe8305a0bd5d28eb16c1806d0`, and comparison `0daec0da1fd6e703111ca361bbceaf84a519e13a6cda15cc262150c8f1311916`. No new trajectory was run in this review. The arithmetic above is diagnostic evidence of an uncovered support regime; it is not itself replacement science authority.

The present package cannot claim independent bare-continuation qualification. No production physics change, localizer change, or tolerance relaxation is justified by R17. Qualification requires the separately authorized cold/frozen support work and fresh independently propagated evidence.
