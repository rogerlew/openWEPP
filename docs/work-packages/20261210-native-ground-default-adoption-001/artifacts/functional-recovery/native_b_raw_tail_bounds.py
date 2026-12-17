"""Standalone Planck-tail bound for native-B thermal qualification; no trajectory."""
import json
from mpmath import mp

mp.dps = 80
H = mp.mpf("6.62607015e-34")
C = mp.mpf("299792458")
K = mp.mpf("1.380649e-23")
SIGMA = 2 * mp.pi**5 * K**4 / (15 * H**3 * C**2)


def tails(temp):
    coefficient = 2 * mp.pi * (K * temp) ** 4 / (H**3 * C**2)
    f = lambda x: x**3 / mp.expm1(x)
    short_x = H * C / (mp.mpf("2.5e-6") * K * temp)
    long_x = H * C / (mp.mpf("1000e-6") * K * temp)
    return mp.quad(f, [short_x, mp.inf]) * coefficient, mp.quad(f, [0, long_x]) * coefficient


def text(value):
    return mp.nstr(value, 30)


def interval(delta, fraction):
    # Pinned integrate.py::limits: snow [0,F*delta], floor columns
    # [F*(-E)*delta,F*RHO*delta], sorted for either tail sign.
    return [[text(min(0, fraction * delta)), text(max(0, fraction * delta))],
            [text(min(-mp.mpf(".96") * fraction * delta, mp.mpf(".04") * fraction * delta)),
             text(max(-mp.mpf(".96") * fraction * delta, mp.mpf(".04") * fraction * delta))]]


def main():
    temperatures = [mp.mpf(x) for x in ("250", "265", "270", "280", "300")]
    sky_213_7 = mp.root(mp.mpf("213.7") / SIGMA, 4)
    temperatures.append(sky_213_7)
    source = {text(t): tails(t) for t in temperatures}
    vectors = []
    for sky in (mp.mpf("250"), mp.mpf("300")):
        for litter in (mp.mpf("265"), mp.mpf("270"), mp.mpf("280")):
            delta = [source[text(sky)][i] - source[text(litter)][i] for i in range(2)]
            vectors.append({"sky_k": text(sky), "litter_k": text(litter), "tail_delta_w_m2": list(map(text, delta)), "f0125_bounds": [interval(d, mp.mpf(".0125")) for d in delta], "f004_bounds": [interval(d, mp.mpf(".04")) for d in delta]})
    out = {"method": "mpmath80 Planck tails copied from pinned broadband/planck.py::tails; interval signs from integrate.py::limits", "sigma": text(SIGMA), "sky_from_lw213_7_k": text(sky_213_7), "tails_w_m2": {key: list(map(text, value)) for key, value in source.items()}, "six_bilateral_vectors": vectors}
    print(json.dumps(out, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
