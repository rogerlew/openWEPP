"""Read-only inherited field/seed/forcing binding; never runs the candidate.

Raw state fields retain K, kg/m2, J/m2. Hourly ledger mass fields retain
nonnegative kg/m2 amounts; in/out and melt/freeze are separate directions.
Signed observables are derived only by metrics.py, never from net receipts.
The raw forcing object's IDs/start are daily-local; the enclosing interval
IDs/start are absolute, as emitted by native_ground_campaign.rs::requests.
"""
import copy
import hashlib
import json
from pathlib import Path
from metrics import daily_observables, require
P = Path(__file__).resolve().parents[1]
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def validate(records, manifest, protocol, inputs):
    profiles = manifest['reference_profiles']
    expected = {(c['case_id'], p) for c in manifest['cases'] for p in ['practical', *profiles]}
    cells = {}
    for r in records:
        key = (r['case_id'], r['profile_id'])
        require(key in expected, 'unknown case/profile')
        kind = r['record_kind']
        if kind == 'cell_start':
            require(key not in cells, 'duplicate cell start')
            cells[key] = {'seed': r['seed'], 'starts': [], 'ends': [], 'closed': False}
        else:
            require(key in cells and not cells[key]['closed'], 'record outside open cell')
            cell = cells[key]
            if kind == 'interval_start': cell['starts'].append(r)
            elif kind == 'interval_end': cell['ends'].append(r)
            elif kind == 'cell_end':
                require(r['status'] == 'SUCCESS' and r['failure'] is None and r['trace_equivalence'] is True and r['completed_s'] == 604800 and r['interval_count'] == 168, 'incomplete reference')
                cell['closed'] = True
            else: require(kind == 'step', 'unknown raw record kind')
    require(set(cells) == expected, 'cell inventory')
    result = {}
    for c in protocol['cases']:
        case = c['id']; inp = inputs[case]
        require(inp['case_id'] == case and inp['provider_id'] == c['provider_id'] and inp['area_id'] == c['area_id'], 'candidate identity')
        require(inp['geometry'] == protocol['geometry'], 'geometry mismatch')
        require(len(inp['forcing']) == 168, 'candidate forcing inventory')
        seed = cells[case, 'practical']['seed']
        require(all(cells[case, p]['seed'] == seed for p in profiles), 'profile initial-state mismatch')
        require(inp['z0'] == [seed['litter']['liquid_kg_m2'] + seed['litter']['ice_kg_m2'], seed['litter']['enthalpy_j_m2'], *[s['temperature_k'] for s in seed['soil']]], 'candidate initial-state mismatch')
        require([s['total_water_kg_m2'] for s in seed['soil']] == inp['geometry']['soil_total_water_kg_m2'], 'soil inventory mismatch')
        result[case] = {}
        for profile in ['practical', *profiles]:
            cell = cells[case, profile]
            require(cell['closed'] and len(cell['starts']) == len(cell['ends']) == 168, 'hourly inventory')
            normalized = []
            for i, (start, end, forcing) in enumerate(zip(cell['starts'], cell['ends'], inp['forcing']), 1):
                require(start['interval_id'] == end['interval_id'] == i and start['start_s'] == (i-1)*3600 and start['duration_s'] == 3600 and end['completed_s'] == i*3600, 'source chronology')
                require(start['provider_id'] == inp['provider_id'] and start['area_id'] == inp['area_id'], 'source ownership')
                local = c['daily_forcing_intervals'][(i-1)%24]
                require(start['forcing'] == local, 'source forcing vs protocol')
                boundary = protocol['boundary']
                require(boundary['terminal_packet'] is None and boundary['pai'] == 0, 'unsupported source boundary')
                expected_forcing = {k:v for k,v in boundary.items() if k not in ('provider','terminal_packet')}
                expected_forcing.update(start['forcing'])
                expected_forcing.update(interval_id=i, start_s=start['start_s'], duration_s=start['duration_s'], provider_id=start['provider_id'], canopy_provider_id=None)
                require(forcing == expected_forcing, 'candidate forcing vs source chronology')
                require(len(end['poststate']['soil']) == 3 and len(end['receipt']['soil_melt']) == len(end['receipt']['soil_freeze']) == 3, 'owner mapping inventory')
                # Explicit identity mapping: no unit conversion, sign flip or netting.
                normalized.append({k:copy.deepcopy(end[k]) for k in ('interval_id','completed_s','poststate','receipt')})
            if profile in profiles: result[case][profile] = daily_observables(normalized)
    return result

def main():
    manifest=json.loads((P/'inputs/workload-manifest.json').read_text())
    protocol_path=P/'inputs/baseline-protocol.json'
    raw_path=P/'artifacts/inherited-hourly-reference.jsonl'
    require(sha(protocol_path)==manifest['reference']['protocol_sha256'], 'protocol custody')
    require(sha(raw_path)==manifest['reference']['extracted_sha256'], 'raw custody')
    records=[json.loads(line) for line in raw_path.open()]
    inputs={}
    for c in manifest['cases']:
        path=P/c['path'];require(sha(path)==c['sha256'], 'input custody')
        inputs[c['case_id']]=json.loads(path.read_text())
    protocol=json.loads(protocol_path.read_text())
    result=validate(records,manifest,protocol,inputs)
    # Poison the real mapping inputs, requiring rejection without candidate use.
    controls=[]
    for name in ('seed','forcing','chronology','owner'):
        bad_records=copy.deepcopy(records);bad_inputs=copy.deepcopy(inputs)
        if name=='seed':
            next(r for r in bad_records if r['record_kind']=='cell_start' and r['profile_id']==manifest['reference_profiles'][0])['seed']['litter']['temperature_k']+=1
        elif name=='forcing': bad_inputs['dry_warm']['forcing'][25]['temperature_k']+=1
        elif name=='chronology':
            next(r for r in bad_records if r['record_kind']=='interval_end')['interval_id']=2
        else:
            next(r for r in bad_records if r['record_kind']=='interval_start')['provider_id']='WRONG'
        try: validate(bad_records,manifest,protocol,bad_inputs)
        except ValueError: controls.append(name)
        else: raise ValueError('poison escaped: '+name)
    output=P/'artifacts/reference-daily-observables.json'
    output.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
    report={'status':'PASS','cases':4,'reference_profiles':4,'validated_hour_pairs':20*168,'observables_per_cell':len(next(iter(next(iter(result.values())).values()))),'controls_rejected':controls,'raw_sha256':sha(raw_path),'normalized_sha256':sha(output),'mapping':'Identity SI fields from interval_end; separate nonnegative gross/directional receipts; daily-local forcing validated against absolute enclosing chronology; all5profile seeds equal'}
    (P/'artifacts/reference-normalization.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report))
if __name__=='__main__':main()
