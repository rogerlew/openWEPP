#!/usr/bin/env python3
"""Independent NG50 material arithmetic reference (not production output)."""
from __future__ import annotations

from decimal import Decimal, getcontext
import json
import math
from pathlib import Path
import struct

getcontext().prec = 96
ROOT = Path(__file__).resolve().parents[5]
OUT = ROOT / "docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/native-material-golden.json"
LOG = ROOT / "docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/validation/qa-material-reference.rawresultlog"
FLOOR = 1.0e-5
ORDER = ("standing", "rill", "ridge", "buried", "root")


def bits(x: float) -> str:
    return f"0x{struct.unpack('>Q', struct.pack('>d', x))[0]:016x}"


def fp(x: float) -> dict[str, object]:
    return {"value": x, "bits": bits(x)}


def ulp(x: float) -> float:
    return math.ulp(x)


def decimal_from_float(x: float) -> Decimal:
    return Decimal.from_float(x)


def accuracy_row(x: float) -> dict[str, object]:
    xd = decimal_from_float(x)
    true_exp = (-xd).exp()
    true_loss = Decimal(1) - true_exp
    fexp = math.exp(-x)
    fexpm1_loss = -math.expm1(-x)
    def observed(value: float, truth: Decimal) -> dict[str, object]:
        error = abs(decimal_from_float(value) - truth)
        return {"binary64": fp(value), "absolute_error": str(error), "ulp_error": str(error / decimal_from_float(ulp(value)))}
    return {"x": fp(x), "true_exp_neg_x_decimal": str(true_exp), "true_loss_decimal": str(true_loss), "exp": observed(fexp, true_exp), "minus_expm1": observed(fexpm1_loss, true_loss)}


def pool(total: float, physical: float, numerical: float) -> dict[str, float]:
    return {"total": total, "physical": physical, "numerical": numerical}


def run_day(before: dict[str, dict[str, float]], env: dict[str, float], fact: float) -> dict[str, object]:
    """NG50 displayed binary64 order: all five floors, then standing FACT."""
    intermediate: dict[str, dict[str, object]] = {}
    for name in ORDER:
        b = before[name]
        rate = env["rate_root"] if name == "root" else env["rate_area"]
        x = env[name] * rate
        f = math.exp(-x)
        g = -math.expm1(-x)
        td = b["total"] * f
        pd = b["physical"] * f
        nd = b["numerical"] * f
        tf = max(td, FLOOR)
        floor_add = tf - td
        nf = nd + floor_add
        loss = b["physical"] * g
        residual = (pd - b["physical"]) + loss
        intermediate[name] = {
            "before": b, "environment": env[name], "rate": rate, "x": x,
            "exp_factor": f, "loss_factor": g, "decayed": pool(td, pd, nd),
            "floored": pool(tf, pd, nf), "floor_addition_total_to_numerical": floor_add,
            "physical_loss": loss, "decay_residual": residual,
        }
    s = intermediate["standing"]["floored"]
    post: dict[str, dict[str, float]] = {}
    ds = pool(s["total"] - s["total"] * fact, s["physical"] - s["physical"] * fact, s["numerical"] - s["numerical"] * fact)
    for name in ORDER:
        floored = intermediate[name]["floored"]
        if name == "standing":
            after = pool(floored["total"] * fact, floored["physical"] * fact, floored["numerical"] * fact)
            debit, credit, applied = ds, pool(0.0, 0.0, 0.0), fact
        elif name in ("rill", "ridge"):
            after = pool(floored["total"] + ds["total"], floored["physical"] + ds["physical"], floored["numerical"] + ds["numerical"])
            debit, credit, applied = pool(0.0, 0.0, 0.0), ds, 1.0
        else:
            after = dict(floored)
            debit, credit, applied = pool(0.0, 0.0, 0.0), pool(0.0, 0.0, 0.0), 1.0
        split = after["total"] - (after["physical"] + after["numerical"])
        intermediate[name].update({"after": after, "fact": applied, "fact_debit": debit, "fact_credit": credit, "split_residual": split})
        post[name] = after
    return {"operations": intermediate, "after": post}


def rich(obj):
    if isinstance(obj, float):
        return fp(obj)
    if isinstance(obj, dict):
        return {k: rich(v) for k, v in obj.items()}
    if isinstance(obj, (list, tuple)):
        return [rich(v) for v in obj]
    return obj


def projection(day: dict[str, object], w: float, density: float, heat: float, donor: float) -> dict[str, object]:
    ops = day["operations"]
    ridge, rill = ops["ridge"], ops["rill"]
    weighted = lambda a, b: w * a + (1.0 - w) * b
    mflat = weighted(ridge["after"]["physical"], rill["after"]["physical"])
    depth = mflat / density
    md = depth * density
    cd = md * heat
    lflat = weighted(ridge["physical_loss"], rill["physical_loss"])
    q = (lflat * heat) * (donor - 273.15)
    return {"w": w, "density": density, "specific_heat": heat, "donor_temperature_k": donor, "m_flat": mflat, "dry_depth": depth, "md": md, "projection_residual": md - mflat, "dry_capacity": cd, "l_flat": lflat, "q_flat": q}


