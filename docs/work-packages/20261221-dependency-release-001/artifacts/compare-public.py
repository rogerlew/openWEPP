#!/usr/bin/env python3
"""Compare all qualified public tables across dependency resolutions.

This supplements, and does not replace, the retained independent HBP, native
closure, restart and protected-daily checks. Parquet encoding bytes may change;
schema including metadata, row order, values, nulls and codecs must agree.
"""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path

import pyarrow.parquet as pq


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('qa_dir', type=Path)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location(
        'qualified_public_inventory', args.qa_dir / 'independent-reproduction-comparator.py')
    inventory = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(inventory)
    result = {'baseline': str(args.baseline), 'candidate': str(args.candidate),
              'inventory_sha256': digest(Path(spec.origin)), 'tables': [], 'errors': []}
    for arm in inventory.ARMS:
        for name in inventory.PUBLIC:
            paths = [root / 'supervisor' / arm / 'output/interchange' / name
                     for root in (args.baseline, args.candidate)]
            tables = [pq.read_table(path) for path in paths]
            parquet = [pq.ParquetFile(path) for path in paths]
            codecs = [sorted({f.metadata.row_group(i).column(j).compression
                              for i in range(f.metadata.num_row_groups)
                              for j in range(f.metadata.num_columns)}) for f in parquet]
            checks = {
                'schema_and_metadata': tables[0].schema.equals(tables[1].schema, check_metadata=True),
                'ordered_values_and_nulls': tables[0].to_pylist() == tables[1].to_pylist(),
                'physical_schema': parquet[0].schema.equals(parquet[1].schema),
                'compression': codecs[0] == codecs[1],
            }
            result['tables'].append({'arm': arm, 'name': name, 'checks': checks,
                                     'rows': [t.num_rows for t in tables], 'codecs': codecs,
                                     'sha256': [digest(p) for p in paths]})
            result['errors'].extend(f'{arm}/{name}: {k}' for k, ok in checks.items() if not ok)
    signed = [json.loads((root / 'supervisor/signed-comparison.json').read_text())
              for root in (args.baseline, args.candidate)]
    key = 'signed_event_minus_control_outlet_delta_m3'
    if any(x.get('status') != 'PASS' for x in signed) or signed[0][key] != signed[1][key]:
        result['errors'].append('signed outlet response differs or is not PASS')
    result['signed_outlet_delta_m3'] = [x[key] for x in signed]
    result['status'] = 'FAIL' if result['errors'] else 'PASS'
    with args.output.open('x') as stream:
        json.dump(result, stream, indent=2)
        stream.write('\n')
    print(json.dumps({'status': result['status'], 'tables': len(result['tables']),
                      'errors': result['errors']}))
    raise SystemExit(bool(result['errors']))


if __name__ == '__main__':
    main()
