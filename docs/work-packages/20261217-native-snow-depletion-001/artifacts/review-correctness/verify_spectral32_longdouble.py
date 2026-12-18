"""Independent long-double verification of the frozen V2 order-16/32 receiver bound."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

import numpy as np


HERE = Path(__file__).resolve().parent
PACKAGE = HERE.parents[1]
TRANSPORT = PACKAGE / "artifacts/transport-low-v2"
COARSE = TRANSPORT / "thermal-low-v2.npz"
FINE = TRANSPORT / "thermal-low-v2-order32.npz"
PROTOCOL = TRANSPORT / "spectral32-r3-pre-run.json"
AUTHOR_RESULT = TRANSPORT / "comparison-order32-r1.json"

EXPECTED = {
    "coarse": "80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb",
    "fine": "cad63fe639d8fbb7730e27c3a7cb0e5280a01114113fe1b0ca9b3236499d7baf",
    "protocol": "0f5d6402a537179b858cd92ea1ddc60d5ae577332f9e007f3298f7bb0ef10826",
    "author_result": "cba6d5ae98f4b875ef639616a4ab926a8b07205e0c7971f2a1410ceb9f0f31f4",
}

LD = np.longdouble
H = LD("6.62607015e-34")
C = LD("299792458")
KB = LD("1.380649e-23")
SIGMA = LD("5.6703744191844294e-8")
TF = LD("273.15")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def chebyshev_lobatto_transform(degree: int) -> np.ndarray:
    """Exact DCT-I interpolation normalization, independent of chebfit."""
    indices = np.arange(degree + 1, dtype=LD)
    endpoint_weights = np.ones(degree + 1, dtype=LD)
    endpoint_weights[[0, -1]] = LD("0.5")
    transform = (
        LD(2)
        / LD(degree)
        * np.cos(np.pi * np.outer(indices, indices) / LD(degree))
        * endpoint_weights[None, :]
    )
    transform[[0, -1], :] *= LD("0.5")
    return transform


def barycentric(points: np.ndarray, nodes: np.ndarray) -> np.ndarray:
    weights = (-LD(1)) ** np.arange(nodes.size)
    weights[[0, -1]] *= LD("0.5")
    result = np.empty((points.size, nodes.size), dtype=LD)
    for row, point in enumerate(points):
        exact = np.flatnonzero(point == nodes)
        if exact.size:
            result[row] = 0
            result[row, exact[0]] = 1
        else:
            terms = weights / (point - nodes)
            result[row] = terms / terms.sum(dtype=LD)
    return result


def planck(nodes: np.ndarray, temperatures: np.ndarray) -> np.ndarray:
    wavelength_m = nodes[:, 0, None] * LD("1e-6")
    temperature = np.asarray(temperatures, dtype=LD)[None, :]
    exponent = H * C / (KB * wavelength_m * temperature)
    return (
        LD(2)
        * np.pi
        * H
        * C**2
        / (wavelength_m**5 * np.expm1(exponent))
        * LD("1e-6")
    )


def main() -> None:
    identities = {
        "coarse": sha(COARSE),
        "fine": sha(FINE),
        "protocol": sha(PROTOCOL),
        "author_result": sha(AUTHOR_RESULT),
    }
    if identities != EXPECTED:
        raise RuntimeError(f"identity mismatch: {identities!r}")

    protocol = json.loads(PROTOCOL.read_text())["protocol"]
    cover = LD(str(protocol["cover_fraction"]))
    limit = LD(str(protocol["receiver_limits_w_m2"]["snow"]))
    raws: list[tuple[np.ndarray, np.ndarray, np.ndarray]] = []
    for path, expected_count in ((COARSE, 4336), (FINE, 8672)):
        with np.load(path) as source:
            mass = source["mass"].astype(LD)
            nodes = source["nodes"].astype(LD)
            factors = source["result"].astype(LD)
        if nodes.shape != (expected_count, 2) or factors.shape != (expected_count, 2, 33, 4):
            raise RuntimeError(f"unexpected raw shape for {path}")
        raws.append((mass, nodes, factors))

    # The capture generated these nodes in binary64; authenticate those exact
    # operands before promoting them to long double for the verification.
    expected_mass = (
        2.5 + 1.5 * np.cos(np.arange(33, dtype=np.float64) * np.pi / 32.0)
    ).astype(LD)
    if any(not np.array_equal(raw[0], expected_mass) for raw in raws):
        raise RuntimeError("mass nodes differ from declared Chebyshev-Lobatto support")

    mass_x = (expected_mass - LD("2.5")) / LD("1.5")
    temperature_z = np.cos(np.arange(17, dtype=LD) * np.pi / LD(16))
    snow_temperature_nodes = (LD(265) + TF) / LD(2) + (TF - LD(265)) / LD(2) * temperature_z
    litter_temperature_nodes = LD("292.5") + LD("27.5") * temperature_z
    mass_transform = chebyshev_lobatto_transform(32)
    temperature_transform = chebyshev_lobatto_transform(16)

    def raw_component(
        raw: tuple[np.ndarray, np.ndarray, np.ndarray],
        channel: int,
        offset: str,
        temperatures: np.ndarray,
    ) -> np.ndarray:
        _, nodes, factors = raw
        thermal = cover * nodes[:, 1, None] * (
            planck(nodes, temperatures) - planck(nodes, np.asarray([TF]))
        )
        return (factors[:, 1, :, channel] - LD(offset)).T @ thermal

    def delta(channel: int, offset: str, temperatures: np.ndarray) -> np.ndarray:
        return raw_component(raws[0], channel, offset, temperatures) - raw_component(
            raws[1], channel, offset, temperatures
        )

    def tensor_coefficients(values: np.ndarray) -> np.ndarray:
        temperature_coefficients = (temperature_transform @ values.T).T
        return mass_transform @ temperature_coefficients

    coefficients = {
        "as": tensor_coefficients(delta(0, "0", snow_temperature_nodes)),
        "cs": tensor_coefficients(delta(2, "0", snow_temperature_nodes)),
        "bl": tensor_coefficients(delta(1, "0.96", litter_temperature_nodes)),
        "cl": tensor_coefficients(delta(2, "0", litter_temperature_nodes)),
    }

    # Quantify cancellation in binary64 raw reductions. The acceptance
    # disposition remains based on the long-double reconstruction above.
    def raw_component_binary64(
        raw: tuple[np.ndarray, np.ndarray, np.ndarray],
        channel: int,
        offset: float,
        temperatures: np.ndarray,
    ) -> np.ndarray:
        _, nodes_ld, factors_ld = raw
        nodes = nodes_ld.astype(np.float64)
        factors = factors_ld.astype(np.float64)
        wavelength = nodes[:, 0, None] * 1e-6
        temperatures64 = np.asarray(temperatures, dtype=np.float64)[None, :]

        def emission(t: np.ndarray) -> np.ndarray:
            exponent = float(H * C / KB) / (wavelength * t)
            return (
                2.0
                * np.pi
                * float(H)
                * float(C) ** 2
                / (wavelength**5 * np.expm1(exponent))
                * 1e-6
            )

        thermal = float(cover) * nodes[:, 1, None] * (
            emission(temperatures64) - emission(np.asarray([[float(TF)]]))
        )
        return (factors[:, 1, :, channel] - offset).T @ thermal

    binary64_node_delta_discrepancy = {}
    binary64_coefficient_discrepancy_l1 = {}
    for name, channel, offset, temperatures in (
        ("as", 0, 0.0, snow_temperature_nodes),
        ("cs", 2, 0.0, snow_temperature_nodes),
        ("bl", 1, 0.96, litter_temperature_nodes),
        ("cl", 2, 0.0, litter_temperature_nodes),
    ):
        delta64 = raw_component_binary64(
            raws[0], channel, offset, temperatures
        ) - raw_component_binary64(raws[1], channel, offset, temperatures)
        delta_ld = delta(channel, str(offset), temperatures)
        binary64_node_delta_discrepancy[name] = float(
            np.abs(delta_ld - delta64.astype(LD)).max()
        )
        temperature64 = np.polynomial.chebyshev.chebfit(
            np.asarray(temperature_z, dtype=np.float64), delta64.T, 16
        ).T
        coefficients64 = np.polynomial.chebyshev.chebfit(
            np.asarray(mass_x, dtype=np.float64), temperature64, 32
        )
        binary64_coefficient_discrepancy_l1[name] = float(
            np.abs(coefficients[name] - coefficients64.astype(LD)).sum(dtype=LD)
        )

    dense_mass = np.linspace(LD(-1), LD(1), 257, dtype=LD)
    dense_snow = np.linspace(LD(265), TF, 129, dtype=LD)
    dense_litter = np.linspace(LD(265), LD(320), 129, dtype=LD)
    mass_bary = barycentric(dense_mass, mass_x)

    direct = {
        "as": mass_bary @ delta(0, "0", dense_snow),
        "bl": mass_bary @ delta(1, "0.96", dense_litter),
        "cs": mass_bary @ delta(2, "0", dense_snow),
        "cl": mass_bary @ delta(2, "0", dense_litter),
    }

    maximum_bound = {"snow": LD(0), "litter": LD(0)}
    maximum_dense = {"snow": LD(0), "litter": LD(0)}
    boundary_binary64_node_delta_max = {"a": LD(0), "b": LD(0)}
    boundary_binary64_coefficient_delta_l1 = {"a": LD(0), "b": LD(0)}
    for lw in protocol["actual_may_longwave_w_m2"]:
        sky = (LD(str(lw)) / SIGMA) ** (LD(1) / LD(4))
        boundary_a_nodes = delta(0, "0", np.asarray([sky], dtype=LD))[:, 0]
        boundary_b_nodes = delta(1, "0.96", np.asarray([sky], dtype=LD))[:, 0]
        boundary_a_coefficients = mass_transform @ boundary_a_nodes
        boundary_b_coefficients = mass_transform @ boundary_b_nodes
        for name, channel, offset, nodes_ld, coefficients_ld in (
            ("a", 0, 0.0, boundary_a_nodes, boundary_a_coefficients),
            ("b", 1, 0.96, boundary_b_nodes, boundary_b_coefficients),
        ):
            nodes64 = (
                raw_component_binary64(raws[0], channel, offset, np.asarray([sky]))
                - raw_component_binary64(raws[1], channel, offset, np.asarray([sky]))
            )[:, 0]
            coefficients64 = np.polynomial.chebyshev.chebfit(
                np.asarray(mass_x, dtype=np.float64), nodes64, 32
            )
            boundary_binary64_node_delta_max[name] = max(
                boundary_binary64_node_delta_max[name],
                np.abs(nodes_ld - nodes64.astype(LD)).max(),
            )
            boundary_binary64_coefficient_delta_l1[name] = max(
                boundary_binary64_coefficient_delta_l1[name],
                np.abs(coefficients_ld - coefficients64.astype(LD)).sum(dtype=LD),
            )

        snow_coefficients = np.zeros((33, 17, 17), dtype=LD)
        litter_coefficients = np.zeros_like(snow_coefficients)
        snow_coefficients[:, 0, 0] += boundary_a_coefficients
        snow_coefficients[:, :, 0] -= coefficients["as"] + coefficients["cs"]
        snow_coefficients[:, 0, :] += coefficients["cl"]
        litter_coefficients[:, 0, 0] += boundary_b_coefficients
        litter_coefficients[:, 0, :] -= coefficients["bl"] + coefficients["cl"]
        litter_coefficients[:, :, 0] += coefficients["cs"]

        snow_bound = np.abs(snow_coefficients).sum(dtype=LD)
        litter_bound = np.abs(litter_coefficients).sum(dtype=LD)
        maximum_bound["snow"] = max(maximum_bound["snow"], snow_bound)
        maximum_bound["litter"] = max(maximum_bound["litter"], litter_bound)

        boundary_a = mass_bary @ boundary_a_nodes
        boundary_b = mass_bary @ boundary_b_nodes
        snow_dense = (
            boundary_a[:, None, None]
            - direct["as"][:, :, None]
            - direct["cs"][:, :, None]
            + direct["cl"][:, None, :]
        )
        litter_dense = (
            boundary_b[:, None, None]
            - direct["bl"][:, None, :]
            - direct["cl"][:, None, :]
            + direct["cs"][:, :, None]
        )
        maximum_dense["snow"] = max(maximum_dense["snow"], np.abs(snow_dense).max())
        maximum_dense["litter"] = max(maximum_dense["litter"], np.abs(litter_dense).max())

    author = json.loads(AUTHOR_RESULT.read_text())
    report = {
        "method": (
            "Independent np.longdouble raw projection; explicit DCT-I Chebyshev-Lobatto "
            "transform (no numpy.chebfit); direct barycentric dense evaluation."
        ),
        "inputs_sha256": identities,
        "declared_rectangle": {
            "covered_mass_kg_m2": [1.0, 4.0],
            "snow_temperature_k": [265.0, 273.15],
            "litter_temperature_k": [265.0, 320.0],
            "actual_may_longwave_w_m2": protocol["actual_may_longwave_w_m2"],
            "cover_fraction": float(cover),
        },
        "limit_w_m2_per_receiver": float(limit),
        "independent_coefficient_sum_bound_w_m2": {
            key: float(value) for key, value in maximum_bound.items()
        },
        "independent_dense_receiver_max_w_m2": {
            key: float(value) for key, value in maximum_dense.items()
        },
        "author_coefficient_sum_bound_w_m2": author["coefficient_sum_bound_w_m2"],
        "author_dense_receiver_max_w_m2": author["dense_receiver_max_w_m2"],
        "absolute_difference_from_author": {
            "coefficient_sum_bound_w_m2": {
                key: abs(float(maximum_bound[key]) - author["coefficient_sum_bound_w_m2"][key])
                for key in maximum_bound
            },
            "dense_receiver_max_w_m2": {
                key: abs(float(maximum_dense[key]) - author["dense_receiver_max_w_m2"][key])
                for key in maximum_dense
            },
        },
        "binary64_vs_longdouble_component_node_delta_max_w_m2": (
            binary64_node_delta_discrepancy
        ),
        "binary64_vs_longdouble_component_coefficient_delta_l1_w_m2": (
            binary64_coefficient_discrepancy_l1
        ),
        "binary64_vs_longdouble_boundary_node_delta_max_w_m2": {
            key: float(value) for key, value in boundary_binary64_node_delta_max.items()
        },
        "binary64_vs_longdouble_boundary_coefficient_delta_l1_w_m2": {
            key: float(value)
            for key, value in boundary_binary64_coefficient_delta_l1.items()
        },
        "predicate_pass": {
            key: bool(maximum_bound[key] <= limit and maximum_dense[key] <= limit)
            for key in maximum_bound
        },
        "status": "PASS"
        if all(maximum_bound[key] <= limit and maximum_dense[key] <= limit for key in maximum_bound)
        else "FAIL",
    }
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
