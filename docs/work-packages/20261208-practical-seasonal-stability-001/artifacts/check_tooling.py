"""Focused synthetic checks; deliberately imports runner/analyzer without invoking main."""
import copy
import importlib.util
import json
import tempfile
from pathlib import Path

ART=Path(__file__).resolve().parent
def require(ok,msg):
    if not ok: raise RuntimeError(msg)
def load(name):
    spec=importlib.util.spec_from_file_location(name,ART/(name+'.py')); mod=importlib.util.module_from_spec(spec); spec.loader.exec_module(mod); return mod
r=load('run_study'); a=load('analyze_study')
reused=[c for c in r.P['cells'] if c['origin']=='reused']
for cell in reused: require(r.old_row(cell)['status']=='COMPLETE','reused row validation')
sample=(r.OLD/r.P['reuse']['results']/'cell-120.stdout').read_text()
for bad,reason in [(sample+'bogus x=y\n','unknown stdout record type'),(sample.replace('daily_state ','daily_state snow=0 snow=1 ',1),'duplicate/empty')]:
    try:r.parse(bad)
    except RuntimeError as e:require(reason in str(e),'wrong malformed rejection')
    else:raise AssertionError('malformed stdout accepted')
for bad in [sample.replace('state snow=', 'state snow=9', 1), sample.replace('phase_s_delta=', 'phase_s_delta=9', 1)]:
    try:r.parse(bad)
    except RuntimeError:pass
    else:raise RuntimeError('terminal aggregate poison accepted')
failure=json.loads((r.OLD/r.P['reuse']['results']/'cell-003.json').read_text()); failure['stdout']=(r.OLD/r.P['reuse']['results']/'cell-003.stdout').read_text(); failure['stderr']=(r.OLD/r.P['reuse']['results']/'cell-003.stderr').read_text()
bad=copy.deepcopy(failure);bad['stderr']=bad['stderr'].replace('shared_history_mass','raw_wmax')
try:r.validate({'multiplier':.1,'max_step_s':60},bad)
except RuntimeError as e:require('failure taxonomy' in str(e),'wrong failure taxonomy')
else:raise AssertionError('bad stderr accepted')
bad=copy.deepcopy(failure);bad['returncode']=2
try:r.validate({'multiplier':.1,'max_step_s':60},bad)
except RuntimeError:pass
else:raise AssertionError('wrong returncode accepted')
row=r.old_row(reused[0]); poisoned=copy.deepcopy(row); poisoned['cell']=dict(poisoned['cell'],multiplier=999)
try:r.validate(poisoned['cell'],dict(returncode=0,stdout=(r.OLD/r.P['reuse']['results']/'cell-120.stdout').read_text(),stderr=''))
except RuntimeError as e:require('cell identity' in str(e),'wrong identity rejection')
else:raise AssertionError('identity poison accepted')
base=copy.deepcopy(row); candidate=copy.deepcopy(row); candidate['days']=copy.deepcopy(row['days']); candidate['days'][0]['cover']='1.0' if float(row['days'][0]['cover']) < .01 else '0.0'
x=a.comparison(candidate,base); require(x['cover_endpoint']['classification']=='DISAGREE','endpoint disagreement')
candidate['days'][0]['phase_s_delta']=str(float(candidate['days'][0]['phase_s_delta'])+.5)
x=a.comparison(candidate,base); require(x['metrics']['phase_s_delta_daily_increment']>=.5 and x['metrics']['phase_s_delta_cumulative_prefix']>=.5,'aligned phase metrics')
require(all(a.budget(m)>0 for m in a.METRICS),'all metric budgets')
missing=copy.deepcopy(base);missing['status']='TYPED_FAILURE';require(a.comparison(missing,base)['status']=='UNRESOLVED','missing reference')
rows=[]
for cell in a.P['cells']:
    z=copy.deepcopy(base);z['cell']=cell;z['origin']=cell['origin'];rows.append(z)
out=a.analyze(rows);require(out['candidates']['m1000-c60']['combined_stability']=='PASS','end-to-end analysis')
rows[1]['days'][0]['snow']=str(float(rows[1]['days'][0]['snow'])+.03)
out=a.analyze(rows);require(out['candidates']['m1000-c60']['numeric_stability']=='UNRESOLVED','U over 20 percent unresolved')
rows=[]
for cell in a.P['cells']:
    z=copy.deepcopy(base);z['cell']=cell;z['origin']=cell['origin'];rows.append(z)
