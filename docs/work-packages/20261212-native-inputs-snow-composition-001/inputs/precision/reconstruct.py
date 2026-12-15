"""SC-CLIMATE-001 v25 external reconstruction. No phase or canopy inference."""
import hashlib
import json
from fractions import Fraction as F
from pathlib import Path

PACKING = Path(__file__).with_name("packing.json")
DIGEST = "be7691ee136b7926281e8e4f76bd4e1873cf77dbbe3994cdda11385ae6e0310e"
FIELDS = {
    "precipitation_rate_kg_m-2_s-1": (1, 7, "kg m**-2 s**-1"),
    "downwelling_longwave_w_m-2": (5, 192, "W m**-2"),
    "visible_beam_downwelling_w_m-2": (4, 200, "W m**-2"),
    "visible_diffuse_downwelling_w_m-2": (4, 201, "W m**-2"),
    "near_ir_beam_downwelling_w_m-2": (4, 202, "W m**-2"),
    "near_ir_diffuse_downwelling_w_m-2": (4, 203, "W m**-2"),
}


class SourceError(ValueError):
    """CLIMATE-E-025 invalid or unsupported source."""


class PrecisionError(ValueError):
    """CLIMATE-E-026 projection outside packing cells."""


def project(prefixes, radii):
    if len(prefixes) != 6 or len(radii) != 6 or min(prefixes) < 0 or min(radii) <= 0:
        raise SourceError("invalid block")
    sums = [F(0)]
    for v in prefixes:
        sums.append(sums[-1] + v)
    out = []
    for j in range(5):
        fitted = max(min((sums[b]-sums[a])/(b-a) for b in range(j+1, 6))
                     for a in range(j+1))
        bounded = min(prefixes[-1], fitted)
        if abs(bounded-prefixes[j]) >= radii[j]:
            raise PrecisionError(f"prefix {j+1} outside quantization cell")
        out.append(bounded)
    return out + [prefixes[-1]]


def unpack(row):
    field, hour = row["field"], row["endStep"]
    if (row["packingType"] != "grid_complex_spatial_differencing"
            or (row["dataDate"], row["dataTime"], row["stepType"], row["discipline"])
            != (20240501, 0, "avg", 0)
            or row["startStep"] != (hour-1)//6*6
            or (row["parameterCategory"], row["parameterNumber"], row["units"])
            != FIELDS.get(field)):
        raise SourceError((field, hour))
    step = F(2)**row["binaryScaleFactor"]
    factor = F(10)**-row["decimalScaleFactor"]
    ref = F(row["referenceValue"])
    n = round((F(row["value"])/factor-ref)/step)
    scaled = ref + n*step
    # Match ecCodes grib_power(-D,10) at every binary64 division.
    multiplier = 1.0
    for _ in range(row["decimalScaleFactor"]):
        multiplier /= 10.0
    if n < 0 or scaled < 0 or float(scaled)*multiplier != row["value"]:
        raise SourceError(("lattice", field, hour))
    return scaled*factor, step*factor


def reconstruct(data):
    if hashlib.sha256(data).hexdigest() != DIGEST:
        raise SourceError("unrecognized packing manifest")
    rows = json.loads(data)
    inputs = {(r["field"], r["endStep"]): unpack(r) for r in rows}
    if len(inputs) != len(rows) or set(inputs) != {(f,h) for f in FIELDS for h in range(1,25)}:
        raise SourceError("incomplete or duplicate grid")
    output = []
    for field in FIELDS:
        for start in range(0, 24, 6):
            block = [inputs[field, start+j] for j in range(1,7)]
            original = [3600*j*y for j,(y,_) in enumerate(block,1)]
            fitted = project(original, [1800*j*q for j,(_,q) in enumerate(block,1)])
            total = F(0)
            for j, ((y,q), source, value) in enumerate(zip(block, original, fitted), 1):
                rate = (value-total)/3600
                if rate < 0:
                    raise PrecisionError("negative hourly value")
                total += rate*3600
                output.append(dict(field=field, hour=start+j, units=FIELDS[field][2],
                                   source_mean=str(y), quantum=str(q), source_integral=str(source),
                                   reconstructed_integral=str(value), change=str(value-source),
                                   hourly_mean=str(rate)))
            if total != original[-1]:
                raise PrecisionError("failed block closure")
    return output


if __name__ == "__main__":
    print(json.dumps(reconstruct(PACKING.read_bytes()), indent=2))
