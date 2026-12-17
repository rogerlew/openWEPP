#!/usr/bin/env python3
"""Independent executable checks for SC-NATIVEPARAM-001 NG37 geometry custody."""
import ast
import copy
import hashlib
import math
from datetime import date
from pathlib import Path

import native_b_oracle as oracle


HERE = Path(__file__).resolve().parent
OPTICS = HERE.parents[2] / "20261212-native-inputs-snow-composition-001/artifacts/sunrise/optics.py"
BOUNDARY = HERE.parents[2] / "20261212-native-inputs-snow-composition-001/artifacts/custody/dry_boundary.py"
OPTICS_SHA256 = "ec567ae958b6e022d70c8a7fa31a68c8bac76815535153686888796f3a56d433"
BOUNDARY_SHA256 = "b63510f7d7d6a78b1411b640f2f713bd961ba7673618f8313fa597a0d5b6c6d1"


def extracted_function(path: Path, name: str, namespace: dict) -> ast.FunctionDef:
    if hashlib.sha256(path.read_bytes()).hexdigest() != (OPTICS_SHA256 if path == OPTICS else BOUNDARY_SHA256):
        raise AssertionError(f"source identity: {path}")
    tree = ast.parse(path.read_text(), filename=str(path))
    node = next((item for item in tree.body if isinstance(item, ast.FunctionDef) and item.name == name), None)
    if node is None:
        raise AssertionError(f"missing retained {name}")
    module = ast.Module(body=[copy.deepcopy(node)], type_ignores=[])
    exec(compile(ast.fix_missing_locations(module), str(path), "exec"), namespace)
    return node


def generalized_elevation() -> tuple[object, object]:
    namespace = {name: getattr(math, name) for name in ("pi", "sin", "cos", "radians", "degrees", "asin")}
    original_node = extracted_function(OPTICS, "elevation", namespace)
    original = namespace["elevation"]
    node = copy.deepcopy(original_node)
    node.args.args.extend([ast.arg(arg="D"), ast.arg(arg="d")])
    for statement in node.body:
        if (isinstance(statement, ast.Assign) and len(statement.targets) == 1
                and isinstance(statement.targets[0], ast.Name) and statement.targets[0].id == "g"):
            # Retain the NOAA source AST verbatim except its historical 366/121
            # constants, which SC-NATIVEPARAM-001 generalizes to D/d.
            statement.value = ast.parse("2*pi/D*(d+(m/60-12)/24)", mode="eval").body
            break
    else:
        raise AssertionError("retained NOAA gamma assignment")
    generalized_namespace = {name: getattr(math, name) for name in ("pi", "sin", "cos", "radians", "degrees", "asin")}
    module = ast.Module(body=[node], type_ignores=[])
    exec(compile(ast.fix_missing_locations(module), str(OPTICS), "exec"), generalized_namespace)
    generalized = generalized_namespace["elevation"]
    for minute in (0., 1.25, 719.5, 1439.75):
        if generalized(minute, 43.068584402488334, 243.24110665529216, 366., 121.) != original(minute, 43.068584402488334, 243.24110665529216):
            raise AssertionError("only retained NOAA year/day constants changed")
    return original, generalized


def source_direction() -> object:
    # Extract the function alone: dry_boundary.py's module imports/readback
    # have side effects irrelevant to this retained numerical operator.
    namespace = {"math": math,
                 "require": lambda condition, label: (_ for _ in ()).throw(AssertionError(label)) if not condition else None,
                 "M": float}
    extracted_function(BOUNDARY, "direction", namespace)
    return namespace["direction"]


def main() -> None:
    _original, elevation = generalized_elevation()
    direction = source_direction()
    year, doy, lat, lon, hour_start = 2024, 122, 43.068584402488334, 243.24110665529216, 18 * 3600
    D = 366.0
    d = float(doy - 1)

    def retained_elevation(minute: float) -> float:
        return elevation(minute, lat, lon, D, d)

    hour = hour_start / 3600.0
    mu4, mu16 = float(direction(retained_elevation, hour, 4)), float(direction(retained_elevation, hour, 16))
    values16 = [math.sin(math.radians(retained_elevation(60.0 * (hour + (i + .5) / (3600 * 16)))))
                for i in range(3600 * 16)]
    values4 = [math.sin(math.radians(retained_elevation(60.0 * (hour + (i + .5) / (3600 * 4)))))
               for i in range(3600 * 4)]
    mask = [any(mu > 0.0 for mu in values16[:3600 * 8]), any(mu > 0.0 for mu in values16[3600 * 8:])]
    mask4 = [any(mu > 0.0 for mu in values4[:1800 * 4]), any(mu > 0.0 for mu in values4[1800 * 4:])]
    if not any(mask) or mask4 != mask or abs(mu4 - mu16) > 1e-8:
        raise AssertionError("whole-hour retained geometry refinement")

    binding = {"epoch_utc": "2024-05-01T00:00:00Z"}
    day = {"identity": {"utc_date": "2024-05-01"}}
    radiation = {
        "raw_basis_sha256": oracle.EXPECTED_RAW_BASIS, "latitude_deg": lat,
        "longitude_deg": lon, "utc_year": year, "utc_day_of_year": doy,
        "hour_start_epoch_s": hour_start, "daylight_clock_mask": mask,
        "effective_cosine": mu16, "hourly_sw_w_m2": [0.0] * 4,
        "clock_sw_w_m2": [0.0] * 4, "lw_down_w_m2": 213.7,
        "carried_fraction": 0.0125,
    }
    first = {"identity": {"exact_start_seconds": hour_start}, "radiation": radiation}
    second = {"identity": {"exact_start_seconds": hour_start + 1800}, "radiation": copy.deepcopy(radiation)}
    oracle.assert_dark_radiation(first, 0, binding, day)
    oracle.assert_dark_radiation(second, 1, binding, day)
    oracle.assert_dark_radiation(first, 0)  # optional custody still has a defined UTC epoch.

    for label, mutate in (
        ("calendar", lambda r: r.update(utc_day_of_year=doy + 1)),
        ("nonleap-day-366", lambda r: r.update(utc_year=2023, utc_day_of_year=366)),
        ("short-sw-groups", lambda r: r.update(hourly_sw_w_m2=[0.0]*3)),
        ("long-sw-groups", lambda r: r.update(clock_sw_w_m2=[0.0]*5)),
        ("site", lambda r: r.update(longitude_deg=-1.0)),
        ("mask", lambda r: r.update(daylight_clock_mask=[False, False])),
        ("cosine", lambda r: r.update(effective_cosine=mu16 + 0.01)),
    ):
        bad = copy.deepcopy(first)
        mutate(bad["radiation"])
        try:
            oracle.assert_dark_radiation(bad, 0, binding, day)
        except ValueError:
            continue
        raise AssertionError(f"{label} corruption accepted")
    print(f"PASS source-AST NOAA geometry: optics_sha256={OPTICS_SHA256} direction_sha256={BOUNDARY_SHA256} "
          f"site=({lat},{lon}) utc={year}-DOY{doy} hour_start_s={hour_start} "
          f"mu4={mu4:.12g} mu16={mu16:.12g} mask={mask}; two clocks share one hour")


if __name__ == "__main__":
    main()
