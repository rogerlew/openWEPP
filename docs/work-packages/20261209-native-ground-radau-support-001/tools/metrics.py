"""Prospective support reference/protected-output comparison predicates."""
import math

MASS_RECEIPTS = {'ledger.liquid_in','ledger.liquid_out','ledger.ice_in','ledger.ice_out'}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def protected(row, include_gross=True):
    result = {}
    states = [row['projected']['litter'], *row['projected']['soil']]
    for i, s in enumerate(states):
        for key, budget in (('temperature_k',.1),('liquid_kg_m2',.1),('ice_kg_m2',.1)):
            result[f'state.{i}.{key}'] = (s[key],budget)
    if include_gross:
        for i,(m,f) in enumerate(zip(row['melt'],row['freeze'],strict=True)):
            result[f'melt.{i}']=(m,1.)
            result[f'freeze.{i}']=(f,1.)
            result[f'net_phase.{i}']=(m-f,1.)
    a=row['receipts']
    for phase in ('liquid','ice'):
        for direction in ('in','out'):
            name=f'ledger.{phase}_{direction}'
            result[name]=(a[name],1.)
        result[f'net_vapor.{phase}']=(a[f'ledger.{phase}_in']-a[f'ledger.{phase}_out'],1.)
    require(all(math.isfinite(v) and b>0 for v,b in result.values()), 'nonfinite protected output')
    return result


def validate_references(candidate, references):
    require(len(references)==3,'requires all three independent widths')
    require([r['width_s'] for r in references]==[4.,2.,1.],'reference width/order inventory')
    names=set(references[-1]['receipts'])
    require(len(names)==22,'reference receipt cardinality')
    for r in references:
        require(r['case_id']==candidate['case_id'],'reference case identity')
        require(r['source_kind']=='independent_reference' and r['closure']['status']=='PASS','reference closure/source')
        require(set(r['receipts'])==names,'reference receipt inventory')
        require(len(r['end_y'])==len(r['start_y'])==5 and len(r['melt'])==len(r['freeze'])==4,'reference state/phase cardinality')
        require(all(math.isfinite(x) for x in [*r['end_y'],*r['start_y'],*r['receipts'].values()]),'nonfinite reference')


def compare_protected(candidate, references, include_gross=True):
    validate_references(candidate,references)
    rr=[protected(r,include_gross) for r in references]
    c=protected(candidate,include_gross)
    require(all(r.keys()==c.keys() for r in rr),'protected output cardinality')
    fields={}
    for key,(v,b) in c.items():
        vals=[r[key][0] for r in rr]
        u=max(vals)-min(vals)
        e=abs(v-vals[-1])
        fields[key]={'error':e,'spread':u,'budget':b,
                     'status':'PASS' if u<=.2*b and e+u<=b else 'FAIL'}
    return {'status':'PASS' if all(f['status']=='PASS' for f in fields.values()) else 'FAIL',
            'scope':'ALL_PROTECTED_SUPPORT_OUTPUTS' if include_gross else 'ENDPOINT_AND_VAPOR_ONLY_GROSS_NOT_QUALIFIED',
            'fields':fields}


def local_estimator(candidate, references):
    # Uses identical reference-based scales for estimate and actual error.
    # Endpoint conserved defects include the actual final-stage residual.
    validate_references(candidate,references)
    start=candidate['start_y']
    high=candidate['end_y']
    ref=references[-1]
    estimates=candidate['estimated_y']
    residual=candidate['endpoint_residual']
    require(len(start)==len(high)==len(estimates)==len(residual)==5,'physical cardinality')
    names=set(ref['receipts'])
    require(set(candidate['receipts'])==names==set(candidate['estimated_receipts']), 'passive cardinality')
    rows=[]
    for i in range(5):
        absolute=.001 if i==0 else 1.
        scale=absolute+.01*max(abs(start[i]),abs(ref['end_y'][i]))
        vals=[r['end_y'][i] for r in references]
        rows.append((abs(estimates[i])+abs(residual[i]),abs(high[i]-vals[-1]),max(vals)-min(vals),scale))
    for name in sorted(names):
        absolute=.001 if name in MASS_RECEIPTS else 1.
        scale=absolute+.01*abs(ref['receipts'][name])
        vals=[r['receipts'][name] for r in references]
        rows.append((abs(candidate['estimated_receipts'][name]),abs(candidate['receipts'][name]-vals[-1]),max(vals)-min(vals),scale))
    require(all(math.isfinite(x) for row in rows for x in row),'nonfinite local comparison')
    eta=max(e/s for e,_,_,s in rows)
    upper=max((e+u)/s for _,e,u,s in rows)
    lower=max(max(0.,e-u)/s for _,e,u,s in rows)
    if eta<=1 and upper<=1:
        verdict='TRUE_ADMISSION'
    elif eta<=1 and lower>1:
        verdict='FALSE_ADMISSION'
    elif eta>1 and upper<=1:
        verdict='FALSE_REJECTION'
    elif eta>1 and lower>1:
        verdict='TRUE_REJECTION'
    else:
        verdict='UNRESOLVED_REFERENCE'
    return {'classification':verdict,'eta':eta,'actual_error_lower':lower,'actual_error_upper':upper,
            'scope':'conserved and passive endpoint only; no gross phase controller qualification'}


def chain(left,right):
    require(left['case_id']=='forcing_jump_left' and right['case_id']=='forcing_jump_right','forcing chain identity')
    require(left['target_s']==right['start_s'],'forcing chain chronology')
    require(left['end_y']==right['start_y'],'forcing chain conserved discontinuity')
    require(left['source_kind']==right['source_kind'],'forcing chain source mismatch')
    if left['source_kind']=='independent_reference':
        require(left['closure']['status']=='PASS' and right['closure']['status']=='PASS','forcing chain reference closure')
    else:
        require(left['source_kind']=='candidate' and left['physical_admission']=='Admitted' and right['physical_admission']=='Admitted','forcing chain physical admission')
    require(left['receipts'].keys()==right['receipts'].keys(),'chain receipt cardinality')
    return {**right,'start_y':left['start_y'],'start_s':left['start_s'],
            'receipts':{k:left['receipts'][k]+right['receipts'][k] for k in right['receipts']},
            'melt':[a+b for a,b in zip(left['melt'],right['melt'],strict=True)],
            'freeze':[a+b for a,b in zip(left['freeze'],right['freeze'],strict=True)]}
