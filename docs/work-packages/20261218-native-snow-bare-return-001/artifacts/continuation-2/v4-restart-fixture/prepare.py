"""Prospective dry mechanical day; original two-day physics inputs stay exact."""
import copy, hashlib, json, pathlib
P=pathlib.Path(__file__).resolve().parent
R=pathlib.Path.cwd()
src=R/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
out=P/'input';out.mkdir(exist_ok=False)
d=json.loads(src.read_text());original=copy.deepcopy(d['days']);day=copy.deepcopy(original[1])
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
   elif k=='utc_date':x[k]='2024-05-03'
   else:shift(v)
shift(day)
prov={'producer_id':'native-v4-restart-mechanical-fixture','method':'Prospective dry zero-vapor thermal control for nonfinal V4 checkpoint mechanics; no meteorological or calibration claim','source_uri':'SC-NATIVEGROUND-001 revisions45-48','assumptions':['ASSUMED_FOR_EXECUTION; distinct third day; original first two days unchanged']}
day['forcing_source']=copy.deepcopy(prov)
for h,(request,rain) in enumerate(zip(day['requests'],day['rain_receipts'])):
 request['boundary']['wind_m_s']=2.0;request['boundary']['pressure_pa']=81840.621875
 f=request['forcing'];f['boundary_temperature_k']=280.0;f['specific_humidity_kg_kg']=.005
 f['lw_down_w_m2']=5.6703744191844294e-8*280.0**4
 for k in ('rain_kg_m2_s','ground_snow_kg_m2','sw_direct_vis_w_m2','sw_diffuse_vis_w_m2','sw_direct_nir_w_m2','sw_diffuse_nir_w_m2'):f[k]=0.0
 request['provenance']=copy.deepcopy(prov)
 rain['mass_kg_m2']=0.0;rain['enthalpy_j_m2']=0.0;rain['rain_rate_kg_m2_s']=0.0;rain['temperature_k']=280.0
 rain['receipt_id']=f'native-v4-restart-dry-control-day3-hour-{h}';rain['provenance']=copy.deepcopy(prov)
for clock in day['cold_snow']['clocks']:clock['right_endpoint_dry_snow']=None
d['days'].append(day);assert d['days'][:2]==original
(out/'three-day-dry-restart-v2.json').write_text(json.dumps(d,indent=2,allow_nan=False)+'\n')
(out/'case.run').write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "native-v4-three-day-dry-restart-mechanics"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v2 = "three-day-dry-restart-v2.json"\n\n[outputs]\nnative_daily = "native-days"\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
(P/'premeasurement.json').write_text(json.dumps({'scope':'Distinct mechanical third day; no new frozen-cohort scientific claim','generator_sha256':sha(pathlib.Path(__file__)),'source':str(src),'source_sha256':sha(src),'first_two_days_exact_object_equality':True,'inputs':{p.name:sha(p) for p in out.iterdir()},'thermal_interval_k':[277.,282.],'humidity':.005,'zero_vapor_band':[.0037151034379434384,.006141125390050245],'execution':'NOT RUN'},indent=2)+'\n')
