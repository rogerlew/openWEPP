"""Reconstruct diagnostic soil water support from the retained NOAA analysis."""
import hashlib
import json
from decimal import Decimal as D
from pathlib import Path

import eccodes as ec
import pyproj

ROOT = Path(__file__).resolve().parent
URL = "https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.20240501/00/atmos/gfs.t00z.sfluxgrbf000.grib2"
INDEX = "edda495744a8b833d1135ba22c4ad1f6d9303e6fa41a0a8d6a53bb74401612c2"
COLUMN = "40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8"


def checked(path, digest):
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f"source mismatch {path}")
    return path


def extract():
    source = ROOT.parents[2] / "20261210-native-ground-default-adoption-001/inputs/data-review"
    pit = checked(source / "rme-owner-20261211/douglas-fir-nrp1-selected-inputs.json",
                  "bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929")
    profile = json.loads(pit.read_text())
    xy = [float(profile["profile"][key].replace(",", ""))
          for key in ("Easting (m)", "Northing (m)")]
    lon, lat = pyproj.Transformer.from_crs(26911, 4326, always_xy=True).transform(*xy)
    lines = checked(ROOT / "f000.idx", INDEX).read_text().splitlines()
    offsets = [int(line.split(":")[1]) for line in lines]
    fields = []
    with checked(ROOT / "column.grib2", COLUMN).open("rb") as stream:
        for i in range(6, 24):
            handle = ec.codes_grib_new_from_file(stream)
            try:
                keys = ["dataDate", "dataTime", "step", "gridType"]
                if [ec.codes_get(handle, k) for k in keys] != [20240501, 0, 0, "regular_gg"]:
                    raise ValueError("wrong grid or time")
                if stream.tell() != offsets[i+1] - offsets[6]:
                    raise ValueError("index mismatch")
                point = ec.codes_grib_find_nearest(handle, lat, lon % 360)[0]
                cell = {k: point[k] for k in ("lat", "lon", "index", "distance")}
                if i == 6:
                    location = cell
                if cell != location or point.value == ec.codes_get(handle, "missingValue"):
                    raise ValueError("missing or incompatible grid cell")
                fields.append(dict(record=lines[i], value=point.value,
                                   units=ec.codes_get(handle, "units")))
            finally:
                ec.codes_release(handle)
    depths = list(map(D, ("0", ".1", ".4", "1", "2")))
    layers = []
    for row in profile["rows"]:
        top, bottom, dz = (D(row[k]) for k in ("Depth Min (m)", "Depth Max (m)", "Horizon Depth (m)"))
        parts = []
        for j, (a, b) in enumerate(zip(depths, depths[1:])):
            overlap = min(b, bottom) - max(a, top)
            if overlap <= 0:
                continue
            t, total, liquid = [D(str(v["value"])) for v in fields[2+3*j:5+3*j]]
            if not (t > D("273.15") and 0 <= liquid == total <= 1):
                raise ValueError("outside unfrozen diagnostic")
            parts.append((overlap, t, overlap * total * 1000))
        if sum(part[0] for part in parts) != dz:
            raise ValueError("incomplete layer")
        layers.append(dict(top_m=top, dz_m=dz, parts_dz_m_T_K_water_kg_m2=parts))
    mass = sum(part[2] for layer in layers for part in layer["parts_dz_m_T_K_water_kg_m2"])
    if mass != sum(D(str(fields[i]["value"])) * width
                   for i, width in zip((3, 6, 9, 12), (100, 300, 600, 420))):
        raise ValueError("column water mismatch")
    return dict(role="DIAGNOSTIC_ONLY", url=URL, inclusive_range=[offsets[6], offsets[24]-1],
                sha256=COLUMN, index_sha256=INDEX, eccodes=ec.codes_get_api_version(),
                pyproj=pyproj.__version__, pit_lon_lat=[lon, lat], cell_distance_km=location,
                records=fields, overlaps=layers, water_kg_m2=mass)


if __name__ == "__main__":
    print(json.dumps(extract(), indent=2, default=str, allow_nan=False))
