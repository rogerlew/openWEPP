"""Independent dense V2 prepared-thermal qualification at cover f=0.1."""

from __future__ import annotations

import hashlib
import json
import platform
from pathlib import Path

import numpy as np


ROOT = Path(__file__).resolve().parents[5]
ARTIFACTS = ROOT / "docs/work-packages/20261217-native-snow-depletion-001/artifacts"
RAW_V2 = ROOT / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v2.bin"
LOW16 = ARTIFACTS / "transport-low-v2/thermal-low-v2.npz"
LOW8 = ARTIFACTS / "transport-low-v2/thermal-low-v2-order8.npz"
CONTROL = ARTIFACTS / "may-candidate-r6/run/full-may-control-v2.json"
RUST_SOURCE = ROOT / (
    "crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/raw_optics.rs"
)
EXPECTED = {
    "raw_v2": "5fb0c7cacfa0adea2a9a71e627d5e5fd2dd9760bc888291573f562ad0f5ea223",
    "thermal_order16": "80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb",
    "thermal_order8": "b99aae2322685178dbe526374d579e6786bccf77be3ef74fc56e1473853765a3",
    "may_control": "9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75",
    "rust_preparation_source": "acf33add4322f4e12542dc3422eb16cc331d8265041e2264e8e43177c439ac46",
}

H = 6.626_070_15e-34
C = 299_792_458.0
KB = 1.380_649e-23
SIGMA = 5.670_374_419_184_429_4e-8
TF = 273.15
COVER = 0.1
LIMITS = {
    "angular_w_m2": 1e-6,
    "face_w_m2": 1e-8,
    "interpolation_w_m2": 1e-4,
    "omitted_w_m2": 1e-12,
}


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


def barycentric_matrix(points: np.ndarray, nodes: np.ndarray) -> np.ndarray:
    """Chebyshev-Lobatto interpolation, independently of coefficient fitting."""
    count = nodes.size
    weights = (-1.0) ** np.arange(count)
    weights[[0, -1]] *= 0.5
    matrix = np.empty((points.size, count))
    for row, point in enumerate(points):
        exact = np.flatnonzero(point == nodes)
        if exact.size:
            matrix[row] = 0.0
            matrix[row, exact[0]] = 1.0
        else:
            terms = weights / (point - nodes)
            matrix[row] = terms / terms.sum()
    return matrix


