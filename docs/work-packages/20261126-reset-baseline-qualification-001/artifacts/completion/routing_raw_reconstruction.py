"""Independent SI-volume reconstruction of actual active-routing JSONL rows.

Uses raw layer stores and independently captured transfers, never reported
residuals or reconciled storage. Run only on retained production provenance.
Geometry, forcing integration and mesh reset require separate evidence.
"""
import collections
import hashlib
import json
import math
import pathlib
import sys


def reconstruct(path):
    raw = path.read_bytes()
    days = collections.defaultdict(list)
    for line in raw.splitlines():
        row = json.loads(line)
        if row["active_router_owned"] is not True:
            raise ValueError("expected actual active-routing provenance")
        days[row["sim_day_index"]].append(row)
    if not days:
        raise ValueError("no provenance rows")
    results = []
    for day, rows in sorted(days.items()):
        rows.sort(key=lambda r: r["ofe_id"])
        if len({r["ofe_id"] for r in rows}) != len(rows):
            raise ValueError("duplicate lane/day")
        base_total = area_total = 0.0
        checks = []
        previous = None
        for r in rows:
            def number(key):
                value = float(r[key])
                if not math.isfinite(value):
                    raise ValueError(f"nonfinite {key}")
                return value

            area = number("area_m2")
            if area <= 0:
                raise ValueError("nonpositive area")
            area_total += area
            delta_mm = (number("storage_post_layers_mm")
                        + number("storage_post_frozen_layers_mm")
                        - number("storage_pre_liquid_mm")
                        - number("storage_pre_frozen_mm"))
            frost_mm = (number("frost_net_liquid_delta_mm")
                        + number("frost_exchange_frozen_after_mm")
                        - number("frost_exchange_frozen_before_mm"))
            # watpdg appears on both sides; watbtm is already inside Dp.
            base_mm = (number("local_liquid_gross_mm") + frost_mm
                       + number("evapotranspiration_storage_return_mm")
                       - math.fsum(number(k) for k in
                                   ("interception_mm", "ep_mm", "es_mm",
                                    "er_mm", "dp_mm", "tile_mm")) - delta_mm)
            base = base_mm * area / 1000
            base_total += base
            incoming = r["incoming_lateral_hourly_m_upstream_basis"]
            outgoing = r["outgoing_lateral_hourly_m_sender_basis"]
            if len(incoming) != 24 or len(outgoing) != 24:
                raise ValueError("invalid hourly lateral capture")
            lin = math.fsum(incoming) * number("incoming_upstream_area_ratio") * area
            lout = math.fsum(outgoing) * area + number("outlet_lateral_export_mm") * area / 1000
            release = number("active_soil_release_m3")
            injection = number("active_solver_injected_m3")
            hin = number("active_solver_inflow_m3")
            hout = number("active_solver_outflow_m3")
            clamp = number("active_clamp_m3")
            mesh = number("active_mesh_storage_delta_m3")
            residuals = {"soil": base + lin - lout - release,
                         "release_injection": release - injection,
                         "router": injection + hin + clamp - hout - mesh,
                         "surface_seam": hin if previous is None else previous[0] - hin,
                         "lateral_seam": lin if previous is None else previous[1] - lin}
            residuals = {k: v * 1000 / area for k, v in residuals.items()}
            if not all(math.isfinite(v) for v in residuals.values()):
                raise ValueError("nonfinite reconstructed residual")
            checks.append({"ofe_id": r["ofe_id"], "residuals_mm": residuals,
                           "pass": all(abs(v) <= 1e-11 for v in residuals.values())})
            previous = (hout, math.fsum(outgoing) * area)
            base_total += clamp - mesh
        terminal = rows[-1]
        base_total -= (terminal["active_solver_outflow_m3"]
                       + terminal["outlet_lateral_export_mm"] * terminal["area_m2"] / 1000)
        combined = base_total * 1000 / area_total
        results.append({"day": day, "lanes": checks, "combined_mm": combined,
                        "pass": abs(combined) <= 1e-9 and all(c["pass"] for c in checks)})
    return {"source": str(path), "sha256": hashlib.sha256(raw).hexdigest(),
            "days": results, "pass": all(d["pass"] for d in results)}


if __name__ == "__main__":
    result = reconstruct(pathlib.Path(sys.argv[1]))
    print(json.dumps(result, indent=2, allow_nan=False))
    sys.exit(0 if result["pass"] else 1)
