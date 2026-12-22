#!/usr/bin/env python3
"""Independent, QA-only decoder for SC-INFILE-HBP-001 native profile 1.2.

This module deliberately uses only Python's standard library.  It does not
import production HBP code.  It is dormant until a producer emits HBP bytes;
then it verifies the native HBP's own byte framing and arithmetic.  Trusted
run-level source/snapshot comparisons are accepted only when their files are
provided to this command.
"""
import argparse
import hashlib
import json
import math
import struct
import tomllib
from pathlib import Path


class OracleError(ValueError):
    pass


def crc32c(data):
    crc = 0xffffffff
    for b in data:
        crc ^= b
        for _ in range(8):
            crc = (crc >> 1) ^ (0x82f63b78 if crc & 1 else 0)
    return crc ^ 0xffffffff


class Cursor:
    def __init__(self, data, pos=0): self.data, self.pos = data, pos
    def raw(self, n):
        if self.pos + n > len(self.data): raise OracleError("truncated")
        x = self.data[self.pos:self.pos+n]; self.pos += n; return x
    def u8(self): return self.raw(1)[0]
    def u16(self): return struct.unpack("<H", self.raw(2))[0]
    def u32(self): return struct.unpack("<I", self.raw(4))[0]
    def u64(self): return struct.unpack("<Q", self.raw(8))[0]
    def i32(self): return struct.unpack("<i", self.raw(4))[0]
    def f64(self): return struct.unpack("<d", self.raw(8))[0]
    def string(self): return self.raw(self.u32()).decode("utf-8")


def no_dupes(pairs):
    result = {}
    for key, value in pairs:
        if key in result: raise OracleError("duplicate JSON key")
        result[key] = value
    return result


def load_json_bytes(raw):
    try: return json.loads(raw.decode("utf-8"), object_pairs_hook=no_dupes)
    except (UnicodeDecodeError, json.JSONDecodeError) as e: raise OracleError(f"invalid JSON: {e}")


def finite_nonnegative(x, label):
    if not math.isfinite(x) or x < 0: raise OracleError(f"{label}: nonfinite/negative")


def ltr_sum(values):
    total = 0.0
    for value in values: total += value
    return total


def close(a, b, tol):
    return abs(a-b) <= tol


def positive_zero(value):
    return struct.pack("<d", value) == b"\0" * 8


def header(data):
    c = Cursor(data)
    if c.raw(8) != b"WFPHBP01": raise OracleError("magic")
    major, minor, endian = c.u16(), c.u16(), c.u8()
    header_bytes = c.u32()
    descriptor_digest = c.raw(32)
    role = c.u8()
    strings = [c.string() for _ in range(4)]
    context_digest = c.raw(32)
    crc_pos = c.pos; stored_crc = c.u32()
    if major != 1 or minor != 2 or endian != 1 or role != 1: raise OracleError("native header profile")
    if c.pos != header_bytes or header_bytes > len(data): raise OracleError("header length")
    mutable = bytearray(data[:header_bytes]); mutable[crc_pos:crc_pos+4] = b"\0" * 4
    if crc32c(mutable) != stored_crc: raise OracleError("header CRC32C")
    return c, descriptor_digest, context_digest, strings


