"""Artifact-only V1 high-mass, actual-May solar cover qualifier.

It reconstructs the same independent mpmath slab response used for the V2
actual-May capture, but over V1's 4--11 kg m^-2 nodes and the prospective
cover support vector.  No engine asset or source is modified.
"""

import hashlib
import json
from pathlib import Path

import numpy as np

from capture_low_solar import V1, V1_LEN, V1_SHA256, primitives, response
from capture_low_solar_actual_may import CONTROL, effective_mu


HERE = Path(__file__).resolve().parent
MASS = 7.5 + 3.5 * np.cos(np.arange(33) * np.pi / 32)
# Retain already-qualified points, the observed ordinal-40 cover and f_q.
COVERS = np.asarray([0.0001, 0.027676284124843353, 0.04, 0.041538162382912414, 0.1])
OUT = HERE / "solar-high-v1-actual-cover.npz"
MANIFEST = HERE / "solar-high-v1-actual-cover.manifest.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def series_metrics(values: np.ndarray) -> tuple[float, float]:
    x = np.cos(np.arange(33) * np.pi / 32)
    dense = np.linspace(-1.0, 1.0, 257)
    tail = 0.0
    refinement = 0.0
    for mu in range(values.shape[1]):
        for cover in range(values.shape[2]):
            for band in range(5):
                for component in range(2):
                    full = np.polynomial.chebyshev.chebfit(x, values[:, mu, cover, band, component], 32)
                    coarse = np.polynomial.chebyshev.chebfit(x[::2], values[::2, mu, cover, band, component], 16)
                    tail = max(tail, float(np.abs(full[21:]).sum()))
                    refinement = max(refinement, float(np.abs(
                        np.polynomial.chebyshev.chebval(dense, full)
                        - np.polynomial.chebyshev.chebval(dense, coarse)
                    ).max()))
    return tail, refinement


def main() -> None:
    control = json.loads(CONTROL.read_text())
    actual = []
    for hour, request in enumerate(control["days"][0]["requests"]):
        forcing = request["forcing"]
        if forcing["sw_direct_vis_w_m2"] > 0 or forcing["sw_direct_nir_w_m2"] > 0:
            actual.append((hour, effective_mu(hour)))
    if any(mu is None for _, mu in actual):
        raise ValueError("direct forcing geometry")
    values = np.empty((33, len(actual), len(COVERS), 5, 3))
    for mass_index, mass in enumerate(MASS):
        for mu_index, (_hour, mu) in enumerate(actual):
            for cover_index, cover in enumerate(COVERS):
                for band, triple in enumerate(primitives()[0]):
                    values[mass_index, mu_index, cover_index, band] = response(
                        float(mass), True, triple, 0.10 if band == 0 else 0.18, float(cover), float(mu)
                    )
    albedos = np.asarray([0.10, 0.18, 0.18, 0.18, 0.18])
    closure = float(np.abs(values.sum(axis=-1) - albedos).max())
    reflected_change = values[..., 2] - albedos[None, None, None, :]
    covered = np.concatenate((values[..., :2], reflected_change[..., None]), axis=-1)
    affine = float(np.abs(covered / COVERS[None, None, :, None, None] - covered[:, :, :1] / COVERS[0]).max())
    tail, refinement = series_metrics(values)
    if not np.isfinite(values).all() or np.any(values[..., [0, 2]] < 0.0) or closure > 1e-12 or affine > 1e-12:
        raise ValueError("passivity, closure, or affine cover")
    np.savez_compressed(OUT, mass=MASS, covers=COVERS, hours=np.asarray([h for h, _ in actual]), direct_mu=np.asarray([m for _, m in actual]), result=values)
    if V1.stat().st_size != V1_LEN or sha256(V1) != V1_SHA256:
        raise ValueError("V1 immutable digest")
    manifest = {
        "schema": "openwepp.native-snow-v1-high-solar-cover-v1",
        "method": "independent mpmath slab; actual-May direct geometry; affine cover sweep",
        "v1_basis": {"bytes": V1_LEN, "sha256": V1_SHA256},
        "covers": COVERS.tolist(), "actual_direct_hours": actual,
        "boundary_closure_max_abs": closure, "covered_affine_scaling_max_abs": affine,
        "series_omitted_coeff_sum_max_abs": tail, "series_order32_minus_order16_max_abs": refinement,
        "output": {"path": OUT.name, "sha256": sha256(OUT)},
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    print(json.dumps(manifest, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
