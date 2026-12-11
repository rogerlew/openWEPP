"""Independent undivided coarse/fine and temporal allocation reconstruction."""
import math
from types import SimpleNamespace
from audit_stages import R
from metrics import require
import enclosures as E

def fields(state,receipt,names):
    result={}
    for owner,value in zip(('litter','soil0','soil1','soil2'),state,strict=True):
        for key in ('temperature_k','liquid_kg_m2','ice_kg_m2'):result[owner+'.'+key]=getattr(value,key)
    for phase in ('melt','freeze'):
        for owner,value in zip(('litter','soil0','soil1','soil2'),receipt['gross_'+phase+'_kg_m2'],strict=True):result[owner+'.gross_'+phase]=value
    v=dict(zip(names,receipt['integrals'],strict=True))
    for phase in ('liquid','ice'):
        for direction in ('in','out'):result[f'litter.{phase}_{direction}']=v[f'ledger.{phase}_{direction}']
        result[f'litter.signed_{phase}_vapor']=v[f'ledger.{phase}_in']-v[f'ledger.{phase}_out']
    for owner in ('litter','soil0','soil1','soil2'):result[owner+'.signed_phase']=result[owner+'.gross_melt']-result[owner+'.gross_freeze']
    return result

def gross_fields(values, gross,derived_sum=False):
    """Enclose the same observables, preserving exact point-only fields."""
    result={k:(v,v) for k,v in values.items()}
    for phase in ('melt','freeze'):
        require(len(gross[phase])==4,'gross enclosure inventory')
        for owner,bounds in zip(('litter','soil0','soil1','soil2'),gross[phase],strict=True):
            key=owner+'.gross_'+phase
            # Fine totals are outward sums of separately validated nonnegative
            # source enclosures; rounding zero down can produce -minsubnormal.
            # Preserve that derived bound, exactly as the producer does.
            result[key]=E.interval(bounds,nonnegative=not derived_sum)
            require(result[key][0]<=values[key]<=result[key][1],'gross representative containment')
    for owner in ('litter','soil0','soil1','soil2'):
        result[owner+'.signed_phase']=E.subtract(result[owner+'.gross_melt'],result[owner+'.gross_freeze'])
    return result

def indications(coarse,fine,coarse_bounds,fine_bounds):
    c=gross_fields(coarse,coarse_bounds);f=gross_fields(fine,fine_bounds,derived_sum=True)
    result={}
    for key in c:
        uncertain='.gross_' in key or key.endswith('.signed_phase')
        value=abs(coarse[key]-fine[key])
        result[key]=E.absolute(E.subtract(c[key],f[key])) if uncertain else (value,value)
    return result

def audit_daily_receipts(out):
    """Reconstruct day receipts from actual accepted fine operands in order."""
    sizes={'integrals':len(out['receipt_names']),'gross_melt_kg_m2':4,'gross_freeze_kg_m2':4}
    ledger={k:[0.]*n for k,n in sizes.items()};days=iter(out['daily']);count=0
    for macro in out['accepted_supports']:
        require(math.floor(macro['start_s']/86400)==math.floor(math.nextafter(macro['end_s'],-math.inf)/86400),'macro crosses daily boundary')
        for half in macro['fine_halves']:
            for k,n in sizes.items():
                operands=half['receipt'][k]
                require(len(operands)==n and all(math.isfinite(x) for x in operands),'daily receipt operand inventory')
                ledger[k]=[a+b for a,b in zip(ledger[k],operands,strict=True)]
                require(all(math.isfinite(x) for x in ledger[k]),'nonfinite daily receipt accumulation')
        if macro['end_s']%86400==0:
            day=next(days,None)
            require(day is not None and day['completed_s']==macro['end_s'],'daily physical receipt boundary')
            require(day['receipt']==ledger,'daily fine-only physical receipt reconstruction')
            ledger={k:[0.]*n for k,n in sizes.items()};count+=1
    require(next(days,None) is None,'extra daily physical receipt')
    return count

