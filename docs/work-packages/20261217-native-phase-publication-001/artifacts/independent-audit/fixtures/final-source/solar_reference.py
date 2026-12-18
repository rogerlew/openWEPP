#!/usr/bin/env python3
"""Independent mp.expm reference vectors for the NG39 cold-solar slab.

This is evidence code, not production radiation code.  It imports each
authenticated binary64 operand as ``mp.mpf(f64)`` and deliberately uses
mpmath's matrix exponential rather than the production fixed-256 Taylor path.
"""
from __future__ import annotations

import hashlib
import json
import math
import os
import struct
import sys
from pathlib import Path

import mpmath as mp


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
ASSET = ROOT / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin"
CONTROL = HERE / "native-b-daylight-control-v2-r2.json"
ASSET_SHA256 = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
CONTROL_SHA256 = "366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72"
HEADER = b"OPENWEPP_COLD_RAW_BASIS_V1\0"
SOLAR_OFFSET, WEIGHTS_OFFSET, TOTAL_BYTES = 9_227_299, 9_227_539, 9_227_603
MASSES = (4.0, 7.5, 11.0)
FIXED_MUS = (0.05, 0.5, 1.0)
COVERS = (("interior_probe", 0.0006), ("admission_max", 0.04))
ALBEDOS = (0.1, 0.18)
EXTERNALLY_VERIFIED_HOUR0_MU_BITS = "3fd9ef36ae9dc112"


class DomainError(ValueError):
    """An explicit rejected optical domain, never a fallback."""


def raw_float(blob: bytes, offset: int) -> float:
    return struct.unpack_from("<d", blob, offset)[0]


def mp_binary64(value: float) -> mp.mpf:
    """Exact binary64-to-mp import (never a decimal rendering)."""
    if not math.isfinite(value):
        raise DomainError("non-finite authenticated binary64 operand")
    return mp.mpf(value)


def authenticated_inputs() -> tuple[bytes, dict]:
    raw = ASSET.read_bytes()
    if len(raw) != TOTAL_BYTES or not raw.startswith(HEADER):
        raise DomainError("raw-basis header/layout")
    if hashlib.sha256(raw).hexdigest() != ASSET_SHA256:
        raise DomainError("raw-basis SHA-256")
    control_raw = CONTROL.read_bytes()
    if hashlib.sha256(control_raw).hexdigest() != CONTROL_SHA256:
        raise DomainError("daylight-control SHA-256")
    return raw, json.loads(control_raw)


def raw_bands(raw: bytes):
    """Return direct/diffuse five-band triples and independently normalized weights."""
    levels = []
    for level in range(2):
        triples = []
        for band in range(5):
            base = SOLAR_OFFSET + (level * 5 + band) * 24
            triple = tuple(mp_binary64(raw_float(raw, base + field * 8)) for field in range(3))
            extinction, omega, asymmetry = triple
            if not (extinction >= 0 and 0 <= omega <= 1 and 0 <= asymmetry < 1):
                raise DomainError("raw solar optical domain")
            triples.append(triple)
        weights = [mp_binary64(raw_float(raw, WEIGHTS_OFFSET + (level * 4 + i) * 8)) for i in range(4)]
        if not all(weight > 0 for weight in weights):
            raise DomainError("raw NIR weight domain")
        total = mp.fsum(weights)
        levels.append((triples, tuple(weight / total for weight in weights)))
    return tuple(levels)


def require(condition: bool, message: str) -> None:
    if not condition:
        raise DomainError(message)


def join(upper: mp.matrix, lower: mp.matrix) -> tuple[mp.matrix, mp.matrix, mp.matrix]:
    denominator = 1 - (lower[2, :2] * upper[:2, 2])[0]
    require(denominator > 0, "nonpositive multiple-reflection denominator")
    top = mp.eye(3)
    top[2, :2] = lower[2, :2] * upper[:2, :2] / denominator
    top[2, 2] = lower[2, 2] / denominator
    bottom = mp.eye(3)
    bottom[:2, :] = upper[:2, :] * top
    result = mp.matrix(4, 3)
    result[:2, :] = lower[:2, :] * bottom
    result[2, :] = upper[2, :] * top
    result[3, :] = upper[3, :] * top + lower[3, :] * bottom
    return result, top, bottom


