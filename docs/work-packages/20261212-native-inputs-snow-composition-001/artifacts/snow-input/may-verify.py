#!/usr/bin/env python3
"""Independent diagnostic audit of the retained May 2024 RME solar replay.

No producer, phase, or Direct code is imported.  Fresh NOAA bytes are compared
to the retained cache, then the site rates are reconstructed with exact
rational arithmetic.  This remains an input diagnostic only.
"""
from __future__ import annotations

import hashlib
import json
from concurrent.futures import ThreadPoolExecutor, as_completed
from fractions import Fraction as Q
from pathlib import Path
from urllib.request import Request, urlopen

import eccodes as ec

HERE = Path(__file__).resolve().parent
CACHE = HERE / "cache"
DAY = "20240501"
FIELDS = ("VBDSF", "VDDSF", "NBDSF", "NDDSF")
NODES = (1230876, 1230875, 1227804, 1227803)
SITE = (Q("43.068584402488334"), Q("243.24110665529216"))
LAT = (Q("43.05238896541755"), Q("43.16953831921985"))
LON = (Q("243.1640628378246"), Q("243.2812503379874"))
URL = "https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.{}/00/atmos/gfs.t00z.sfluxgrbf{:03}.grib2"
KEYS = ("packingType", "binaryScaleFactor", "decimalScaleFactor", "referenceValue",
        "bitsPerValue", "dataDate", "dataTime", "startStep", "endStep", "stepType",
        "units", "discipline", "parameterCategory", "parameterNumber", "gridType",
        "Ni", "Nj", "iScansNegatively", "jScansPositively")


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def fetch(url: str) -> bytes:
    with urlopen(url, timeout=120) as response:
        return response.read()


def ranged(url: str, first: int, last: int) -> bytes:
    with urlopen(Request(url, headers={"Range": f"bytes={first}-{last}"}), timeout=120) as response:
        body = response.read()
        if response.status != 206 or len(body) != last-first+1:
            raise ValueError("invalid range response")
        if not response.headers.get("Content-Range", "").startswith(f"bytes {first}-{last}/"):
            raise ValueError("invalid Content-Range")
        return body


def cached(hour: int, field: str) -> dict:
    return json.loads((CACHE / f"gfs-{DAY}-00-f{hour:03d}-{field}.json").read_text())


def code(value: float, metadata: dict) -> int:
    # Integer post-reference lattice coordinate; strict float round-trip.
    if metadata["referenceValue"] != 0 or metadata["decimalScaleFactor"] != 3:
        raise ValueError("unexpected solar lattice")
    quantum = 2 ** metadata["binaryScaleFactor"]
    result = round(value * 1000 / quantum)
    if result < 0 or result * quantum * 0.001 != value:
        raise ValueError("off lattice")
    return result


def audit_one(hour: int, field: str, fresh_index: bytes) -> dict:
    saved = cached(hour, field)
    retained = (CACHE / f"gfs-{DAY}-00-f{hour:03d}.idx").read_bytes()
    if fresh_index != retained or sha(fresh_index) != saved["index_sha256"]:
        raise ValueError("index identity")
    lines = fresh_index.decode().splitlines()
    try:
        position = lines.index(saved["index_line"])
    except ValueError as exc:
        raise ValueError("missing selected index row") from exc
    if position + 1 == len(lines):
        raise ValueError("unbounded final index row")
    first = int(lines[position].split(":", 2)[1])
    last = int(lines[position+1].split(":", 2)[1])-1
    if saved["span"] != [first, last]:
        raise ValueError("span identity")
    payload = ranged(saved["url"], first, last)
    if sha(payload) != saved["payload_sha256"] or len(payload) != saved["payload_bytes"]:
        raise ValueError("payload identity")
    handle = ec.codes_new_from_message(payload)
    try:
        metadata = {key: ec.codes_get(handle, key) for key in KEYS}
        if metadata != saved["metadata"]:
            raise ValueError("metadata identity")
        target = saved["target"]
        actual = ec.codes_grib_find_nearest(handle, target["latitude_deg"], target["longitude_deg_east"], False, 4)
        if len(actual) != 4 or len(saved["points"]) != 4:
            raise ValueError("four points")
        codes = []
        for ordinal, (point, prior) in enumerate(zip(actual, saved["points"], strict=True)):
            got = {"index": int(point.index), "x": int(point.index) % metadata["Ni"],
                   "y": int(point.index) // metadata["Ni"], "latitude_deg": float(point.lat),
                   "longitude_deg_east": float(point.lon), "value": float(point.value),
                   "distance_km": float(point.distance)}
            if got != prior:
                raise ValueError(f"ordered point {ordinal}")
            codes.append(code(got["value"], metadata))
        return {"hour": hour, "field": field, "codes": codes}
    finally:
        ec.codes_release(handle)


def weights() -> tuple[Q, Q, Q, Q]:
    a = (SITE[0]-LAT[0])/(LAT[1]-LAT[0])
    b = (SITE[1]-LON[0])/(LON[1]-LON[0])
    return ((1-a)*b, (1-a)*(1-b), a*b, a*(1-b))


def fit(prefix: list[Q], radius: list[Q]) -> list[Q]:
    sums = [Q(0)]
    for value in prefix:
        sums.append(sums[-1]+value)
    output = []
    for j in range(5):
        candidate = max(min((sums[b]-sums[a])/(b-a) for b in range(j+1, 6)) for a in range(j+1))
        chosen = min(prefix[-1], candidate)
        if abs(chosen-prefix[j]) >= radius[j]:
            raise ValueError("strict packing cell")
        output.append(chosen)
    return output+[prefix[-1]]


