#!/usr/bin/env python3
"""Strict aggregate readback; does not approve average-table chronology semantics."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import pyarrow.parquet as pq


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def number(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value) or value < 0:
        raise ValueError('Expected finite nonnegative mass')
    return float(value)


def total(values):
    return number(sum(number(value) for value in values))


def close_kg(actual, expected):
    if abs(number(actual) - number(expected)) > 1.0e-9:
        raise ValueError('Aggregate/class mass exceeds TOL-ROUTE-007 (1e-9 kg)')


def vector(value):
    if not isinstance(value, list) or len(value) != 5:
        raise ValueError('Expected five sediment classes')
    return [number(item) for item in value]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', type=Path, required=True)
    parser.add_argument('--receiver-audit', type=Path, required=True)
    parser.add_argument('--loss-chn', type=Path, required=True)
    parser.add_argument('--expected-rows', type=int, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    if args.expected_rows <= 0:
        raise ValueError('Expected row count must be positive')
    receipt = json.loads(args.receipt.read_text())
    audit = json.loads(args.receiver_audit.read_text())
    if audit.get('conservation_status') != 'PASS' or audit.get('receipt_sha256') != sha(args.receipt):
        raise ValueError('Receipt lacks a matching independent conservation audit')
    derived = []
    for day in receipt['days']:
        if len(day['intervals']) != 144:
            raise ValueError('Incomplete interval history')
        intervals = [vector(item['egress_kg']) for item in day['intervals']]
        classes = [total(row[cls] for row in intervals) for cls in range(5)]
        for actual, expected in zip(vector(day['class_egress_kg']), classes, strict=True):
            close_kg(actual, expected)
        derived.append({'date': day['date'], 'egress_kg': total(classes), 'classes_kg': classes})
    if not derived:
        raise ValueError('Missing receiver days')
    table = pq.read_table(args.loss_chn)
    if (table.schema.field('Sediment Yield').metadata or {}).get(b'units') != b'tonne':
        raise ValueError('Public sediment field must declare tonne units')
    rows = table.to_pylist()
    if len(rows) != args.expected_rows:
        raise ValueError('Unexpected public row cardinality')
    for row in rows:
        if row['Type'] != 'watershed' or row['chn_enum'] != receipt['channel_id'] or row['wepp_id'] != receipt['structure_element_id']:
            raise ValueError('Public row receiver identity mismatch')
    public_tonne = total(row['Sediment Yield'] for row in rows)
    public_kg = number(public_tonne * 1000.0)
    receipt_kg = total(row['egress_kg'] for row in derived)
    close_kg(public_kg, receipt_kg)
    args.out.write_text(json.dumps({
        'audit': 'public-sediment-readback-v2', 'status': 'PASS',
        'scope': 'aggregate numeric readback only; no table chronology/cardinality qualification',
        'receipt_sha256': sha(args.receipt), 'receiver_audit_sha256': sha(args.receiver_audit),
        'loss_chn_sha256': sha(args.loss_chn), 'driver_sha256': sha(Path(__file__)),
        'public_rows': len(rows), 'metadata_units': 'tonne',
        'public_sediment_kg': public_kg, 'receipt_interval_egress_kg': receipt_kg,
        'days_from_receipt_only': derived,
        'limitation': 'Public loss table has no day columns or per-day class masses; no row-order identity claim.',
    }, indent=2, allow_nan=False) + '\n')


if __name__ == '__main__':
    main()
