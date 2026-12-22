from pathlib import Path
import hashlib,json,subprocess,sys
import pyarrow as pa
import pyarrow.parquet as pq
p=Path(__file__).resolve().parent
out=p/'public-sediment-negative-01';out.mkdir(exist_ok=False)
source=p/'receiver-stable-04/execution/output/interchange/loss_pw0.chn.parquet'
receipt=p/'receiver-stable-04/execution/output/hillslope-jobs/H1/receiver-receipt.json'
audit=p/'qa/cut04/receiver.json';driver=p/'qa/public-sediment-readback-v2.py'
def sha(x):return hashlib.sha256(x.read_bytes()).hexdigest()
inputs={str(x):sha(x) for x in [source,receipt,audit,driver]}
table=pq.read_table(source);results=[]
for case in ['null','nan','wrong-id','missing-row']:
 rows=table.to_pylist()
 if case=='null':rows[0]['Sediment Yield']=None
 elif case=='nan':rows[0]['Sediment Yield']=float('nan')
 elif case=='wrong-id':rows[0]['wepp_id']=999
 else:rows=rows[:-1]
 mutated=out/(case+'.parquet');pq.write_table(pa.Table.from_pylist(rows,schema=table.schema),mutated)
 report=out/(case+'.json')
 argv=[sys.executable,str(driver),'--receipt',str(receipt),'--receiver-audit',str(audit),'--loss-chn',str(mutated),'--expected-rows','2','--out',str(report)]
 r=subprocess.run(argv,capture_output=True,text=True)
 (out/(case+'.log')).write_text(r.stdout+r.stderr)
 results.append(dict(case=case,argv=argv,exit=r.returncode,report_exists=report.exists(),mutation_sha256=sha(mutated)))
record=dict(executor='root; not independent review',inputs=inputs,inputs_unchanged=inputs=={x:sha(Path(x)) for x in inputs},driver_sha256=sha(Path(__file__)),cases=results)
record['status']='PASS' if record['inputs_unchanged'] and all(x['exit']!=0 and not x['report_exists'] for x in results) else 'FAIL'
(out/'results.json').write_text(json.dumps(record,indent=2)+'\n');print(record['status']);assert record['status']=='PASS'
