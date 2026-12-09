"""Retain hourly endpoints and observed events from the committed v2 raw source."""
from pathlib import Path
import gzip
import hashlib
import json

package = Path(__file__).resolve().parents[1]
source = package.parent/'20261208-native-coupled-consumer-admission-001/artifacts/v2-correctness.jsonl.gz'
expected = '6c6154babb2ee35644f7e38908721b664ea33ea809b7232b4687bea29ddb2ce5'
with source.open('rb') as stream:
    actual = hashlib.file_digest(stream, 'sha256').hexdigest()
if actual != expected:
    raise RuntimeError('reference source identity mismatch')
counts = {}; records = []; terminals = {}
expected_keys = {f'{case}::{profile}'
                 for case in ('dry_warm','wet_warm','frozen_ground','freeze_thaw')
                 for profile in ('practical','ref_1e-06_60','ref_1e-06_225','ref_1e-05_60','ref_1e-05_225')}
with gzip.open(source, 'rb') as stream:
    for line in stream:
        # The producer's sorted object places record_kind in the first256bytes
        # for step records. All nonstep records are parsed and retained below.
        if b'"record_kind":"step"' in line[:256]:
            if b'"event_keys":[]' in line:
                continue
            row = json.loads(line)
            if not row['trace']['event_keys']:
                raise RuntimeError('unexpected nonempty event dispatch')
            records.append({key:row[key] for key in ('case_id','profile_id','interval_id')} | {'record_kind':'observed_event','event_keys':row['trace']['event_keys'],'event_time_s':row['trace']['event_time_s']})
        else:
            row = json.loads(line)
            if row['record_kind'] == 'step':
                raise RuntimeError('step exceeded fixed header prefix; cannot silently omit')
            if row['record_kind'] not in ('cell_start','interval_start','interval_end','cell_end'):
                raise RuntimeError('unknown reference record')
            records.append(row)
            key = f"{row['case_id']}::{row['profile_id']}"
            if row['record_kind'] == 'interval_end':
                counts[key] = counts.get(key,0)+1
            elif row['record_kind'] == 'cell_end':
                if key in terminals or row['status'] != 'SUCCESS' or row['completed_s'] != 604800 or row['failure'] is not None or row['trace_equivalence'] is not True:
                    raise RuntimeError('invalid/duplicate reference terminal '+key)
                terminals[key] = True
if set(counts) != expected_keys or set(terminals) != expected_keys or any(n != 168 for n in counts.values()):
    raise RuntimeError(f'incomplete reference inventory {counts}')
output = package/'inputs/reference-hourly.json'
output.write_text(json.dumps({'source':str(source.relative_to(package.parent.parent.parent)), 'source_sha256':actual, 'scope':'hourly endpoints and observed events only; no claim to repeat prior elementary closure verification', 'counts':counts,'records':records},separators=(',',':'))+'\n')
print(json.dumps({'status':'PASS','cells':len(counts),'hours':sum(counts.values()),'records':len(records),'sha256':hashlib.sha256(output.read_bytes()).hexdigest()}))
