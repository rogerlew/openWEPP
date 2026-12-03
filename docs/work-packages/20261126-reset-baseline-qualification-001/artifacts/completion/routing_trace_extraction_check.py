"""Check extracted CSV values against both printed nextest trace blocks."""
import csv
import hashlib
import json
import pathlib
import re
import sys

log = pathlib.Path(sys.argv[1])
csv_path = pathlib.Path(sys.argv[2])
pattern = (r"active routing step source_m2=(\S+) width_m=(\S+) "
           r"t_start_s=(\S+) t_end_s=(\S+) dt_s=(\S+)")
printed = re.findall(pattern, log.read_text())
with csv_path.open(newline="") as stream:
    reader = csv.reader(stream)
    header = next(reader)
    extracted = [tuple(row) for row in reader]
assert header == ["source_m2", "width_m", "t_start_s", "t_end_s", "dt_s"]
assert extracted and len(printed) == 2 * len(extracted)
assert printed[:len(extracted)] == extracted
assert printed[len(extracted):] == extracted
print(json.dumps({
    "evidence": "CSV is an extracted printed trace, not a serialized solver artifact or complete source patch",
    "log": str(log), "log_sha256": hashlib.sha256(log.read_bytes()).hexdigest(),
    "csv": str(csv_path), "csv_sha256": hashlib.sha256(csv_path.read_bytes()).hexdigest(),
    "printed_records": len(printed), "csv_records": len(extracted),
    "both_printed_blocks_match_csv_field_strings": True,
}, indent=2))