def response(tau: mp.mpf, omega: mp.mpf, asymmetry: mp.mpf, mu: mp.mpf) -> mp.matrix:
    require(all(mp.isfinite(value) for value in (tau, omega, asymmetry, mu))
            and tau >= 0 and 0 <= omega <= 1 and 0 <= asymmetry < 1 and 0 < mu <= 1,
            "slab domain")
    a = 1 - omega * asymmetry * asymmetry
    require(a > 0, "delta-scaling denominator")
    x, o, b = a * tau, omega * (1 - asymmetry * asymmetry) / a, asymmetry / (1 + asymmetry)
    root = mp.sqrt(3)
    p, q, c = root * (2 - o * (1 + b)) / 2, root * o * (1 - b) / 2, (1 - root * b * mu) / 2
    generator = mp.matrix([[-p, o * (1-c) / mu, q, 0],
                           [0, -1 / mu, 0, 0],
                           [-q, -o * c / mu, p, 0],
                           [root * (1-o), (1-o) / mu, root * (1-o), 0]]) * x
    norm, count = mp.mnorm(generator, mp.inf), 0
    while norm > 1:
        norm /= 2
        count += 1
    transfer = mp.expm(generator / (2 ** count))
    require(transfer[2, 2] > 0, "singular upward transfer")
    incident = mp.eye(3)
    incident[2, :2] = -transfer[2, :2] / transfer[2, 2]
    incident[2, 2] = 1 / transfer[2, 2]
    output = transfer[:, :3] * incident
    output[2, :] = incident[2, :]
    for _ in range(count):
        output, _, _ = join(output, output)
    return output


def boundary(tau, omega, asymmetry, mu, cover, albedo, beam, diffuse):
    tolerance = mp.mpf("1e-40")
    require(all(mp.isfinite(value) for value in (tau, omega, asymmetry, mu, cover, albedo, beam, diffuse))
            and 0 < cover <= mp_binary64(.04) and 0 <= albedo <= 1 and beam >= 0 and diffuse >= 0,
            "boundary domain")
    slab = response(tau, omega, asymmetry, mu)
    floor = mp.matrix([[1, 0, 0], [0, 1, 0], [albedo, albedo, 0], [0, 0, 0]])
    stack, top, _ = join(slab, floor)
    incoming = mp.matrix([diffuse, beam, 0])
    down, unscattered, up, integral = stack * incoming
    out_d, out_b, out_u, absorbed = slab * top * incoming
    top_d, top_b, top_u = top * incoming
    # The two interface fluxes are receiver-oriented: top outflow uses the
    # slab's upward result, and bottom inflow uses the top-interface upward.
    layer = cover * ((top_d + top_b - out_u) - (out_d + out_b - top_u))
    require(all(mp.isfinite(value) and value >= 0 for value in
                (top_d, top_b, top_u, out_d, out_b, out_u, absorbed)),
            "negative or nonfinite radiation")
    require(abs(layer - cover * absorbed) <= tolerance, "layer energy closure")
    total = diffuse + beam
    covered = down + unscattered
    floor_flux = cover * covered + (1-cover) * total
    net = cover * (total-up) + (1-cover) * (1-albedo) * total
    floor_net = (1-albedo) * floor_flux
    require(all(mp.isfinite(value) and value >= 0 for value in
                (floor_flux, floor_net, net, integral, net-floor_net)),
            "nonpassive floor or net flux")
    require(abs(net-floor_net-cover*integral) <= tolerance, "stack energy closure")
    return {"net_absorbed": net-floor_net, "snow_absorbed_integral": cover*integral,
            "floor_net": floor_net, "top_net": net, "floor_down": floor_flux}


def encoded(value: mp.mpf) -> dict:
    rounded = float(value)
    return {"decimal": mp.nstr(value, 90), "f64_hex": struct.pack(">d", rounded).hex()}


def matrix_encoded(matrix: mp.matrix):
    return [[encoded(matrix[row, column]) for column in range(3)] for row in range(4)]


def input_scalar(value: float) -> dict:
    """The exact binary64 operand identity plus a readable diagnostic."""
    return {"decimal": repr(value), "f64_hex": struct.pack(">d", value).hex()}


def layer_input(extinction: float, omega: float, asymmetry: float, mass: float, cover: float) -> dict:
    return {"extinction_m2_kg": input_scalar(extinction), "omega": input_scalar(omega),
            "g": input_scalar(asymmetry), "covered_mass_kg_m2": input_scalar(mass),
            "cover_fraction": input_scalar(cover)}


