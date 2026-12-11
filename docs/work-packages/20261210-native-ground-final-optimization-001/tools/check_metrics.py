"""Synthetic metric controls, not physical or candidate-run evidence."""
import copy,json
from metrics import compare,daily_observables,require
owner={'temperature_k':280.,'liquid_kg_m2':1.,'ice_kg_m2':0.}
receipt={'ledger':dict(liquid_in=0.,liquid_out=0.,ice_in=0.,ice_out=0.,melt=0.,freeze=0.),'soil_melt':[0.]*3,'soil_freeze':[0.]*3}
rows=[dict(interval_id=i,completed_s=i*3600,poststate={'litter':owner,'soil':[owner]*3},receipt=copy.deepcopy(receipt)) for i in range(1,169)]
v=daily_observables(rows)
profiles={p:v for p in ('ref_1e-06_60','ref_1e-06_225','ref_1e-05_60','ref_1e-05_225')}
require(compare(v,profiles)['status']=='PASS','identity')
wrong=dict(v);wrong['day.7.state.0.temperature_k']+=.101
require(compare(wrong,profiles)['status']=='FAIL','temperature poison')
wrong=dict(v);wrong['day.7.prefix.phase.0.melt']=1.01;wrong['day.7.prefix.phase.0.freeze']=1.01
require(compare(wrong,profiles)['status']=='FAIL','gross cancellation poison')
for row in rows:row['receipt']['ledger']['liquid_in']=0.01
v2=daily_observables(rows)
require(abs(v2['day.7.prefix.vapor.liquid_in']-1.68)<1e-14,'prefix must not reset daily')
require(abs(v2['day.7.increment.vapor.liquid_in']-.24)<1e-14,'daily increment')
require(compare(v2,profiles)['status']=='FAIL','cumulative drift poison')
print(json.dumps({'status':'PASS','scope':'synthetic temporal/gross-direction metric controls'}))
