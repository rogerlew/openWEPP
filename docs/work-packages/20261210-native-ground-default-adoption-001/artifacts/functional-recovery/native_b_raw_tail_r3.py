"""Combine r2 short/long passive intervals; no new physical threshold."""
import json
from decimal import Decimal
from pathlib import Path

HERE=Path(__file__).parent
r2=json.loads((HERE/'native-b-raw-tail-r2.json').read_text())
def combine(rows, key):
    pairs=[row[key] for row in rows]
    lo=sum((Decimal(pair[0]) for pair in pairs),Decimal())
    hi=sum((Decimal(pair[1]) for pair in pairs),Decimal())
    return {'outward_interval_w_m2':[str(lo),str(hi)],'max_absolute_w_m2':str(max(abs(lo),abs(hi)))}
def summary(rows): return {'snow_qs':combine(rows,'snow_qs_bound'),'floor_ql':combine(rows,'floor_ql_bound')}
out={'method':'exact decimal sum of r2 short/long interval endpoints; reports uncertainty only, no PASS threshold',
     'six_bilateral':[{'sky_k':v['sky_k'],'litter_k':v['litter_k'],'f0125':summary(v['f0125']),'f004':summary(v['f004'])} for v in r2['six_bilateral_nonisothermal']],
     'actual_lw213_7':{'sky_k':r2['actual_lw213_7']['sky_k'],'f004':[summary(x) for x in r2['actual_lw213_7']['f004']]}}
print(json.dumps(out,indent=2,sort_keys=True))
