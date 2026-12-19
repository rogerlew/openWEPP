"""Compare independently integrated order-16/32 finite-slab receiver powers.

The wavelength quadrature nodes deliberately differ between orders. This tool
therefore never subtracts raw arrays: it integrates each capture at identical
physical mass, cover, sky and common-node-temperature inputs in W m^-2.
"""

from pathlib import Path

import numpy as np


HERE = Path(__file__).resolve().parent
LOW = HERE / "unresolved-common-node-thermal-order16-raw.npz"
HIGH = HERE / "unresolved-common-node-thermal-order32-raw.npz"
H = 6.62607015e-34
C = 299792458.0
KB = 1.380649e-23
SIGMA = 5.6703744191844294e-8
LIMIT_W_M2 = 1e-6 / 1800.0
MASS_SAMPLES = np.linspace(0.0, 1.0, 129)
PHYSICAL_SAMPLES = (
    (0.019367890952278866, 221.7, 269.7),
    (0.019367890952278866, 221.7, 273.15),
    (0.1, 221.7, 269.7),
    (0.1, 221.7, 276.0),
)


def planck(nodes: np.ndarray, temperature: float) -> np.ndarray:
    wavelength = nodes[:, 0] * 1e-6
    return 2 * np.pi * H * C * C / (
        wavelength**5 * np.expm1(H * C / (KB * wavelength * temperature))
    ) * 1e-6


def bary(points: np.ndarray, nodes: np.ndarray) -> np.ndarray:
    weights = (-1.0) ** np.arange(len(nodes))
    weights[[0, -1]] *= 0.5
    result = np.empty((len(points), len(nodes)))
    for row, point in enumerate(points):
        exact = np.flatnonzero(point == nodes)
        if len(exact):
            result[row] = 0
            result[row, exact[0]] = 1
        else:
            value = weights / (point - nodes)
            result[row] = value / value.sum()
    return result


def receiver_powers(source: np.lib.npyio.NpzFile) -> np.ndarray:
    mass, nodes, primitive = source["mass"], source["nodes"], source["primitive"]
    if primitive.shape != (len(nodes), 2, len(mass), 5) or not np.isfinite(primitive).all():
        raise ValueError("primitive shape or finiteness")
    reflection, transmission, absorption = primitive[..., 4], primitive[..., 3], primitive[..., 2]
    if not np.all((reflection >= 0) & (transmission >= 0) & (absorption >= 0)):
        raise ValueError("primitive nonnegative passivity")
    if not np.all(reflection + transmission <= 1):
        raise ValueError("primitive closure passivity")
    denominator = 1 - 0.04 * reflection
    eps_s = (1 - reflection - transmission) * (1 + 0.04 * transmission / denominator)
    eps_l = 0.96 * transmission / denominator
    interpolate = bary(MASS_SAMPLES, mass)
    result = []
    for cover, lw_down, node_temperature in PHYSICAL_SAMPLES:
        sky_temperature = (lw_down / SIGMA) ** 0.25
        spectral = nodes[:, 1] * (planck(nodes, sky_temperature) - planck(nodes, node_temperature))
        snow = interpolate @ (cover * (eps_s[:, 1, :] * spectral[:, None]).sum(axis=0))
        litter = interpolate @ (cover * (eps_l[:, 1, :] * spectral[:, None]).sum(axis=0))
        result.append(np.stack((snow, litter), axis=1))
    return np.asarray(result)


def main() -> None:
    with np.load(LOW) as low, np.load(HIGH) as high:
        if not np.array_equal(low["mass"], high["mass"]):
            raise ValueError("physical mass grid identity")
        for source in (low, high):
            for name in ("nodes", "primitive", "residuals", "metadata"):
                if name not in source:
                    raise ValueError(f"missing raw {name}")
            if np.abs(source["residuals"]).max() > 1e-8:
                raise ValueError("raw primitive residual qualification")
        delta = receiver_powers(low) - receiver_powers(high)
    maximum = float(np.abs(delta).max())
    worst = tuple(int(index) for index in np.unravel_index(np.abs(delta).argmax(), delta.shape))
    if maximum > LIMIT_W_M2:
        raise ValueError(f"receiver-power order difference {maximum} > {LIMIT_W_M2}")
    print({"maximum_receiver_power_difference_w_m2": maximum, "worst_index": worst,
           "limit_w_m2": LIMIT_W_M2, "mass_samples": len(MASS_SAMPLES),
           "physical_samples": PHYSICAL_SAMPLES}, flush=True)


if __name__ == "__main__":
    main()
