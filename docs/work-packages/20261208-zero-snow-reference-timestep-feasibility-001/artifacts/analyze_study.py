"""Output-error screens and cost vectors; no production tolerance adoption."""
import json
import hashlib
import math
import statistics
from pathlib import Path

ART=Path(__file__).resolve().parent
P=json.loads((ART/'protocol.json').read_text())
CONFIGS=[c['id'] for c in P['candidate_configurations']]
REGIMES=P['regimes']
PHASE=P['comparison']['phase_fields']
METRICS=['cpu_us_per_day','internal_wall_us_per_day','process_wall_us_per_day']


def require(ok,msg):
    if not ok:
        raise RuntimeError(msg)


def verify():
    custody=json.loads((ART/'custody.json').read_text())
    for item in custody['files']:
        require(hashlib.sha256((ART.parent/item['path']).read_bytes()).hexdigest()==item['sha256'], 'custody changed: '+item['path'])


def number(day,key):
    value=float(day[key])
    require(math.isfinite(value),'nonfinite comparison operand')
    return value


def pick(rows,lane,regime,configuration):
    selected=[r for r in rows if r['cell']['lane']==lane and r['cell']['regime']==regime and r['cell']['configuration']==configuration]
    require(len(selected)==(3 if lane=='timing' else 1),'missing/duplicate expected cells')
    if lane=='timing':
        success=[r for r in selected if r['status']=='COMPLETE']
        if len(success)!=3:
            return None
        require(all(r['days'][0]==success[0]['days'][0] for r in success),'timing replicate state drift')
    else:
        success=[r for r in selected if r['status']=='COMPLETE']
    if not success:
        return None
    row=success[0]
    count=90 if regime=='chronology' else 1
    return dict(days=row['days'][:count],events=[e for e in row['events'] if int(e['day_index'])<count])


def difference(candidate,reference):
    if candidate is None or reference is None:
        return dict(status='UNAVAILABLE')
    require(len(candidate['days'])==len(reference['days']),'unmatched daily support')
    out=dict(status='AVAILABLE',storage_mm=0.,temperature_k=0.,cover=0.,cumulative_phase_mm=0.,max_water_error_percent=0.,water_error_percent_by_field={},by_field={},phase_cumulative_by_field={},events={})
    phase_a={k:0. for k in PHASE};phase_b=phase_a.copy()
    for a,b in zip(candidate['days'],reference['days']):
        denominator=.8+number(b,'source_mass')
        for field in ['snow','litter_liquid','litter_ice','common_t_k','soil_t_k','cover','wmax','source_mass','source_heat_j_m2','external_heat_j_m2','snow_surface_heat_j_m2','soil_heat_j_m2',*PHASE]:
            delta=abs(number(a,field)-number(b,field))
            out['by_field'][field]=max(out['by_field'].get(field,0.),delta)
            if field in ['snow','litter_liquid']:
                out['storage_mm']=max(out['storage_mm'],delta) # 1 kg/m2 water = 1 mm
            if field in ['snow','litter_liquid','litter_ice']:
                out['max_water_error_percent']=max(out['max_water_error_percent'],100*delta/denominator)
                out['water_error_percent_by_field'][field]=max(out['water_error_percent_by_field'].get(field,0.),100*delta/denominator)
            if field in ['common_t_k','soil_t_k']:
                out['temperature_k']=max(out['temperature_k'],delta)
            if field=='cover':
                out['cover']=max(out['cover'],delta)
        for field in PHASE:
            phase_a[field]+=number(a,field);phase_b[field]+=number(b,field)
            delta=abs(phase_a[field]-phase_b[field])
            out['phase_cumulative_by_field'][field]=max(out['phase_cumulative_by_field'].get(field,0.),delta)
            out['cumulative_phase_mm']=max(out['cumulative_phase_mm'],delta)
    out['terminal_phase_difference']={k:abs(phase_a[k]-phase_b[k]) for k in PHASE}
    ea,eb=candidate['events'],reference['events']
    # Match ordered physical kinds; day-crossing events may still be corresponding.
    truncated=any(d['events_truncated']=='true' for trajectory in [candidate,reference] for d in trajectory['days'])
    if truncated:
        out['events']={'status':'EVENT_TRUNCATED','time_error':'UNRESOLVED','candidate_retained':len(ea),'reference_retained':len(eb)}
    elif not ea and not eb:
        out['events']={'status':'ABSENT_BOTH','time_error':'NOT_ASSESSED'}
    elif [e['kind'] for e in ea]!=[e['kind'] for e in eb]:
        out['events']={'status':'EVENT_MISMATCH','candidate_count':len(ea),'reference_count':len(eb),'time_error':'UNRESOLVED'}
    else:
        gaps=[];widths=[]
        for a,b in zip(ea,eb):
            alo=int(a['day_index'])*86400+float(a['start_s']);ahi=int(a['day_index'])*86400+float(a['end_s'])
            blo=int(b['day_index'])*86400+float(b['start_s']);bhi=int(b['day_index'])*86400+float(b['end_s'])
            gaps.append(max(0.,alo-bhi,blo-ahi));widths.append(max(ahi-alo,bhi-blo))
        out['events']={'status':'ORDERED_TOPOLOGY_MATCH','count':len(ea),'max_bracket_separation_s':max(gaps),'max_bracket_width_s':max(widths),'interpretation':'Interval separation only; overlapping intervals do not prove zero event-time error.'}
    return out


