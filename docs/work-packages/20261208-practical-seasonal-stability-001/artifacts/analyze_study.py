"""Protocol-defined sensitivity analysis; it never launches the diagnostic."""
import hashlib
import itertools
import json
import math
from pathlib import Path

ART=Path(__file__).resolve().parent
PKG=ART.parent
ROOT=PKG.parents[2]
P=json.loads((ART/'protocol.json').read_text())
STATE=['snow','litter_liquid','litter_ice','common_t_k','soil_t_k','cover']
PHASE=['phase_s_delta','phase_i_delta','phase_l_delta','gross_melt_mass','gross_refreeze_mass']
METRICS=STATE + [x+'_daily_increment' for x in PHASE] + [x+'_cumulative_prefix' for x in PHASE]

def require(ok,msg):
    if not ok: raise RuntimeError(msg)
def verify_custody():
    custody=ART/'custody.json'; require(custody.exists(),'frozen custody.json required before analysis')
    for item in json.loads(custody.read_text())['files']:
        path=(ROOT/item['path']).resolve()
        require(hashlib.sha256(path.read_bytes()).hexdigest()==item['sha256'],'custody changed: '+item['path'])
def num(d,k):
    x=float(d[k]); require(math.isfinite(x),'nonfinite '+k); return x
def maxabs(a,b,k): return max(abs(num(x,k)-num(y,k)) for x,y in zip(a,b,strict=True))
def phase_prefix(a,b,k):
    aa=bb=best=0.0
    for x,y in zip(a,b,strict=True): aa+=num(x,k);bb+=num(y,k);best=max(best,abs(aa-bb))
    return best
def budget(metric):
    k=metric.removesuffix('_daily_increment').removesuffix('_cumulative_prefix')
    return P['budgets'][k+'_mm' if k in PHASE or k in {'snow','litter_liquid','litter_ice'} else k]
def metric_value(a,b,m):
    if m in STATE:return maxabs(a,b,m)
    k=m.removesuffix('_daily_increment').removesuffix('_cumulative_prefix')
    return maxabs(a,b,k) if m.endswith('_daily_increment') else phase_prefix(a,b,k)
def signed(a,b,k): return num(a[-1],k)-num(b[-1],k)
def covered(days): return [num(d,'cover')>=P['covered_endpoint_threshold'] for d in days]

def comparison(a,b):
    if a['status']!='COMPLETE' or b['status']!='COMPLETE': return {'status':'UNRESOLVED','reason':'failed_or_missing'}
    da,db=a['days'],b['days']; require(len(da)==len(db)==P['days'],'daily support')
    def shared(x,y):
        wa,wb=num(x,'wmax'),num(y,'wmax'); sa,sb=num(x,'snow'),num(y,'snow')
        return 0.0 if wa==0 or wb==0 else abs(wa*min(sa/wa,sb/wb)-wb*min(sa/wa,sb/wb))
    def cycle(day):
        return {'state_signed':{k:num(da[day-1],k)-num(db[day-1],k) for k in STATE},'phase_prefix_signed':{k:sum(num(z,k) for z in da[:day])-sum(num(z,k) for z in db[:day]) for k in PHASE}}
    out={'status':'AVAILABLE','metrics':{m:metric_value(da,db,m) for m in METRICS},'cycle_ends':{str(d):cycle(d) for d in [30,60,90]},'final_signed':cycle(90),'raw_wmax_max_abs':maxabs(da,db,'wmax'),'shared_history_mass_consequence_max_abs':max(shared(x,y) for x,y in zip(da,db,strict=True))}
    out['water_percent_max_known_initial_0p8mm']=max(100*abs(num(x,k)-num(y,k))/(.8+num(y,'source_mass')) for x,y in zip(da,db,strict=True) for k in ['snow','litter_liquid','litter_ice'])
    ca,cb=covered(da),covered(db); out['cover_endpoint']={'reference_count':sum(cb),'candidate_count':sum(ca),'changed_days':[i for i,(x,y) in enumerate(zip(ca,cb,strict=True)) if x!=y], 'classification':'MATCH' if ca==cb else 'DISAGREE'}
    truncated=any(d['events_truncated']=='true' for d in da+db)
    out['subdaily_events']={'status':'UNRESOLVED_TRUNCATED' if truncated else 'VISIBLE_NOT_ACCEPTANCE','candidate_records':len(a['events']),'reference_records':len(b['events'])}
    return out

