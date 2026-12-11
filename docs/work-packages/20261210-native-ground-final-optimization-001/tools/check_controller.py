"""Analytic controller reconstruction and indication/allocation poison controls."""
import copy,json,math
import check_stages as S
from audit_controller import audit,fields
from metrics import require
out=copy.deepcopy(S.output);inp=S.trajectory
projected=S.R.project(S.y,inp,S.p);r=out['accepted_supports'][0]['fine_halves'][0]['receipt']
keys=list(fields([projected[0],*projected[1]],r,out['receipt_names']))
out['controller_fields']=[{'name':k,'unit':'K' if k.endswith('.temperature_k') else 'kg m^-2','budget':.1 if k.endswith(('.temperature_k','.liquid_kg_m2','.ice_kg_m2')) else 1.,'prefix_applicable':not k.endswith(('.temperature_k','.liquid_kg_m2','.ice_kg_m2'))} for k in keys]
out['controller_field_names']=keys
out['prefix_indication_totals']=[0.]*30;out['daily']=[]
m=out['accepted_supports'][0];m.update(coarse_endpoint_y=S.y,coarse_receipt={k:[2*x for x in a] for k,a in r.items()},indications=[0.]*30,eta=0.)
m['coarse_endpoint_state']=copy.deepcopy(S.view)
zero={'melt':[[0.,0.] for _ in range(4)],'freeze':[[0.,0.] for _ in range(4)]}
m['coarse_gross_enclosures']=copy.deepcopy(zero)
for half in m['fine_halves']:half['gross_enclosures']=copy.deepcopy(zero)
m['indication_enclosures']=[[0.,0.] for _ in keys];m['indication_upper_bounds']=[0.]*30
require(audit(inp,out)['status']=='PASS','analytic controller')
for poison in ('indication','budget','prefix','missing_enclosure','hidden_uncertainty','upper_binding','negative_gross','midpoint'):
    bad=copy.deepcopy(out)
    if poison=='indication':bad['accepted_supports'][0]['indications'][0]=1e-4
    elif poison=='budget':bad['controller_fields'][0]['budget']=100.
    elif poison=='prefix':bad['prefix_indication_totals'][20]=1e-4
    elif poison=='missing_enclosure':del bad['accepted_supports'][0]['coarse_gross_enclosures']
    elif poison=='hidden_uncertainty':
        bad['accepted_supports'][0]['coarse_gross_enclosures']['melt'][0]=[0.,1e-6]
        bad['accepted_supports'][0]['coarse_receipt']['gross_melt_kg_m2'][0]=5e-7
    elif poison=='upper_binding':bad['accepted_supports'][0]['indication_upper_bounds'][12]=1e-6
    elif poison=='negative_gross':bad['accepted_supports'][0]['fine_halves'][0]['gross_enclosures']['freeze'][0]=[-1.,0.]
    elif poison=='midpoint':bad['accepted_supports'][0]['fine_halves'][0]['gross_enclosures']['melt'][0]=[0.,1e-8]
    try:audit(inp,bad)
    except (ValueError,KeyError):pass
    else:raise ValueError('poison escaped '+poison)
print(json.dumps({'status':'PASS','scope':'analytic controller and eight scalar/enclosure/budget/prefix poison controls; no candidate execution'}))
# Nonzero reconstruction uncertainty must be admitted using upper bounds even
# when the published scalar coarse/fine difference is exactly zero.
from audit_controller import indications
import enclosures as E
bounded=copy.deepcopy(out);bm=bounded['accepted_supports'][0]
for half in bm['fine_halves']:
    for phase in ('melt','freeze'):
        half['receipt']['gross_'+phase+'_kg_m2'][0]=1e-6
        half['gross_enclosures'][phase][0]=[1e-6-1e-12,1e-6+1e-12]
for phase in ('melt','freeze'):
    bm['coarse_receipt']['gross_'+phase+'_kg_m2'][0]=2e-6
    bm['coarse_gross_enclosures'][phase][0]=[2e-6-2e-12,2e-6+2e-12]
