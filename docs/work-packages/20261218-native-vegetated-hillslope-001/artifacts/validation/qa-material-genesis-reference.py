#!/usr/bin/env python3
"""Independent selected-management genesis reconstruction; not runtime output."""
from __future__ import annotations

import hashlib
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
PKG = ROOT / "docs/work-packages/20261218-native-vegetated-hillslope-001"
SELECTED = PKG / "artifacts/input-selection.json"
OUT = PKG / "artifacts/validation/qa-material-genesis-reference.json"
LOG = PKG / "artifacts/validation/qa-material-genesis-reference.rawresultlog"


def bits(x: float) -> str:
    return f"0x{struct.unpack('>Q', struct.pack('>d', x))[0]:016x}"


def fp(x: float) -> dict[str, object]:
    return {"value": x, "bits": bits(x)}


def main() -> None:
    selected = json.loads(SELECTED.read_text())
    source = selected["management_source"]
    path = ROOT / source["path"]
    raw = path.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == source["sha256"]
    lines = [line.strip() for line in raw.decode("utf-8").splitlines()]
    # Exact selected first cropland initial record, mapped by infile.for:760-795.
    start = lines.index("Aft_11389")
    iresd = int(lines[lines.index("1 # iresd  <Whe_27068>", start)].split()[0])
    imngm2 = int(lines[lines.index("1 # mang annual", start)].split()[0])
    hydraulic = [float(x) for x in lines[lines.index("175.00000 0.02000 0.20000 0.01000 0.00000", start)].split()]
    rtyp = int(lines[lines.index("1  # rtyp - temporary", start)].split()[0])
    geometry = [float(x) for x in lines[lines.index("0.00000 0.00000 0.10000 0.20000 0.00000", start)].split()]
    roots_buried = [float(x) for x in lines[lines.index("0.40000 0.10000", start)].split()]
    crop = lines.index("Whe_27068")
    unit = lines.index("WeppWillSet", crop)
    numeric = []
    for line in lines[unit + 1 :]:
        try:
            numeric.append([float(x) for x in line.split()])
        except ValueError:
            continue
        if len(numeric) == 3:
            break
    row1, row2, row3 = numeric
    cf, fact, oratea, orater = row1[4], row2[3], row3[0], row3[1]
    # infile.for:1381-1423: raw zero spacing defaults to 1; imodel=1
    # temporary-rill branch converts raw zero width to .15.
    imodel = 1
    raw_rspace, raw_width = hydraulic[4], geometry[4]
    rspace = 1.0 if raw_rspace <= 0.0 else raw_rspace
    width = 0.15 if rtyp == 1 and imodel == 1 and raw_width <= 0.0 else raw_width
    w = (rspace - width) / rspace
    ridge_cover, rill_cover = 0.2, hydraulic[2]
    ridge = -math.log(1.0 - ridge_cover) / cf
    rill = -math.log(1.0 - rill_cover) / cf
    flat = w * ridge + (1.0 - w) * rill
    rho, c = 30.0, 1000.0
    dz, md, cd = flat / rho, (flat / rho) * rho, ((flat / rho) * rho) * c
    depth_input = json.loads((PKG / "inputs/limited/input.json").read_text())["initial"]["native_parameters"]["litter_depth_m"]
    result = {
        "evidence_class": "Static independent source reconstruction; no production output, parser acceptance, or runtime qualification.",
        "source": {"path": source["path"], "sha256": source["sha256"], "selected_ofe": source["management_ofe_index"], "selected_year": source["management_year_index"], "crop": source["crop_name"], "pinned_infile_for": "infile.for:524-540,760-795,1338-1423", "pinned_init1_for": "init1.for:131-134,295-300", "pinned_res_dp_for": "res_dp.for:88-125"},
        "raw_initial_record": {"iresd": iresd, "imngm2": imngm2, "rfcum_mm": hydraulic[0], "rhini_m": hydraulic[1], "rill_cover": rill_cover, "rrini_m": hydraulic[3], "rspace_m": raw_rspace, "rtyp": rtyp, "snow_depth_m": geometry[0], "thaw_depth_m": geometry[1], "tillage_depth_1_m": geometry[2], "tillage_depth_2_m": geometry[3], "width_m": raw_width, "dead_root_kg_m2": roots_buried[0], "buried_kg_m2": roots_buried[1]},
        "crop_fields": {"cf": fp(cf), "fact": fp(fact), "oratea_per_day": fp(oratea), "orater_per_day": fp(orater)},
        "normalization": {"imodel": imodel, "rspace_m": fp(rspace), "width_m": fp(width), "interrill_weight": fp(w), "ridge_cover": fp(ridge_cover), "rill_cover": fp(rill_cover), "note": "imodel is execution mode, not a field in the management bytes; rspace/width raw values and normalization are separately retained."},
        "initial_pools_canonical_order": [{"pool": "standing", "physical_kg_m2": fp(0.0)}, {"pool": "rill", "physical_kg_m2": fp(rill)}, {"pool": "ridge", "physical_kg_m2": fp(ridge)}, {"pool": "buried", "physical_kg_m2": fp(roots_buried[1])}, {"pool": "root", "physical_kg_m2": fp(roots_buried[0])}],
        "dry_projection": {"formula": "flat=w*ridge+(1-w)*rill; dz=flat/rho; Md=dz*rho; Cd=Md*c", "flat_mass_kg_m2": fp(flat), "dry_density_kg_m3": fp(rho), "dry_depth_m": fp(dz), "sealed_md_kg_m2": fp(md), "dry_capacity_j_m2_k": fp(cd), "projection_residual_kg_m2": fp(md-flat)},
        "generated_input_geometry_check": {"input_litter_depth_m": fp(depth_input), "source_reconstructed_depth_m": fp(dz), "bits_match": bits(depth_input) == bits(dz), "conclusion": "consistent: hollow-residue factor .3 in res_dp gives effective 30 kg m-3 and source flat mass produces the supplied depth."},
        "extraction_errors": [],
    }
    assert result["generated_input_geometry_check"]["bits_match"]
    OUT.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    LOG.write_text("qa-material-genesis-reference.py completed\nflat=%r dz=%r Md=%r residual=%r\n" % (flat, dz, md, md-flat))


if __name__ == "__main__":
    main()
