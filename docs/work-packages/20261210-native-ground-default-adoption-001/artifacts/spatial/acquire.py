#!/usr/bin/env python3
"""Bounded NOAA GFS sflux message acquisition for the RME spatial diagnostic.

Each retained JSON file represents exactly one archive GRIB message, decoded at
the four ecCodes nearest grid points bracketing RME.  It is an input diagnostic,
not a forcing product or an interpolation prescription.

Example (the decoder is intentionally supplied outside the repository):

  PYTHONPATH=/tmp/rme-decoder LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu \\
    .venv/bin/python -Bu acquire.py 20240630 20240701 20240702 20240703
"""
from __future__ import annotations

import hashlib
import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime
from tempfile import NamedTemporaryFile
from pathlib import Path
from urllib.request import Request, urlopen

import eccodes as ec

ROOT = Path(__file__).resolve().parent
CACHE = ROOT / "cache"
LAT = 43.068584402488334
LON_EAST = 243.24110665529216
ARCHIVE = "https://noaa-gfs-bdp-pds.s3.amazonaws.com"
HOURS = (4, 5, 6, 28, 29, 30)
MEAN_FIELDS = {
    "PRATE": ("surface", "mean"),
    "DLWRF": ("surface", "mean"),
    "VBDSF": ("surface", "mean"),
    "VDDSF": ("surface", "mean"),
    "NBDSF": ("surface", "mean"),
    "NDDSF": ("surface", "mean"),
}
INSTANT_FIELDS = {
    "TMP": "2 m above ground",
    "SPFH": "2 m above ground",
    "UGRD": "10 m above ground",
    "VGRD": "10 m above ground",
    "PRES": "surface",
}
SCREEN_FIELDS = ("VBDSF", "VDDSF", "NBDSF", "NDDSF")
KEYS = (
    "packingType", "binaryScaleFactor", "decimalScaleFactor", "referenceValue",
    "bitsPerValue", "dataDate", "dataTime", "startStep", "endStep", "stepType",
    "units", "discipline", "parameterCategory", "parameterNumber", "gridType",
    "Ni", "Nj", "iScansNegatively", "jScansPositively",
)


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def source_url(day: str, hour: int) -> str:
    return f"{ARCHIVE}/gfs.{day}/00/atmos/gfs.t00z.sfluxgrbf{hour:03d}.grib2"


def get_index(day: str, hour: int) -> tuple[bytes, list[str]]:
    cached = CACHE / f"gfs-{day}-00-f{hour:03d}.idx"
    if cached.exists():
        raw = cached.read_bytes()
        return raw, raw.decode("utf-8").splitlines()
    url = source_url(day, hour)
    with urlopen(url + ".idx", timeout=90) as response:
        raw = response.read()
    # Exact source index bytes are retained once.  They anchor every matching
    # JSON message without retaining large GRIB objects.
    if not raw:
        raise ValueError(f"empty index {url}.idx")
    # Concurrent field requests may observe the name immediately. Link
    # only a complete file, then compare any other winner byte-for-byte.
    with NamedTemporaryFile(dir=CACHE) as stage:
        stage.write(raw)
        stage.flush()
        try:
            cached.hardlink_to(stage.name)
        except FileExistsError:
            if cached.read_bytes() != raw:
                raise ValueError(f"concurrent index digest mismatch {url}.idx") from None
    lines = raw.decode("utf-8").splitlines()
    if not lines:
        raise ValueError(f"empty index {url}.idx")
    return raw, lines


