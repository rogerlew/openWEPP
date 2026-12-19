"""Independent soil-owner period reconstruction from retained reference operands.

Diagnostic until the input reference geometry and complete owner proof qualify.
No reported residual or net energy is used as an operand.
"""
import copy, hashlib, json, math, sys
from pathlib import Path
prefix_path, owners_path, event_path, wet_path, arm, output_path = sys.argv[1:]
paths = list(map(Path, (prefix_path, owners_path, event_path, wet_path)))
def load(path):
    text = path.read_text()
    return json.JSONDecoder().raw_decode(text[text.index('{'):])[0]
def vector(value):
    assert len(value) == 10 and all(math.isfinite(x) for x in value)
    return list(value)
def joined(a, b):
    assert len(a) == len(b) == 10
    assert all(abs(x-y) <= 1e-6 for x,y in zip(a,b,strict=True)), 'soil state join'
def summed(vectors):
    return [math.fsum(v[k] for v in vectors) for k in range(10)]
prefix, owners, events, wet = map(load, paths)
rows = []
for r in prefix['rows_by_producer_profile_arm'][arm]:
    trace = r['accepted_step_trace']; faces = []
    for step in trace:
        duration = step['duration_s']/2
        assert duration > 0 and math.isfinite(duration)
        for name in ('fine_first_operands','fine_second_operands'):
            rate = vector(step[name]['interfaces_downward_w_m2'])
            components = step[name.replace('_operands', '_external_components')]
            assert step[name]['shortwave_w_m2'] * duration == components[0], 'prefix rate-versus-total units'
            assert rate[0] * duration == components[3], 'prefix top-face rate-versus-total units'
            faces.append([duration*x for x in rate])
    rows.append(dict(clock=r['clock'],pre=vector(trace[0]['state_pre_j_m2'][1:]),post=vector(r['soil_enthalpy_j_m2']),faces=summed(faces)))
for r in owners['rows']:
    rows.append(dict(clock=r['ordinal'],pre=vector(r['raw_pre']['soil_enthalpy_j_m2']),post=vector(r['raw_post']['soil_enthalpy_j_m2']),faces=vector(r['gross_operands']['soil_faces_j_m2'])))
event = events[arm]
for r in wet['rows']:
    if r['ordinal']==52:
        event_soil=vector(event['event_state'][3:13])
        joined(event_soil, vector(r['common_pre_state']['soil_h']))
        faces=summed([vector(event['event_state'][22:32]),vector(r['common_ledger']['soil_faces']),vector(r['bare_ledger']['soil_faces'])])
        # These subsegment equations independently check the serialization join.
        for start,end,ledger in ((r['common_pre_state']['soil_h'],r['s0_state']['soil_h'],r['common_ledger']), (r['s0_state']['soil_h'],r['state']['soil_h'],r['bare_ledger'])):
            fs=vector(ledger['soil_faces'])
            assert all(abs(end[i]-start[i]-fs[i]+(fs[i+1] if i<9 else 0))<=1e-6 for i in range(10)), 'clock52 soil segment closure'
    else:
        faces=vector(r['ledger']['soil_faces'])
    rows.append(dict(clock=r['ordinal'],pre=rows[-1]['post'],post=vector(r['state']['soil_h']),faces=faces))
assert [r['clock'] for r in rows]==list(range(96))
def validate(records):
    for a,b in zip(records,records[1:]): joined(a['post'],b['pre'])
    folds=[]
    for label,group in (('day1',records[:48]),('day2',records[48:]),('two_day',records)):
        incoming=summed([r['faces'] for r in group]); outgoing=incoming[1:]+[0.]
        delta=[group[-1]['post'][i]-group[0]['pre'][i] for i in range(10)]
        residual=[delta[i]-incoming[i]+outgoing[i] for i in range(10)]
        assert all(math.isfinite(x) and abs(x)<=1e-6 for x in residual), (label,residual)
        folds.append(dict(period=label,initial=group[0]['pre'],final=group[-1]['post'],incoming_face_j_m2=incoming,outgoing_face_j_m2=outgoing,store_delta_j_m2=delta,residual_j_m2=residual))
    return folds
folds=validate(rows)
poison=copy.deepcopy(rows);poison[48]['faces'][1]+=1.
try:validate(poison)
except AssertionError: rejected=True
else:raise AssertionError('opposing soil-owner poison was accepted')
result=dict(status='PASS_SOIL_OWNER_PERIODS_ONLY',scope='ten soil owners, each day and two-day; not complete reference or package qualification',arm=arm,sources={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths},folds=folds,opposing_owner_face_poison_rejected=rejected)
Path(output_path).write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(dict(status=result['status'],max_abs_energy_residual_j_m2=max(abs(x) for f in folds for x in f['residual_j_m2']))))