def grid_report(rows, ref):
    by={(r['cell']['multiplier'],r['cell']['max_step_s']):r for r in rows}
    edges=[]
    for mult in [1e3,1e4,1e5]:
        for lo,hi in [(60,225),(225,900)]:
            if (mult,lo) in by and (mult,hi) in by: edges.append({'axis':'cap','from':[mult,lo],'to':[mult,hi],'comparison':comparison(by[(mult,hi)],by[(mult,lo)])})
    for cap in [60,225,900]:
        for lo,hi in [(1e3,1e4),(1e4,1e5)]:
            if (lo,cap) in by and (hi,cap) in by: edges.append({'axis':'multiplier','from':[lo,cap],'to':[hi,cap],'comparison':comparison(by[(hi,cap)],by[(lo,cap)])})
    labels={m:[] for m in METRICS}; trends=[]
    for edge in edges:
        c=edge['comparison']
        if c['status']=='AVAILABLE':
            for m,v in c['metrics'].items(): labels[m].append({'edge':[edge['from'],edge['to']],'label':'PLATEAU' if v==0 else 'CHANGE','value':v})
    for axis, fixeds, levels in [('cap',[1e3,1e4,1e5],[900,225,60]),('multiplier',[60,225,900],[1e5,1e4,1e3])]:
        for fixed in fixeds:
            keys=[(fixed,v) if axis=='cap' else (v,fixed) for v in levels]
            cs=[comparison(by[k],ref) if k in by else {'status':'UNRESOLVED'} for k in keys]
            for m in METRICS:
                if any(c['status']!='AVAILABLE' for c in cs): label='UNRESOLVED'; values=None; deltas=None
                else:
                    values=[c['metrics'][m] for c in cs]; d1,d2=values[1]-values[0],values[2]-values[1]; deltas=[d1,d2]
                    label='REVERSAL' if d1*d2<0 else ('EXACT_PLATEAU' if d1==0 and d2==0 else ('NONINCREASING_ERROR_ON_REFINEMENT' if d1<=0 and d2<=0 else 'NONDECREASING_ERROR_ON_REFINEMENT'))
                trends.append({'axis':axis,'fixed':fixed,'metric':m,'levels':levels,'E':values,'deltas':deltas,'label':label})
    return {'edges':edges,'metric_edge_labels':labels,'trends':trends,'interpretation':'Exact E-to-R three-level trend labels; no tolerance, fitted order, or continuum extrapolation.'}

def analyze(rows):
    require(len(rows)==11,'exactly eleven rows')
    ids=[r['cell']['id'] for r in rows]; require(ids==[c['id'] for c in P['cells']],'protocol row identity')
    byid={r['cell']['id']:r for r in rows}; ref=byid[P['reference']['id']]
    square=[byid[x] for x in P['inner_square']]
    complete=all(r['status']=='COMPLETE' for r in square)
    pairs=[comparison(a,b) for a,b in itertools.combinations(square,2)] if complete else []
    U={m:max((x['metrics'][m] for x in pairs),default=None) for m in METRICS}
    square_classes=[x['cover_endpoint']['classification'] for x in pairs if x['status']=='AVAILABLE']
    square_cover='UNRESOLVED' if not complete or 'DISAGREE' in square_classes else 'MATCH'
    candidates={}
    for cell in P['cells']:
        row=byid[cell['id']]; e=comparison(row,ref)
        screens={}
        for m in METRICS:
            b=budget(m)
            screens[m]='UNRESOLVED' if e['status']!='AVAILABLE' or U[m] is None or U[m]>.2*b else ('PASS' if e['metrics'][m]+U[m]<=b else 'FAIL')
        numeric='UNRESOLVED' if 'UNRESOLVED' in screens.values() else ('FAIL' if 'FAIL' in screens.values() else 'PASS')
        endpoint='UNRESOLVED' if square_cover=='UNRESOLVED' or e['status']!='AVAILABLE' else e['cover_endpoint']['classification']
        combined='UNRESOLVED' if endpoint=='UNRESOLVED' or numeric=='UNRESOLVED' else ('FAIL' if endpoint=='DISAGREE' or numeric=='FAIL' else 'PASS')
        candidates[cell['id']]={'E_vs_R':e,'screens':screens,'numeric_stability':numeric,'endpoint_cover':endpoint,'combined_stability':combined}
    return {'schema':P['schema'],'reference_spread_U':U,'inner_square_cover':square_cover,'candidates':candidates,'grid':grid_report(rows,ref),'timing':'No fresh timing population is constructed here; reused timing remains separate provenance only.'}
def main():
    verify_custody()
    idx=json.loads((ART/'results/index.json').read_text()); rows=idx['rows']
    out=analyze(rows)
    (ART/'analysis.json').write_text(json.dumps(out,indent=2)+'\n'); verify_custody(); print(json.dumps({'inner_square_cover':out['inner_square_cover'],'combined':{k:v['combined_stability'] for k,v in out['candidates'].items()}},indent=2))
if __name__=='__main__':main()