def parse_context(raw, digest, descriptor_digest, strings):
    if len(raw) > 1_048_576 or hashlib.sha256(raw).digest() != digest: raise OracleError("context digest/size")
    context = load_json_bytes(raw)
    # JSON decoding is deliberately separate from byte equality: canonical
    # producer serialization must reproduce the context byte-for-byte.
    canonical = json.dumps(context, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()
    if canonical != raw: raise OracleError("noncanonical native context bytes")
    required = ["schema", "version", "run_id", "hillslope_id", "descriptor_sha256", "supplied_v4_sha256", "runfile_sha256", "producer_binary_sha256", "created_utc", "lanes", "terminal_lane_id", "terminal_receiver", "expected_days", "groundwater_reservoir"]
    if list(context) != required or context["schema"] != "openwepp.hbp.native-context" or context["version"] != 1 or context["groundwater_reservoir"] != "disabled": raise OracleError("native context shape")
    if context["descriptor_sha256"] != descriptor_digest.hex() or strings[0] != "openwepp-native-watershed-hbp/1" or strings[3] != "SI-native-v1": raise OracleError("header/context provenance")
    if strings[1] != "sha256:" + context["producer_binary_sha256"] or strings[2] != context["created_utc"]: raise OracleError("producer/creation receipt")
    if [x.get("lane_id") for x in context["lanes"]] != [0, 1] or context["terminal_lane_id"] != 1: raise OracleError("lane order/terminal lane")
    receiver = context["terminal_receiver"]
    if receiver.get("runfile_key") != "native_watershed_receiver_profile" or not receiver.get("source_uri"): raise OracleError("receiver runfile custody")
    for lane in context["lanes"]:
        if lane["management"]["source_uri"] != f"/lanes/{lane['lane_id']}/vegetated/management_utf8": raise OracleError("management pointer")
        for field in ("area_m2",):
            if not math.isfinite(lane["binding"][field]) or lane["binding"][field] <= 0: raise OracleError(field)
        for field in ("length_m", "width_m"):
            if not math.isfinite(lane[field]) or lane[field] <= 0: raise OracleError(field)
        if lane["layer_count"] <= 0: raise OracleError("layer_count")
    if context["lanes"][0]["width_m"] != context["lanes"][1]["width_m"] or context["lanes"][0]["layer_count"] != context["lanes"][1]["layer_count"]: raise OracleError("lane compatibility")
    return context


def state_entry(c, max_layers, expected_id):
    ident = c.u16()
    entry_length = c.u32()
    end = c.pos + entry_length
    required, rep, unit, rank = c.u8(), c.u8(), c.u16(), c.u8()
    dims = [c.u32() for _ in range(rank)]
    count = math.prod(dims); values = [c.f64() for _ in range(count)]
    if c.pos != end or ident != expected_id: raise OracleError("state entry framing/order")
    expected_dims = [2, max_layers] if ident in (1002, 1003) else [2]
    expected_unit = {1000:1000,1001:1001,1002:1000,1003:1001,1004:1002,1005:1003,1006:1002,1007:1004}[ident]
    if (required, rep, unit, dims) != (1, 2, expected_unit, expected_dims): raise OracleError("state schema")
    for value in values:
        if not math.isfinite(value) or (ident not in (1001,1003) and value < 0): raise OracleError("state value")
    if ident == 1007 and any(struct.pack("<d", x) != b"\0"*8 for x in values): raise OracleError("ifrost positive zero")
    return {"id":ident, "values":values}


def parse_payload(payload, entry, max_layers, width_m):
    c = Cursor(payload)
    year, calendar, julian, kind, minor, nstates = c.u32(), c.i32(), c.u16(), c.u8(), c.u16(), c.u16()
    if (year, calendar, julian, kind) != entry[:4] or minor != 2 or nstates != 8: raise OracleError("payload common header")
    identity = c.string(); native_sha, erosion_sha = c.raw(32), c.raw(32)
    surface, lateral, duration, peak, detachment, deposition = [c.f64() for _ in range(6)]
    for label, value in zip(("surface","lateral","duration","peak","detachment","deposition"), (surface,lateral,duration,peak,detachment,deposition)): finite_nonnegative(value, label)
    def vector(count):
        if c.u32() != count: raise OracleError("vector count")
        values = [c.f64() for _ in range(count)]
        for value in values: finite_nonnegative(value, "vector")
        return values
    conc, frac, hourly_surface, hourly_sed, hourly_lateral = vector(5), vector(5), vector(24), vector(24), vector(24)
    refusal_count = c.u8()
    if refusal_count > 24: raise OracleError("refusal receipt count")
    refusals = []
    previous_hour = -1
    for _ in range(refusal_count):
        if c.u16() != 202: raise OracleError("refusal receipt body length")
        tags = [c.u8() for _ in range(10)]
        version, hour, upper_lane, refusing_lane, diagnostic, count, discarded, disposition, upper_active, lower_status = tags
        if (version, upper_lane, refusing_lane, diagnostic, count, discarded, disposition, lower_status) != (1, 0, 1, 1, 1, 2, 1, 0): raise OracleError("refusal receipt tags")
        if hour > 23 or hour <= previous_hour or upper_active not in (0, 1): raise OracleError("refusal receipt hour/order/activity")
        if not positive_zero(hourly_sed[hour]): raise OracleError("refusal receipt terminal sediment")
        values = [c.f64() for _ in range(24)]
        if any(not math.isfinite(value) for value in values): raise OracleError("refusal receipt nonfinite operand")
        # Widths, qin, qsout, slopes, and discarded totals are canonical
        # nonnegative quantities. The six Wave-1 coefficients remain signed.
        if any(value < 0 for value in values[:8] + values[19:]): raise OracleError("refusal receipt negative operand")
        fractions = values[14:19]
        if any(value < 0 or value > 1 for value in fractions): raise OracleError("refusal receipt fraction domain")
        if values[4] > 0 and not close(ltr_sum(fractions), 1.0, 1e-9): raise OracleError("refusal receipt fraction sum")
        if values[4] == 0 and any(not positive_zero(value) for value in fractions): raise OracleError("refusal receipt zero-qin fractions")
        refusals.append({"hour":hour, "upper_active":bool(upper_active), "widths_m":values[:4], "attempted_lower_inflow":values[4:19], "discarded_upper_totals":values[19:]})
        previous_hour = hour
    states = [state_entry(c, max_layers, ident) for ident in range(1000, 1008)]
    if c.pos != len(payload): raise OracleError("payload trailing bytes")
    if not ((kind == 2 and surface > 0) or (kind == 1 and surface == 0 and lateral > 0) or (kind == 0 and surface == 0 and lateral == 0)): raise OracleError("event kind")
    if ltr_sum(hourly_surface) != surface or ltr_sum(hourly_lateral) != lateral: raise OracleError("hourly water sum")
    if peak == 0:
        if surface != 0 or duration != 0: raise OracleError("zero peak/duration")
    elif not close(peak, max(hourly_surface)/3600.0, 0.0) or not close(duration, surface/peak, 1.001e-9): raise OracleError("peak/duration")
    sediment = ltr_sum(hourly_sed)
    if sediment > 0:
        if not close(sum(frac), 1.0, 1e-9): raise OracleError("fraction sum")
    elif any(not positive_zero(value) for value in frac):
        raise OracleError("zero-sediment fractions")
    if surface > 0:
        for c_i, f_i in zip(conc, frac):
            if not close(c_i*surface, f_i*sediment, 1e-9): raise OracleError("class closure")
    elif any(not positive_zero(x) for x in conc): raise OracleError("zero-surface concentration")
    # TOL-SED-007 has a fixed 1e-9 kg/m floor.  Divide first: the floor does
    # not scale with width, so common-width cancellation is invalid.
    sed_m, det_m, dep_m = sediment / width_m, detachment / width_m, deposition / width_m
    scale = max(abs(sed_m), abs(det_m), abs(dep_m), 1e-9)
    if abs(sed_m - (det_m-dep_m)) > 1e-9 * scale: raise OracleError("sediment D/P closure")
    return {"identity":identity, "native_pair_sha256":native_sha.hex(), "erosion_day_sha256":erosion_sha.hex(), "surface":surface, "lateral":lateral, "duration":duration, "peak":peak, "detachment":detachment, "deposition":deposition, "conc":conc, "frac":frac, "hourly_surface":hourly_surface, "hourly_sed":hourly_sed, "hourly_lateral":hourly_lateral, "refusal_receipts":refusals, "states":states}


def parse_registry(c):
    expected = {
        1000:(1,2,1000,1,1), 1001:(1,2,1001,1,1),
        1002:(1,2,1000,2,2), 1003:(1,2,1001,2,2),
        1004:(1,2,1002,1,1), 1005:(1,2,1003,1,1),
        1006:(1,2,1002,1,1), 1007:(1,2,1004,1,1),
    }
    rows = []
    for _ in range(c.u32()):
        ident = c.u16(); row = (c.u8(), c.u8(), c.u16(), c.u8(), c.u8())
        label = c.string(); rows.append((ident, row, label))
    if [row[0] for row in rows] != list(expected): raise OracleError("native registry order/membership")
    if any(row != expected[ident] for ident, row, _ in rows): raise OracleError("native registry schema")
    return rows


def parse_years(c, nyear):
    years = [(c.u32(), c.i32(), c.u16(), c.u16(), c.u16(), c.u8()) for _ in range(c.u32())]
    if len(years) != nyear: raise OracleError("year count")
    expected = sum(row[2] for row in years)
    if any(row[0] != i+1 or row[2] == 0 or row[3] > row[4] for i, row in enumerate(years)): raise OracleError("year table")
    return years, expected


def parse_directory(c, expected_count):
    start = c.pos; entries = []
    for _ in range(c.u32()):
        year, calendar, julian, kind = c.u32(), c.i32(), c.u16(), c.u8()
        entries.append((year, calendar, julian, kind, c.u64(), c.u32(), c.u32()))
    end = c.pos
    if len(entries) != expected_count or not entries: raise OracleError("directory count")
    if [(x[0],x[2]) for x in entries] != sorted((x[0],x[2]) for x in entries): raise OracleError("directory order")
    return start, end, entries


def verify_footer(data, directory_start, directory_end, entries):
    payload_end = directory_end
    for entry in entries:
        if entry[4] != payload_end or entry[5] < 1: raise OracleError("payload offsets")
        payload_end += entry[5]
    if payload_end + 20 != len(data): raise OracleError("schema1 footer position")
    c = Cursor(data, payload_end); directory_crc, file_crc = c.u32(), c.u32(); count, magic = c.u32(), c.raw(8)
    if magic != b"ENDHBP01" or count != len(entries): raise OracleError("footer fields")
    if crc32c(data[directory_start:directory_end]) != directory_crc: raise OracleError("directory CRC32C")
    mutable = bytearray(data); mutable[payload_end+4:payload_end+8] = b"\0" * 4
    if crc32c(mutable) != file_crc: raise OracleError("file CRC32C")


def compare_raw_days(days, context, native_root):
    if native_root is None: return []
    results = []
    if len(days) != len(context["expected_days"]): raise OracleError("expected history length")
    for i, (day, expected) in enumerate(zip(days, context["expected_days"], strict=True), 1):
        # The payload identity is canonical JSON of exactly the ExpectedDay pair.
        expected_bytes = json.dumps(expected, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
        if day["identity"] != expected_bytes: raise OracleError("ExpectedDay payload identity")
        interval = expected["lower"]["day_interval_id"]
        pair = native_root / "connected-pair" / f"day-{interval}.json"
        erosion = native_root / "native-wave1-erosion" / f"day-{interval}.json"
        if not pair.is_file() or not erosion.is_file(): raise OracleError("native raw day missing")
        if hashlib.sha256(pair.read_bytes()).hexdigest() != day["native_pair_sha256"]: raise OracleError("native pair digest")
        if hashlib.sha256(erosion.read_bytes()).hexdigest() != day["erosion_day_sha256"]: raise OracleError("erosion day digest")
        results.append({"day":i, "interval":interval, "raw_digests":"matched"})
    return results


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--hbp", type=Path, required=True)
    ap.add_argument("--descriptor", type=Path, required=True)
    ap.add_argument("--supplied-v4", type=Path)
    ap.add_argument("--runfile", type=Path)
    ap.add_argument("--receiver-profile", type=Path)
    ap.add_argument("--native-days", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args(); data = args.hbp.read_bytes()
    c, descriptor_sha, context_sha, strings = header(data)
    if descriptor_sha != hashlib.sha256(args.descriptor.read_bytes()).digest(): raise OracleError("descriptor digest")
    hillslope, nyear, begin, npart, nofe, max_layers = c.u32(), c.u32(), c.i32(), c.u16(), c.u16(), c.u16()
    _calendar, _enum, simulation = c.string(), c.u16(), c.u8()
    profile, raw_context = c.u16(), c.raw(c.u32())
    if (profile, npart, nofe, simulation) != (1,5,2,1): raise OracleError("native dimensions")
    context = parse_context(raw_context, context_sha, descriptor_sha, strings)
    if context["hillslope_id"] != hillslope: raise OracleError("hillslope context identity")
    if args.supplied_v4 and hashlib.sha256(args.supplied_v4.read_bytes()).hexdigest() != context["supplied_v4_sha256"]: raise OracleError("supplied-V4 digest")
    if args.supplied_v4:
        supplied = load_json_bytes(args.supplied_v4.read_bytes())
        for lane in context["lanes"]:
            text = supplied["lanes"][lane["lane_id"]]["vegetated"]["management_utf8"]
            if not isinstance(text, str) or hashlib.sha256(text.encode("utf-8")).hexdigest() != lane["management"]["sha256"]: raise OracleError("management source custody")
    if args.runfile and hashlib.sha256(args.runfile.read_bytes()).hexdigest() != context["runfile_sha256"]: raise OracleError("runfile digest")
    if args.receiver_profile and hashlib.sha256(args.receiver_profile.read_bytes()).hexdigest() != context["terminal_receiver"]["receiver_profile_sha256"]: raise OracleError("receiver-profile digest")
    if args.runfile and args.receiver_profile:
        with args.runfile.open("rb") as f: runfile = tomllib.load(f)
        declared = runfile.get("inputs", {}).get("native_watershed_receiver_profile")
        if not isinstance(declared, str) or (args.runfile.parent / declared).resolve() != args.receiver_profile.resolve(): raise OracleError("receiver runfile resolver")
    diameters = [c.f64() for _ in range(c.u32())]
    if len(diameters) != 5 or any(not math.isfinite(x) or x <= 0 for x in diameters): raise OracleError("diameters")
    years, expected_count = parse_years(c, nyear)
    registry = parse_registry(c)
    directory_start, directory_end, entries = parse_directory(c, expected_count)
    verify_footer(data, directory_start, directory_end, entries)
    days = []
    for entry in entries:
        payload = data[entry[4]:entry[4]+entry[5]]
        if crc32c(payload) != entry[6]: raise OracleError("payload CRC32C")
        days.append(parse_payload(payload, entry, max_layers, context["lanes"][1]["width_m"]))
    raw_comparisons = compare_raw_days(days, context, args.native_days)
    report = {"audit":"native-hbp-independent-oracle-v2", "status":"PASS", "hbp_sha256":hashlib.sha256(data).hexdigest(), "header_strings":strings, "context":context, "dimensions":{"hillslope_id":hillslope,"nyear":nyear,"begin_year":begin,"npart":npart,"nofe":nofe,"max_layers":max_layers}, "particle_diameter_m":diameters, "year_entries":len(years), "registry":registry, "days":days, "raw_day_comparisons":raw_comparisons, "note":"Independent byte decoder; validates SC-INFILE-HBP-001 refusal records as 202-byte bodies plus u16 wire prefix. External supplied-V4/runfile/receiver custody comparisons require their dedicated files and are intentionally not inferred."}
    args.out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
