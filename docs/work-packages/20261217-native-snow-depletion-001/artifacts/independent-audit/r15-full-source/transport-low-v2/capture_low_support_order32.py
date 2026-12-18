"""Independent order-32 spectral capture on the retained 1--4 mass support.

This intentionally reuses the reviewed full-spectrum transport implementation.
It changes only the Chebyshev covered-mass interval; transport.MASS remains
0.4 times covered mass because the reviewed slab-depth calculation contains an
explicit 0.4 divisor.
"""

from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import sys

import numpy as np

REPO = Path(__file__).resolve().parents[5]
RETAINED = REPO / (
    "docs/work-packages/20261212-native-inputs-snow-composition-001/"
    "artifacts/resolved"
)
sys.path.insert(0, str(RETAINED))

import resolved_transport as transport  # noqa: E402


HERE = Path(__file__).resolve().parent
MASS = 2.5 + 1.5 * np.cos(np.arange(33) * np.pi / 32)


def main() -> None:
    transport.MASS = tuple(0.4 * MASS)
    # Same Gauss-Legendre panel map, independently extended to order 32.
    # The historical helper intentionally accepts only its old 8/16 protocol.
    x, w = transport.roots_legendre(32)
    nodes = np.array([
        ((a+b)/2+(b-a)/2*u, (b-a)/2*v)
        for a, b in transport.panels() for u, v in zip(x, w, strict=True)
    ])
    result = np.empty((len(nodes), 2, len(MASS), 4))
    with ProcessPoolExecutor(max_workers=8) as pool:
        for index, (metadata, levels) in enumerate(
            pool.map(transport.solve, nodes[:, 0], chunksize=3)
        ):
            if index % 300 == 0:
                print(index, len(nodes), flush=True)
            values = np.asarray(levels)
            if (
                metadata[0] != nodes[index, 0]
                or not np.isfinite(values).all()
                or abs(values[:, :, 5:]).max() > 1e-8
            ):
                raise ValueError("raw transport qualification")
            reflection, _discard, absorption, transmission, face = np.moveaxis(
                values[:, :, :5], 2, 0
            )
            reflection = face
            denominator = 1 - 0.04 * reflection
            result[index] = np.stack(
                [
                    (1 - transmission - reflection)
                    * (1 + 0.04 * transmission / denominator),
                    0.96 * transmission / denominator,
                    0.96 * (1 - transmission - reflection) / denominator,
                    absorption * (1 + 0.04 * transmission / (1 - 0.04 * face)),
                ],
                axis=-1,
            )
    if not np.all((result >= 0) & (result <= 1)):
        raise ValueError("passivity")
    np.savez_compressed(HERE / "thermal-low-v2-order32.npz", mass=MASS, result=result, nodes=nodes)
    print("passive", result.shape, flush=True)


if __name__ == "__main__":
    main()
