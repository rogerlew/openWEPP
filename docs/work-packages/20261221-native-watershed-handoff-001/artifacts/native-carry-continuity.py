#!/usr/bin/env python3
"""Check actual adjacent erosion carries by IEEE bits; not width-normalizer parity."""
import argparse
import hashlib
import json
from pathlib import Path
import struct


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native_root', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    files = [args.native_root / 'native-wave1-erosion' / f'day-{day}.json'
             for day in (1, 2)]
    identities = {str(path.resolve()): sha(path) for path in files}
    first, second = [json.loads(path.read_text()) for path in files]
    for name in ('runfile_sha256', 'supplied_v4_sha256', 'source_lineage'):
        if first[name] != second[name]:
            raise RuntimeError('Adjacent source identity differs: ' + name)
    before, after = first['carries_after_day'], second['carries_before_day']
    if len(before) != 2 or len(after) != 2:
        raise RuntimeError('Expected exactly two actual OFE carries')
    rows = []
    for lane, (left, right) in enumerate(zip(before, after)):
        row = {'lane': lane, 'f64_bits': {}}
        for name in ('rfcum_m', 'daydis', 'rill_width_m'):
            a, b = struct.pack('<d', left[name]), struct.pack('<d', right[name])
            if a != b:
                raise RuntimeError(f'Carry discontinuity at lane {lane}: {name}')
            row['f64_bits'][name] = a.hex()
        if left['ifrost'] != right['ifrost']:
            raise RuntimeError('Integer frost carry differs')
        row['ifrost'] = left['ifrost']
        rows.append(row)
    if any(sha(Path(path)) != digest for path, digest in identities.items()):
        raise RuntimeError('Input bytes changed during readback')
    result = dict(status='PASS', scope=__doc__, source_files=identities,
                  driver_sha256=sha(Path(__file__)), carries=rows,
                  first_day_refusal_count=len(first['refusals']),
                  not_proven=['canonical initial width normalization',
                              'producer fatal error classification'])
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