def screen(delta,ref_deltas,band):
    if delta['status']!='AVAILABLE' or any(d['status']!='AVAILABLE' for d in ref_deltas):
        return 'UNRESOLVED'
    keys=['storage_mm','temperature_k','cover','cumulative_phase_mm']
    if any(ref_delta[k]>P['comparison']['reference_fraction_of_screen']*band[k] for ref_delta in ref_deltas for k in keys):
        return 'UNRESOLVED'
    return 'PASS' if all(delta[k]<=band[k] for k in keys) else 'FAIL'


def pareto(scales,costs):
    eligible=[s for s in scales if str(s) in costs]
    def dominates(a,b):
        x=[costs[str(a)][r]['medians']['cpu_us_per_day'] for r in REGIMES]
        y=[costs[str(b)][r]['medians']['cpu_us_per_day'] for r in REGIMES]
        return all(v<=w for v,w in zip(x,y)) and any(v<w for v,w in zip(x,y))
    return [s for s in eligible if not any(dominates(other,s) for other in eligible if other!=s)]


def main():
    verify()
    index=json.loads((ART/'results/index.json').read_text())
    require(index['cells']==len(P['cells']),'incomplete study index')
    rows=[json.loads((ART/'results'/name).read_text()) for name in index['rows']]
    for i,row in enumerate(rows):require(row['index']==i and row['cell']==P['cells'][i],'cell identity/order')
    ref={};ref_difference={}
    for regime in [*REGIMES,'chronology']:
        ref[regime]=pick(rows,'reference',regime,'r2')
        ref_difference[regime]={a+'-'+b:difference(pick(rows,'reference',regime,a),pick(rows,'reference',regime,b)) for a,b in P['comparison']['resolution_reference_pairs']}
    result=dict(evidence='SYNTHETIC_NUMERICAL_SENSITIVITY',production='NOT_QUALIFIED',legacy_comparison='NOT_COMPARABLE',study_counts=index,reference_differences=ref_difference,candidates={},costs={},frontiers={})
    for configuration in CONFIGS:
        entry={'differences':{},'screens':{}}
        cost={}
        for regime in [*REGIMES,'chronology']:
            lane='chronology' if regime=='chronology' else 'timing'
            candidate=pick(rows,lane,regime,configuration)
            entry['differences'][regime]=difference(candidate,ref[regime])
            if regime!='chronology':
                selected=[r for r in rows if r['cell']['lane']=='timing' and r['cell']['regime']==regime and r['cell']['configuration']==configuration]
                if all(r['status']=='COMPLETE' for r in selected):
                    cost[regime]={'samples':{m:[r['cost'][m] for r in selected] for m in METRICS},'medians':{m:statistics.median(r['cost'][m] for r in selected) for m in METRICS},'counts':{k:int(selected[0]['days'][0][k]) for k in ['carrier_calls','accepted_trials','rejected_trials']}}
        for regime, values in cost.items():
            cap=next(c['max_step_s'] for c in P['candidate_configurations'] if c['id']==configuration)
            floor=int(86400/cap)
            values['trial_cap_s']=cap
            values['minimum_trials_per_day']=floor
            values['at_cap_work_floor']=values['counts']['accepted_trials']==floor and values['counts']['rejected_trials']==0
        if len(cost)==3:result['costs'][configuration]=cost
        for band in P['screens']:
            by_regime={r:screen(entry['differences'][r],list(ref_difference[r].values()),band) for r in [*REGIMES,'chronology']}
            def combine(names):
                statuses=[by_regime[r] for r in names]
                return 'FAIL' if 'FAIL' in statuses else ('UNRESOLVED' if 'UNRESOLVED' in statuses else 'PASS')
            entry['screens'][band['name']]={'by_regime':by_regime,'one_day':combine(REGIMES),'full_90day':combine([*REGIMES,'chronology']),'event_acceptance':'NOT_ADOPTED; inspect separate topology/bracket evidence'}
        result['candidates'][configuration]=entry
    for band in P['screens']:
        result['frontiers'][band['name']]={scope:pareto([s for s in CONFIGS if result['candidates'][s]['screens'][band['name']][scope]=='PASS'],result['costs']) for scope in ['one_day','full_90day']}
    verify()
    (ART/'analysis.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps({'frontiers':result['frontiers'],'reference_status':{r:{pair:d['status'] for pair,d in pairs.items()} for r,pairs in ref_difference.items()},'costs':{s:{r:c['medians']['cpu_us_per_day'] for r,c in v.items()} for s,v in result['costs'].items()}},indent=2))


if __name__=='__main__':main()