state=[projected[0],*projected[1]]
cf=fields(state,bm['coarse_receipt'],out['receipt_names'])
fr={k:[a+b for a,b in zip(bm['fine_halves'][0]['receipt'][k],bm['fine_halves'][1]['receipt'][k],strict=True)] for k in ('integrals','gross_melt_kg_m2','gross_freeze_kg_m2')}
ff=fields(state,fr,out['receipt_names'])
fb={phase:[E.add(a,b) for a,b in zip(bm['fine_halves'][0]['gross_enclosures'][phase],bm['fine_halves'][1]['gross_enclosures'][phase],strict=True)] for phase in ('melt','freeze')}
bounds=indications(cf,ff,bm['coarse_gross_enclosures'],fb)
bm['indication_enclosures']=[bounds[k] for k in keys]
bm['indication_upper_bounds']=[bounds[k][1] for k in keys]
bounded['prefix_indication_totals']=[bounds[k][1] if m['prefix_applicable'] else 0. for k,m in zip(keys,bounded['controller_fields'],strict=True)]
bm['eta']=max(bounds[k][1]/(.8*m['budget']*2/86400) for k,m in zip(keys,bounded['controller_fields'],strict=True))
require(bm['eta']>0 and max(bm['indications'])==0,'nonvacuous zero-point/nonzero-bound control')
require(audit(inp,bounded)['status']=='PASS','nonzero gross uncertainty admission')
for poison in ('point_admission','point_prefix','narrow_enclosure'):
    bad=copy.deepcopy(bounded);b=bad['accepted_supports'][0]
    if poison=='point_admission':b['eta']=0.
    elif poison=='point_prefix':bad['prefix_indication_totals']=[0.]*30
    else:
        b['indication_enclosures'][12]=[0.,0.];b['indication_upper_bounds'][12]=0.
    try:audit(inp,bad)
    except ValueError:pass
    else:raise ValueError('uncertainty poison escaped '+poison)
print(json.dumps({'status':'PASS','scope':'positive nonzero gross uncertainty and three upper-bound admission poisons; no candidate execution'}))

from audit_controller import audit_daily_receipts
physical={'receipt_names':['energy'],'daily':[], 'accepted_supports':[]}
for day in range(2):
    energies=[0.]*44+[1e16,float(day+1),-1e16,float(day+1)]
    for hour in range(24):
        halves=[]
        for j in (2*hour,2*hour+1):
            halves.append({'receipt':{'integrals':[energies[j]],'gross_melt_kg_m2':[(j+1)*.25]*4,'gross_freeze_kg_m2':[j*.125]*4}})
        physical['accepted_supports'].append({'start_s':day*86400.+hour*3600.,'end_s':day*86400.+(hour+1)*3600.,'fine_halves':halves})
    # Binary fractions are exact; ordered cancellation gives1 then4, unlike
    # regrouping or reversing the last pair. No producer receipt is reused.
    physical['daily'].append({'completed_s':(day+1)*86400.,'receipt':{'integrals':[[1.,4.][day]],'gross_melt_kg_m2':[294.]*4,'gross_freeze_kg_m2':[141.]*4}})
require(audit_daily_receipts(physical)==2,'two multi-macro days with ordered receipt reset')
for poison in ('missing','duplicate','coarse','carry','boundary','reorder','overflow'):
    bad=copy.deepcopy(physical)
    if poison=='missing':bad['daily'].pop()
    elif poison=='duplicate':bad['daily'].append(copy.deepcopy(bad['daily'][-1]))
    elif poison=='coarse':bad['daily'][0]['receipt']['integrals'][0]+=1.
    elif poison=='carry':bad['daily'][1]['receipt']['integrals'][0]+=1.
    elif poison=='boundary':bad['daily'][0]['completed_s']-=1.
    elif poison=='reorder':bad['accepted_supports'][23]['fine_halves'].reverse()
    else:
        for half in bad['accepted_supports'][0]['fine_halves']:half['receipt']['integrals']=[1e308]
        bad['daily'][0]['receipt']['integrals']=[float('inf')]
    try:audit_daily_receipts(bad)
    except ValueError:pass
    else:raise ValueError('daily receipt poison escaped '+poison)
