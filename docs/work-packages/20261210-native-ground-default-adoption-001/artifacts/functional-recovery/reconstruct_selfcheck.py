#!/usr/bin/env python3
"""Manufactured ledger checks and frozen arithmetic regressions, not model qualification."""
import copy
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location("reconstruction", Path(__file__).with_name("reconstruct.py"))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)

# Python 3.12 sum uses improved summation; Rust += preserves operand order.
assert audit.ordered_binary64_fold([1e16, 1.0, -1e16]) == 0.0
assert sum([1e16, 1.0, -1e16], 0.0) == 1.0
# Preserve per-hour litter + soil-fold + transport-fold, then day-fold.
phase_hours = [(1.0, [1e16, -1e16], [0.0]), (2.0, [3.0], [4.0])]
nested = audit.ordered_binary64_fold(litter + audit.ordered_binary64_fold(soil) +
    audit.ordered_binary64_fold(transport) for litter, soil, transport in phase_hours)
assert nested == 10.0
assert audit.ordered_binary64_fold(v for litter, soil, transport in phase_hours
    for v in [litter, *soil, *transport]) == 9.0
print("PASS explicit ordered aggregate and nested phase arithmetic")


def checked(value, seen=None):
    # Manufactured accepted counts for manufactured accounting, not run evidence.
    return audit.check(value, seen, [2]*24)


def owner(mass):
    return dict(total_water_kg_m2=mass, liquid_kg_m2=mass, ice_kg_m2=0.0,
                enthalpy_j_m2=333600.0 * mass, temperature_k=273.15)


initial = dict(litter=owner(1), soil=[owner(50), owner(50)])
final = dict(litter=owner(2), soil=[owner(49), owner(51)])
initial["litter"]["capacity_state"] = final["litter"]["capacity_state"] = "Free"
ledger = {key: 0.0 for key in (
    "liquid_in_kg_m2", "liquid_out_kg_m2", "ice_in_kg_m2", "ice_out_kg_m2",
    "rain_mass_in_kg_m2", "drain_mass_out_kg_m2", "liquid_energy_in_j_m2",
    "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2",
    "rain_energy_in_j_m2", "drain_energy_out_j_m2", "vapor_energy_in_j_m2",
    "vapor_energy_out_j_m2", "litter_melt_kg_m2", "litter_freeze_kg_m2",
    "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2")}
edge = dict(kind="internal", donor_layer=0, receiver_layer=1,
            donor_lineage="native-hydraulic-Percolation-donor:0",
            receiver_lineage="native-hydraulic-Percolation-receiver:1", source="Percolation",
            mass_kg_m2=1.0, enthalpy_j_m2=333600.0, donor_debit_mass_kg_m2=1.0,
            receiver_credit_mass_kg_m2=1.0, donor_debit_enthalpy_j_m2=333600.0,
            receiver_credit_enthalpy_j_m2=333600.0)
hours, partitions = [], []
for h in range(24):
    current = copy.deepcopy(ledger)
    if h == 0:
        current.update(rain_mass_in_kg_m2=1.0, rain_energy_in_j_m2=333600.0,
                       q_lw_j_m2=-10.0, sensible_j_m2=-10.0)
    hours.append(dict(hour_ordinal=h, interval_id=h+1, receipt_id=f"rain-{h}",
                      pre_state=copy.deepcopy(initial if h == 0 else final),
                      post_state=copy.deepcopy(final), ledger=current,
                      top_litter_debit_j_m2=0.0, top_soil_credit_j_m2=0.0,
                      internal_owner_debits_j_m2=[0.0], internal_receiver_credits_j_m2=[0.0],
                      soil_melt_kg_m2=[0.0, 0.0], soil_freeze_kg_m2=[0.0, 0.0],
                      transport_soil_melt_kg_m2=[0.0, 0.0], transport_soil_freeze_kg_m2=[0.0, 0.0],
                      snow_contact_out_j_m2=0, edges=[copy.deepcopy(edge)] if h == 0 else []))
    partitions.append(dict(hour_ordinal=h, **{f"{name}_{unit}": 0.0 for name in
        ("ingress", "infiltration", "retention", "runoff") for unit in ("kg_m2", "j_m2")}))
