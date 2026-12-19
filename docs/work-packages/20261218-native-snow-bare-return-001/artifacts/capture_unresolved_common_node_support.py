"""Capture a separate 0--1 kg m^-2 unresolved finite-slab thermal basis."""

from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import sys

import numpy as np

REPO = Path(__file__).resolve().parents[4]
RETAINED = REPO / (
    "docs/work-packages/20261212-native-inputs-snow-composition-001/"
    "artifacts/resolved"
)
sys.path.insert(0, str(RETAINED))

import resolved_transport as transport  # noqa: E402


HERE = Path(__file__).resolve().parent
MASS = 0.5 + 0.5 * np.cos(np.arange(32, -1, -1) * np.pi / 32)


def main() -> None:
    transport.MASS = tuple(0.4 * MASS)
    nodes = transport.rule(16)
    result = np.empty((len(nodes), 2, len(MASS), 4))
    with ProcessPoolExecutor(max_workers=8) as pool:
        for index, (metadata, levels) in enumerate(pool.map(transport.solve, nodes[:, 0], chunksize=3)):
            values = np.asarray(levels)
            if metadata[0] != nodes[index, 0] or not np.isfinite(values).all() or abs(values[:, :, 5:]).max() > 1e-8:
                raise ValueError("unresolved raw transport qualification")
            reflection, _discard, absorption, transmission, face = np.moveaxis(values[:, :, :5], 2, 0)
            reflection = face
            denominator = 1 - 0.04 * reflection
            result[index] = np.stack([
                (1 - transmission - reflection) * (1 + 0.04 * transmission / denominator),
                0.96 * transmission / denominator,
                0.96 * (1 - transmission - reflection) / denominator,
                absorption * (1 + 0.04 * transmission / denominator),
            ], axis=-1)
    if not np.all((result >= 0) & (result <= 1)):
        raise ValueError("unresolved transport passivity")
    np.savez_compressed(HERE / "unresolved-common-node-thermal.npz", mass=MASS, result=result, nodes=nodes)
    print("passive", result.shape, flush=True)


if __name__ == "__main__":
    main()
