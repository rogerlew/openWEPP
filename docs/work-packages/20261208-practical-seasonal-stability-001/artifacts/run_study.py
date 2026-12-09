"""Frozen seasonal-study collector.  Importing this module never launches a subprocess."""
import hashlib
import json
import math
import resource
import re
import subprocess
import sys
import time
from pathlib import Path

ART = Path(__file__).resolve().parent
PKG = ART.parent
ROOT = PKG.parents[2]
P = json.loads((ART / "protocol.json").read_text())
OLD = (PKG / P["reuse"]["prior_package"]).resolve()
DAILY = {"snow", "litter_ice", "litter_liquid", "common_t_k", "soil_t_k", "cover", "wmax", "source_mass", "source_heat_j_m2", "external_heat_j_m2", "snow_surface_heat_j_m2", "soil_heat_j_m2", "gross_melt_mass", "gross_refreeze_mass", "phase_s_delta", "phase_i_delta", "phase_l_delta", "day_index", "carried_state", "completed_seconds", "accepted_trials", "rejected_trials", "carrier_calls", "creation_boundaries", "exhaustion_boundaries", "event_records", "omitted_events", "events_truncated", "checksum"}
EVENT = {"kind", "day_index", "start_s", "end_s"}
HEADER = {"regime_id","chronology","observation_mode","multiplier","max_step_s","requested_days","completed_days","completed_seconds_per_day","internal_wall_ns","attempted_carrier_calls","accepted_trials","rejected_trials","attempted_source_calls","attempted_snow_flux_evals","attempted_reconcile_positive","attempted_reconcile_zero","accepted_snow_free_seconds","accepted_snow_covered_seconds","accepted_cover_seconds","phase_events","creation_boundaries","exhaustion_boundaries","gross_melt_mass","gross_refreeze_mass","phase_s_delta","phase_i_delta","phase_l_delta","events_truncated","omitted_events","min_snow_kg_m2","max_snow_kg_m2","persistent_snow_at_observed_accepted_states","checksum"}
FINAL_STATE = {"snow", "litter_ice", "litter_liquid", "common_t_k", "soil_t_k", "f", "wmax", "volume_m3_m2"}
LEDGERS = {"external_mass", "external_heat_j_m2", "source_mass", "source_heat_j_m2", "surface_heat_j_m2", "snow_surface_heat_j_m2", "soil_heat_j_m2"}

def require(ok, message):
    if not ok: raise RuntimeError(message)