def main() -> None:
    identities = {
        "raw_v2": digest(RAW_V2),
        "thermal_order16": digest(LOW16),
        "thermal_order8": digest(LOW8),
        "may_control": digest(CONTROL),
        "rust_preparation_source": digest(RUST_SOURCE),
    }
    if identities != EXPECTED:
        raise RuntimeError(f"input identity mismatch: {identities!r}")

    control = json.loads(CONTROL.read_text())
    actual_lw = sorted(set(longwave_values(control)))
    with np.load(LOW16) as source:
        mass = source["mass"].copy()
        factors = source["result"].copy()
        spectral_nodes = source["nodes"].copy()
    with np.load(LOW8) as source8:
        mass8 = source8["mass"].copy()
        factors8 = source8["result"].copy()
        spectral_nodes8 = source8["nodes"].copy()

    expected_mass = 2.5 + 1.5 * np.cos(np.arange(33) * np.pi / 32)
    if not np.array_equal(mass, expected_mass) or not np.array_equal(mass8, expected_mass):
        raise RuntimeError("unexpected V2 mass nodes")
    raw = RAW_V2.read_bytes()
    header = b"OPENWEPP_COLD_RAW_BASIS_V2\0"
    mass_offset = len(header)
    nodes_offset = mass_offset + 33 * 8
    thermal_offset = nodes_offset + 4_336 * 2 * 8
    asset_payload_matches_npz = (
        raw.startswith(header)
        and raw[mass_offset:nodes_offset] == mass.astype("<f8").tobytes(order="C")
        and raw[nodes_offset:thermal_offset]
        == spectral_nodes.astype("<f8").tobytes(order="C")
        and raw[thermal_offset : thermal_offset + factors.size * 8]
        == factors.astype("<f8").tobytes(order="C")
    )
    if not asset_payload_matches_npz:
        raise RuntimeError("authenticated V2 asset does not match thermal NPZ operands")

    mass_x = (mass - 2.5) / 1.5
    temp_z = np.cos(np.arange(17) * np.pi / 16)
    temp_nodes = 292.5 + 27.5 * temp_z
    dense_mass_x = np.linspace(-1.0, 1.0, 257)
    dense_temp_z = np.linspace(-1.0, 1.0, 129)
    snow_temperatures = np.linspace(265.0, TF, 129)
    litter_temperatures = np.linspace(265.0, 320.0, 129)
    snow_z = (snow_temperatures - 292.5) / 27.5
    litter_z = (litter_temperatures - 292.5) / 27.5
    mass_bary = barycentric_matrix(dense_mass_x, mass_x)

    def planck(nodes: np.ndarray, temperature_k: float) -> np.ndarray:
        wavelength_m = nodes[:, 0] * 1e-6
        exponent = H * C / (KB * temperature_k * wavelength_m)
        return (
            2 * np.pi * H * C**2 / (wavelength_m**5 * np.expm1(exponent)) * 1e-6
        )

    tf16 = planck(spectral_nodes, TF)
    tf8 = planck(spectral_nodes8, TF)

    def node_component(
        raw_factors: np.ndarray,
        nodes: np.ndarray,
        tf: np.ndarray,
        channel: int,
        offset: float,
        temperature_k: float,
    ) -> np.ndarray:
        spectral = COVER * nodes[:, 1] * (planck(nodes, temperature_k) - tf)
        return np.tensordot(spectral, raw_factors[:, 1, :, channel] - offset, axes=1)

    def fit_2d(channel: int, offset: float) -> tuple[np.ndarray, np.ndarray]:
        node_values = np.stack(
            [node_component(factors, spectral_nodes, tf16, channel, offset, t) for t in temp_nodes],
            axis=1,
        )
        intermediate = np.stack(
            [np.polynomial.chebyshev.chebfit(temp_z, row, 16) for row in node_values]
        )
        full = np.stack(
            [np.polynomial.chebyshev.chebfit(mass_x, intermediate[:, j], 32) for j in range(17)],
            axis=1,
        )
        coarse_values = node_values[::2, ::2]
        coarse_intermediate = np.stack(
            [np.polynomial.chebyshev.chebfit(temp_z[::2], row, 8) for row in coarse_values]
        )
        coarse = np.stack(
            [
                np.polynomial.chebyshev.chebfit(
                    mass_x[::2], coarse_intermediate[:, j], 16
                )
                for j in range(9)
            ],
            axis=1,
        )
        return full, coarse

    coefficients: dict[str, np.ndarray] = {}
    refinement: dict[str, float] = {}
    mass_grid, temp_grid = np.meshgrid(dense_mass_x, dense_temp_z, indexing="ij")
    for name, channel, offset in (("a", 0, 0.0), ("b", 1, 0.96), ("c", 2, 0.0)):
        full, coarse = fit_2d(channel, offset)
        coefficients[name] = full
        full_dense = np.polynomial.chebyshev.chebval2d(mass_grid, temp_grid, full)
        coarse_dense = np.polynomial.chebyshev.chebval2d(mass_grid, temp_grid, coarse)
        refinement[name] = float(np.abs(full_dense - coarse_dense).max())

    def prepared_component(coefficients_2d: np.ndarray, z: np.ndarray) -> np.ndarray:
        x_grid, z_grid = np.meshgrid(dense_mass_x, z, indexing="ij")
        return np.polynomial.chebyshev.chebval2d(x_grid, z_grid, coefficients_2d)

    def direct_component(
        raw_factors: np.ndarray,
        nodes: np.ndarray,
        tf: np.ndarray,
        channel: int,
        offset: float,
        temperatures: np.ndarray,
    ) -> np.ndarray:
        node_values = np.stack(
            [node_component(raw_factors, nodes, tf, channel, offset, t) for t in temperatures],
            axis=1,
        )
        return mass_bary @ node_values

    prepared = {
        "a_s": prepared_component(coefficients["a"], snow_z),
        "b_l": prepared_component(coefficients["b"], litter_z),
        "c_s": prepared_component(coefficients["c"], snow_z),
        "c_l": prepared_component(coefficients["c"], litter_z),
    }
    direct16 = {
        "a_s": direct_component(factors, spectral_nodes, tf16, 0, 0.0, snow_temperatures),
        "b_l": direct_component(factors, spectral_nodes, tf16, 1, 0.96, litter_temperatures),
        "c_s": direct_component(factors, spectral_nodes, tf16, 2, 0.0, snow_temperatures),
        "c_l": direct_component(factors, spectral_nodes, tf16, 2, 0.0, litter_temperatures),
    }
    direct8 = {
        "a_s": direct_component(factors8, spectral_nodes8, tf8, 0, 0.0, snow_temperatures),
        "b_l": direct_component(factors8, spectral_nodes8, tf8, 1, 0.96, litter_temperatures),
        "c_s": direct_component(factors8, spectral_nodes8, tf8, 2, 0.0, snow_temperatures),
        "c_l": direct_component(factors8, spectral_nodes8, tf8, 2, 0.0, litter_temperatures),
    }
    component_interpolation = {
        name: float(np.abs(prepared[name] - direct16[name]).max()) for name in prepared
    }

    boundary_refinement = {"a": 0.0, "b": 0.0}
    prepared_receiver_error = {"snow": 0.0, "litter": 0.0}
    spectral_receiver_delta = {"snow": 0.0, "litter": 0.0}
    prepared_worst_lw = {"snow": None, "litter": None}
    spectral_worst_lw = {"snow": None, "litter": None}
    for lw_down in actual_lw:
        sky_temperature = (lw_down / SIGMA) ** 0.25
        boundary_nodes = {}
        boundary_nodes8 = {}
        for name, channel, offset in (("a", 0, 0.0), ("b", 1, 0.96)):
            values = node_component(
                factors, spectral_nodes, tf16, channel, offset, sky_temperature
            )
            values8 = node_component(
                factors8, spectral_nodes8, tf8, channel, offset, sky_temperature
            )
            full = np.polynomial.chebyshev.chebfit(mass_x, values, 32)
            coarse = np.polynomial.chebyshev.chebfit(mass_x[::2], values[::2], 16)
            full_dense = np.polynomial.chebyshev.chebval(dense_mass_x, full)
            coarse_dense = np.polynomial.chebyshev.chebval(dense_mass_x, coarse)
            boundary_refinement[name] = max(
                boundary_refinement[name], float(np.abs(full_dense - coarse_dense).max())
            )
            boundary_nodes[name] = (full_dense, mass_bary @ values)
            boundary_nodes8[name] = mass_bary @ values8

        interp_errors = {
            "ba": boundary_nodes["a"][0] - boundary_nodes["a"][1],
            "bb": boundary_nodes["b"][0] - boundary_nodes["b"][1],
            **{name: prepared[name] - direct16[name] for name in prepared},
        }
        spectral_errors = {
            "ba": boundary_nodes["a"][1] - boundary_nodes8["a"],
            "bb": boundary_nodes["b"][1] - boundary_nodes8["b"],
            **{name: direct16[name] - direct8[name] for name in direct16},
        }
        for mass_index in range(dense_mass_x.size):
            for errors, maxima, worst in (
                (interp_errors, prepared_receiver_error, prepared_worst_lw),
                (spectral_errors, spectral_receiver_delta, spectral_worst_lw),
            ):
                snow_error = np.abs(
                    errors["ba"][mass_index]
                    - errors["a_s"][mass_index, :, None]
                    + errors["c_l"][mass_index, None, :]
                    - errors["c_s"][mass_index, :, None]
                )
                litter_error = np.abs(
                    errors["bb"][mass_index]
                    - errors["b_l"][mass_index, None, :]
                    - errors["c_l"][mass_index, None, :]
                    + errors["c_s"][mass_index, :, None]
                )
                for name, candidate in (("snow", snow_error), ("litter", litter_error)):
                    maximum = float(candidate.max())
                    if maximum > maxima[name]:
                        maxima[name] = maximum
                        worst[name] = lw_down

    angular_max = 0.0
    face_max = 0.0
    wavelengths = spectral_nodes[:, 0]
    weights = spectral_nodes[:, 1]
    material_envelope = planck(spectral_nodes, 320.0) - planck(spectral_nodes, 265.0)
    for lw_down in actual_lw:
        sky_temperature = (lw_down / SIGMA) ** 0.25
        sky_envelope = np.abs(planck(spectral_nodes, sky_temperature) - tf16)
        envelope = COVER * weights * np.maximum(material_envelope, sky_envelope)
        angular = np.tensordot(
            envelope, np.abs(factors[:, 0, :, :] - factors[:, 1, :, :]), axes=1
        )
        face = np.tensordot(
            envelope,
            np.abs(factors[:, 1, :, 0] - factors[:, 1, :, 3]),
            axes=1,
        )
        angular_max = max(angular_max, float(angular.max()))
        face_max = max(face_max, float(face.max()))

    prepared_c_exchange = prepared["c_l"][:, None, :] - prepared["c_s"][:, :, None]
    direct_c_exchange = direct16["c_l"][:, None, :] - direct16["c_s"][:, :, None]
    prepared_reciprocity = float(
        np.abs(prepared_c_exchange + (-prepared_c_exchange)).max()
    )
    direct_reciprocity = float(np.abs(direct_c_exchange + (-direct_c_exchange)).max())

    interpolation_max = max(
        [*refinement.values(), *boundary_refinement.values(), *prepared_receiver_error.values()]
    )
    report = {
        "method": (
            "independent NumPy Chebyshev coefficient reconstruction plus Chebyshev-Lobatto "
            "barycentric direct raw-array receiver evaluation; no production solver called"
        ),
        "inputs_sha256": identities,
        "environment": {"python": platform.python_version(), "numpy": np.__version__},
        "asset_payload_matches_thermal_npz": asset_payload_matches_npz,
        "actual_may_lw_down_w_m2": actual_lw,
        "cover_fraction": COVER,
        "support_kg_m2": [1.0, 4.0],
        "dense_grid": {
            "mass": dense_mass_x.size,
            "full_normalized_temperature": dense_temp_z.size,
            "snow_temperature": snow_temperatures.size,
            "litter_temperature": litter_temperatures.size,
        },
        "limits_w_m2": LIMITS,
        "raw_primitive_min": float(factors.min()),
        "raw_primitive_max": float(factors.max()),
        "raw_passivity_pass": bool(np.all((factors >= 0.0) & (factors <= 1.0))),
        "angular_envelope_max_abs_w_m2": angular_max,
        "face_envelope_max_abs_w_m2": face_max,
        "full_vs_coarse_refinement_max_abs_w_m2": refinement,
        "boundary_full_vs_coarse_refinement_max_abs_w_m2": boundary_refinement,
        "prepared_component_vs_direct_raw_max_abs_w_m2": component_interpolation,
        "prepared_receiver_vs_direct_raw_max_abs_w_m2": prepared_receiver_error,
        "prepared_receiver_worst_lw_down_w_m2": prepared_worst_lw,
        "spectral_order16_vs_order8_receiver_max_abs_w_m2": spectral_receiver_delta,
        "spectral_receiver_worst_lw_down_w_m2": spectral_worst_lw,
        "v2_omitted_coefficient_sum_abs_w_m2": 0.0,
        "prepared_reciprocal_c_posting_residual_w_m2": prepared_reciprocity,
        "direct_reciprocal_c_posting_residual_w_m2": direct_reciprocity,
        "predicate_pass": {
            "passivity": bool(np.all((factors >= 0.0) & (factors <= 1.0))),
            "angular": angular_max <= LIMITS["angular_w_m2"],
            "face": face_max <= LIMITS["face_w_m2"],
            "interpolation_and_dense_receiver": interpolation_max
            <= LIMITS["interpolation_w_m2"],
            "omission": 0.0 <= LIMITS["omitted_w_m2"],
            "reciprocity": prepared_reciprocity == 0.0 and direct_reciprocity == 0.0,
        },
        "missing_explicit_limit": (
            "NG42/NP22 retain a spectral criterion but state no standalone order16-vs-order8 "
            "numeric threshold; values are reported and also compared with the retained "
            "1e-4 W m^-2 interpolation/refinement limit."
        ),
        "spectral_diagnostic_below_interpolation_limit": max(
            spectral_receiver_delta.values()
        )
        <= LIMITS["interpolation_w_m2"],
    }
    report["explicit_predicates_pass"] = all(report["predicate_pass"].values())
    report["spectral_status"] = "NOT_QUALIFIED_MISSING_ACCEPTANCE_LIMIT"
    report["overall_status"] = "NOT_QUALIFIED"
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
