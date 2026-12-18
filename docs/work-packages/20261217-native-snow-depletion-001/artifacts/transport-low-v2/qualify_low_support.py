"""Author-side raw-array qualification metrics for the low-support capture.

The output intentionally retains primitive comparison metrics for independent
review; it is not an independent acceptance verdict or a production asset
assembler.
"""

import json
from pathlib import Path

import numpy as np


HERE = Path(__file__).resolve().parent
# HERE is the capture directory itself (rather than this file), so its fourth
# parent is the repository root.
REPO = HERE.parents[4]
HIGH = REPO / (
    "docs/work-packages/20261212-native-inputs-snow-composition-001/"
    "artifacts/resolved/thermal.npz"
)
LOW = HERE / "thermal-low-v2.npz"
LOW8 = HERE / "thermal-low-v2-order8.npz"
SOLAR = HERE / "solar-low-v2.npy"
SOLAR_ACTUAL_MAY = HERE / "solar-low-v3-actual-may.npz"

H = 6.626_070_15e-34
C = 299_792_458.0
KB = 1.380_649e-23


def planck(wavelength_m: np.ndarray, temperature_k: float) -> np.ndarray:
    return 2 * np.pi * H * C**2 / (
        wavelength_m**5 * np.expm1(H * C / (KB * temperature_k * wavelength_m))
    ) * 1e-6


def projected(data: np.lib.npyio.NpzFile, temperature_k: float) -> np.ndarray:
    wavelength_um, weights = data["nodes"].T
    wavelength_m = wavelength_um * 1e-6
    # Same physical spectral difference used by the retained raw-table reducer;
    # the envelope cover fraction is the source capture's fixed geometry.
    spectral = 0.04 * weights * (planck(wavelength_m, temperature_k) - planck(wavelength_m, 273.15))
    factors = data["result"].copy()
    factors[:, :, :, 1] -= 0.96
    return np.tensordot(spectral, factors, axes=1)


def solar_series_metrics(values: np.ndarray) -> tuple[float, float]:
    """Return max omitted-tail and 33/17-node refinement for raw solar paths."""
    x = np.cos(np.arange(33) * np.pi / 32)
    dense = np.linspace(-1.0, 1.0, 257)
    tail = 0.0
    refinement = 0.0
    for direction in range(2):
        for band in range(5):
            for component in range(2):  # snow absorption and floor change
                full = np.polynomial.chebyshev.chebfit(x, values[:, direction, band, component], 32)
                coarse = np.polynomial.chebyshev.chebfit(
                    x[::2], values[::2, direction, band, component], 16
                )
                tail = max(tail, float(np.abs(full[21:]).sum()))
                refinement = max(
                    refinement,
                    float(
                        np.abs(
                            np.polynomial.chebyshev.chebval(dense, full)
                            - np.polynomial.chebyshev.chebval(dense, coarse)
                        ).max()
                    ),
                )
    return tail, refinement


def actual_solar_series_metrics(values: np.ndarray) -> tuple[float, float]:
    """Max mass-series bounds across every captured actual-May mu and cover."""
    x = np.cos(np.arange(33) * np.pi / 32)
    dense = np.linspace(-1.0, 1.0, 257)
    tail = 0.0
    refinement = 0.0
    for mu in range(values.shape[1]):
        for cover in range(values.shape[2]):
            for band in range(5):
                for component in range(2):
                    full = np.polynomial.chebyshev.chebfit(x, values[:, mu, cover, band, component], 32)
                    coarse = np.polynomial.chebyshev.chebfit(
                        x[::2], values[::2, mu, cover, band, component], 16
                    )
                    tail = max(tail, float(np.abs(full[21:]).sum()))
                    refinement = max(
                        refinement,
                        float(np.abs(
                            np.polynomial.chebyshev.chebval(dense, full)
                            - np.polynomial.chebyshev.chebval(dense, coarse)
                        ).max()),
                    )
    return tail, refinement