authoritative = {key: 0.0 for key in (
    "vapor_liquid_mass_in_kg_m2", "vapor_liquid_mass_out_kg_m2",
    "vapor_ice_mass_in_kg_m2", "vapor_ice_mass_out_kg_m2", "rain_mass_in_kg_m2",
    "floor_drain_mass_out_kg_m2", "external_ingress_mass_kg_m2", "external_egress_mass_kg_m2",
    "internal_debit_mass_kg_m2", "internal_credit_mass_kg_m2", "liquid_energy_in_j_m2",
    "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2", "rain_energy_in_j_m2",
    "floor_drain_energy_out_j_m2", "external_ingress_energy_j_m2", "external_egress_energy_j_m2",
    "internal_debit_energy_j_m2", "internal_credit_energy_j_m2", "q_sw_j_m2", "q_lw_j_m2",
    "sensible_j_m2", "plant_export_mass_debit_kg_m2", "plant_export_mass_credit_kg_m2",
    "plant_export_energy_debit_j_m2", "plant_export_energy_credit_j_m2")}
authoritative.update(rain_mass_in_kg_m2=1.0, rain_energy_in_j_m2=333600.0,
    internal_debit_mass_kg_m2=1.0, internal_credit_mass_kg_m2=1.0,
    internal_debit_energy_j_m2=333600.0, internal_credit_energy_j_m2=333600.0,
    q_lw_j_m2=-10.0, sensible_j_m2=-10.0)
sink = dict(schema="openwepp.native-daily-sink", version=1,
            sink_id=dict(run_id=1, lane_id=0, day_ordinal=0, day_interval_id=1),
            initial_state=initial, final_state=final, authoritative=authoritative,
            diagnostics=dict(hourly=hours, wb14_partitions=partitions,
                gross_melt_kg_m2=0.0, gross_freeze_kg_m2=0.0,
                vapor_energy_in_j_m2=0.0, vapor_energy_out_j_m2=0.0),
            requests=[dict(interval_id=h+1) for h in range(24)],
            rain_receipts=[dict(interval_id=h+1, receipt_id=f"rain-{h}") for h in range(24)],
            residuals=dict(mass_kg_m2=0.0, liquid_kg_m2=0.0, ice_kg_m2=0.0, energy_j_m2=0.0,
                mass_scale_kg_m2=206.0, liquid_scale_kg_m2=206.0, ice_scale_kg_m2=0.0,
                energy_scale_j_m2=68721620.0))
sink["binding"] = dict(run_id=1, source_id="modeled", provider_id="external",
    tile_id="tile", area_id="area", area_m2=1.0, calendar="proleptic_gregorian_utc",
    epoch_utc="2026-01-01T00:00:00Z")
sink["identity"] = dict(source_id="modeled", provider_id="external", tile_id="tile",
    area_id="area", day_ordinal=0, utc_date="2026-01-01", start_epoch_s=0,
    end_epoch_s=86400, day_interval_id=1)
for h, (request, rain, hour) in enumerate(zip(sink["requests"], sink["rain_receipts"], hours)):
    request.update(provider_id="external", area_id="area", start_epoch_s=h*3600,
        duration_s=3600, boundary=dict(provider_id="external", area_id="area"),
        forcing=dict(rain_kg_m2_s=0.0))
    rain.update(run_id=1, source_id="modeled", provider_id="external", tile_id="tile",
        area_id="area", utc_date="2026-01-01", day_ordinal=0, hour_ordinal=h,
        start_epoch_s=h*3600, end_epoch_s=(h+1)*3600, phase="liquid_v1",
        caloric_profile="liquid_v1", rain_rate_kg_m2_s=(1/3600 if h == 0 else 0),
        mass_kg_m2=hour["ledger"]["rain_mass_in_kg_m2"],
        enthalpy_j_m2=hour["ledger"]["rain_energy_in_j_m2"])
checked(sink)
print("PASS manufactured rain/internal-transfer/signed-energy ledger (not a model run)")


def reject(label, mutate, expected_guard=None):
    candidate = copy.deepcopy(sink)
    mutate(candidate)
    try:
        checked(candidate)
    except audit.InvalidEvidence as error:
        if expected_guard is not None:
            assert expected_guard in str(error), (expected_guard, str(error))
        print(f"PASS rejects {label}: {error}")
    else:
        raise AssertionError(f"accepted corruption: {label}")