def sha(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def verify_custody():
    custody = ART / "custody.json"
    require(custody.exists(), "frozen custody.json required before execution")
    for item in json.loads(custody.read_text())["files"]:
        path = (ROOT / item["path"]).resolve()
        require(sha(path) == item["sha256"], "custody changed: " + item["path"])

def fields(line, allowed, label, exact=True):
    result = {}
    for token in line.split()[1:]:
        require("=" in token, label + " malformed token")
        key, value = token.split("=", 1)
        require(not exact or key in allowed, label + " unknown field: " + key)
        require(key not in result and value != "", label + " duplicate/empty field: " + key)
        result[key] = value
    require(allowed <= set(result) if not exact else set(result) == allowed, label + " incomplete record")
    return result

def parse(text):
    days, events, header, final_state, ledgers = [], [], None, None, None
    for line in text.splitlines():
        if not line: continue
        tag = line.split(maxsplit=1)[0]
        if tag == "daily_state": days.append(fields(line, DAILY, tag))
        elif tag == "event": events.append(fields(line, EVENT, tag))
        elif tag == "state":
            require(final_state is None, "duplicate final state")
            final_state=fields(line, FINAL_STATE, tag)
        elif tag == "ledgers":
            require(ledgers is None, "duplicate ledgers")
            ledgers=fields(line, LEDGERS, tag)
        elif tag.startswith("regime_id="):
            require(header is None, "duplicate terminal header")
            header = fields("header " + line, HEADER, "header")
        else: raise RuntimeError("unknown stdout record type: " + tag)
    require(header is not None and final_state is not None and ledgers is not None, "missing terminal header/final state/ledgers")
    for label, record in [("final state", final_state), ("ledgers", ledgers), ("header", header)]:
        for key, value in record.items():
            if key not in {"regime_id","chronology","observation_mode","events_truncated","persistent_snow_at_observed_accepted_states"}:
                try: require(math.isfinite(float(value)), label+" nonfinite "+key)
                except ValueError: raise RuntimeError(label+" nonnumeric "+key)
    if days:
        for key in ["snow","litter_ice","litter_liquid","common_t_k","soil_t_k","wmax"]:
            require(abs(float(final_state[key])-float(days[-1][key])) <= 1e-8+1e-8*abs(float(days[-1][key])), "final-state daily aggregate "+key)
        for key in ["gross_melt_mass","gross_refreeze_mass","phase_s_delta","phase_i_delta","phase_l_delta"]:
            try: total=sum(float(d[key]) for d in days)
            except ValueError as exc: raise RuntimeError("nonnumeric daily aggregate "+key) from exc
            require(abs(float(header[key])-total) <= 1e-8+1e-8*abs(total), "header daily aggregate "+key)
        require(int(header["creation_boundaries"]) == sum(int(d["creation_boundaries"]) for d in days) and int(header["exhaustion_boundaries"]) == sum(int(d["exhaustion_boundaries"]) for d in days), "header event aggregate")
        require(int(header["omitted_events"]) == sum(int(d["omitted_events"]) for d in days), "header omitted-event aggregate")
        for ledger, daily in [("external_mass","source_mass"),("external_heat_j_m2","external_heat_j_m2"),("source_mass","source_mass"),("source_heat_j_m2","source_heat_j_m2"),("snow_surface_heat_j_m2","snow_surface_heat_j_m2"),("soil_heat_j_m2","soil_heat_j_m2")]:
            observed=float(days[-1][daily]); reported=float(ledgers[ledger])
            require(abs(reported-observed) <= 1e-8+1e-8*max(abs(reported),abs(observed)), "ledger daily aggregate "+ledger)
    if days:
        require(float(final_state['f']) == float(days[-1]['cover']), 'terminal cover identity')
        require(header['events_truncated'] == str(any(d['events_truncated']=='true' for d in days)).lower(), 'header truncation identity')
        require(float(ledgers['surface_heat_j_m2']) == float(ledgers['external_heat_j_m2'])-float(ledgers['source_heat_j_m2']), 'surface energy ledger identity')
        for d in days:
            for kind,field in [('creation','creation_boundaries'),('exhaustion','exhaustion_boundaries')]:
                retained=sum(e['kind']==kind and int(e['day_index'])==int(d['day_index']) for e in events)
                declared=int(d[field])
                require(declared>=retained and (d['events_truncated']=='true' or retained==declared), 'event kind identity')
    require(float(header['completed_seconds_per_day'])==86400, 'header daily seconds identity')
    for header_field,daily_field in [('accepted_trials','accepted_trials'),('rejected_trials','rejected_trials'),('attempted_carrier_calls','carrier_calls')]:
        require(int(header[header_field])==sum(int(d[daily_field]) for d in days), 'header work aggregate '+header_field)
    checksum=0
    for d in days:
        checksum=(checksum*0x517cc1b727220a95+int(d['checksum'])) & ((1<<64)-1)
    require(int(header['checksum'])==checksum, 'header rolling checksum identity')
    require(float(final_state['volume_m3_m2'])==float(final_state['snow'])/100.0, 'terminal snow volume identity')
    return days, events, header

def validate(cell, row):
    days, events, header = parse(row["stdout"])
    require(len(days) <= P["days"], "too many daily rows")
    for i, d in enumerate(days):
        require(int(d["day_index"]) == i and d["carried_state"] == "true", "daily chronology identity")
        require(float(d["completed_seconds"]) == 86400, "incomplete daily endpoint")
        for key in DAILY - {"day_index", "carried_state", "events_truncated"}:
            value = float(d[key]); require(math.isfinite(value), "nonfinite " + key)
        require(0 <= float(d["cover"]) <= 1 and min(float(d[k]) for k in ["snow","litter_ice","litter_liquid","wmax","gross_melt_mass","gross_refreeze_mass"]) >= 0, "state domain")
        phase = [float(d[k]) for k in ["phase_s_delta", "phase_i_delta", "phase_l_delta"]]
        require(abs(sum(phase)) <= 1e-9 + 1e-8 * sum(map(abs, phase)), "phase closure")
        require(int(d["accepted_trials"]) > 0 and int(d["rejected_trials"]) >= 0 and int(d["carrier_calls"]) == 3 * (int(d["accepted_trials"]) + int(d["rejected_trials"])), "controller count identity")
    for e in events:
        require(e["kind"] in {"creation", "exhaustion"} and 0 <= int(e["day_index"]) < P["days"] and 0 <= float(e["start_s"]) <= float(e["end_s"]) <= 86400, "event identity")
    for d in days:
        count = sum(int(e["day_index"]) == int(d["day_index"]) for e in events)
        total = int(d["creation_boundaries"]) + int(d["exhaustion_boundaries"])
        require(count == int(d["event_records"]) and int(d["omitted_events"]) == total-count and d["events_truncated"] == str(total > count).lower(), "event retention identity")
    require(int(header["completed_days"]) == len(days) and int(header["requested_days"]) == P["days"] and header["chronology"] == "true" and header["regime_id"] == P["regime"] and header["observation_mode"] == "on", "terminal identity")
    require(float(header["multiplier"]) == cell["multiplier"] and float(header["max_step_s"]) == cell["max_step_s"], "cell identity")
    if row["returncode"] == 0:
        require(row["stderr"] == "" and len(days) == P["days"] and int(header["internal_wall_ns"]) > 0, "successful cell incomplete or stderr")
        status = "COMPLETE"
    else:
        prefix='trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax\n'
        require(row["returncode"] == 1 and len(days) < P["days"] and row["stderr"].startswith(prefix), "unexpected failure taxonomy")
        failure=re.fullmatch(r'error day_index=(\d+) typed_error=(adaptive timestep below minimum|64 consecutive adaptive rejections) at t=([0-9.eE+\\-]+), dt=([0-9.eE+\\-]+)\n?', row["stderr"][len(prefix):])
        require(failure is not None and int(failure.group(1)) == len(days), "failure day identity")
        t,dt=float(failure.group(3)),float(failure.group(4)); require(math.isfinite(t) and math.isfinite(dt) and 0<=t<86400 and dt>0, "failure t/dt support")
        if failure.group(2) == 'adaptive timestep below minimum': require(dt < 1e-9, "minimum-step failure threshold")
        status = "TYPED_FAILURE"
    return days, events, header, status

def old_row(cell):
    base = OLD / P["reuse"]["results"] / f"cell-{cell['prior_cell']:03d}"
    row = json.loads(base.with_suffix(".json").read_text())
    require(row["cell"]["regime"] == P["regime"] and row["cell"]["days"] == P["days"] and row["cell"]["multiplier"] == cell["multiplier"] and row["cell"]["max_step_s"] == cell["max_step_s"], "reused cell identity")
    require(row["argv"][0] == str((PKG / P["binary"]).resolve()), "reused binary argv identity")
    require(row["argv"][1:] == ["--regime",P["regime"],"--iterations","90","--multiplier",str(cell["multiplier"]),"--max-step",str(cell["max_step_s"])], "reused argv identity")
    stdout, stderr = base.with_suffix(".stdout").read_text(), base.with_suffix(".stderr").read_text()
    days, events, header, status = validate(cell, dict(row, stdout=stdout, stderr=stderr))
    require(status == "COMPLETE", "reused cell is not complete")
    return {"cell": cell, "origin": "reused", "prior": {"json": str(base.with_suffix('.json').relative_to(ROOT)), "stdout": str(base.with_suffix('.stdout').relative_to(ROOT)), "stderr": str(base.with_suffix('.stderr').relative_to(ROOT)), "sha256": {x: sha(base.with_suffix('.'+x)) for x in ["json","stdout","stderr"]}, "original_argv": row["argv"], "old_timing": {k: row[k] for k in ["user_cpu_s","system_cpu_s","process_wall_ns","cumulative_child_peak_rss_kib","cost"] if k in row}}, "returncode": row["returncode"], "days": days, "events": events, "header": header, "status": status}

def run_fresh(cell, out):
    binary = (PKG / P["binary"]).resolve()
    argv = [str(binary), "--regime", P["regime"], "--iterations", str(P["days"]), "--multiplier", str(cell["multiplier"]), "--max-step", str(cell["max_step_s"])]
    stem = out / cell["id"]; require(not any(stem.with_suffix("."+s).exists() for s in ["json","stdout","stderr"]), "refusing overwrite: " + cell["id"])
    before = resource.getrusage(resource.RUSAGE_CHILDREN); start = time.perf_counter_ns()
    proc = subprocess.run(argv, cwd=PKG, text=True, capture_output=True, check=False)
    wall = time.perf_counter_ns()-start; after = resource.getrusage(resource.RUSAGE_CHILDREN)
    stem.with_suffix(".stdout").write_text(proc.stdout); stem.with_suffix(".stderr").write_text(proc.stderr)
    raw = {"cell":cell,"origin":"fresh","argv":argv,"returncode":proc.returncode,"stdout":proc.stdout,"stderr":proc.stderr,"user_cpu_s":after.ru_utime-before.ru_utime,"system_cpu_s":after.ru_stime-before.ru_stime,"process_wall_ns":wall,"cumulative_child_peak_rss_kib":after.ru_maxrss}
    stem.with_suffix(".json").write_text(json.dumps({k:v for k,v in raw.items() if k not in {"stdout","stderr"}}, indent=2)+"\n")
    days, events, header, status = validate(cell, raw)
    raw.update(days=days, events=events, header=header, status=status); raw.pop("stdout"); raw.pop("stderr")
    stem.with_suffix(".json").write_text(json.dumps(raw,indent=2)+"\n")
    return raw

def main():
    require(sys.argv[1:] == [], "runner takes no arguments")
    verify_custody(); out = ART / "results"; require(not out.exists(), "results already exists; no overwrite")
    out.mkdir(); rows=[]
    for cell in P["cells"]:
        verify_custody()
        row = old_row(cell) if cell["origin"] == "reused" else run_fresh(cell, out)
        rows.append(row); print(cell["id"] + " " + row["status"], flush=True)
    (out/"index.json").write_text(json.dumps({"schema":P["schema"],"rows":rows,"fresh_timing_population":"Only fresh cells carry this epoch's clocks; reused timing is provenance only."}, indent=2)+"\n")
    verify_custody()

if __name__ == "__main__": main()