def main() -> None:
    with np.load(LOW) as low, np.load(LOW8) as low8, np.load(HIGH) as high:
        expected_low = 2.5 + 1.5 * np.cos(np.arange(33) * np.pi / 32)
        expected_high = 7.5 + 3.5 * np.cos(np.arange(33) * np.pi / 32)
        if not np.array_equal(low["mass"], expected_low):
            raise ValueError("low mass nodes")
        if not np.array_equal(high["mass"], expected_high):
            raise ValueError("high mass nodes")
        if not np.array_equal(low["nodes"], high["nodes"]):
            raise ValueError("high/low spectral nodes")
        if not np.array_equal(low["mass"], low8["mass"]):
            raise ValueError("low spectral-refinement mass nodes")
        arrays = [low["result"], low8["result"], high["result"]]
        if any(not np.isfinite(array).all() for array in arrays):
            raise ValueError("nonfinite primitive")
        if any(np.any((array < 0.0) | (array > 1.0)) for array in arrays):
            raise ValueError("primitive passivity")
        low_at_four = low["result"][:, :, 0, :]
        high_at_four = high["result"][:, :, 32, :]
        join = np.abs(low_at_four - high_at_four)
        wave_um, weights = low["nodes"].T
        wavelength_m = wave_um * 1e-6
        envelope = 0.04 * weights * (planck(wavelength_m, 320.0) - planck(wavelength_m, 265.0))
        angular = np.tensordot(
            envelope, np.abs(low["result"][:, 0] - low["result"][:, 1]), axes=1
        )
        direct = np.tensordot(
            envelope,
            np.abs(low["result"][:, :, :, 0] - low["result"][:, :, :, 3]),
            axes=1,
        )
        temperatures = (265.0, 273.15, 320.0)
        spectral = {
            str(temperature): float(
                np.abs(projected(low, temperature) - projected(low8, temperature)).max()
            )
            for temperature in temperatures
        }
        solar = np.load(SOLAR)
        if solar.shape != (33, 2, 5, 3) or not np.isfinite(solar).all():
            raise ValueError("low solar primitive shape")
        if np.any(solar[..., [0, 2]] < 0.0):
            raise ValueError("low solar primitive passivity")
        albedos = np.asarray([0.10, 0.18, 0.18, 0.18, 0.18])
        solar_closure = float(np.abs(solar.sum(axis=-1) - albedos).max())
        if solar_closure > 1e-12:
            raise ValueError("low solar primitive closure")
        solar_tail, solar_refinement = solar_series_metrics(solar)
        with np.load(SOLAR_ACTUAL_MAY) as actual_solar:
            actual_values = actual_solar["result"]
            actual_mu = actual_solar["direct_mu"]
            actual_covers = actual_solar["covers"]
        if actual_values.shape != (33, len(actual_mu), len(actual_covers), 5, 3):
            raise ValueError("actual-May solar primitive shape")
        actual_tail, actual_refinement = actual_solar_series_metrics(actual_values)
        report = {
            "method": "author-side primitive raw-array checks; independent review remains required",
            "low_mass_range_kg_m2": [float(low["mass"].min()), float(low["mass"].max())],
            "high_mass_range_kg_m2": [float(high["mass"].min()), float(high["mass"].max())],
            "low_shape": list(low["result"].shape),
            "low8_shape": list(low8["result"].shape),
            "high_shape": list(high["result"].shape),
            "low_primitive_min": float(low["result"].min()),
            "low_primitive_max": float(low["result"].max()),
            "join_at_4_max_abs": float(join.max()),
            "angular_envelope_max_abs": float(angular.max()),
            "direct_face_envelope_max_abs": float(direct.max()),
            "spectral_order16_minus_order8_max_abs": spectral,
            "solar_primitive_shape": list(solar.shape),
            "solar_boundary_closure_max_abs": solar_closure,
            "solar_series_omitted_coeff_sum_max_abs": solar_tail,
            "solar_series_order32_minus_order16_max_abs": solar_refinement,
            "actual_may_direct_mu_min": float(actual_mu.min()),
            "actual_may_direct_mu_max": float(actual_mu.max()),
            "actual_may_solar_series_omitted_coeff_sum_max_abs": actual_tail,
            "actual_may_solar_series_order32_minus_order16_max_abs": actual_refinement,
        }
    (HERE / "qualification.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
