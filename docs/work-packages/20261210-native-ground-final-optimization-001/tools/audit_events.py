"""Fine-event journal custody audit, not independent continuous root isolation.

The Rust root certificates need their separately reviewed arithmetic controls.
This audit reconstructs identity, chronology, grouping and ordinal bookkeeping
from retained fine-root evidence, never coarse roots or event-work counters.
"""
import math
from metrics import require

PHASE={'EnthalpyZero','LiquidCapacity','SoilFreezing'}
SOIL={'SoilFreezing','SoilCapOnset','SoilSaturationDry'}

def key(value):
    require(isinstance(value,dict) and set(value)=={'owner','boundary'},'event key inventory')
    owner=value['owner'];boundary=value['boundary']
    if owner=='Litter':
        require(boundary in {'EnthalpyZero','LiquidCapacity'},'litter event boundary')
        owner_id='litter'
    else:
        require(isinstance(owner,dict) and set(owner)=={'SoilLayer'} and type(owner['SoilLayer']) is int and 0<=owner['SoilLayer']<3,'soil event owner')
        require(boundary in SOIL,'soil event boundary')
        owner_id='soil'+str(owner['SoilLayer'])
    return owner_id,boundary

def root(value,start,end):
    k=key(value['key']);direction=value['direction']
    require(type(direction) is int and direction in (-1,1),'event direction')
    lo,hi=value['lo_s'],value['hi_s']
    require(all(type(x) in (float,int) and math.isfinite(x) for x in (lo,hi)),'event finite bracket')
    require(start<=lo<=hi<=end and hi>start and hi-lo<=1e-6,'fine root chronology/width')
    return k,direction,lo,hi

def audit(out):
    ordinals={};cursor=0.;count=0;groups=0
    for macro in out['accepted_supports']:
        start,end=macro['start_s'],macro['end_s']
        require(start==cursor and math.isfinite(end) and end>start,'event macro chronology')
        roots=[];half_cursor=start
        require(len(macro['fine_halves'])==2,'event fine inventory')
        for half in macro['fine_halves']:
            require(half['start_s']==half_cursor and half['end_s']>half_cursor,'event half chronology')
            roots.extend(root(r,half['start_s'],half['end_s']) for r in half['root_enclosures'])
            half_cursor=half['end_s']
        require(half_cursor==end,'event macro endpoint')
        events=macro['events']
        require(len(events)==len(roots),'committed fine occurrence inventory')
        require(len(set(roots))==len(roots),'duplicate fine occurrence evidence')
        remaining=list(roots);priority=[]
        expected_ordinals={}
        for occurrence in {(r[0],r[1]) for r in roots}:
            ordered=sorted((r for r in roots if (r[0],r[1])==occurrence),key=lambda r:(r[2],r[3]))
            require(all(a[3]<b[2] for a,b in zip(ordered,ordered[1:])),'unresolved repeated occurrence ordering')
            for offset,r in enumerate(ordered,1):
                expected_ordinals[r]=ordinals.get(occurrence,0)+offset
        if roots:
            first=min(r[2] for r in roots)
            # All members share the first window; overlapping later windows do
            # not extend membership through a transitive chain.
            require(max(r[3] for r in roots)-first<=1e-6,'nontransitive first occurrence group')
            require(end-first<=1e-6,'fresh event group in final bridge window')
            witness=macro['event_replay']
            require(isinstance(witness,dict),'missing fresh replay witness')
            require(witness['start_s']==start,'immutable replay start time')
            source=witness['start_y']
            require(len(source)==5 and all(type(v) in (float,int) and math.isfinite(v) for v in source),'immutable replay source inventory')
            require(source==macro['coarse_initial_y']==macro['fine_halves'][0]['initial_y'],'immutable replay source binding')
            require(type(witness['replay_count']) is int and 1<=witness['replay_count']<=64,'fresh replay count')
            require(math.isfinite(witness['selected_from_end_s']) and end<=witness['selected_from_end_s']<=start+3600,'pre-replay selection chronology')
            selected=witness['selected_members']
            require(len(selected)==len(events),'fresh replay selected inventory')
            original=[root(e,start,witness['selected_from_end_s']) for e in selected]
            require(len(set(original))==len(original),'duplicate original selection')
            require(max(r[3] for r in original)-min(r[2] for r in original)<=1e-6,'original first-window selection')
            for old,oldroot,event in zip(selected,original,events,strict=True):
                fresh=root(event,start,end)
                require(oldroot[:2]==fresh[:2],'fresh replay selected membership/priority')
                original_rank=1+sum(r[:2]==oldroot[:2] and r[3]<oldroot[2] for r in original)
                fresh_rank=1+sum(r[:2]==fresh[:2] and r[3]<fresh[2] for r in roots)
                require(type(old['ordinal']) is int and old['ordinal']==original_rank==fresh_rank,'original occurrence ordinal binding')
                for other in original:
                    if other!=oldroot and other[:2]==oldroot[:2]:
                        require(other[3]<oldroot[2] or oldroot[3]<other[2],'unresolved original occurrence ordering')
            groups+=1
        else:
            require(macro['event_replay'] is None,'event-free support replay witness')
        for event in events:
            r=root(event,start,end)
            require(r in remaining,'journal bound to fresh fine root')
            remaining.remove(r)
            occurrence=(r[0],r[1]);ordinal=ordinals.get(occurrence,0)+1
            require(type(event['ordinal']) is int and event['ordinal']==ordinal==expected_ordinals[r],'chronological per-key direction ordinal')
            ordinals[occurrence]=ordinal
            priority.append(0 if r[0][1] in PHASE else 1)
            count+=1
        require(not remaining and priority==sorted(priority),'event membership and phase-first priority')
        cursor=end
    require(cursor==out['completed_s'],'event trace completion')
    return {'status':'PASS','events':count,'groups':groups,'scope':'fine-root journal identity, immutable replay source/selection binding, chronology, first-window grouping, phase priority and ordinals; not independent root certification'}