print('PASS: multi-macro daily ordered fine-only receipt/reset reconstruction and seven poison controls')

# A distinct represented state point can be physically consistent with the
# same independently inverted temperature. Bookkeeping still binds it exactly.
point_case=copy.deepcopy(out);pm=point_case['accepted_supports'][0]
pm['coarse_endpoint_state']['soil'][0]['temperature_k']=math.nextafter(S.view['soil'][0]['temperature_k'],math.inf)
index=keys.index('soil0.temperature_k')
delta=pm['coarse_endpoint_state']['soil'][0]['temperature_k']-S.view['soil'][0]['temperature_k']
pm['indications'][index]=delta;pm['indication_enclosures'][index]=[delta,delta]
pm['indication_upper_bounds'][index]=delta;pm['eta']=delta/(.8*.1*2/86400)
require(audit(inp,point_case)['status']=='PASS','represented point versus independent inverse')
for poison in ('hidden_point','changed_operand','physical_operand'):
    bad=copy.deepcopy(point_case);bm=bad['accepted_supports'][0]
    if poison=='hidden_point':bm['indications'][index]=0.
    elif poison=='changed_operand':bm['coarse_endpoint_state']['soil'][0]['temperature_k']=S.view['soil'][0]['temperature_k']
    else:bm['coarse_endpoint_state']['soil'][0]['temperature_k']+=1.
    try:audit(inp,bad)
    except ValueError:pass
    else:raise ValueError('controller operand poison escaped '+poison)
print('PASS: represented state indication binding and three operand poisons')

# Both physical half enclosures remain nonnegative, while their outward sum
# legitimately has a negative subnormal lower endpoint. Do not narrow it.
derived=copy.deepcopy(out);dm=derived['accepted_supports'][0]
for half in dm['fine_halves']:
    for phase in ('melt','freeze'):
        half['gross_enclosures'][phase][0]=[0.,1e-12]
        half['receipt']['gross_'+phase+'_kg_m2'][0]=5e-13
cv=fields([projected[0],*projected[1]],dm['coarse_receipt'],out['receipt_names'])
fr={k:[a+b for a,b in zip(dm['fine_halves'][0]['receipt'][k],dm['fine_halves'][1]['receipt'][k],strict=True)] for k in r}
fv=fields([projected[0],*projected[1]],fr,out['receipt_names'])
fb={phase:[E.add(a,b) for a,b in zip(dm['fine_halves'][0]['gross_enclosures'][phase],dm['fine_halves'][1]['gross_enclosures'][phase],strict=True)] for phase in ('melt','freeze')}
require(fb['melt'][0][0]<0,'outward-sum negative-lower witness')
db=indications(cv,fv,dm['coarse_gross_enclosures'],fb)
dm['indications']=[abs(cv[k]-fv[k]) for k in keys]
dm['indication_enclosures']=[db[k] for k in keys];dm['indication_upper_bounds']=[db[k][1] for k in keys]
dm['eta']=max(db[k][1]/(.8*m['budget']*2/86400) for k,m in zip(keys,derived['controller_fields'],strict=True))
derived['prefix_indication_totals']=[db[k][1] if m['prefix_applicable'] else 0. for k,m in zip(keys,derived['controller_fields'],strict=True)]
require(audit(inp,derived)['status']=='PASS','derived outward sum retains signed lower bound')
bad=copy.deepcopy(derived);bad['accepted_supports'][0]['fine_halves'][0]['gross_enclosures']['melt'][0][0]=-math.ulp(0.)
try:audit(inp,bad)
except ValueError:pass
else:raise ValueError('negative source enclosure poison escaped')
print('PASS: outward derived gross sum and negative physical-source poison')
