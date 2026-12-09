"""Negative controls for frozen support comparison semantics."""
import copy
import json
from pathlib import Path
import metrics as M
import reference as R

P=Path(__file__).resolve().parents[1]
case=copy.deepcopy(next(c for c in json.loads((P/'inputs/cases.json').read_text())['cases'] if c['case_id']=='forcing_jump_left'))
case['target_s']=8.
row=R.reference(case,1.)
refs=[{**copy.deepcopy(row),'width_s':w} for w in (4.,2.,1.)]
M.require(M.compare_protected(row,refs)['status']=='PASS','identity control')
for field in ('temperature','phase','vapor'):
    bad=copy.deepcopy(row)
    if field=='temperature': bad['projected']['soil'][1]['temperature_k']+=.11
    elif field=='phase': bad['melt'][2]+=1.1;bad['freeze'][2]+=1.1
    else: bad['receipts']['ledger.ice_in']+=1.1;bad['receipts']['ledger.ice_out']+=1.1
    M.require(M.compare_protected(bad,refs)['status']=='FAIL','protected alias escape '+field)
wide=copy.deepcopy(refs);wide[0]['projected']['litter']['temperature_k']+=.03
M.require(M.compare_protected(row,wide)['status']=='FAIL','reference spread escape')
actual={**row,'estimated_y':[0.]*5,'endpoint_residual':[0.]*5,
        'estimated_receipts':{k:0. for k in row['receipts']}}
M.require(M.local_estimator(actual,refs)['classification']=='TRUE_ADMISSION','local identity')
bad=copy.deepcopy(actual);bad['end_y'][0]+=.1
M.require(M.local_estimator(bad,refs)['classification']=='FALSE_ADMISSION','false admission escape')
bad=copy.deepcopy(actual);bad['estimated_y'][0]=.1
M.require(M.local_estimator(bad,refs)['classification']=='FALSE_REJECTION','false rejection escape')
left=copy.deepcopy(row);right=copy.deepcopy(row)
left.update(case_id='forcing_jump_left',target_s=900.)
right.update(case_id='forcing_jump_right',start_s=900.,start_y=list(left['end_y']))
left['melt'][0]=.75;right['melt'][0]=.75
M.require(M.chain(left,right)['melt'][0]==1.5,'chain prefix sum')
for mutation in ('duplicate_width','order','closure','case','receipts','jump','admission'):
    bad=copy.deepcopy(refs)
    try:
        if mutation=='duplicate_width':bad[1]['width_s']=4.
        elif mutation=='order':bad.reverse()
        elif mutation=='closure':bad[0]['closure']['status']='FAIL'
        elif mutation=='case':bad[0]['case_id']='wrong'
        elif mutation=='receipts':del bad[0]['receipts']['ledger.liquid_in']
        elif mutation=='jump':
            broken=copy.deepcopy(right);broken['start_y'][1]+=1.;M.chain(left,broken);raise RuntimeError('jump escaped')
        elif mutation=='admission':
            broken=copy.deepcopy(left);broken['closure']['status']='FAIL';M.chain(broken,right);raise RuntimeError('admission escaped')
        M.compare_protected(row,bad)
    except ValueError:pass
    else:raise ValueError('negative control escaped '+mutation)
print(json.dumps({'status':'PASS','checks':['identity','temperature perturbation','opposed gross phase','opposed vapor','reference spread','local true/false admission/rejection','forcing chain sum']}))
