#!/usr/bin/env python3
"""Independently authenticate the retained 2022-06-22 GFS point messages.

This deliberately does not import the acquisition or screening code.  It reads
the retained index and JSON claims, downloads a fresh index and the claimed
range from NOAA for every retained message, and decodes that fresh message.
No GRIB payload is retained by this audit.
"""
from __future__ import annotations

import hashlib
import json
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from urllib.request import Request, urlopen

import eccodes as ec


ROOT = Path(__file__).resolve().parent
CACHE = ROOT / "cache"
DAY = "20220622"
FIELDS = ("PRATE", "DLWRF", "VBDSF", "VDDSF", "NBDSF", "NDDSF",
          "TMP", "SPFH", "UGRD", "VGRD", "PRES")
SOLAR = {"VBDSF", "VDDSF", "NBDSF", "NDDSF"}
HOURS = tuple(range(1, 49))
URL = "https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.{}/00/atmos/gfs.t00z.sfluxgrbf{:03}.grib2"
KEYS = ("packingType", "binaryScaleFactor", "decimalScaleFactor", "referenceValue",
        "bitsPerValue", "dataDate", "dataTime", "startStep", "endStep", "stepType",
        "units", "discipline", "parameterCategory", "parameterNumber", "gridType",
        "Ni", "Nj", "iScansNegatively", "jScansPositively")


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def get(url: str) -> bytes:
    with urlopen(url, timeout=120) as response:
        return response.read()


def get_range(url: str, start: int, end: int) -> bytes:
    with urlopen(Request(url, headers={"Range": f"bytes={start}-{end}"}), timeout=120) as response:
        raw = response.read()
        content_range = response.headers.get("Content-Range", "")
        if response.status != 206 or len(raw) != end - start + 1:
            raise ValueError(f"bad range length {url} {start}-{end}")
        if not content_range.startswith(f"bytes {start}-{end}/"):
            raise ValueError(f"bad content range {content_range!r}")
        return raw


def row(hour: int, field: str) -> dict:
    path = CACHE / f"gfs-{DAY}-00-f{hour:03d}-{field}.json"
    return json.loads(path.read_text())


def line_span(lines: list[str], claimed: dict) -> tuple[int, int]:
    try:
        position = lines.index(claimed["index_line"])
    except ValueError as exc:
        raise ValueError("cached index line absent from fresh index") from exc
    if position + 1 == len(lines):
        raise ValueError("selected record is last index row; no bounded range")
    start = int(lines[position].split(":", 2)[1])
    end = int(lines[position + 1].split(":", 2)[1]) - 1
    return start, end


def solar_code(value: float, metadata: dict) -> int:
    # GFS may select E=3 or E=4 per message.  Recover the non-negative
    # post-reference GRIB integer and require an exact decoder float
    # round-trip through that message's stated E/D lattice -- no tolerance.
    reference = metadata["referenceValue"]
    binary = metadata["binaryScaleFactor"]
    decimal = metadata["decimalScaleFactor"]
    if reference != 0 or decimal != 3 or binary < 0:
        raise ValueError("unexpected solar lattice")
    step = 2 ** binary
    code = round(value * (10 ** decimal) / step - reference)
    if code < 0 or (reference + code * step) * (10 ** -decimal) != value:
        raise ValueError(f"off exact solar lattice {value!r}")
    return code


def verify(hour: int, field: str, fresh_index: bytes) -> dict:
    claimed = row(hour, field)
    idx_path = CACHE / f"gfs-{DAY}-00-f{hour:03d}.idx"
    retained_index = idx_path.read_bytes()
    if retained_index != fresh_index:
        raise ValueError("fresh index differs from retained index")
    if digest(fresh_index) != claimed["index_sha256"]:
        raise ValueError("index digest differs from JSON")
    lines = fresh_index.decode("utf-8").splitlines()
    start, end = line_span(lines, claimed)
    if claimed["span"] != [start, end]:
        raise ValueError(f"JSON span {claimed['span']!r} != fresh span {[start, end]!r}")
    raw = get_range(claimed["url"], start, end)
    if digest(raw) != claimed["payload_sha256"] or len(raw) != claimed["payload_bytes"]:
        raise ValueError("raw message digest or byte count differs from JSON")
    handle = ec.codes_new_from_message(raw)
    try:
        metadata = {key: ec.codes_get(handle, key) for key in KEYS}
        if metadata != claimed["metadata"]:
            raise ValueError("decoded metadata differs from JSON")
        target = claimed["target"]
        points = ec.codes_grib_find_nearest(handle, target["latitude_deg"], target["longitude_deg_east"], False, 4)
        if len(points) != 4 or len(claimed["points"]) != 4:
            raise ValueError("not four selected points")
        solar_codes = []
        for ordinal, (actual, saved) in enumerate(zip(points, claimed["points"], strict=True)):
            actual_map = {"index": int(actual.index), "x": int(actual.index) % metadata["Ni"],
                          "y": int(actual.index) // metadata["Ni"], "latitude_deg": float(actual.lat),
                          "longitude_deg_east": float(actual.lon), "value": float(actual.value),
                          "distance_km": float(actual.distance)}
            if actual_map != saved:
                raise ValueError(f"ordered point {ordinal} differs")
            if field in SOLAR:
                solar_codes.append(solar_code(actual_map["value"], metadata))
        return {"hour": hour, "field": field, "span": [start, end], "payload_sha256": digest(raw),
                "solar_codes": solar_codes}
    finally:
        ec.codes_release(handle)


def main() -> None:
    expected = {(hour, field) for hour in HOURS for field in FIELDS}
    actual = set()
    for path in CACHE.glob(f"gfs-{DAY}-00-f*-*.json"):
        bits = path.stem.split("-")
        actual.add((int(bits[3][1:]), bits[4]))
    if actual != expected:
        raise ValueError(f"expected 528 cached messages; missing={sorted(expected-actual)!r} extra={sorted(actual-expected)!r}")
    indexes = {}
    for hour in HOURS:
        retained = (CACHE / f"gfs-{DAY}-00-f{hour:03d}.idx").read_bytes()
        fresh = get(URL.format(DAY, hour) + ".idx")
        if fresh != retained:
            raise ValueError(f"fresh index differs for hour {hour}")
        indexes[hour] = fresh
    jobs = [(hour, field) for hour in HOURS for field in FIELDS]
    results = []
    with ThreadPoolExecutor(max_workers=5) as pool:
        pending = [pool.submit(verify, hour, field, indexes[hour]) for hour, field in jobs]
        for future in as_completed(pending):
            results.append(future.result())
    results.sort(key=lambda item: (item["hour"], item["field"]))
    solar = [item for item in results if item["field"] in SOLAR]
    print(json.dumps({"status": "PASS", "day": DAY, "records": len(results), "indexes": len(indexes),
                      "solar_lattice_records": len(solar), "solar_code_sha256": digest(
                          json.dumps(solar, sort_keys=True, separators=(",", ":")).encode()),
                      "eccodes_api_version": ec.codes_get_api_version()}, sort_keys=True))


if __name__ == "__main__":
    main()