rows[9]['days'][0]['snow']=str(float(rows[9]['days'][0]['snow'])+0.2)
out=a.analyze(rows)
require(out['candidates']['m1000000-c900']['screens']['snow']=='FAIL','outer candidate E budget failure')
rows[9]['days'][0]['cover']='1.0' if float(rows[0]['days'][0]['cover']) < .01 else '0.0';out=a.analyze(rows);require(out['candidates']['m1000000-c900']['combined_stability']=='FAIL','endpoint override')
wa=copy.deepcopy(base); wb=copy.deepcopy(base); wa['days'][0]['wmax']='2'; wb['days'][0]['wmax']='4'; wa['days'][0]['snow']='1'; wb['days'][0]['snow']='3'
require(abs(a.comparison(wa,wb)['shared_history_mass_consequence_max_abs']-1.0)<1e-12,'shared-history formula')
plateau=[x for x in a.analyze(rows)['grid']['trends'] if x['axis']=='cap' and x['fixed']==1000 and x['metric']=='snow'][0]
require(plateau['label']=='EXACT_PLATEAU','grid plateau trend')
rows[1]['days'][0]['snow']=str(float(rows[1]['days'][0]['snow'])+.01); rows[2]['days'][0]['snow']=str(float(rows[2]['days'][0]['snow'])+.005)
reversal=[x for x in a.analyze(rows)['grid']['trends'] if x['axis']=='cap' and x['fixed']==1000 and x['metric']=='snow'][0]
require(reversal['label']=='REVERSAL','grid reversal trend')
with tempfile.TemporaryDirectory() as td:
    root=Path(td); (root/'results').mkdir(); (root/'custody.json').write_text('{"files":[]}')
    (root/'results'/'index.json').write_text(json.dumps({'rows':rows}))
    old_art=a.ART; a.ART=root
    try:a.main()
    finally:a.ART=old_art
    require((root/'analysis.json').exists(),'analysis main output')
print('PASS: 6 immutable reuse validations, malformed stdout/failure/identity poison, and semantic phase/endpoint/missing checks; no subprocess launched')

threshold=a.P['covered_endpoint_threshold']
require(a.covered([{'cover':str(threshold-1e-12)},{'cover':str(threshold)},{'cover':str(threshold+1e-12)}]) == [False,True,True], 'exact protocol endpoint boundary')
print('PASS: protocol endpoint boundary and coarse-to-fine grid convention')

require(reversal['levels']==[900,225,60], 'coarse-to-fine cap direction')

# Exact predicate boundaries use zero-baseline synthetic snow to avoid subtraction cancellation.
import math
for boundary_kind in ['reference_spread','candidate_budget']:
    limit=(.2 if boundary_kind=='reference_spread' else 1.0)*a.budget('snow')
    for value,expected in [(math.nextafter(limit,-math.inf),'PASS'),(limit,'PASS'),(math.nextafter(limit,math.inf),'UNRESOLVED' if boundary_kind=='reference_spread' else 'FAIL')]:
        boundary_rows=[]
        for cell in a.P['cells']:
            row_copy=copy.deepcopy(base);row_copy['cell']=cell
            for day in row_copy['days']:day['snow']='0'
            boundary_rows.append(row_copy)
        changed=1 if boundary_kind=='reference_spread' else 9
        boundary_rows[changed]['days'][0]['snow']=repr(value)
        target='m1000-c60' if boundary_kind=='reference_spread' else 'm1000000-c900'
        require(a.analyze(boundary_rows)['candidates'][target]['screens']['snow']==expected, boundary_kind+' exact threshold')
print('PASS: below/equal/above reference spread and candidate budget predicates')

# One-terminal-record poisons must be rejected without changing daily data.
def poison_terminal(text, tag, field, value):
    lines=text.splitlines()
    for index,line in enumerate(lines):
        if line.startswith(tag):
            tokens=line.split()
            tokens=[field+'='+str(value) if token.startswith(field+'=') else token for token in tokens]
            lines[index]=' '.join(tokens)
            return '\n'.join(lines)+'\n'
    raise RuntimeError('poison target absent')
for tag,field,value in [('regime_id=','completed_seconds_per_day',1),('regime_id=','accepted_trials',1),('regime_id=','rejected_trials',0),('regime_id=','attempted_carrier_calls',1),('regime_id=','checksum',1),('regime_id=','events_truncated','false'),('regime_id=','omitted_events',0),('state ','f',.8),('state ','volume_m3_m2',1),('ledgers ','external_mass',1),('ledgers ','external_heat_j_m2',0),('ledgers ','surface_heat_j_m2',1)]:
    try:r.validate(reused[0],dict(returncode=0,stdout=poison_terminal(sample,tag,field,value),stderr=''))
    except RuntimeError:pass
    else:raise RuntimeError('terminal poison accepted '+field)
require(r.validate({'multiplier':.1,'max_step_s':60},failure)[3]=='TYPED_FAILURE','real minimum-step taxonomy acceptance')
print('PASS: 12 terminal poisons and retained real minimum-step failure')
