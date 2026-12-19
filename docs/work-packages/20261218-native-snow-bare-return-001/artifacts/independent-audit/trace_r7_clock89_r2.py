"""Observe unchanged R7 Euler pieces at clock89; no state/step modification."""
from pathlib import Path
import hashlib, importlib.util, json, sys
HERE=Path(__file__).resolve().parent
source=HERE/'wet-bare-r7.source.py'
assert hashlib.sha256(source.read_bytes()).hexdigest()=='0aab788e91132f1c3b5410476752b174b538f02ce1a164f8cb52a91f2e68db0e'
spec=importlib.util.spec_from_file_location('observed_r7',source)
m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m)
arm=sys.argv[1]
assert arm in ('10','3')
observed=[]; active=False
original_step=m.euler_step
original_interval=m.interval

def step(provider,state,dt,cd):
    result=original_step(provider,state,dt,cd)
    if active:
        y,rate=result
        observed.append({'dt_s':dt,'pre_h':state.h,'post_h':y[0].h,'pre_b':state.b,'pre_w':state.w,'pre_i':state.i,'pre_soil_h':state.soil_h,'post_soil_h':y[0].soil_h,'temperature_k':m.cn.common_temperature(state,cd),'power_w_m2':rate.p(),'bare_sensible_out_w_m2':rate.bare_sensible_out,'litter_lw_w_m2':rate.litter_lw,'soil_top_w_m2':rate.soil_top_loss})
    return result

def interval(*args,**kwargs):
    global active
    active=args[-1]==89
    try:return original_interval(*args,**kwargs)
    finally:active=False
m.euler_step=step;m.interval=interval
result=m.run(900.,arm)
row=next(row for row in result['rows'] if row['ordinal']==89)
old=(HERE/f'wet-bare-r7-arm{arm}.json').read_text();old=json.loads(old[old.index('{'):]);oldrow=next(row for row in old['rows'] if row['ordinal']==89)
assert json.loads(json.dumps(row))==oldrow,'observation changed canonical result'
print(json.dumps({'evidence':'Diagnostic only: all trial pieces, not only accepted pieces; unchanged clock89 result asserted','arm':arm,'source_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),'wrapper_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'row':row,'pieces':observed},indent=2))