reject("duplicate balanced edge", lambda s: s["diagnostics"]["hourly"][0]["edges"].append(copy.deepcopy(edge)))
reject("missing edge", lambda s: s["diagnostics"]["hourly"][0]["edges"].clear())
reject("phase diagnostic duplicate", lambda s: s["diagnostics"].update(gross_melt_kg_m2=1.0))
reject("signed scale cancellation", lambda s: s["residuals"].update(energy_scale_j_m2=68721600.0))
reject("reported residual forgery", lambda s: s["residuals"].update(energy_j_m2=0.01))
reject("unmatched receiver credit", lambda s: s["diagnostics"]["hourly"][0]["edges"][0].update(receiver_credit_mass_kg_m2=2.0))
reject("replayed receipt", lambda s: s["diagnostics"]["hourly"][1].update(receipt_id="rain-0"))
reject("nonfinite energy", lambda s: s["diagnostics"]["hourly"][0]["ledger"].update(q_sw_j_m2=float("nan")))

reject("rain receipt/ledger mismatch", lambda s: s["rain_receipts"][0].update(
    mass_kg_m2=2.0, rain_rate_kg_m2_s=2/3600, enthalpy_j_m2=667200.0), "rain receipt/ledger")
reject("raw rain duplicated", lambda s: s["requests"][0]["forcing"].update(rain_kg_m2_s=1.0))
reject("foreign request area", lambda s: s["requests"][0].update(area_id="wrong"))
reject("wrong internal direction", lambda s: s["diagnostics"]["hourly"][0]["edges"][0].update(source="NativePoreCap"))
reject("wrong internal lineage", lambda s: s["diagnostics"]["hourly"][0]["edges"][0].update(donor_lineage="wrong"))
reject("negative gross mass", lambda s: s["diagnostics"]["hourly"][0]["edges"][0].update(mass_kg_m2=-1.0))
reject("short state", lambda s: s["diagnostics"]["hourly"][0]["post_state"]["soil"].pop())
reject("long state", lambda s: s["diagnostics"]["hourly"][0]["post_state"]["soil"].append(owner(1)))
reject("wrong calendar", lambda s: s["identity"].update(utc_date="2026-02-01"))
reject("foreign run", lambda s: s["sink_id"].update(run_id=2))
reject("nonzero plant total", lambda s: s["authoritative"].update(plant_export_mass_debit_kg_m2=1.0))


def changed_post(s, index, **deltas):
    # Apply a manufactured first-hour net change to all subsequent snapshots.
    states = [s["final_state"], *(r["post_state"] for r in s["diagnostics"]["hourly"]),
              *(r["pre_state"] for r in s["diagnostics"]["hourly"][1:])]
    for state in states:
        target = state["litter"] if index == 0 else state["soil"][index-1]
        for key, delta in deltas.items():
            target[key] += delta


def positive(label, candidate):
    checked(candidate)
    print(f"PASS manufactured {label} (accounting only)")


incoming = copy.deepcopy(sink)
changed_post(incoming, 0, total_water_kg_m2=-0.5, liquid_kg_m2=-0.5, enthalpy_j_m2=-166800.0)
changed_post(incoming, 1, total_water_kg_m2=0.5, liquid_kg_m2=0.5, enthalpy_j_m2=166800.0)
incoming["diagnostics"]["hourly"][0]["ledger"].update(drain_mass_out_kg_m2=0.5, drain_energy_out_j_m2=166800.0)
incoming["diagnostics"]["hourly"][0]["edges"].append(dict(kind="external_ingress",
    receiver_layer=0, donor_lineage="native-wb14-ingress", mass_kg_m2=0.5, enthalpy_j_m2=166800.0,
    donor_debit_mass_kg_m2=None, donor_debit_enthalpy_j_m2=None,
    receiver_credit_mass_kg_m2=0.5, receiver_credit_enthalpy_j_m2=166800.0))
incoming["diagnostics"]["wb14_partitions"][0].update(ingress_kg_m2=0.5, infiltration_kg_m2=0.4,
    retention_kg_m2=0.1, ingress_j_m2=166800.0, infiltration_j_m2=133440.0, retention_j_m2=33360.0)
