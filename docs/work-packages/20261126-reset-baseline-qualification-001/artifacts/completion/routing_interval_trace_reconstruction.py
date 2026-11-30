"""Independently audit successful pulse intervals and actual flux ledgers."""
import hashlib
import json
import math
import pathlib
import re
import sys
path = pathlib.Path(sys.argv[1])
raw = path.read_bytes()
active = False
cases = []
groups = []
for line in raw.decode().splitlines():
    if re.match(r"\s+PASS ", line):
        active = "cqr_laned_active_upstream_pulse_" in line
    if not active:
        continue
    if "raw_solver_ledger " in line:
        groups.append({"header": line.strip(), "steps": []})
    elif "raw_solver_step," in line:
        groups[-1]["steps"].append(list(map(float, line.split("raw_solver_step,")[1].split(","))))
    elif "clamp_probe cells=" in line:
        assert len(groups) == 2
        lanes = []
        for group in groups:
            fields = {k: float(v) for k, v in re.findall(r"(\w+_m2): ([^,}]+)", group["header"])}
            width = float(re.search(r"width=(\S+)", group["header"])[1])
            area = float(re.search(r"area=(\S+)", group["header"])[1])
            assert fields["outflow_m2"] == fields["scheme_outflow_m2"]
            residual = math.fsum([fields["inflow_m2"], fields["rainfall_excess_m2"], fields["positivity_clamp_m2"], -fields["outflow_m2"], -fields["storage_change_m2"]]) * width * 1000 / area
            assert abs(residual) <= 1e-11
            rows = group["steps"]
            summary = {"width_m": width, "area_m2": area, "steps": len(rows), "router_residual_mm": residual, "clamp_m3": fields["positivity_clamp_m2"] * width,
                       "inflow_m3": fields["inflow_m2"] * width, "outflow_m3": fields["outflow_m2"] * width}
            if rows:
                prior_end = 0.0
                for t, dt, source, inflow, outflow, clamp, before, after in rows:
                    assert t == prior_end and dt > 0 and dt <= 300
                    end = t + dt
                    assert end - t == dt
                    assert not t < 3600 < end
                    prior_end = end
                assert prior_end == 108000.0
                source_rows = [row for row in rows if row[2] > 0]
                active_duration = math.fsum(row[1] for row in source_rows)
                assert active_duration == 3600.0
                source_total = math.fsum(row[2] for row in rows)
                outflow_total = math.fsum(row[4] for row in rows)
                for total, field in [(source_total, "rainfall_excess_m2"), (outflow_total, "outflow_m2")]:
                    assert abs(total - fields[field]) * width * 1000 / area <= 1e-11
                independent_residual = math.fsum([source_total, math.fsum(row[3] for row in rows), math.fsum(row[5] for row in rows), -outflow_total, -(rows[-1][7] - rows[0][6])]) * width * 1000 / area
                assert abs(independent_residual) <= 1e-11
                summary.update(active_duration_s=active_duration, end_s=prior_end, source_fsum_m2=source_total, outflow_fsum_m2=outflow_total, independent_residual_mm=independent_residual)
            lanes.append(summary)
        seam_mm = (lanes[0]["outflow_m3"] - lanes[1]["inflow_m3"]) * 1000 / lanes[1]["area_m2"]
        assert abs(seam_mm) <= 1e-11
        cases.append({"case": line.strip(), "lanes": lanes, "adjacent_seam_mm": seam_mm})
        groups = []
assert len(cases) == 8 and not groups
assert sum(any(lane["clamp_m3"] > 0 for lane in case["lanes"]) for case in cases) == 4
print(json.dumps({"input": str(path), "input_sha256": hashlib.sha256(raw).hexdigest(), "script_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(), "cases": cases, "pass": True}, indent=2))