def source_prefix(hour: int, field: str) -> tuple[list[Q], Q]:
    row = cached(hour, field)
    metadata = row["metadata"]
    if (row["field"] != field or metadata["dataDate"] != int(DAY) or metadata["endStep"] != hour
            or metadata["startStep"] != ((hour-1)//6)*6 or metadata["stepType"] != "avg"):
        raise ValueError("time support")
    quantum = 2 ** metadata["binaryScaleFactor"]
    # Each six-hour accumulated-mean group restarts at its startStep: convert
    # its j-hour mean to the prefix integral relative to that group, not to
    # cycle hour zero.
    duration = hour-metadata["startStep"]
    return [Q(duration*code(next(p for p in row["points"] if p["index"] == node)["value"], metadata)*quantum, 1000)
            for node in NODES], Q(duration*quantum, 2000)


def sunset(field: str, w: tuple[Q, Q, Q, Q]) -> list[Q]:
    source = [source_prefix(h, field) for h in range(1, 7)]
    centers, radii = zip(*source, strict=True)
    lower, upper = [], []
    for node in range(4):
        lower.append(max(x[node]-r for x, r in zip(centers[2:], radii[2:], strict=True)))
        upper.append(min(x[node]+r for x, r in zip(centers[2:], radii[2:], strict=True)))
    if any(a >= b for a, b in zip(lower, upper, strict=True)):
        raise ValueError("disjoint sunset node")
    total = sum(x*y for x, y in zip(w, centers[-1], strict=True))
    lo, hi = sum(x*y for x, y in zip(w, lower, strict=True)), sum(x*y for x, y in zip(w, upper, strict=True))
    if not lo < total < hi:
        raise ValueError("sunset site cell")
    t = (total-lo)/(hi-lo)
    end = [a+t*(b-a) for a, b in zip(lower, upper, strict=True)]
    values = [list(centers[h]) if h < 2 else end for h in range(6)]
    last = [Q(0)]*4
    rates = []
    for current, encoded, radius in zip(values, centers, radii, strict=True):
        if any(abs(x-y) >= radius or x < z for x, y, z in zip(current, encoded, last, strict=True)):
            raise ValueError("sunset support")
        rates.append(sum(x*(y-z) for x, y, z in zip(w, current, last, strict=True)))
        last = current
    if sum(rates) != total:
        raise ValueError("sunset endpoint")
    return rates


def rates(field: str, w: tuple[Q, Q, Q, Q]) -> list[Q]:
    output = sunset(field, w)
    for start in (6, 12, 18):
        raw = [source_prefix(start+h, field) for h in range(1, 7)]
        centers, radii = zip(*raw, strict=True)
        nodes = [fit([row[node] for row in centers], list(radii)) for node in range(4)]
        last = [Q(0)]*4
        for h in range(6):
            current = [nodes[node][h] for node in range(4)]
            output.append(sum(x*(y-z) for x, y, z in zip(w, current, last, strict=True)))
            last = current
    if any(value < 0 for value in output) or any(output[3:12]):
        raise ValueError("night support")
    return output


def main() -> None:
    expected = {(h, f) for h in range(1, 25) for f in FIELDS}
    actual = {(int(p.stem.split("-")[3][1:]), p.stem.split("-")[4]) for p in CACHE.glob(f"gfs-{DAY}-00-f*-*.json")}
    if actual != expected:
        raise ValueError("incomplete cached solar grid")
    indexes = {}
    for hour in range(1, 25):
        fresh = fetch(URL.format(DAY, hour)+".idx")
        if fresh != (CACHE/f"gfs-{DAY}-00-f{hour:03d}.idx").read_bytes():
            raise ValueError(f"fresh index {hour}")
        indexes[hour] = fresh
    results = []
    with ThreadPoolExecutor(max_workers=4) as pool:
        futures = [pool.submit(audit_one, hour, field, indexes[hour]) for hour, field in sorted(expected)]
        for future in as_completed(futures):
            results.append(future.result())
    w = weights()
    rebuilt = {field: rates(field, w) for field in FIELDS}
    retained = {field: [Q(x) for x in values] for field, values in json.loads((HERE/"solar.json").read_text()).items()}
    if rebuilt != retained:
        raise ValueError("retained solar rates differ")
    point = [line.split() for line in (HERE/"point.txt").read_text().splitlines()]
    if len(point) != 24 or any(len(row) != 11 for row in point):
        raise ValueError("point shape")
    for column, field in enumerate(FIELDS, 7):
        if [float(row[column]).hex() for row in point] != [float(v).hex() for v in rebuilt[field]]:
            raise ValueError("point solar projection")
    precipitation = [(hour+1, Q(row[5])) for hour, row in enumerate(point) if Q(row[5])]
    results.sort(key=lambda x: (x["hour"], x["field"]))
    print(json.dumps({"status": "PASS", "messages": len(results), "indexes": len(indexes),
                      "solar_code_sha256": sha(json.dumps(results, sort_keys=True, separators=(",", ":")).encode()),
                      "night_zero_hours": "04-12 UTC", "precipitation_nonzero_hours": [h for h, _ in precipitation],
                      "precipitation_depth_kg_m2": str(sum(value*3600 for _, value in precipitation)),
                      "solar_energy_j_m2": {k: str(sum(v)*3600) for k, v in rebuilt.items()},
                      "eccodes_api_version": ec.codes_get_api_version()}, sort_keys=True))


if __name__ == "__main__":
    main()
