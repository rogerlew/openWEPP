"""Independent byte-custody check of the prescribed cold raw basis; no trajectory."""
import hashlib
import json
from pathlib import Path

import numpy as np
from scipy.io import netcdf_file


def checked_bytes(path, expected):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"source digest: {path}")
    return data


def main():
    root = Path(__file__).resolve().parents[5]
    adoption = root / "docs/work-packages/20261210-native-ground-default-adoption-001"
    snow = root / "docs/work-packages/20261212-native-inputs-snow-composition-001"
    thermal = snow / "artifacts/resolved/thermal.npz"
    solar = adoption / "inputs/snicar/snicar_optics_5bnd_c090915.nc"
    checked_bytes(thermal, "a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712")
    checked_bytes(solar, "a17f1b42616ce0b5c0534ccc0f92c33f0020db574bcc2888d326c7da6b69c305")
    chunks = [b"OPENWEPP_COLD_RAW_BASIS_V1\0"]
    with np.load(thermal, allow_pickle=False) as archive:
        for name, shape in (("mass", (33,)), ("nodes", (4336, 2)),
                            ("result", (4336, 2, 33, 4))):
            values = archive[name]
            if values.shape != shape or values.dtype.str != "<f8" or not values.flags.c_contiguous:
                raise ValueError(f"raw array shape/dtype/order: {name}")
            if not np.isfinite(values).all():
                raise ValueError(f"nonfinite raw array: {name}")
            chunks.append(values.tobytes(order="C"))
    with netcdf_file(solar, "r", mmap=False) as dataset:
        for source in ("drc", "dfs"):
            columns = []
            for field in ("ext_cff_mss", "ss_alb", "asm_prm"):
                variable = dataset.variables[f"{field}_ice_{source}"]
                if variable.shape != (5, 1471) or variable.dimensions != ("wvl", "radius_um"):
                    raise ValueError("solar axes")
                columns.append(variable[:, 70].copy())
            values = np.asarray(np.column_stack(columns), dtype="<f8")
            if not np.isfinite(values).all():
                raise ValueError("nonfinite solar data")
            chunks.append(values.tobytes(order="C"))
    weights = np.asarray([
        [.49352158521175, .18099494230665, .12094898498813, .20453448749347],
        [.58581507618433, .20156903770812, .10917889346386, .10343699264369],
    ], dtype="<f8")
    chunks.append(weights.tobytes(order="C"))
    data = b"".join(chunks)
    digest = hashlib.sha256(data).hexdigest()
    if len(data) != 9227603 or digest != "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7":
        raise ValueError(f"encoded basis mismatch: {len(data)} {digest}")
    print(json.dumps({"result": "PASS", "bytes": len(data), "sha256": digest}))


if __name__ == "__main__":
    main()