incoming["authoritative"].update(floor_drain_mass_out_kg_m2=0.5, floor_drain_energy_out_j_m2=166800.0,
    external_ingress_mass_kg_m2=0.5, external_ingress_energy_j_m2=166800.0)
incoming["residuals"].update(mass_scale_kg_m2=207.0, liquid_scale_kg_m2=207.0, energy_scale_j_m2=69055220.0)
positive("WB14/external ingress", incoming)

outgoing = copy.deepcopy(sink)
changed_post(outgoing, 2, total_water_kg_m2=-0.25, liquid_kg_m2=-0.25, enthalpy_j_m2=-83400.0)
outgoing["diagnostics"]["hourly"][0]["edges"].append(dict(kind="external_egress", donor_layer=1,
    donor_lineage="soil-layer:1", receiver_lineage="native-hydraulic-BottomPercolation", sink="BottomPercolation",
    mass_kg_m2=0.25, enthalpy_j_m2=83400.0, donor_debit_mass_kg_m2=0.25, donor_debit_enthalpy_j_m2=83400.0,
    receiver_credit_mass_kg_m2=None, receiver_credit_enthalpy_j_m2=None))
outgoing["authoritative"].update(external_egress_mass_kg_m2=0.25, external_egress_energy_j_m2=83400.0)
positive("bottom external egress", outgoing)
plant = copy.deepcopy(outgoing)
plant["diagnostics"]["hourly"][0]["edges"][-1].update(sink="Plant", receiver_lineage="native-hydraulic-Plant")
try:
    checked(plant)
except audit.InvalidEvidence as error:
    print(f"PASS rejects Plant edge: {error}")
else:
    raise AssertionError("accepted Plant edge")

upward = copy.deepcopy(sink)
changed_post(upward, 1, total_water_kg_m2=0.5, liquid_kg_m2=0.5, enthalpy_j_m2=166800.0)
changed_post(upward, 2, total_water_kg_m2=-0.5, liquid_kg_m2=-0.5, enthalpy_j_m2=-166800.0)
upward["diagnostics"]["hourly"][0]["edges"].append(dict(kind="internal", source="NativePoreCap",
    donor_layer=1, receiver_layer=0, donor_lineage="native-hydraulic-NativePoreCap-donor:1",
    receiver_lineage="native-hydraulic-NativePoreCap-receiver:0", mass_kg_m2=0.5, enthalpy_j_m2=166800.0,
    donor_debit_mass_kg_m2=0.5, receiver_credit_mass_kg_m2=0.5,
    donor_debit_enthalpy_j_m2=166800.0, receiver_credit_enthalpy_j_m2=166800.0))
upward["authoritative"].update(internal_debit_mass_kg_m2=1.5, internal_credit_mass_kg_m2=1.5,
    internal_debit_energy_j_m2=500400.0, internal_credit_energy_j_m2=500400.0)
upward["residuals"].update(mass_scale_kg_m2=207.0, liquid_scale_kg_m2=207.0, energy_scale_j_m2=69055220.0)
positive("upward NativePoreCap", upward)

conductive = copy.deepcopy(sink)
changed_post(conductive, 0, enthalpy_j_m2=-100.0)
changed_post(conductive, 1, enthalpy_j_m2=50.0)
changed_post(conductive, 2, enthalpy_j_m2=50.0)
conductive["diagnostics"]["hourly"][0].update(top_litter_debit_j_m2=100.0, top_soil_credit_j_m2=-100.0,
    internal_owner_debits_j_m2=[50.0], internal_receiver_credits_j_m2=[-50.0])
conductive["residuals"].update(energy_scale_j_m2=68721920.0)
positive("nonzero top/internal conduction", conductive)

phase = copy.deepcopy(sink)
changed_post(phase, 1, liquid_kg_m2=-0.25, ice_kg_m2=0.25)
phase["diagnostics"]["hourly"][0].update(soil_melt_kg_m2=[0.25, 0.0], transport_soil_freeze_kg_m2=[0.5, 0.0])
phase["diagnostics"].update(gross_melt_kg_m2=0.25, gross_freeze_kg_m2=0.5)
phase["residuals"].update(liquid_scale_kg_m2=206.5, ice_scale_kg_m2=1.0)
positive("gross melt/freeze phase ledger", phase)

