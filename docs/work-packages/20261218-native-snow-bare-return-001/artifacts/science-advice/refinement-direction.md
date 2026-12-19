# Bounded response-grid direction

Static: principal transcription of /root/thin_snow_direction's 2026-12-18
advisory message. This is design direction, not independent acceptance review.
The adviser reported a read-only numerical reconstruction but did not retain
an exact invocation/raw output artifact; the numbers below are reported and
must not replace qualified response evidence.

Reported order-32 input NPZ SHA-256:
`b979b0caf2744c58ba74f8db2635e4f3f80c05e70bc2f7930a904e6cfa686808`.
At f=.1 and LW221.7, 33-versus-17 linear-mass refinement differences:
snow .00686917120858 W/m²; floor .00740481266241 W/m². At 320 K emission:
snow .0202373526112 W/m²; floor .0214960216249 W/m². Worst mass near .020 kg/m².
Temperature-only 17-versus-9 difference reportedly 5.49e-12 W/m².
The production preparation's exact typed failure is `Domain("thermal refinement")`.

Proposed single V3 replacement: fresh transport at 65 Chebyshev mass nodes
in eta = 2 sqrt(m / (1 kg/m²)) - 1, retaining 17 temperature nodes.
Use the nested 33 x 9 comparison and the existing independent frozen77-mass
transport capture, excluded from fitting. SC-NATIVEGROUND r22 supplies the
square-root-coordinate precedent. This is a candidate to test, not a claim
that it passes. Retain receiver/component refinement1e-4 W/m² at fmax=.1,
angular, spectral, face-absorption, passivity and omitted-spectrum predicates.
No cancellation, interpolation of old nodes into nominal new evidence,
V1/V2 mutation, fallback, clipping, extrapolation or tolerance relaxation.

Principal has requested independent correctness review of the bounded method
and canonical amendment. Actual transport generation and deployed-fit
qualification remain required before production admission.