def fixed_nonexact_geometry_and_corrupt_history() -> dict[str, object]:
    """Keep an intentionally corrupt history as an expected-rejection vector."""
    m_flat, rho, c = 0.03123, 7.0, 1000.0
    depth = m_flat / rho
    md = depth * rho
    l1, l2 = 0.004, 0.003
    md0, md1, md2 = 0.08, md, 0.02
    q1, q2 = 2.5, -0.75
    h0, h1, h2 = 100.0, 100.0 - q1, 100.0 - q1 - q2
    d1_mass = (md1 - md0) + l1
    d2_mass = (md2 - md1) + l2
    d1_energy = (h1 - h0) + q1
    d2_energy = (h2 - h1) + q2
    return {
        "geometry": {"m_flat": m_flat, "density": rho, "specific_heat": c, "depth": depth, "md": md, "rprojection": md - m_flat},
        "corrupt_history_expected_reject": {
            "initial": {"md": md0, "enthalpy": h0},
            "days": [
                {"md_before": md0, "md_after": md1, "l_flat": l1, "h_before": h0, "h_after": h1, "q_flat": q1, "rmass": d1_mass, "renergy": d1_energy},
                {"md_before": md1, "md_after": md2, "l_flat": l2, "h_before": h1, "h_after": h2, "q_flat": q2, "rmass": d2_mass, "renergy": d2_energy},
            ],
            "endpoint_reconstruction": {"mass": (md2 - md0) + l1 + l2, "mass_sum_of_daily_residuals": d1_mass + d2_mass, "energy": (h2 - h0) + q1 + q2, "energy_sum_of_daily_residuals": d1_energy + d2_energy},
        },
    }


def valid_receiver_history(base: dict[str, dict[str, float]], d1: dict[str, object], d2: dict[str, object]) -> dict[str, object]:
    """Two days reconstructed only from actual weighted pool operands and Q."""
    w, rho, c, tf = 0.37, 30.0, 1000.0, 273.15
    weighted = lambda ridge, rill: w * ridge + (1.0 - w) * rill
    md0 = (weighted(base["ridge"]["physical"], base["rill"]["physical"]) / rho) * rho
    h0 = md0 * c * (280.0 - tf)
    p1 = projection(d1, w, rho, c, 280.0)
    h1 = h0 - p1["q_flat"]
    t1 = tf + h1 / (p1["md"] * c)
    p2 = projection(d2, w, rho, c, t1)
    h2 = h1 - p2["q_flat"]
    r1m = (p1["md"] - md0) + p1["l_flat"]
    r2m = (p2["md"] - p1["md"]) + p2["l_flat"]
    r1h = (h1 - h0) + p1["q_flat"]
    r2h = (h2 - h1) + p2["q_flat"]
    mass_scale1 = abs(p1["md"]) + abs(md0) + abs(p1["l_flat"])
    mass_scale2 = abs(p2["md"]) + abs(p1["md"]) + abs(p2["l_flat"])
    energy_scale1 = abs(h1) + abs(h0) + abs(p1["q_flat"])
    energy_scale2 = abs(h2) + abs(h1) + abs(p2["q_flat"])
    return {"initial": {"md": md0, "enthalpy": h0, "temperature_k": 280.0}, "days": [
        {"md_before": md0, "md_after": p1["md"], "l_flat": p1["l_flat"], "h_before": h0, "h_after": h1, "t_donor_k": 280.0, "q_flat": p1["q_flat"], "rmass": r1m, "renergy": r1h, "mass_scale": mass_scale1, "energy_scale": energy_scale1},
        {"md_before": p1["md"], "md_after": p2["md"], "l_flat": p2["l_flat"], "h_before": h1, "h_after": h2, "t_donor_k": t1, "q_flat": p2["q_flat"], "rmass": r2m, "renergy": r2h, "mass_scale": mass_scale2, "energy_scale": energy_scale2},
    ], "endpoint_reconstruction": {"mass": (p2["md"] - md0) + p1["l_flat"] + p2["l_flat"], "mass_sum_of_daily_residuals": r1m + r2m, "energy": (h2 - h0) + p1["q_flat"] + p2["q_flat"], "energy_sum_of_daily_residuals": r1h + r2h}}