def cosine(latitude, longitude, hour):
    """The existing radiation.rs binary64 NOAA midpoint geometry, independently transcribed."""
    latitude = math.radians(latitude)
    total = correction = squared = square_correction = 0.0
    masks = [False, False]
    for sample in range(3600 * 16):
        minute = hour * 60.0 + (sample + .5) / 16.0 / 60.0
        gamma = math.tau / 366.0 * (121.0 + (minute / 60.0 - 12.0) / 24.0)
        equation = 229.18 * (.000075 + .001868*math.cos(gamma) - .032077*math.sin(gamma) - .014615*math.cos(2*gamma) - .040849*math.sin(2*gamma))
        declination = (.006918 - .399912*math.cos(gamma) + .070257*math.sin(gamma) - .006758*math.cos(2*gamma) + .000907*math.sin(2*gamma) - .002697*math.cos(3*gamma) + .00148*math.sin(3*gamma))
        angle = math.radians((minute + equation + 4.0*(longitude-360.0))/4.0 - 180.0)
        value = math.sin(latitude)*math.sin(declination) + math.cos(latitude)*math.cos(declination)*math.cos(angle)
        if value > 0:
            masks[int(sample >= 3600 * 16 // 2)] = True
            next_total = total + value
            correction += ((total-next_total)+value if abs(total) >= abs(value) else (value-next_total)+total)
            total = next_total
            square = value * value
            next_squared = squared + square
            square_correction += ((squared-next_squared)+square if abs(squared) >= abs(square) else (square-next_squared)+squared)
            squared = next_squared
    return masks, ((squared + square_correction) / (total + correction) if total + correction > 0 else None)


def old_per_half_cosine(latitude, longitude, hour):
    """Retained negative control: the rejected r4 half-fold order."""
    latitude = math.radians(latitude)
    sums = [0.0, 0.0]; corrections = [0.0, 0.0]; squares = [0.0, 0.0]; square_corrections = [0.0, 0.0]
    for sample in range(3600 * 16):
        minute = hour * 60.0 + (sample + .5) / 16.0 / 60.0
        gamma = math.tau / 366.0 * (121.0 + (minute / 60.0 - 12.0) / 24.0)
        equation = 229.18 * (.000075 + .001868*math.cos(gamma) - .032077*math.sin(gamma) - .014615*math.cos(2*gamma) - .040849*math.sin(2*gamma))
        declination = (.006918 - .399912*math.cos(gamma) + .070257*math.sin(gamma) - .006758*math.cos(2*gamma) + .000907*math.sin(2*gamma) - .002697*math.cos(3*gamma) + .00148*math.sin(3*gamma))
        angle = math.radians((minute + equation + 4.0*(longitude-360.0))/4.0 - 180.0)
        value = math.sin(latitude)*math.sin(declination) + math.cos(latitude)*math.cos(declination)*math.cos(angle)
        if value > 0:
            clock = int(sample >= 3600 * 16 // 2)
            for values, compensations, item in ((sums, corrections, value), (squares, square_corrections, value*value)):
                next_value = values[clock] + item
                compensations[clock] += ((values[clock]-next_value)+item if abs(values[clock]) >= abs(item) else (item-next_value)+values[clock])
                values[clock] = next_value
    total, squared = sum(sums)+sum(corrections), sum(squares)+sum(square_corrections)
    return squared / total if total > 0 else None


def assert_control_cosine(hour: int, value: float) -> None:
    if hour == 0 and struct.pack(">d", value).hex() != EXTERNALLY_VERIFIED_HOUR0_MU_BITS:
        raise DomainError("control hour zero effective cosine bit identity")


def compute(dps: int, raw: bytes, control: dict) -> dict:
    with mp.workdps(dps):
        tolerance = mp.mpf("1e-40")
        levels = raw_bands(raw)
        site = control["cold_support"]["site"]
        actual = []
        for hour in range(24):
            mask, mu = cosine(site["latitude_deg"], site["longitude_deg"], hour)
            if mu is not None:
                assert_control_cosine(hour, mu)
                actual.append({"hour_utc_zero_based": hour, "mask": mask, "mu": mp_binary64(mu)})
        mus = [("fixed", mp_binary64(mu)) for mu in FIXED_MUS] + [(f"control_hour_{row['hour_utc_zero_based']+1}", row["mu"]) for row in actual]
        responses, equal_split_max, unequal_split_max = [], mp.mpf(0), mp.mpf(0)
        for level, (triples, weights) in enumerate(levels):
            for band, (extinction, omega, asymmetry) in enumerate(triples):
                raw_base = SOLAR_OFFSET + (level * 5 + band) * 24
                raw_triple = tuple(raw_float(raw, raw_base + field * 8) for field in range(3))
                for mass_float in MASSES:
                    mass = mp_binary64(mass_float)
                    tau = extinction * mass
                    for name, mu in mus:
                        full = response(tau, omega, asymmetry, mu)
                        half = response(tau / 2, omega, asymmetry, mu)
                        equal_split, _, _ = join(half, half)
                        equal_error = max(abs(full[i, j]-equal_split[i, j]) for i in range(4) for j in range(3))
                        equal_split_max = max(equal_split_max, equal_error)
                        require(equal_error <= tolerance, "equal split-layer closure")
                        first_third = response(tau / 3, omega, asymmetry, mu)
                        last_two_thirds = response(2 * tau / 3, omega, asymmetry, mu)
                        unequal_split, _, _ = join(first_third, last_two_thirds)
                        unequal_error = max(abs(full[i, j]-unequal_split[i, j]) for i in range(4) for j in range(3))
                        unequal_split_max = max(unequal_split_max, unequal_error)
                        require(unequal_error <= tolerance, "unequal split-layer closure")
                        require(all(mp.isfinite(matrix[row, column]) and matrix[row, column] >= 0
                                    for matrix in (full, equal_split, unequal_split)
                                    for row in range(4) for column in range(3)), "response passivity")
                        responses.append({"level": ("direct" if level == 0 else "diffuse"), "band": band + 1,
                                          "covered_mass_kg_m2": mass_float, "mu_id": name,
                                          "input": {"layers": [layer_input(*raw_triple, mass_float, .04)],
                                                    "mu": input_scalar(float(mu)), "floor_albedo": input_scalar(0.0),
                                                    "direct_top": input_scalar(0.0), "diffuse_top": input_scalar(0.0)},
                                          "mu": encoded(mu), "tau": encoded(tau),
                                          "matrix_rows_down_diffuse_down_direct_up_integral": matrix_encoded(full)})
        boundaries = []
        for level, (triples, _) in enumerate(levels):
            for band, (extinction, omega, asymmetry) in enumerate(triples):
                raw_base = SOLAR_OFFSET + (level * 5 + band) * 24
                raw_triple = tuple(raw_float(raw, raw_base + field * 8) for field in range(3))
                tau = extinction * mp_binary64(7.5)
                for cover_name, cover_float in COVERS:
                    cover = mp_binary64(cover_float)
                    for albedo_float in ALBEDOS:
                        albedo = mp_binary64(albedo_float)
                        for incidence in ("direct", "diffuse"):
                            mu = mp_binary64(.5 if incidence == "direct" else 1.0)
                            result = boundary(tau, omega, asymmetry, mu, cover, albedo,
                                              mp.mpf(1) if incidence == "direct" else mp.mpf(0),
                                              mp.mpf(1) if incidence == "diffuse" else mp.mpf(0))
                            boundaries.append({"level": ("direct" if level == 0 else "diffuse"), "band": band + 1,
                                               "covered_mass_kg_m2": 7.5, "cover_id": cover_name,
                                               "cover_fraction": cover_float, "floor_albedo": albedo_float,
                                               "incidence": incidence,
                                               "input": {"layers": [layer_input(*raw_triple, 7.5, cover_float)],
                                                         "mu": input_scalar(float(mu)), "floor_albedo": input_scalar(albedo_float),
                                                         "direct_top": input_scalar(1.0 if incidence == "direct" else 0.0),
                                                         "diffuse_top": input_scalar(1.0 if incidence == "diffuse" else 0.0)},
                                               "mu": encoded(mu),
                                               "receipt": {key: encoded(value) for key, value in result.items()},
                                               "boundary": {"net_absorbed_hex": encoded(result["net_absorbed"])["f64_hex"],
                                                            "floor_absorbed_hex": encoded(result["floor_net"])["f64_hex"],
                                                            "floor_downward_hex": encoded(result["floor_down"])["f64_hex"]}})
        transparent = boundary(mp.mpf(0), mp.mpf(0), mp.mpf(0), mp.mpf(1), mp_binary64(.04), mp_binary64(.1), mp.mpf(1), mp.mpf(0))
        require(transparent["net_absorbed"] == 0 and transparent["snow_absorbed_integral"] == 0, "transparent analytic zero")
        negatives = []
        for name, values in (("negative_tau", (-1, .5, .2, .5)), ("negative_mu", (1, .5, .2, 0)), ("invalid_omega", (1, 1.1, .2, .5))):
            try:
                response(*map(mp.mpf, values))
            except DomainError:
                negatives.append(name)
            else:
                raise AssertionError(f"negative vector accepted: {name}")
        for name, call in (("nonfinite_optical", lambda: response(mp.inf, mp.mpf('.5'), mp.mpf('.2'), mp.mpf('.5'))),
                           ("nonfinite_boundary_incidence", lambda: boundary(mp.mpf(1), mp.mpf('.5'), mp.mpf('.2'), mp.mpf('.5'), mp_binary64(.04), mp_binary64(.1), mp.inf, mp.mpf(0)))):
            try:
                call()
            except DomainError:
                negatives.append(name)
            else:
                raise AssertionError(f"negative vector accepted: {name}")
        try:
            upper, lower = mp.matrix(4, 3), mp.matrix(4, 3)
            upper[0, 2], lower[2, 0] = 1, 1  # 1 - lower_U,D * upper_D,U == 0
            join(upper, lower)
        except DomainError:
            negatives.append("nonpositive_multiple_reflection_denominator")
        else:
            raise AssertionError("nonpositive multiple-reflection denominator accepted")
        old = old_per_half_cosine(site["latitude_deg"], site["longitude_deg"], 0)
        require(struct.pack(">d", old).hex() == "3fd9ef36ae9dc113", "retained old cosine witness")
        one_ulp_mutation = struct.unpack(">d", bytes.fromhex("3fd9ef36ae9dc113"))[0]
        try:
            assert_control_cosine(0, one_ulp_mutation)
        except DomainError:
            negatives.append("one_ulp_mutated_control_cosine")
        else:
            raise AssertionError("one-ULP cosine mutation accepted")
        return {"dps": dps, "actual_cosines": [{"hour_utc_zero_based": x["hour_utc_zero_based"], "mask": x["mask"], "mu": encoded(x["mu"])} for x in actual],
                "responses": responses, "boundaries": boundaries,
                "equal_split_max": mp.nstr(equal_split_max, 30),
                "unequal_split_max": mp.nstr(unequal_split_max, 30), "negative_rejections": negatives}


def main() -> None:
    raw, control = authenticated_inputs()
    low, high = compute(70, raw, control), compute(100, raw, control)
    # Decimal strings differ by requested precision; rounded binary64 results must not.
    def f64_projection(value):
        if isinstance(value, dict):
            return tuple(item for key, child in sorted(value.items()) for item in ((child if key == "f64_hex" else f64_projection(child)),))
        if isinstance(value, list):
            return tuple(f64_projection(child) for child in value)
        return ()
    if f64_projection(low) != f64_projection(high):
        raise AssertionError("70/100 dps rounded binary64 convergence")
    output = {"schema": "openwepp.native_ground.solar_reference.r1", "method": "independent mpmath mp.expm; exact raw binary64 import; 70/100 dps rounded-binary64 convergence",
              "source": {"asset": str(ASSET.relative_to(ROOT)), "asset_sha256": ASSET_SHA256, "header_bytes": len(HEADER), "solar_offset": SOLAR_OFFSET, "weights_offset": WEIGHTS_OFFSET, "total_bytes": TOTAL_BYTES,
                         "control": str(CONTROL.relative_to(ROOT)), "control_sha256": CONTROL_SHA256},
              "coverage": {"levels": ["direct", "diffuse"], "bands_per_level": 5, "masses": MASSES, "fixed_mu": FIXED_MUS,
                           "cover_vectors": [{"id": name, "value": value} for name, value in COVERS], "albedos": ALBEDOS,
                           "response_cases": len(low["responses"]), "boundary_cases": len(low["boundaries"])},
              "precision": {"reference_dps": 70, "recheck_dps": 100, "internal_tolerance": "1e-40",
                            "equal_split_max_70": low["equal_split_max"], "equal_split_max_100": high["equal_split_max"],
                            "unequal_split_max_70": low["unequal_split_max"], "unequal_split_max_100": high["unequal_split_max"]},
              "actual_cosines": low["actual_cosines"], "response_vectors": low["responses"], "boundary_vectors": low["boundaries"],
              "transparent_analytic_zero": {"net_absorbed_f64_hex": "0000000000000000", "snow_absorbed_integral_f64_hex": "0000000000000000"},
              "negative_rejections": low["negative_rejections"]}
    destination = HERE / os.environ.get("SOLAR_REFERENCE_OUTPUT", "solar-reference-r1.json")
    destination.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"result": "PASS", "response_cases": len(low["responses"]), "boundary_cases": len(low["boundaries"]),
                      "actual_positive_cosines": len(low["actual_cosines"]), "negative_rejections": low["negative_rejections"],
                      "equal_split_max_70": low["equal_split_max"], "equal_split_max_100": high["equal_split_max"],
                      "unequal_split_max_70": low["unequal_split_max"], "unequal_split_max_100": high["unequal_split_max"]}, sort_keys=True))


if __name__ == "__main__":
    main()