# Second day repeats the manufactured rain and downward transfer from prior state.
second = copy.deepcopy(sink)
second["initial_state"] = copy.deepcopy(sink["final_state"])
second["diagnostics"]["hourly"][0]["pre_state"] = copy.deepcopy(second["initial_state"])
changed_post(second, 0, total_water_kg_m2=1.0, liquid_kg_m2=1.0, enthalpy_j_m2=333600.0)
changed_post(second, 1, total_water_kg_m2=-1.0, liquid_kg_m2=-1.0, enthalpy_j_m2=-333600.0)
changed_post(second, 2, total_water_kg_m2=1.0, liquid_kg_m2=1.0, enthalpy_j_m2=333600.0)
second["sink_id"].update(day_ordinal=1, day_interval_id=2)
second["identity"].update(day_ordinal=1, day_interval_id=2, utc_date="2026-01-02", start_epoch_s=86400, end_epoch_s=172800)
for h, (hour, request, rain) in enumerate(zip(second["diagnostics"]["hourly"], second["requests"], second["rain_receipts"])):
    hour.update(interval_id=25+h, receipt_id=f"day1-rain-{h}")
    request.update(interval_id=25+h, start_epoch_s=86400+h*3600)
    rain.update(interval_id=25+h, receipt_id=f"day1-rain-{h}", day_ordinal=1,
        utc_date="2026-01-02", start_epoch_s=86400+h*3600, end_epoch_s=86400+(h+1)*3600)
second["residuals"].update(mass_scale_kg_m2=208.0, liquid_scale_kg_m2=208.0, energy_scale_j_m2=69388820.0)
seen = set()
checked(sink, seen)
checked(second, seen)
print("PASS manufactured consecutive-day receipt custody")
replay = copy.deepcopy(second)
replay["rain_receipts"][0]["receipt_id"] = replay["diagnostics"]["hourly"][0]["receipt_id"] = "rain-0"
try:
    checked(replay, {f"rain-{h}" for h in range(24)})
except audit.InvalidEvidence as error:
    print(f"PASS rejects cross-day receipt replay: {error}")
else:
    raise AssertionError("accepted cross-day replay")

vapor = copy.deepcopy(sink)
changed_post(vapor, 0, total_water_kg_m2=0.01, liquid_kg_m2=0.01, enthalpy_j_m2=28346.0)
vapor["diagnostics"]["hourly"][0]["ledger"].update(liquid_in_kg_m2=0.01,
    liquid_energy_in_j_m2=28346.0, vapor_energy_in_j_m2=28346.0+5e-7)
vapor["diagnostics"].update(vapor_energy_in_j_m2=28346.0+5e-7)
vapor["authoritative"].update(vapor_liquid_mass_in_kg_m2=0.01, liquid_energy_in_j_m2=28346.0)
vapor["residuals"].update(mass_scale_kg_m2=206.02, liquid_scale_kg_m2=206.02, energy_scale_j_m2=68778312.0)
positive("nonzero vapor diagnostic within source roundoff bound", vapor)
vapor["diagnostics"]["hourly"][0]["ledger"]["vapor_energy_in_j_m2"] = 28346.0+1.1e-6
try:
    checked(vapor)
except audit.InvalidEvidence as error:
    assert str(error) == "vapor diagnostic", str(error)
    print("PASS rejects vapor diagnostic beyond source bound")
else:
    raise AssertionError("accepted excess vapor diagnostic mismatch")

try:
    audit.check(sink)
except audit.AuditUnavailable:
    print("PASS positive rain audit unavailable without accepted-piece evidence")
else:
    raise AssertionError("missing piece evidence was silently accepted")

rounded = copy.deepcopy(sink)
# Retained receipt can differ from integrated ledger by arithmetic roundoff.
rounded["rain_receipts"][0].update(mass_kg_m2=1.0+2**-50,
    rain_rate_kg_m2_s=(1.0+2**-50)/3600, enthalpy_j_m2=333600.0*(1.0+2**-50))
checked(rounded)
print("PASS manufactured rain accumulation roundoff within accepted-count bound")

# Verify the actual file-bound evidence entry point, using manufactured files.
import contextlib
import hashlib
import io
import json
import tempfile
import subprocess
import sys

