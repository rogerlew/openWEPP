#!/usr/bin/env python3
"""Independent raw-REAL4 reconstruction for the retained p313 QA2 trace."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import struct
from collections import Counter, defaultdict
from pathlib import Path


LINE = re.compile(
    r"^(?P<tag>\S+) y=\s*(?P<year>-?\d+) d=\s*(?P<day>-?\d+) "
    r"p=\s*(?P<plane>-?\d+) (?:(?:v=\s*(?P<value>\S+) bits=(?P<bits>[0-9A-F]{8}))|"
    r"(?:i=\s*(?P<int>-?\d+)))$"
)


def f32(value: float) -> float:
    return struct.unpack(">f", struct.pack(">f", value))[0]


def bit_float(bits: str) -> float:
    return struct.unpack(">f", bytes.fromhex(bits))[0]


def parse(path: Path):
    records = []
    for number, raw in enumerate(path.read_text().splitlines(), 1):
        match = LINE.match(raw)
        if not match:
            raise ValueError(f"unparseable trace line {number}: {raw!r}")
        data = match.groupdict()
        data["day"] = int(data["day"])
        data["plane"] = int(data["plane"])
        if data["bits"] is not None:
            data["f32"] = bit_float(data["bits"])
        else:
            data["int"] = int(data["int"])
        records.append(data)
    return records


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("trace", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    records = parse(args.trace)
    tags = Counter(row["tag"] for row in records)
    by_day = defaultdict(dict)
    for row in records:
        if row["plane"] == 1 and row["bits"] is not None:
            by_day[row["day"]][row["tag"]] = row

    required_daily = [
        "P313_WB_CARRY_PRE", "P313_WB_CARRY_BEFORE_CLEANUP",
        "P313_WB_CARRY_POSTCLEAN", "P313_WB_PLAINT_PRECLEAN",
        "P313_WB_PLAINT_POSTCLEAN", "P313_EVP_RAW_EP",
        "P313_FIN_RAIN", "P313_FIN_A", "P313_FIN_C", "P313_FIN_R",
        "P313_FIN_MELT", "P313_FIN_IRDEPT", "P313_FIN_IRAPLO",
        "P313_FIN_RUNOFF_LATER", "P313_WB_FIN_PRECLIP", "P313_FIN_FINAL",
    ]
    missing_daily = {
        str(day): [tag for tag in required_daily if tag not in by_day[day]]
        for day in range(1, 75)
        if any(tag not in by_day[day] for tag in required_daily)
    }

    zero_tags = [
        "P313_WB_CARRY_PRE", "P313_SWU_CARRY",
        "P313_WB_CARRY_BEFORE_CLEANUP", "P313_WB_CARRY_POSTCLEAN",
    ]
    zero_failures = {
        tag: [row["day"] for row in records if row["tag"] == tag and row["bits"] != "00000000"]
        for tag in zero_tags
    }

    fin_failures = []
    for day in range(1, 75):
        data = by_day[day]
        # Exact source order: rain - (plaint - pintlv + resint) + melt + irdept + iraplo.
        inner = f32(f32(data["P313_FIN_A"]["f32"] - data["P313_FIN_C"]["f32"]) + data["P313_FIN_R"]["f32"])
        local = f32(data["P313_FIN_RAIN"]["f32"] - inner)
        local = f32(local + data["P313_FIN_MELT"]["f32"])
        local = f32(local + data["P313_FIN_IRDEPT"]["f32"])
        local = f32(local + data["P313_FIN_IRAPLO"]["f32"])
        final = f32(local - data["P313_FIN_RUNOFF_LATER"]["f32"])
        if struct.pack(">f", local) != bytes.fromhex(data["P313_WB_FIN_PRECLIP"]["bits"]):
            fin_failures.append({"day": day, "stage": "local", "expected": local, "observed_bits": data["P313_WB_FIN_PRECLIP"]["bits"]})
        if struct.pack(">f", final) != bytes.fromhex(data["P313_FIN_FINAL"]["bits"]):
            fin_failures.append({"day": day, "stage": "final", "expected": final, "observed_bits": data["P313_FIN_FINAL"]["bits"]})

    caller_days = defaultdict(dict)
    for row in records:
        if row["tag"].startswith("P313_CONT_"):
            caller_days[row["day"]][row["tag"]] = row["int"]
    caller_complete = all(set(caller_days[day]) == {
        "P313_CONT_NORFLG", "P313_CONT_NOIRR", "P313_CONT_IRSYST",
        "P313_CONT_NOMELT", "P313_CONT_IRS_BRANCH",
    } for day in range(1, 75))
    caller_irs_days = [day for day in range(1, 75) if caller_days[day].get("P313_CONT_IRS_BRANCH") == 1]
    idat_days = sorted({row["day"] for row in records if row["tag"] == "P313_IDAT_KPLANT"})
    idat_capacity = {
        str(day): {
            tag: {"bits": by_day[day][tag]["bits"], "value": by_day[day][tag]["f32"]}
            for tag in ("P313_IDAT_TLIVE", "P313_IDAT_KPLANT", "P313_IDAT_KRES",
                        "P313_IDAT_POSTRM_PLAINT", "P313_IDAT_POSTRM_RESINT")
        }
        for day in idat_days
    }
    raw_ep = [row["f32"] for row in records if row["tag"] == "P313_EVP_RAW_EP"]

    result = {
        "reviewer": "secondary QA independent reconstruction",
        "trace": str(args.trace),
        "trace_sha256": hashlib.sha256(args.trace.read_bytes()).hexdigest(),
        "trace_rows": len(records),
        "tag_counts": dict(sorted(tags.items())),
        "daily_required_records_missing": missing_daily,
        "caller_complete_days_1_74": caller_complete,
        "caller_irs_days": caller_irs_days,
        "idat_days": idat_days,
        "idat_capacity_raw_bits": idat_capacity,
        "mutation_records": tags.get("P313_MUT", 0),
        "mutation_tag_records": sum(count for tag, count in tags.items() if tag.startswith("P313_MUT")),
        "carry_raw_zero_failures": zero_failures,
        "raw_ep": {"count": len(raw_ep), "min": min(raw_ep), "max": max(raw_ep), "positive_all": all(v > 0 for v in raw_ep)},
        "fin_real4_ordered_reconstruction_failures": fin_failures,
        "fin_formula": "REAL4 ordered rain - ((plaint - pintlv) + resint) + wmelt + irdept + iraplo, then final - runoff_later",
        "limits": [
            "Trace reconstruction verifies this executed prefix only.",
            "It cannot establish WAT equality or water closure because water output was disabled.",
            "It does not establish baseline/current trajectory equivalence, a global carry certificate, or a production/campaign result.",
            "PMET factor values are recorded; ETKS derivation branching is not reconstructed here.",
        ],
    }
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
