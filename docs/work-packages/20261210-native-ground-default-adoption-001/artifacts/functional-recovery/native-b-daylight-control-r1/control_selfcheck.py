#!/usr/bin/env python3
"""Read-only validation of the prescribed daylight input, before CLI execution."""
import copy
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
FR = HERE.parent
ROOT = HERE.parents[5]
FIELDS = ("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2",
          "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2")
Q = (7.250038311685556, 32.971220909912844,
     23.51412552970429, 29.648274029753253)


def pinned(path, digest):
    raw = path.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == digest, str(path)
    return raw


def daylight(hour, rate, latitude, longitude):
    """Independent scalar NOAA evaluation for the frozen 2024-05-01 site."""
    lat = math.radians(latitude)
    mask = [False, False]
    for i in range(3600 * rate):
        minute = hour * 60 + (i + .5) / rate / 60
        gamma = 2 * math.pi / 366 * (121 + (minute / 60 - 12) / 24)
        equation = 229.18 * (.000075 + .001868 * math.cos(gamma)
            - .032077 * math.sin(gamma) - .014615 * math.cos(2 * gamma)
            - .040849 * math.sin(2 * gamma))
        decl = (.006918 - .399912 * math.cos(gamma) + .070257 * math.sin(gamma)
            - .006758 * math.cos(2 * gamma) + .000907 * math.sin(2 * gamma)
            - .002697 * math.cos(3 * gamma) + .00148 * math.sin(3 * gamma))
        angle = math.radians((minute + equation + 4 * (longitude - 360)) / 4 - 180)
        cosine = math.sin(lat) * math.sin(decl) + math.cos(lat) * math.cos(decl) * math.cos(angle)
        if cosine > 0:
            mask[i // (1800 * rate)] = True
    return mask


def check_fields(original, candidate, masks):
    restored = copy.deepcopy(candidate)
    changed = 0
    rows = []
    for hour in range(24):
        old = original["days"][0]["requests"][hour]["forcing"]
        new = candidate["days"][0]["requests"][hour]["forcing"]
        count = sum(masks[hour])
        if hour >= 5:
            assert count == (0 if hour < 12 else 1 if hour == 12 else 2)
            for field, power in zip(FIELDS, Q, strict=True):
                assert new[field] == count / 2 * power, (hour + 1, field)
                clock = [power if lit else 0. for lit in masks[hour]]
                assert 3600 * new[field] == 1800 * sum(clock), (hour + 1, field, "energy")
                changed += new[field] != old[field]
                restored["days"][0]["requests"][hour]["forcing"][field] = old[field]
        rows.append({"hour": hour + 1, "mask": masks[hour], "groups": [new[f] for f in FIELDS]})
    assert changed == 48
    before = original["days"][0]["forcing_source"]
    after = restored["days"][0]["forcing_source"]
    assert "row14" in after["method"] and "prescribed illuminated-clock plateau" in after["method"]
    assert all("ASSUMED_FOR_EXECUTION" in text for text in after["assumptions"])
    after["method"], after["assumptions"] = before["method"], before["assumptions"]
    assert restored == original, "unapproved non-solar or identity change"
    return rows


def main():
    original = json.loads(pinned(FR / "native-b-cold-control-v2-hydraulic-r3.json",
        "a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22"))
    candidate = json.loads(pinned(HERE / "native-b-daylight-control-v2-r2.json",
        "366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72"))
    point = pinned(ROOT / "docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/snow-input/point.txt",
        "17f7711f39fb9fe9c41d1a2c0d654a19b96c97bfa070bb26d78aecd9070f051c")
    assert tuple(map(float, point.decode().splitlines()[13].split()[7:11])) == Q
    site = candidate["cold_support"]["site"]
    assert candidate["days"][0]["identity"]["utc_date"] == "2024-05-01"
    masks = [daylight(h, 16, site["latitude_deg"], site["longitude_deg"]) for h in range(24)]
    assert masks == [daylight(h, 4, site["latitude_deg"], site["longitude_deg"]) for h in range(24)]
    rows = check_fields(original, candidate, masks)
    corrupt = copy.deepcopy(candidate)
    corrupt["days"][0]["requests"][5]["forcing"][FIELDS[0]] = Q[0]
    try:
        check_fields(original, corrupt, masks)
    except AssertionError:
        pass
    else:
        raise AssertionError("wrong dark-hour placement escaped the validator")
    corrupt = copy.deepcopy(candidate)
    corrupt["days"][0]["requests"][0]["forcing"]["boundary_temperature_k"] += 1
    try:
        check_fields(original, corrupt, masks)
    except AssertionError:
        pass
    else:
        raise AssertionError("non-solar input mutation escaped the validator")
    corrupt = copy.deepcopy(candidate)
    forcing = corrupt["days"][0]["requests"][13]["forcing"]
    forcing[FIELDS[0]], forcing[FIELDS[1]] = forcing[FIELDS[1]], forcing[FIELDS[0]]
    try:
        check_fields(original, corrupt, masks)
    except AssertionError:
        pass
    else:
        raise AssertionError("swapped bands escaped the validator")
    corrupt = copy.deepcopy(candidate)
    corrupt["days"][0]["requests"][12]["forcing"][FIELDS[0]] = Q[0]
    try:
        check_fields(original, corrupt, masks)
    except AssertionError:
        pass
    else:
        raise AssertionError("doubled sunrise power escaped the validator")
    wrong_masks = copy.deepcopy(masks)
    wrong_masks[12] = [True, True]
    try:
        check_fields(original, candidate, wrong_masks)
    except AssertionError:
        pass
    else:
        raise AssertionError("wrong illuminated count escaped the validator")
    print(json.dumps({"result": "PASS", "physical_changed_leaves": 48,
        "negative_controls": ["dark-hour SW", "non-solar forcing", "swapped bands",
                              "doubled sunrise", "wrong illuminated count"], "hours": rows}))


if __name__ == "__main__":
    main()
