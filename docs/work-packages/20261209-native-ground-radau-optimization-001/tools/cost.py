"""Calibrated full-support CPU ledger; no empty-loop subtraction or daily claim."""
import argparse
import hashlib
import json
import math
import sys
import subprocess
from pathlib import Path

from audit_support_evidence import work

P=Path(__file__).resolve().parents[1]


def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def require(ok,message):
    if not ok:raise ValueError(message)


def reduce(rows, protocol):
    grouped={}
    for row in rows:
        require(row['exit']==0 and row['stderr']=='','benchmark execution failure')
        result=row['result']
        profile=result.get('profile_phase_nanoseconds',[0]*6) # Immutable baseline predates instrumentation.
        require(isinstance(profile,list) and len(profile)==6 and all(type(v) is int and v==0 for v in profile),'instrumented cost row')
        n=row['iterations']
        require(result['iterations']==n and result['cpu_ns']>=0 and result['wall_ns']>0,'invalid timing row')
        require(isinstance(result['checksum'],(int,float)) and math.isfinite(result['checksum']),'missing/nonfinite full result checksum')
        require(result['algebraic_status'] in ('Converged','NonlinearSupportFailure'),'unknown algebraic status')
        require(result['physical_admission'] in ('Admitted','InteriorPhaseTransitionUnsupported','DenseAdmissionUnresolved','DenseAdmissionRejected'),'unknown admission')
        require(result['physical_admission']!='Admitted' or result['algebraic_status']=='Converged','admitted nonlinear failure')
        work(result['work'])
        cell=grouped.setdefault(row['case_id'],{'calibration':[],'measurement':[]})
        require(row['kind'] in cell,'unknown timing kind')
        cell[row['kind']].append(row)
    summary={}
    for name,cell in grouped.items():
        cal=cell['calibration'];rep=cell['measurement']
        require(cal and cal[0]['iterations']==256,'missing calibration start')
        require(all(b['iterations']==a['iterations']*2 for a,b in zip(cal,cal[1:])),'calibration sequence')
        require(cal[-1]['result']['cpu_ns']>=protocol['calibration_target_cpu_ns'],'short calibration')
        require(len(rep)==protocol['repetitions'] and sorted(r['repetition'] for r in rep)==list(range(protocol['repetitions'])),'repetition inventory')
        require(all(r['iterations']==cal[-1]['iterations'] for r in rep),'measurement iteration drift')
        require(all(r['result']['cpu_ns']>=protocol['minimum_measurement_cpu_ns'] for r in rep),'measurement clock floor')
        signatures=[(r['result']['algebraic_status'],r['result']['physical_admission'],r['result']['work'],r['result']['checksum']/r['iterations']) for r in cal+rep]
        first=signatures[0]
        require(all(v[:3]==first[:3] and math.isclose(v[3],first[3],rel_tol=1e-10,abs_tol=0.) for v in signatures),'nondeterministic status/work/checksum')
        cpu=[r['result']['cpu_ns']/r['iterations']/1000 for r in rep]
        wall=[r['result']['wall_ns']/r['iterations']/1000 for r in rep]
        summary[name]={'cpu_max_us':max(cpu),'cpu_median_us':sorted(cpu)[len(cpu)//2],
                       'wall_max_us':max(wall),'wall_median_us':sorted(wall)[len(wall)//2],
                       'algebraic_status':first[0],'physical_admission':first[1],'work_per_support':first[2],
                       'qualification':'ADMITTED_FIXED_SUPPORT' if first[:2]==('Converged','Admitted') else 'ATTEMPTED_NOT_QUALIFIED',
                       'scope':'repeated complete fixed support including preparation and full checksum; not a completed day'}
    return summary


def validate_workload(rows,binary,output,selected):
    require(set(r['case_id'] for r in rows)==set(c['case_id'] for c in selected),'cost case inventory')
    for r in rows:
        if binary.resolve()==(P/'artifacts/native-ground-radau-support').resolve():
            require('profile_phase_nanoseconds' in r['result'],'candidate profile identity missing')
        case=next(c for c in selected if c['case_id']==r['case_id'])
        expected=output/(case['case_id']+'.json')
        require(json.loads(expected.read_text())==case and sha(expected)==r['input_sha256'],'case payload drift')
        require(r['argv']==[str(binary.resolve()),'bench-support','--input',str(expected.resolve()),'--iterations',str(r['iterations'])],'argv mismatch')


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('binary',type=Path)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--reduce',action='store_true')
    args=parser.parse_args()
    subprocess.run([sys.executable,str(P/'tools/freeze.py'),'verify'],check=True)
    data=json.loads((P/'inputs/cases.json').read_text())
    protocol=data['cost']
    selected=[c for c in data['cases'] if c['role']=='smooth_support_and_work_refinement']
    if args.reduce:
        rows=[json.loads(s) for s in (args.output/'raw.jsonl').read_text().splitlines()]
        receipt=json.loads((args.output/'run.json').read_text())
        require(receipt['freeze_sha256']==sha(P/'inputs/freeze.json') and receipt['postrun_identity_verified'],'cost freeze binding')
        require(receipt['raw_sha256']==sha(args.output/'raw.jsonl'),'raw hash drift')
        require(receipt['binary_sha256']==sha(args.binary),'binary hash drift')
    else:
        args.output.mkdir(parents=True,exist_ok=False)
        identities={str(p):sha(p) for p in (args.binary,P/'inputs/cases.json',Path(__file__))}
        rows=[]
        for case in selected:
            path=args.output/(case['case_id']+'.json')
            path.write_text(json.dumps(case,allow_nan=False)+'\n')
            def run(n,kind,rep=None):
                argv=[str(args.binary.resolve()),'bench-support','--input',str(path.resolve()),'--iterations',str(n)]
                proc=subprocess.run(argv,capture_output=True,text=True)
                row={'case_id':case['case_id'],'kind':kind,'repetition':rep,'iterations':n,
                     'argv':argv,'input_sha256':sha(path),'exit':proc.returncode,'stderr':proc.stderr,
                     'stdout':proc.stdout}
                if proc.returncode==0:
                    row['result']=json.loads(proc.stdout)
                with (args.output/'raw.jsonl').open('a') as f:f.write(json.dumps(row,allow_nan=False)+'\n')
                rows.append(row)
                require(proc.returncode==0,'benchmark failed; raw retained')
                return row['result']
            n=256
            while True:
                result=run(n,'calibration')
                if result['cpu_ns']>=protocol['calibration_target_cpu_ns']:break
                require(n<1<<26,'calibration exhausted')
                n*=2
            for rep in range(protocol['repetitions']):run(n,'measurement',rep)
            print(case['case_id'],'measured',flush=True)
        require(all(sha(p)==v for p,v in identities.items()),'source/binary/input drift')
        receipt={'binary_sha256':sha(args.binary),'identities':identities,
                 'raw_sha256':sha(args.output/'raw.jsonl'),'freeze_sha256':sha(P/'inputs/freeze.json'),'postrun_identity_verified':True}
        (args.output/'run.json').write_text(json.dumps(receipt,indent=2)+'\n')
    validate_workload(rows,args.binary,args.output,selected)
    subprocess.run([sys.executable,str(P/'tools/freeze.py'),'verify'],check=True)
    result=reduce(rows,protocol)
    for case in selected:
        row=result[case['case_id']]
        row['hypothetical_supports_per_day']=86400/(case['target_s']-case['start_s'])
        row['hypothetical_ground_cpu_us']=row['cpu_max_us']*row['hypothetical_supports_per_day']
        row['unmeasured_controller_cost']='NOT_MEASURED; excludes varying-state/rejection/event work'
    (args.output/'summary.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':main()
