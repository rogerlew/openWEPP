"""Extend the reviewed invariant dry control by one day for V4->V2 chain tests."""
import copy,hashlib,json,pathlib
P=pathlib.Path(__file__).resolve().parent
src=P/'input/three-day-dry-restart-v2.json';d=json.loads(src.read_text());original=copy.deepcopy(d['days']);day=copy.deepcopy(original[-1])
def shift(x):
 if isinstance(x,list):
  for y in x:shift(y)
 elif isinstance(x,dict):
  for k,v in x.items():
   if k in ('start_epoch_s','end_epoch_s','support_start_epoch_s','support_end_epoch_s'):x[k]=v+86400
   elif k in ('day_ordinal','day_interval_id'):x[k]=v+1
   elif k=='interval_id':x[k]=v+24
   elif k=='clock_ordinal':x[k]=v+48
   elif k in ('thermal_interval_id','cover_proposal_id'):x[k]=v+96
   elif k=='utc_date':x[k]='2024-05-04'
   else:shift(v)
shift(day)
# Provenance distinguishes the repeated fourth-day control.
def relabel(x):
 if isinstance(x,list):
  for i,v in enumerate(x):x[i]=relabel(v)
 elif isinstance(x,dict):
  for k,v in x.items():x[k]=relabel(v)
 elif isinstance(x,str):return x.replace('distinct third day','distinct fourth day')
 return x
relabel(day)
for h,r in enumerate(day['rain_receipts']):r['receipt_id']=f'native-v4-restart-dry-control-day4-hour-{h}'
d['days'].append(day);assert d['days'][:3]==original
out=P/'input-four-day';out.mkdir(exist_ok=False)
(out/'four-day-dry-restart-v2.json').write_text(json.dumps(d,indent=2,allow_nan=False)+'\n')
(out/'case.run').write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "native-v4-four-day-dry-restart-mechanics"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v2 = "four-day-dry-restart-v2.json"\n\n[outputs]\nnative_daily = "native-days"\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
(P/'four-day-premeasurement.json').write_text(json.dumps({'scope':'Required V4-A to nonfinal B checkpoint to final C fresh-process chain; invariant dry control repeated','generator_sha256':sha(pathlib.Path(__file__)),'source_sha256':sha(src),'first_three_days_exact_object_equality':True,'inputs':{p.name:sha(p) for p in out.iterdir()},'execution':'NOT RUN'},indent=2)+'\n')