with tempfile.TemporaryDirectory(prefix="openwepp-audit-selfcheck-") as tmp:
    directory = Path(tmp)
    sink_path = directory / "sink.json"
    sink_path.write_text(json.dumps(sink))
    cli = subprocess.run([sys.executable, str(Path(__file__).with_name("reconstruct.py")),
                          str(sink_path)], capture_output=True, text=True, check=False)
    assert cli.returncode == 2 and "AUDIT UNAVAILABLE" in cli.stderr, (cli.returncode, cli.stderr)
    print("PASS CLI missing piece evidence exits 2")
    proof = dict(schema="openwepp.native-piece-count-audit", version=1,
                 source_commit="a"*40, sinks=[dict(
        sink_sha256=hashlib.sha256(sink_path.read_bytes()).hexdigest(), sink_id=sink["sink_id"],
        hourly=[dict(hour_ordinal=h, interval_id=h+1, accepted_steps=2) for h in range(24)])])
    proof_path = directory / "evidence.json"
    proof_path.write_text(json.dumps(proof))
    with contextlib.redirect_stdout(io.StringIO()):
        audit.main([str(sink_path)], str(proof_path), "a"*40)
    print("PASS manufactured file-bound accepted-piece evidence")
    for label, mutation in (
        ("source", lambda x: x.update(source_commit="b"*40)),
        ("hash", lambda x: x["sinks"][0].update(sink_sha256="0"*64)),
        ("interval", lambda x: x["sinks"][0]["hourly"][0].update(interval_id=999))):
        wrong = copy.deepcopy(proof)
        mutation(wrong)
        proof_path.write_text(json.dumps(wrong))
        try:
            audit.main([str(sink_path)], str(proof_path), "a"*40)
        except audit.AuditUnavailable:
            print(f"PASS mismatched {label} evidence makes audit unavailable")
        else:
            raise AssertionError(f"accepted mismatched evidence {label}")

with tempfile.TemporaryDirectory(prefix="openwepp-audit-malformed-") as tmp:
    directory = Path(tmp)
    sink_path = directory / "sink.json"
    sink_path.write_text(json.dumps(sink))
    proof_path = directory / "evidence.json"
    valid = copy.deepcopy(proof)
    valid["sinks"][0]["sink_sha256"] = hashlib.sha256(sink_path.read_bytes()).hexdigest()
    for label, mutation in (
        ("missing sinks", lambda x: x.pop("sinks")),
        ("unknown top field", lambda x: x.update(unexpected=1)),
        ("unknown entry field", lambda x: x["sinks"][0].update(unexpected_entry=1)),
        ("unknown hour field", lambda x: x["sinks"][0]["hourly"][0].update(extra=0)),
        ("null sinks", lambda x: x.update(sinks=None)),
        ("boolean count", lambda x: x["sinks"][0]["hourly"][0].update(accepted_steps=True))):
        wrong = copy.deepcopy(valid)
        mutation(wrong)
        proof_path.write_text(json.dumps(wrong))
        cli = subprocess.run([sys.executable, str(Path(__file__).with_name("reconstruct.py")),
            "--evidence", str(proof_path), "--source-commit", "a"*40, str(sink_path)],
            capture_output=True, text=True, check=False)
        assert cli.returncode == 2 and "AUDIT UNAVAILABLE" in cli.stderr, (label, cli.returncode, cli.stderr)
        print(f"PASS CLI {label} evidence unavailable exits 2")

# Frozen real-data arithmetic regressions only; full model audit is separate.
for filename, field, hourly_field, expected in (
    ("two-days-day-0.json", "vapor_liquid_mass_out_kg_m2", "liquid_out_kg_m2", 0.81558362288149),
    ("dry-two-days-day-0.json", "q_lw_j_m2", "q_lw_j_m2", -3654150.9657253246),
):
    frozen = json.loads((Path(__file__).with_name("serializer-evidence") / filename).read_bytes())
    values = [hour["ledger"][hourly_field] for hour in frozen["diagnostics"]["hourly"]]
    assert frozen["authoritative"][field] == expected
    assert audit.ordered_binary64_fold(values) == expected
    assert sum(values, 0.0) != expected
    print(f"PASS frozen ordered-aggregate regression {filename} {field}")
