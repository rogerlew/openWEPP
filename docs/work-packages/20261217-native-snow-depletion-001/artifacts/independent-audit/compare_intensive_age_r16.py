"""Compare intensive age using each trajectory's own post-endpoint mass."""
from pathlib import Path
import json,hashlib,datetime
HERE=Path(__file__).resolve().parent;OUT=HERE/'r16-execution'
ind=OUT/'full48.json';prod=HERE.parent/'may-candidate-r8/run/native-days/20240501/lane-000/day-1.json'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
files={str(p):sha(p) for p in (Path(__file__),ind,prod)}
(OUT/'intensive-age.pre.json').write_text(json.dumps({'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_inputs_sha256':files,'limit_days':1e-9},indent=2)+'\n')
a=json.loads(ind.read_text());p=json.loads(prod.read_text())['cold_snow']['clocks'];arms={}
for arm,data in a['arms'].items():
 rows=[];bad=[]
 for row in data['rows']:
  clock=p[row['ordinal']];z=clock.get('cold',clock.get('phase'));state=row.get('final_cold',row.get('final_phase'));mass=row['post']['absolute_snow_mass_kg_m2'];assert mass>0
  age=state[32]/mass;delta=age-z['post_snow']['age_days'];record={'ordinal':row['ordinal'],'independent_mass_kg_m2':mass,'independent_age_days':age,'producer_age_days':z['post_snow']['age_days'],'difference_days':delta};rows.append(record)
  if not abs(delta)<=1e-9:bad.append(record)
 arms[arm]={'rows':rows,'breaches':bad,'maximum_absolute_difference_days':max(abs(r['difference_days']) for r in rows)}
report={'arms':arms,'unchanged':all(sha(Path(path))==digest for path,digest in files.items())};report['status']='PASS' if report['unchanged'] and not any(x['breaches'] for x in arms.values()) else 'FAIL'
(OUT/'intensive-age.json').write_text(json.dumps(report,indent=2)+'\n');print({arm:r['maximum_absolute_difference_days'] for arm,r in arms.items()});raise SystemExit(report['status']!='PASS')
