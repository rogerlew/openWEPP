"""Independent daily endpoint and directional/gross prefix comparisons."""
import math

def require(ok,message):
    if not ok:raise ValueError(message)

def state_metrics(state):
    require(len(state['soil'])==3,'state owner inventory')
    result={}
    for i,owner in enumerate([state['litter'],*state['soil']]):
        for field in ('temperature_k','liquid_kg_m2','ice_kg_m2'):
            value=owner[field]
            require(type(value) in (int,float) and math.isfinite(value),'nonfinite state')
            result[f'state.{i}.{field}']=value
    return result

def phase_metrics(receipt):
    ledger=receipt['ledger']
    require(len(receipt['soil_melt'])==len(receipt['soil_freeze'])==3,'gross owner inventory')
    result={f'vapor.{name}':ledger[name] for name in ('liquid_in','liquid_out','ice_in','ice_out')}
    for phase in ('melt','freeze'):
        result[f'phase.0.{phase}']=ledger[phase]
        for i,value in enumerate(receipt['soil_'+phase],1):result[f'phase.{i}.{phase}']=value
    require(all(type(v) in (int,float) and math.isfinite(v) and v>=0 for v in result.values()),'invalid directional/gross receipt')
    for i in range(4):
        result[f'phase.{i}.net_melt']=result[f'phase.{i}.melt']-result[f'phase.{i}.freeze']
    for phase in ('liquid','ice'):
        result[f'vapor.{phase}_net_in']=result[f'vapor.{phase}_in']-result[f'vapor.{phase}_out']
    return result

def daily_observables(rows):
    require(len(rows)==168,'expected168hourly records')
    result={};day_receipts={};prefix_terms={}
    for hour,row in enumerate(rows,1):
        require(row['interval_id']==hour and row['completed_s']==hour*3600,'hour chronology')
        values=phase_metrics(row['receipt'])
        for key,value in values.items():
            day_receipts.setdefault(key,[]).append(value)
            prefix_terms.setdefault(key,[]).append(value)
        if hour%24==0:
            day=hour//24
            result.update({f'day.{day}.{key}':value for key,value in state_metrics(row['poststate']).items()})
            for key in values:
                result[f'day.{day}.increment.{key}']=math.fsum(day_receipts[key])
                result[f'day.{day}.prefix.{key}']=math.fsum(prefix_terms[key])
            day_receipts={}
    return result

def compare(candidate,reference_by_profile,finest='ref_1e-06_60'):
    require(finest in reference_by_profile and len(reference_by_profile)==4,'reference profile inventory')
    finest_values=reference_by_profile[finest]
    require(all(set(v)==set(candidate) for v in reference_by_profile.values()),'observable inventory')
    fields={}
    for key,x in candidate.items():
        require(math.isfinite(x),'nonfinite candidate')
        values=[v[key] for v in reference_by_profile.values()]
        require(all(math.isfinite(v) for v in values),'nonfinite reference')
        budget=0.1 if '.state.' in key else 1.0
        error=abs(x-finest_values[key]);spread=max(values)-min(values)
        fields[key]={'error':error,'spread':spread,'budget':budget,
          'status':'PASS' if spread<=0.2*budget and error+spread<=budget else 'FAIL'}
    return {'status':'PASS' if all(v['status']=='PASS' for v in fields.values()) else 'FAIL',
      'maximum_E_plus_U_over_B':max((v['error']+v['spread'])/v['budget'] for v in fields.values()),
      'fields':fields}
