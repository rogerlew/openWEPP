#!/usr/bin/env python3
"""Functional admission tests against the frozen production HBP parser, not a physics audit."""
from pathlib import Path
import argparse
import hashlib
import importlib.util
import json
import struct
import subprocess

HERE = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--source', type=Path, required=True)
parser.add_argument('--probe', type=Path, required=True)
parser.add_argument('--rlib', type=Path, required=True)
parser.add_argument('--out', type=Path, required=True)
parser.add_argument('--build-record', type=Path, required=True)
parser.add_argument('--prefix', type=Path)
args = parser.parse_args()
SOURCE, PROBE, RLIB, OUT = args.source, args.probe, args.rlib, args.out
ORACLE = HERE / 'qa/native-hbp-independent-oracle.py'

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

spec = importlib.util.spec_from_file_location('independent_framing', ORACLE)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
data = SOURCE.read_bytes()
c, *_ = module.header(data)
c.u32(); nyear = c.u32(); c.i32(); c.u16(); c.u16(); c.u16()
c.string(); c.u16(); c.u8(); c.u16(); c.raw(c.u32())
c.raw(c.u32() * 8)
_, expected = module.parse_years(c, nyear)
module.parse_registry(c)
ds, de, entries = module.parse_directory(c, expected)
module.verify_footer(data, ds, de, entries)
payloads = [data[e[4]:e[4] + e[5]] for e in entries]
p = module.Cursor(payloads[0], 15)
p.string(); p.raw(64 + 48)
vector_offsets = []
for count in (5, 5, 24, 24, 24):
    assert p.u32() == count
    vector_offsets.append(p.pos)
    p.raw(8 * count)
count_pos = p.pos
assert p.u8() == 1
receipt = p.pos
assert p.u16() == 202
assert p.raw(10) == bytes([1, 1, 0, 1, 1, 1, 2, 1, 1, 0])
values = p.pos
assert p.pos + 192 == receipt + 204

# Rebuild only structural integrity fields after each semantic mutation. This
# ensures receipt tests reach the production semantic guards, not a stale CRC.
def packet(first):
    bodies = [bytes(first), *payloads[1:]]
    directory = bytearray(struct.pack('<I', len(entries)))
    offset = de
    for entry, body in zip(entries, bodies, strict=True):
        directory += struct.pack('<IiHBQII', *entry[:4], offset, len(body), module.crc32c(body))
        offset += len(body)
    assert len(directory) == de - ds
    out = bytearray(data[:ds]) + directory + b''.join(bodies)
    out += struct.pack('<III8s', module.crc32c(directory), 0, len(entries), b'ENDHBP01')
    struct.pack_into('<I', out, len(out) - 16, module.crc32c(out))
    return bytes(out)

assert packet(payloads[0]) == data
cases = []
def scalar_case(name, offset, fmt, value):
    body = bytearray(payloads[0]); struct.pack_into(fmt, body, offset, value)
    cases.append((name, packet(body), 'native refusal'))

scalar_case('body-length', receipt, '<H', 201)
for name, index, value in [('version',0,2), ('hour',1,24), ('upper-lane',2,1), ('refusing-lane',3,0), ('diagnostic',4,2), ('refusal-count-tag',5,2), ('discarded-count',6,1), ('disposition',7,0), ('upper-active',8,2), ('lower-result',9,1)]:
    scalar_case(name, receipt + 2 + index, '<B', value)
scalar_case('receipt-count-range', count_pos, '<B', 25)
scalar_case('negative-width', values, '<d', -1.0)
scalar_case('nonfinite-coefficient', values + 8 * 8, '<d', float('nan'))
scalar_case('negative-qin', values + 4 * 8, '<d', -1.0)
scalar_case('fraction-domain', values + 14 * 8, '<d', 1.1)
scalar_case('fraction-sum', values + 14 * 8, '<d', 0.05)
scalar_case('zero-qin-nonzero-fractions', values + 4 * 8, '<d', 0.0)
scalar_case('refused-hour-nonzero-sediment', vector_offsets[3] + 8, '<d', 0.1)
for name, second_hour in [('duplicate-hour', 1), ('unsorted-hours', 0)]:
    body = bytearray(payloads[0]); duplicate = bytearray(body[receipt:receipt + 204]); duplicate[3] = second_hour
    body[count_pos] = 2; body[receipt + 204:receipt + 204] = duplicate
    cases.append((name, packet(body), 'native refusal'))
cases += [('truncated', data[:-1], None), ('payload-corruption', data[:entries[0][4]] + bytes([data[entries[0][4]] ^ 1]) + data[entries[0][4] + 1:], None)]

if args.prefix is not None:
    cases.append(('private-prefix-not-complete', args.prefix.read_bytes(), None))
OUT.mkdir(exist_ok=False)
input_paths = [SOURCE, PROBE, RLIB, ORACLE, Path(__file__), HERE / 'hbp-parser-probe.rs', args.build_record]
if args.prefix is not None:
    input_paths.append(args.prefix)
inputs = {str(path): sha(path) for path in input_paths}
(OUT / 'protocol.json').write_text(json.dumps({'scope':'production parser functional negatives; no restart/supervisor or physics acceptance', 'inputs':inputs, 'negative_cases':[name for name, _, _ in cases], 'positive_stdout':'ACCEPT days=2 refusals=1', 'expected_negative_exit':1}, indent=2) + '\n')
results = []
for name, raw, expected_detail in [('positive', data, None), *cases]:
    path = OUT / (name + '.hbp'); path.write_bytes(raw)
    run = subprocess.run([str(PROBE), str(path)], capture_output=True, text=True)
    (OUT / (name + '.log')).write_text(run.stdout + run.stderr)
    ok = (run.returncode == 0 and run.stdout.strip() == 'ACCEPT days=2 refusals=1') if name == 'positive' else (run.returncode == 1 and 'REJECT' in run.stderr and (expected_detail is None or expected_detail in run.stderr))
    results.append({'case':name, 'exit':run.returncode, 'expected_detail':expected_detail, 'pass':ok, 'input_sha256':sha(path)})
unchanged = inputs == {path:sha(Path(path)) for path in inputs}
record = {'scope':'production parser bound to supplied immutable probe/library/build record', 'status':'PASS' if unchanged and all(r['pass'] for r in results) else 'FAIL', 'inputs_unchanged':unchanged, 'cases':results}
(OUT / 'results.json').write_text(json.dumps(record, indent=2) + '\n')
print(json.dumps(record, indent=2))
assert record['status'] == 'PASS'
