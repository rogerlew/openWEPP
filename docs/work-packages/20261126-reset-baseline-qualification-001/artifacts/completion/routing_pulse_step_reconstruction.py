"""Reconstruct retained actual router step sums without its accumulator."""
import hashlib
import json
import math
import pathlib
import re
import sys

path = pathlib.Path(sys.argv[1])
raw = path.read_bytes()
groups = []
for line in raw.decode().splitlines():
    if "raw_solver_ledger " in line:
        groups.append({"header": line.strip(), "steps": []})
    elif "raw_solver_step," in line:
        groups[-1]["steps"].append(list(map(float, line.split("raw_solver_step,")[1].split(","))))
assert len(groups) == 8 and groups[:4] == groups[4:], "expected two identical nextest output copies"
results = []
for group in groups[:4]:
    rows = group["steps"]
    if not rows:
        continue
    width = float(re.search(r"width=(\S+)", group["header"])[1])
    area = float(re.search(r"area=(\S+)", group["header"])[1])
    fields = dict(re.findall(r"(\w+_m2): ([^,}]+)", group["header"]))
    sums = [math.fsum(row[k] for row in rows) for k in range(2, 6)]
    naive_outflow = 0.0
    for row in rows:
        naive_outflow += row[4]
    assert naive_outflow == float(fields["outflow_m2"])
    assert sums[0] == float(fields["rainfall_excess_m2"])
    storage = rows[-1][-1] - rows[0][-2]
    assert storage == float(fields["storage_change_m2"])
    accurate_residual_mm = math.fsum([sums[0], sums[1], -sums[2], sums[3], -storage]) * width * 1000 / area
    reported_residual_mm = (float(fields["rainfall_excess_m2"]) + float(fields["inflow_m2"]) + float(fields["positivity_clamp_m2"]) - float(fields["outflow_m2"]) - storage) * width * 1000 / area
    results.append({"steps": len(rows), "width_m": width, "area_m2": area,
                    "actual_source_fsum_m2": sums[0], "actual_outflow_fsum_m2": sums[2],
                    "sequential_outflow_m2": naive_outflow, "storage_delta_m2": storage,
                    "reported_residual_mm": reported_residual_mm,
                    "accurate_residual_mm": accurate_residual_mm,
                    "accurate_pass_TOL007": abs(accurate_residual_mm) <= 1e-11})
print(json.dumps({"input": str(path), "input_sha256": hashlib.sha256(raw).hexdigest(),
                  "script_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
                  "results": results}, indent=2))
assert len(results) == 2 and all(item["accurate_pass_TOL007"] for item in results)
