"""Inherited closure replay and synthetic operand-corruption controls only."""
import json,copy
from pathlib import Path
from audit_hourly import audit
from metrics import require
P=Path(__file__).resolve().parents[1]
cells={}
for line in (P/'artifacts/inherited-hourly-reference.jsonl').open():
    r=json.loads(line);key=(r['case_id'],r['profile_id'])
    if r['record_kind']=='cell_start':cells[key]=[r['seed'],[]]
    elif r['record_kind']=='interval_end':cells[key][1].append(r)
reports={str(k):audit(*v) for k,v in cells.items()}
require(len(reports)==20 and all(r['status']=='PASS' for r in reports.values()),'inherited hourly closure')
seed,rows=cells['dry_warm','practical']
for name in ('mass','energy','interface','phase_energy'):
    bad=copy.deepcopy(rows);r=bad[0]['receipt']
    if name=='mass':r['ledger']['liquid_in']+=1
    elif name=='energy':r['q_sw']+=100
    elif name=='interface':r['top_soil_credit']+=100
    else:r['ledger']['liquid_energy_in']+=100
    require(audit(seed,bad)['status']=='FAIL','poison escaped '+name)
report={'status':'PASS','scope':'inherited hourly closure and mass/energy/interface/phase-energy poison controls; not new candidate evidence','cells':reports}
(P/'artifacts/hourly-audit-controls.json').write_text(json.dumps(report,indent=2)+'\n')
print('PASS:20inherited cells and4operand poison controls')
