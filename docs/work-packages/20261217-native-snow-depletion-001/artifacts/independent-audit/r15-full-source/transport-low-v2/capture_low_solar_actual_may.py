"""Independent actual-May geometry/cover sweep for low-mass solar support."""

import json
import hashlib
import math
from pathlib import Path
import platform
import sys

import mpmath
import numpy as np

from capture_low_solar import MASS, V1, V1_LEN, V1_SHA256, primitives, response


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
CONTROL = HERE.parent / "may-baseline-r1/run/full-may-control-v2.json"
LATITUDE_DEG = 43.068584402488334
LONGITUDE_DEG = 243.24110665529216
YEAR = 2024
DAY = 122
# Include the observed producer endpoint cover and the admitted upper bound.
COVERS = np.asarray([0.0001, 0.027676284124843353, 0.04])


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def cosine(minute: float) -> float:
    latitude = math.radians(LATITUDE_DEG)
    gamma = math.tau / 366.0 * ((DAY - 1) + (minute / 60.0 - 12.0) / 24.0)
    equation = 229.18 * (
        0.000075 + 0.001868 * math.cos(gamma) - 0.032077 * math.sin(gamma)
        - 0.014615 * math.cos(2 * gamma) - 0.040849 * math.sin(2 * gamma)
    )
    declination = (
        0.006918 - 0.399912 * math.cos(gamma) + 0.070257 * math.sin(gamma)
        - 0.006758 * math.cos(2 * gamma) + 0.000907 * math.sin(2 * gamma)
        - 0.002697 * math.cos(3 * gamma) + 0.00148 * math.sin(3 * gamma)
    )
    hour_angle = math.radians((minute + equation + 4 * (LONGITUDE_DEG - 360)) / 4 - 180)
    return math.sin(latitude) * math.sin(declination) + math.cos(latitude) * math.cos(declination) * math.cos(hour_angle)


def effective_mu(utc_hour: int) -> float | None:
    values = []
    for sample in range(3600 * 16):
        value = cosine(utc_hour * 60 + (sample + 0.5) / (16 * 60))
        if value > 0:
            values.append(value)
    if not values:
        return None
    return math.fsum(value * value for value in values) / math.fsum(values)


def main() -> None:
    control = json.loads(CONTROL.read_text())
    requests = control["days"][0]["requests"]
    actual = []
    for hour, request in enumerate(requests):
        forcing = request["forcing"]
        if forcing["sw_direct_vis_w_m2"] > 0 or forcing["sw_direct_nir_w_m2"] > 0:
            mu = effective_mu(hour)
            if mu is None:
                raise ValueError(f"direct forcing without daylight at hour {hour}")
            actual.append((hour, mu))
    triples = primitives()
    values = np.empty((len(MASS), len(actual), len(COVERS), 5, 3))
    for mass_index, mass in enumerate(MASS):
        for mu_index, (_hour, mu) in enumerate(actual):
            for cover_index, cover in enumerate(COVERS):
                for band, triple in enumerate(triples[0]):
                    values[mass_index, mu_index, cover_index, band] = response(
                        float(mass), True, triple, 0.10 if band == 0 else 0.18,
                        float(cover), mu,
                    )
    albedos = np.asarray([0.10, 0.18, 0.18, 0.18, 0.18])
    closure = np.abs(values.sum(axis=-1) - albedos).max()
    # For unit incidence, the independent boundary solver has
    # R_total=(1-f)*alpha + f*R_covered.  Snow absorption and the
    # occupied-minus-bare floor change are already covered-only receipts;
    # subtracting alpha from reflected response verifies the same affine
    # uncovered/covered composition rather than dropping reflection.
    reflected_change = values[..., 2] - albedos[None, None, None, :]
    covered_terms = np.concatenate((values[..., :2], reflected_change[..., None]), axis=-1)
    scaled = covered_terms / COVERS[None, None, :, None, None]
    scaling = np.abs(scaled - scaled[:, :, :1]).max()
    if not np.isfinite(values).all() or np.any(values[..., [0, 2]] < 0):
        raise ValueError("solar passivity")
    if closure > 1e-12 or scaling > 1e-12:
        raise ValueError("solar closure or cover scaling")
    output = HERE / "solar-low-v3-actual-may.npz"
    np.savez_compressed(
        output,
        mass=MASS,
        covers=COVERS,
        hours=np.asarray([hour for hour, _mu in actual]),
        direct_mu=np.asarray([mu for _hour, mu in actual]),
        result=values,
    )
    if V1.stat().st_size != V1_LEN or sha256(V1) != V1_SHA256:
        raise ValueError("V1 immutable digest after capture")
    solar = REPO / "docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/solar"
    manifest = {
        "schema": "openwepp.native-snow-low-solar-capture-v1",
        "method": "independent mpmath slab; actual-May direct geometry and affine cover sweep",
        "python": sys.version,
        "platform": platform.platform(),
        "numpy": np.__version__,
        "mpmath": mpmath.__version__,
        "v1_basis": {"path": str(V1.relative_to(REPO)), "bytes": V1_LEN, "sha256": V1_SHA256},
        "sources": {
            "actual_capture": sha256(Path(__file__)),
            "solar_capture": sha256(HERE / "capture_low_solar.py"),
            "finite_optics": sha256(solar / "finite_optics.py"),
            "slab": sha256(solar / "slab.py"),
            "control": sha256(CONTROL),
        },
        "output": {"path": output.name, "sha256": sha256(output)},
        "actual_direct_hours": actual,
        "covers": COVERS.tolist(),
        "boundary_closure_max_abs": float(closure),
        "covered_affine_scaling_max_abs": float(scaling),
    }
    (HERE / "solar-low-v3-actual-may.manifest.json").write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n"
    )
    print(f"actual_hours={actual}")
    print(f"passive {values.shape} boundary_closure={closure:.17g} cover_scaling={scaling:.17g}")


if __name__ == "__main__":
    main()
