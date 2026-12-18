"""Independent V1 retained-series stress check for the proposed f<=1 domain."""

from __future__ import annotations

import hashlib
import json
import platform
from pathlib import Path

import numpy as np


ROOT = Path(__file__).resolve().parents[5]
RAW = ROOT / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin"
THERMAL = ROOT / (
    "docs/work-packages/20261212-native-inputs-snow-composition-001/"
    "artifacts/resolved/thermal.npz"
)
CONTROL = ROOT / (
    "docs/work-packages/20261217-native-snow-depletion-001/"
    "artifacts/may-candidate-r6/run/full-may-control-v2.json"
)
EXPECTED = {
    "raw_v1": "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7",
    "thermal_npz": "a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712",
    "may_control": "9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75",
}

H = 6.626_070_15e-34
C = 299_792_458.0
KB = 1.380_649e-23
SIGMA = 5.670_374_419_184_429_4e-8
LIMIT_W_M2 = 1e-12


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def longwave_values(value: object):
    if isinstance(value, dict):
        for key, child in value.items():
            if key == "lw_down_w_m2":
                yield float(child)
            yield from longwave_values(child)
    elif isinstance(value, list):
        for child in value:
            yield from longwave_values(child)


def main() -> None:
    identities = {
        "raw_v1": digest(RAW),
        "thermal_npz": digest(THERMAL),
        "may_control": digest(CONTROL),
    }
    if identities != EXPECTED:
        raise RuntimeError(f"input identity mismatch: {identities!r}")

    control = json.loads(CONTROL.read_text())
    actual_lw = sorted(set(longwave_values(control)))
    with np.load(THERMAL) as source:
        mass = source["mass"]
        factors = source["result"][:, 1, :, :]
        wavelength_um, weights = source["nodes"].T
    expected_mass = 7.5 + 3.5 * np.cos(np.arange(33) * np.pi / 32)
    if not np.array_equal(mass, expected_mass):
        raise RuntimeError("unexpected V1 mass nodes")
    mass_x = (mass - 7.5) / 3.5
    temp_z = np.cos(np.arange(17) * np.pi / 16)
    temp_nodes = 292.5 + 27.5 * temp_z
    wavelength_m = wavelength_um * 1e-6

    def planck(temperature_k: float) -> np.ndarray:
        exponent = H * C / (KB * temperature_k * wavelength_m)
        return 2 * np.pi * H * C**2 / (wavelength_m**5 * np.expm1(exponent)) * 1e-6

    tf = planck(273.15)

    def fit_1d(values: np.ndarray) -> np.ndarray:
        return np.polynomial.chebyshev.chebfit(mass_x, values, 32)

    def fit_2d(channel: int, offset: float) -> np.ndarray:
        node_values = np.stack(
            [
                np.sum(
                    weights[:, None]
                    * (factors[:, :, channel] - offset)
                    * (planck(temperature) - tf)[:, None],
                    axis=0,
                )
                for temperature in temp_nodes
            ],
            axis=1,
        )
        intermediate = np.stack(
            [np.polynomial.chebyshev.chebfit(temp_z, row, 16) for row in node_values]
        )
        return np.stack(
            [np.polynomial.chebyshev.chebfit(mass_x, intermediate[:, j], 32) for j in range(17)],
            axis=1,
        )

    def retained(full: np.ndarray) -> np.ndarray:
        out = np.zeros_like(full)
        out[:13, :11] = full[:13, :11]
        return out

    emission = {
        "a": fit_2d(0, 0.0),
        "b": fit_2d(1, 0.96),
        "c": fit_2d(2, 0.0),
    }
    omitted_mask = np.fromfunction(
        lambda i, j: (i > 12) | (j > 10), (33, 17), dtype=int
    )
    omitted_sums = {
        name: float(np.abs(coefficients[omitted_mask]).sum())
        for name, coefficients in emission.items()
    }

    dense_mass = np.linspace(-1.0, 1.0, 257)
    dense_temp = np.linspace(-1.0, 1.0, 129)
    mass_grid, temp_grid = np.meshgrid(dense_mass, dense_temp, indexing="ij")

    def error_2d(coefficients: np.ndarray) -> np.ndarray:
        return np.polynomial.chebyshev.chebval2d(
            mass_grid, temp_grid, coefficients - retained(coefficients)
        )

    emission_errors = {name: error_2d(value) for name, value in emission.items()}
    channel_dense_max = {
        name: float(np.abs(value).max()) for name, value in emission_errors.items()
    }

    snow_z = (np.linspace(265.0, 273.15, 129) - 292.5) / 27.5
    litter_z = (np.linspace(265.0, 320.0, 129) - 292.5) / 27.5

    def eval_error_at_z(coefficients: np.ndarray, z: np.ndarray) -> np.ndarray:
        delta = coefficients - retained(coefficients)
        return np.stack(
            [
                np.polynomial.chebyshev.chebval(
                    dense_mass,
                    [np.polynomial.chebyshev.chebval(value, row) for row in delta],
                )
                for value in z
            ],
            axis=1,
        )

    a_s = eval_error_at_z(emission["a"], snow_z)
    b_l = eval_error_at_z(emission["b"], litter_z)
    c_s = eval_error_at_z(emission["c"], snow_z)
    c_l = eval_error_at_z(emission["c"], litter_z)
    receiver_max = {"snow": 0.0, "litter": 0.0}
    boundary_omitted_max = {"a": 0.0, "b": 0.0}
    worst_lw = {"snow": None, "litter": None}
    for lw_down in actual_lw:
        sky = (lw_down / SIGMA) ** 0.25
        sky_delta = planck(sky) - tf
        boundary_a = fit_1d(
            np.sum(weights[:, None] * factors[:, :, 0] * sky_delta[:, None], axis=0)
        )
        boundary_b = fit_1d(
            np.sum(
                weights[:, None] * (factors[:, :, 1] - 0.96) * sky_delta[:, None],
                axis=0,
            )
        )
        boundary_omitted_max["a"] = max(
            boundary_omitted_max["a"], float(np.abs(boundary_a[21:]).sum())
        )
        boundary_omitted_max["b"] = max(
            boundary_omitted_max["b"], float(np.abs(boundary_b[21:]).sum())
        )
        ba_error = np.polynomial.chebyshev.chebval(
            dense_mass, np.r_[np.zeros(21), boundary_a[21:]]
        )
        bb_error = np.polynomial.chebyshev.chebval(
            dense_mass, np.r_[np.zeros(21), boundary_b[21:]]
        )
        for mass_index in range(dense_mass.size):
            snow_error = np.abs(
                ba_error[mass_index]
                - a_s[mass_index, :, None]
                + c_l[mass_index, None, :]
                - c_s[mass_index, :, None]
            )
            litter_error = np.abs(
                bb_error[mass_index]
                - b_l[mass_index, None, :]
                - c_l[mass_index, None, :]
                + c_s[mass_index, :, None]
            )
            for name, candidate in (("snow", snow_error), ("litter", litter_error)):
                maximum = float(candidate.max())
                if maximum > receiver_max[name]:
                    receiver_max[name] = maximum
                    worst_lw[name] = lw_down

    coefficient_max = max([*omitted_sums.values(), *boundary_omitted_max.values()])
    report = {
        "method": "independent NumPy reconstruction of V1 full 33x17 versus retained 13x11 thermal series",
        "inputs_sha256": identities,
        "environment": {"python": platform.python_version(), "numpy": np.__version__},
        "actual_may_lw_down_w_m2": actual_lw,
        "cover_fraction": 1.0,
        "retained_absolute_limit_w_m2": LIMIT_W_M2,
        "boundary_omitted_coefficient_sum_max_abs_w_m2": boundary_omitted_max,
        "emission_omitted_coefficient_sum_abs_w_m2": omitted_sums,
        "omitted_coefficient_sum_max_abs_w_m2": coefficient_max,
        "dense_grid": {"mass": 257, "snow_temperature": 129, "litter_temperature": 129},
        "emission_channel_dense_max_abs_w_m2": channel_dense_max,
        "composed_receiver_dense_max_abs_w_m2": receiver_max,
        "composed_receiver_worst_lw_down_w_m2": worst_lw,
        "scaled_to_cover_0_04": {
            "omitted_coefficient_sum_max_abs_w_m2": 0.04 * coefficient_max,
            "composed_receiver_dense_max_abs_w_m2": {
                key: 0.04 * value for key, value in receiver_max.items()
            },
        },
        "f1_limit_pass": coefficient_max <= LIMIT_W_M2
        and max(receiver_max.values()) <= LIMIT_W_M2,
    }
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