def audit(inp,out):
    audit_daily_receipts(out)
    p=R.parameters(inp);metadata=out['controller_fields'];names=[m['name'] for m in metadata]
    require(out.get('controller_field_names')==names,'controller name binding')
    require(len(names)==len(set(names))==30,'controller inventory')
    daily={k:0. for k in names};prefix={k:0. for k in names};days={d['completed_s']:d for d in out['daily']};horizon=sum(f['duration_s'] for f in inp['forcing']);count=0
    for macro in out['accepted_supports']:
        h=macro['end_s']-macro['start_s'];require(math.isfinite(h) and 0<h<=3600,'controller duration')
        coarse=R.project(macro['coarse_endpoint_y'],inp,p);fine=R.project(macro['fine_halves'][-1]['endpoint_y'],inp,p)
        independent_c=fields([coarse[0],*coarse[1]],macro['coarse_receipt'],out['receipt_names'])
        a,b=[x['receipt'] for x in macro['fine_halves']]
        r={k:[x+y for x,y in zip(a[k],b[k],strict=True)] for k in ('integrals','gross_melt_kg_m2','gross_freeze_kg_m2')}
        independent_f=fields([fine[0],*fine[1]],r,out['receipt_names'])
        # Point bookkeeping uses the actual projected operands. Independently
        # inverted conserved states remain a separate physical check; their
        # rounded values are not rigorous point enclosures of Rust's operands.
        def operands(view):
            require(len(view['soil'])==3,'controller state inventory')
            return [SimpleNamespace(**s) for s in [view['litter'],*view['soil']]]
        c=fields(operands(macro['coarse_endpoint_state']),macro['coarse_receipt'],out['receipt_names'])
        f=fields(operands(macro['fine_halves'][-1]['endpoint_state']),r,out['receipt_names'])
        require(set(c)==set(f)==set(names),'observable names')
        for actual,expected in ((c,independent_c),(f,independent_f)):
            for key in names:
                require(math.isfinite(actual[key]) and abs(actual[key]-expected[key])<=1e-9+1e-8*(abs(actual[key])+abs(expected[key])),
                        'independent controller operand '+key)
        cb=macro['coarse_gross_enclosures']
        halves=[x['gross_enclosures'] for x in macro['fine_halves']]
        for half,bounds in zip(macro['fine_halves'],halves,strict=True):
            for phase in ('melt','freeze'):
                require(len(bounds[phase])==4,'half gross enclosure inventory')
                for value,enclosure in zip(half['receipt']['gross_'+phase+'_kg_m2'],bounds[phase],strict=True):
                    require(value==E.midpoint(enclosure),'deterministic half gross midpoint')
        for phase in ('melt','freeze'):
            require(len(cb[phase])==4,'coarse gross enclosure inventory')
            for value,enclosure in zip(macro['coarse_receipt']['gross_'+phase+'_kg_m2'],cb[phase],strict=True):
                require(value==E.midpoint(enclosure),'deterministic coarse gross midpoint')
        fb={phase:[E.add(x,y) for x,y in zip(halves[0][phase],halves[1][phase],strict=True)] for phase in ('melt','freeze')}
        bounds=indications(c,f,cb,fb)
        require(all(len(macro[key])==30 for key in ('indications','indication_enclosures','indication_upper_bounds')),'indication inventory')
        eta=0.
        for m,point,recorded,upper in zip(metadata,macro['indications'],macro['indication_enclosures'],macro['indication_upper_bounds'],strict=True):
            k=m['name'];is_state=k.endswith(('.temperature_k','.liquid_kg_m2','.ice_kg_m2'));budget=.1 if is_state else 1.
            require(m['budget']==budget and m['prefix_applicable']==(not is_state),'budget/prefix metadata')
            require(m['unit']==('K' if k.endswith('.temperature_k') else 'kg m^-2'),'unit metadata')
            expected=abs(c[k]-f[k]);require(math.isfinite(point) and point==expected,'undivided coarse/fine indication '+k)
            independent=abs(independent_c[k]-independent_f[k])
            require(abs(point-independent)<=1e-8+1e-8*independent,'independent coarse/fine indication '+k)
            lo,hi=E.interval(recorded,nonnegative=True)
            require(lo<=bounds[k][0] and hi>=bounds[k][1],'outward indication enclosure '+k)
            require(lo<=point<=hi,'scalar indication containment '+k)
            require(upper==hi,'upper-bound admission binding '+k)
            e=upper
            q=.8*budget*h/86400;require(math.isfinite(q) and q>0,'daily allocation')
            eta=max(eta,e/q,(daily[k]+e)/(.8*budget));daily[k]+=e
            if not is_state:
                q=.8*budget*h/horizon;require(math.isfinite(q) and q>0,'prefix allocation')
                eta=max(eta,e/q,(prefix[k]+e)/(.8*budget));prefix[k]+=e
        require(math.isfinite(eta) and eta<=1 and abs(eta-macro['eta'])<=1e-12*max(1.,eta),'controller admission eta')
        if macro['end_s']%86400==0:
            recorded=days[macro['end_s']]['controller_indications']
            require(all(abs(daily[k]-x)<=1e-12 for k,x in zip(names,recorded,strict=True)),'daily ledger/reset')
            daily={k:0. for k in names}
        count+=1
    require(all(abs(prefix[k]-x)<=1e-12 for k,x in zip(names,out['prefix_indication_totals'],strict=True)),'prefix ledger')
    return {'status':'PASS','accepted_macros':count,'scope':'30undivided scalar/enclosed indicators, upper-bound admission, metadata, daily reset and retained prefix'}
