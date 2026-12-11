"""Analytic journal controls only; no physical candidate execution."""
import copy,json
from audit_events import audit
from metrics import require

def event(boundary,lo,hi,ordinal=1):
    owner='Litter' if boundary=='EnthalpyZero' else {'SoilLayer':0}
    return {'key':{'owner':owner,'boundary':boundary},'direction':1,'ordinal':ordinal,'lo_s':lo,'hi_s':hi}

def selection(events):
    result=copy.deepcopy(events)
    for e in result:
        e['ordinal']=1+sum(r['key']==e['key'] and r['direction']==e['direction'] and r['hi_s']<e['lo_s'] for r in events)
    return result

def macro(start,end,ordinal):
    events=[event('EnthalpyZero',end-5e-7,end-4e-7,ordinal),event('SoilCapOnset',end-3e-7,end-2e-7,ordinal)]
    roots=[copy.deepcopy({k:v for k,v in e.items() if k!='ordinal'}) for e in events]
    source=[1.,100.,200.,300.,400.]
    witness={'start_s':start,'start_y':source,'selected_from_end_s':end+.1,'selected_members':selection(events),'replay_count':1}
    return {'coarse_initial_y':source,'event_replay':witness,'start_s':start,'end_s':end,'events':events,'fine_halves':[{'start_s':start,'end_s':(start+end)/2,'initial_y':source,'root_enclosures':[]},{'start_s':(start+end)/2,'end_s':end,'root_enclosures':roots}]}

out={'completed_s':4.,'accepted_supports':[macro(0.,2.,1),macro(2.,4.,2)]}
require(audit(out)['events']==4,'repeated event ordinals')
within=copy.deepcopy(out);first=within['accepted_supports'][0]
first['events'][1]=event('EnthalpyZero',2.-3e-7,2.-2e-7,2)
first['fine_halves'][1]['root_enclosures']=[copy.deepcopy({k:v for k,v in e.items() if k!='ordinal'}) for e in first['events']]
first['event_replay']['selected_members']=selection(first['events'])
within['accepted_supports'][1]['events'][0]['ordinal']=3
within['accepted_supports'][1]['events'][1]['ordinal']=1
require(audit(within)['events']==4,'ordered same-key occurrences within group')

for poison in ('ordinal','missing','foreign','direction','priority','earlier_root','duplicate','half_chronology','zero_time','selection','replay_source','replay_count','transitive_chain','reordered_same_key','original_ordinal','original_bounds'):
    bad=copy.deepcopy(out);m=bad['accepted_supports'][0]
    if poison=='ordinal':bad['accepted_supports'][1]['events'][0]['ordinal']=1
    elif poison=='missing':m['events'].pop()
    elif poison=='foreign':m['events'][0]['key']['boundary']='LiquidCapacity'
    elif poison=='direction':
        m['events'][0]['direction']=0;m['event_replay']['selected_members'][0]['direction']=0
    elif poison=='priority':
        m['events'].reverse();m['event_replay']['selected_members'].reverse()
    elif poison=='earlier_root':
        for item in (m['events'][0],m['fine_halves'][1]['root_enclosures'][0]):item.update(lo_s=1.999998,hi_s=1.9999981)
    elif poison=='duplicate':
        m['events'].append(copy.deepcopy(m['events'][0]));m['fine_halves'][1]['root_enclosures'].append(copy.deepcopy(m['fine_halves'][1]['root_enclosures'][0]))
    elif poison=='half_chronology':m['fine_halves'][1]['start_s']=1.1
    elif poison=='selection':m['event_replay']['selected_members']=[]
    elif poison=='replay_source':m['event_replay']['start_y']=[0.]*5
    elif poison=='original_ordinal':m['event_replay']['selected_members'][0]['ordinal']=2
    elif poison=='original_bounds':m['event_replay']['selected_members'][0]['hi_s']=3.
    elif poison=='replay_count':m['event_replay']['replay_count']=0
    elif poison=='reordered_same_key':
        m['events']=[event('EnthalpyZero',2.-2e-7,2.-1e-7,1),event('EnthalpyZero',2.-5e-7,2.-4e-7,2)]
        m['fine_halves'][1]['root_enclosures']=[copy.deepcopy({k:v for k,v in e.items() if k!='ordinal'}) for e in m['events']]
        m['event_replay']['selected_members']=selection(m['events'])
        bad['accepted_supports'][1]['events'][0]['ordinal']=3
        bad['accepted_supports'][1]['events'][1]['ordinal']=1
    elif poison=='transitive_chain':
        m['events']=[event('EnthalpyZero',2.-1.8e-6,2.-1.7e-6),event('SoilFreezing',2.-1.e-6,2.-.9e-6),event('SoilCapOnset',2.-.2e-6,2.-.1e-6)]
        m['fine_halves'][1]['root_enclosures']=[{k:v for k,v in e.items() if k!='ordinal'} for e in m['events']]
        m['event_replay']['selected_members']=selection(m['events'])
    else:
        e=m['events'][0];e['lo_s']=e['hi_s']=0.
        m['fine_halves'][0]['root_enclosures']=[{k:v for k,v in e.items() if k!='ordinal'}]
        m['fine_halves'][1]['root_enclosures'].pop(0)
    try:audit(bad)
    except (ValueError,KeyError):pass
    else:raise ValueError('event poison escaped '+poison)
print(json.dumps({'status':'PASS','scope':'analytic repeated-event journal and sixteen custody/replay poison controls; no physical run'}))