def main() -> None:
    xs = [0.0, math.ldexp(1.0, -55), 0.0085 * (2.0 / 9.0), 0.0085 * 0.434, 1.0]
    base = {
        "standing": pool(0.0, 0.0, 0.0),
        "rill": pool(7.0e-6, 7.0e-6, 0.0),
        "ridge": pool(0.031, 0.031, 0.0),
        "buried": pool(0.1, 0.1, 0.0),
        "root": pool(0.4, 0.4, 0.0),
    }
    env = {name: 2.0 / 9.0 for name in ORDER} | {"rate_area": 0.0085, "rate_root": 0.0085}
    d1 = run_day(base, env, 0.99)
    d2 = run_day(d1["after"], env, 0.99)
    tiny_x = math.ldexp(1.0, -55)
    rounded = run_day({name: pool(0.0, 0.0, 0.0) for name in ORDER} | {"rill": pool(0.4, 0.4, 0.0)}, {name: 1.0 for name in ORDER} | {"rate_area": tiny_x, "rate_root": tiny_x}, 1.0)
    underflow = run_day({name: pool(0.0, 0.0, 0.0) for name in ORDER} | {"rill": pool(math.nextafter(0.0, 1.0), math.nextafter(0.0, 1.0), 0.0)}, {name: 1.0 for name in ORDER} | {"rate_area": tiny_x, "rate_root": tiny_x}, 1.0)
    numerical = run_day({name: pool(0.0, 0.0, 0.0) for name in ORDER}, {name: 0.434 for name in ORDER} | {"rate_area": 0.0085, "rate_root": 0.0085}, 0.99)
    p_warm = projection(d1, 0.37, 30.0, 1000.0, 280.0)
    p_cold = projection(d1, 0.37, 30.0, 1000.0, 270.0)
    corrupt = fixed_nonexact_geometry_and_corrupt_history()
    geometry = corrupt["geometry"]
    valid_history = valid_receiver_history(base, d1, d2)
    # Assertions make this a selection-controlled oracle rather than a log of
    # whatever a future implementation happens to produce.
    assert rounded["operations"]["rill"]["exp_factor"] == 1.0
    assert rounded["operations"]["rill"]["physical_loss"] > 0.0
    assert underflow["operations"]["rill"]["before"]["physical"] > 0.0
    assert tiny_x > 0.0 and underflow["operations"]["rill"]["physical_loss"] == 0.0
    assert numerical["operations"]["standing"]["after"]["physical"] == 0.0
    debit = d1["operations"]["standing"]["fact_debit"]
    assert d1["operations"]["rill"]["fact_credit"] == debit == d1["operations"]["ridge"]["fact_credit"]
    assert p_warm["q_flat"] > 0.0 and p_cold["q_flat"] < 0.0
    assert geometry["rprojection"] != 0.0
    for row in valid_history["days"]:
        assert abs(row["rmass"]) <= 1e-9 + 1e-8 * row["mass_scale"]
        assert abs(row["renergy"]) <= 1e-6 + 1e-8 * row["energy_scale"]
    endpoint = valid_history["endpoint_reconstruction"]
    assert abs(endpoint["mass"] - endpoint["mass_sum_of_daily_residuals"]) <= 1e-9 + 1e-8 * sum(row["mass_scale"] for row in valid_history["days"])
    assert abs(endpoint["energy"] - endpoint["energy_sum_of_daily_residuals"]) <= 1e-6 + 1e-8 * sum(row["energy_scale"] for row in valid_history["days"])
    result = {
        "evidence_class": "Static independent A1 oracle; Python binary64 recurrence plus Decimal(96) transcendental observations. Not production output or runtime qualification.",
        "authority": "SC-NATIVEGROUND-001 Revision 50 accepted operation order; all floors precede standing-only FACT.",
        "pool_order": list(ORDER), "floor_kg_m2": fp(FLOOR),
        "transcendental_accuracy_observation": [accuracy_row(x) for x in xs],
        "cases": {
            "two_day_tpn_floor_fact": rich({"initial": base, "environment": env, "fact": 0.99, "day1": d1, "day2": d2, "projection_warm": p_warm, "projection_cold": p_cold}),
            "positive_loss_when_exp_rounds_one": rich({"x": tiny_x, "case": rounded, "expect": "accept: rill physical_loss is positive although exp_factor is exactly one"}),
            "numerical_only_standing_floor_fact": rich({"case": numerical, "expect": "SOURCE-OPERATOR-ONLY: standing floor is numerical custody, then standing-only FACT credits rill and ridge; native geometry must reject zero Md."}),
            "underflow_positive_physical_loss": rich({"x": tiny_x, "case": underflow, "expect": "reject: positive physical and x yield physical_loss rounded to zero"}),
            "nonexact_geometry": rich({"case": geometry, "expect": "arithmetic unit vector: nonzero Rprojection retained; it is not a receiver-history acceptance vector"}),
            "corrupt_receiver_history": rich({"case": corrupt["corrupt_history_expected_reject"], "expect": "reject: arbitrary Md/Q history violates NG50 receiver equation and unchanged closure"}),
            "valid_two_day_receiver_history": rich({"case": valid_history, "expect": "accept: raw weighted P/L, sealed Md, and Q=L*c*(Tdonor-Tf) reconstruct each day and endpoint within unchanged closure limits"}),
        },
        "runtime_hold": "No implementation, execution, restart, receipt, or closure evidence is represented here.",
    }
    OUT.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    LOG.write_text("qa-material-reference.py completed\n" + "two_day case, rounded-one, source-operator-only numerical case, underflow-reject, warm/cold Q, nonexact geometry, corrupt-history reject, valid receiver history generated\n" + "underflow rill physical_loss=" + repr(underflow["operations"]["rill"]["physical_loss"]) + "\n" + "nonexact Rprojection=" + repr(geometry["rprojection"]) + "\n")


if __name__ == "__main__":
    main()