def match_line(lines: list[str], name: str, level: str, hour: int) -> int:
    if name in MEAN_FIELDS:
        start = ((hour - 1) // 6) * 6
        suffix = f":{name}:{level}:{start}-{hour} hour ave fcst:"
    else:
        suffix = f":{name}:{level}:{hour} hour fcst:"
    matches = [i for i, line in enumerate(lines) if line.endswith(suffix)]
    if len(matches) != 1:
        raise ValueError(f"expected one index record {suffix!r}, got {len(matches)}")
    return matches[0]


def range_get(url: str, start: int, end: int) -> bytes:
    request = Request(url, headers={"Range": f"bytes={start}-{end}"})
    with urlopen(request, timeout=120) as response:
        data = response.read()
        content_range = response.headers.get("Content-Range", "")
        if (response.status != 206 or len(data) != end - start + 1
                or not content_range.startswith(f"bytes {start}-{end}/")):
            raise ValueError(f"invalid range response {url} {start}-{end}")
    return data


def point_record(point, ni: int) -> dict[str, float | int]:
    # ecCodes indexes the regular grid row-major; x/y are zero-based grid axes.
    return {
        "index": int(point.index),
        "x": int(point.index) % ni,
        "y": int(point.index) // ni,
        "latitude_deg": float(point.lat),
        "longitude_deg_east": float(point.lon),
        "value": float(point.value),
        "distance_km": float(point.distance),
    }


def decode(day: str, hour: int, name: str, level: str, index_raw: bytes, lines: list[str]) -> dict:
    position = match_line(lines, name, level, hour)
    line = lines[position]
    start = int(line.split(":", 2)[1])
    end = int(lines[position + 1].split(":", 2)[1]) - 1
    url = source_url(day, hour)
    data = range_get(url, start, end)
    handle = ec.codes_new_from_message(data)
    try:
        metadata = {key: ec.codes_get(handle, key) for key in KEYS}
        if metadata["gridType"] != "regular_gg" or metadata["Ni"] <= 0:
            raise ValueError(f"unsupported grid {metadata['gridType']!r}")
        points = ec.codes_grib_find_nearest(handle, LAT, LON_EAST, False, 4)
        if len(points) != 4:
            raise ValueError(f"expected four nearest points, got {len(points)}")
        missing = ec.codes_get(handle, "missingValue")
        extracted = [point_record(point, metadata["Ni"]) for point in points]
        if any(point["value"] == missing for point in extracted):
            raise ValueError("missing selected spatial point")
        expected_start = ((hour - 1) // 6) * 6 if name in MEAN_FIELDS else hour
        expected_kind = "avg" if name in MEAN_FIELDS else "instant"
        if (metadata["dataDate"], metadata["dataTime"], metadata["startStep"],
                metadata["endStep"], metadata["stepType"]) != (
                    int(day), 0, expected_start, hour, expected_kind):
            raise ValueError(f"unexpected time metadata {metadata}")
        return {
            "schema": "rme-gfs-sflux-spatial-message-v1",
            "archive": "NOAA GFS BDP public S3",
            "target": {"latitude_deg": LAT, "longitude_deg_east": LON_EAST},
            "url": url,
            "index_sha256": sha256(index_raw),
            "index_line": line,
            "span": [start, end],
            "payload_sha256": sha256(data),
            "payload_bytes": len(data),
            "field": name,
            "field_kind": "mean" if name in MEAN_FIELDS else "instantaneous",
            "metadata": metadata,
            "points": extracted,
            "decoder": {"eccodes_api_version": ec.codes_get_api_version(), "npoints": 4},
        }
    finally:
        ec.codes_release(handle)


def acquire_one(args: tuple[str, int, str]) -> tuple[Path, bool]:
    day, hour, name = args
    level = MEAN_FIELDS.get(name, (INSTANT_FIELDS.get(name), "instant"))[0]
    if level is None:
        raise ValueError(f"unsupported field {name}")
    output = CACHE / f"gfs-{day}-00-f{hour:03d}-{name}.json"
    index_raw, lines = get_index(day, hour)
    if output.exists():
        return output, False
    row = decode(day, hour, name, level, index_raw, lines)
    with output.open("x") as handle:
        json.dump(row, handle, indent=2, sort_keys=True, allow_nan=False)
        handle.write("\n")
    return output, True


def main(argv: list[str]) -> None:
    all_fields = argv[:1] == ["--all-fields-f001-f048"]
    if all_fields:
        argv = argv[1:]
    days = argv or ["20240630", "20240701", "20240702", "20240703"]
    for day in days:
        datetime.strptime(day, "%Y%m%d")
    CACHE.mkdir(parents=True, exist_ok=True)
    hours = tuple(range(1, 49)) if all_fields else HOURS
    fields = tuple(MEAN_FIELDS) + tuple(INSTANT_FIELDS) if all_fields else SCREEN_FIELDS
    jobs = [(day, hour, name) for day in days for hour in hours for name in fields]
    # Five bounded archive requests meet the assigned download concurrency limit.
    with ThreadPoolExecutor(max_workers=5) as pool:
        completed = list(pool.map(acquire_one, jobs))
    for output, fetched in completed:
        print(json.dumps({"json_sha256": sha256(output.read_bytes()), "path": str(output),
                          "status": "fetched" if fetched else "preserved"}, sort_keys=True))
    print(json.dumps({"cache": str(CACHE), "fields": list(fields), "hours": list(hours),
                      "messages": len(completed)}, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1:])
