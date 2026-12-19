"""Fresh 65-node square-root-mass primitive capture for the NG45 V3 candidate."""

from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import sys
import hashlib
import json
import platform

import numpy as np

REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(REPO / "docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved"))
import resolved_transport as transport  # noqa: E402

HERE = Path(__file__).resolve().parent
MASS = (0.5 + 0.5 * np.cos(np.arange(64, -1, -1) * np.pi / 64)) ** 2


def main() -> None:
    order = int(sys.argv[1]) if len(sys.argv) == 2 else 32
    if order not in (16, 32):
        raise ValueError("order must be 16 or 32")
    transport.MASS = tuple(0.4 * MASS)
    # Preserve the predecessor's panel map; the old helper admits only 8/16.
    quadrature_x, quadrature_w = transport.roots_legendre(order)
    nodes = np.array([
        ((a + b) / 2 + (b - a) / 2 * u, (b - a) / 2 * v)
        for a, b in transport.panels()
        for u, v in zip(quadrature_x, quadrature_w, strict=True)
    ])
    source_paths = [Path(__file__), Path(transport.__file__),
                    Path(sys.modules["slab"].__file__),
                    Path(sys.modules["optics"].__file__), Path(transport.ICE_TABLE)]
    manifest = {
        "order": order, "python": platform.python_version(),
        "numpy": np.__version__, "miepython": transport.miepython.__version__,
        "scipy": sys.modules["scipy"].__version__,
        "sources": {str(path): hashlib.sha256(path.read_bytes()).hexdigest()
                    for path in source_paths},
        "mass_nodes": MASS.tolist(), "coordinate": "eta=2*sqrt(m/(1 kg m^-2))-1", "mass_node_count": 65, "nested_comparison_node_count": 33, "spectral_nodes": len(nodes),
        "primitive_fields": list(transport.FIELDS[:5]),
        "residual_fields": list(transport.FIELDS[5:]),
    }
    (HERE / f"unresolved-common-node-sqrt65-order{order}-source.json").write_text(
        json.dumps(manifest, indent=2) + "\n")
    primitive = np.empty((len(nodes), 2, len(MASS), 5))
    residuals = np.empty((len(nodes), 2, len(MASS), 6))
    metadata_rows = []
    with ProcessPoolExecutor(max_workers=8) as pool:
        for index, (metadata, levels) in enumerate(pool.map(transport.solve, nodes[:, 0], chunksize=3)):
            if index % 300 == 0:
                print(index, len(nodes), flush=True)
            values = np.asarray(levels)
            if metadata[0] != nodes[index, 0] or not np.isfinite(values).all():
                raise ValueError("unresolved primitive transport source failure")
            primitive[index] = values[:, :, :5]
            residuals[index] = values[:, :, 5:]
            metadata_rows.append(metadata)
    raw_path = HERE / f"unresolved-common-node-sqrt65-thermal-order{order}-raw.npz"
    np.savez_compressed(
        raw_path,
        mass=MASS,
        nodes=nodes,
        primitive=primitive,
        residuals=residuals,
        metadata=np.asarray(metadata_rows),
    )
    residual_abs = np.abs(residuals)
    worst_flat = int(np.argmax(residual_abs))
    worst = tuple(int(value) for value in np.unravel_index(worst_flat, residual_abs.shape))
    print(
        {
            "raw": str(raw_path),
            "residual_abs_min": float(residual_abs.min()),
            "residual_abs_max": float(residual_abs.max()),
            "worst_residual_index": worst,
        },
        flush=True,
    )
    if residual_abs.max() > 1e-8:
        raise ValueError("unresolved primitive residual qualification")
    reflection = primitive[..., 4]
    transmission = primitive[..., 3]
    absorption = primitive[..., 2]
    if not np.all((reflection >= 0) & (transmission >= 0) & (absorption >= 0) & (reflection + transmission <= 1)):
        raise ValueError("unresolved primitive passivity")
    denominator = 1 - 0.04 * reflection
    factors = np.stack([
        (1 - transmission - reflection) * (1 + 0.04 * transmission / denominator),
        0.96 * transmission / denominator,
        0.96 * (1 - transmission - reflection) / denominator,
        absorption * (1 + 0.04 * transmission / denominator),
    ], axis=-1)
    if not np.all(np.isfinite(factors)):
        raise ValueError("unresolved factor finiteness")
    np.savez_compressed(HERE / f"unresolved-common-node-sqrt65-thermal-order{order}.npz", mass=MASS, nodes=nodes, primitive=primitive, factors=factors)
    print("passive", primitive.shape, factors.shape, flush=True)


if __name__ == "__main__":
    main()
