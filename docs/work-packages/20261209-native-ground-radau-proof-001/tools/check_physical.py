"""Independent physical value, derivative and tendency/receipt closure checks."""
import argparse
import hashlib
import json
import math
import subprocess
import tempfile
from pathlib import Path
import prepare_physical as ref

P = Path(__file__).resolve().parents[1]


def flatten(value, prefix=''):
    if isinstance(value, dict):
        return {key:item for name,part in value.items() for key,item in flatten(part, prefix+('.' if prefix else '')+name).items()}
    if isinstance(value,list):
        return {key:item for i,part in enumerate(value) for key,item in flatten(part,prefix+'.'+str(i)).items()}
    return {prefix: value}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary',type=Path)
    parser.add_argument('--output',type=Path,required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True,exist_ok=False)
    binary = args.binary.resolve()
    input_path = P/'inputs/physical.json'
    data = json.loads(input_path.read_text())
    ids = {str(p):sha(p) for p in (binary,input_path,Path(__file__),P/'tools/prepare_physical.py')}
    rows=[]
    with tempfile.TemporaryDirectory(prefix='radau-physical-') as tmp:
        path = Path(tmp)/'case.json'
        for sample in data['samples']:
            path.write_text(json.dumps({'geometry':sample.get('geometry',data['geometry']),'boundary':data['boundary'], **{key:sample[key] for key in ('case_id','regime','role','z','forcing')}})+'\n')
            proc = subprocess.run([str(binary),'physical-eval','--input',str(path)],capture_output=True,text=True)
            with (args.output/'raw.jsonl').open('a') as out:
                out.write(json.dumps({'case_id':sample['case_id'],'input_sha256':sha(path),'exit':proc.returncode,'stdout':proc.stdout,'stderr':proc.stderr})+'\n')
            row={'case_id':sample['case_id']}
            try:
                if proc.returncode:
                    raise ValueError('candidate nonzero exit')
                actual=json.loads(proc.stdout)
                if actual.get('error'):
                    raise ValueError('candidate typed failure '+str(actual['error']))
                # Canonical CLI serializes StageOutput without a second schema.
                actual['f']=actual['f_y']
                actual['jacobian']=actual['jacobian_by_z']
                actual['litter']=actual['projected']['litter']
                actual['soil']=actual['projected']['soil']
                expect=ref.expected(sample['z'],sample['forcing'],sample.get('geometry'))
                flat=flatten(expect['receipts'])
                names=actual['receipt_names']
                required={name for name in flat if not name.startswith(('soil_melt.','soil_freeze.')) and name not in ('accepted_steps','ledger.melt','ledger.freeze')}
                if len(set(names))!=len(names) or set(names)!=required:
                    raise ValueError('receipt inventory mismatch '+str(set(names)^required))
                if len(actual['y'])!=5 or len(actual['f'])!=5 or len(actual['receipts'])!=len(names):
                    raise ValueError('invalid output vector shape')
                if actual.get('passive_derivative_names',names)!=names:
                    raise ValueError('passive derivative ordering differs from receipts')
                values=actual['y']+actual['f']+actual['receipts']
                expected=expect['y']+expect['f']+[flat[name] for name in names]
                worst=0.
                for x,y in zip(values,expected,strict=True):
                    if not math.isfinite(x):raise ValueError('nonfinite candidate')
                    worst=max(worst,abs(x-y)/(1e-8+2e-11*max(abs(x),abs(y))))
                for key in ('litter','soil'):
                    projected=flatten(actual[key]);reference=flatten(expect[key])
                    if projected.keys()!=reference.keys():raise ValueError('projected state inventory mismatch '+key)
                    for name,y in reference.items():
                        x=projected[name]
                        if not math.isfinite(x):raise ValueError('nonfinite projected state')
                        worst=max(worst,abs(x-y)/(1e-8+2e-11*max(abs(x),abs(y))))
                branches=actual['branches']
                if set(branches)!=set(('litter','soil','vapor','conductivity')) or not isinstance(branches['litter'],str):
                    raise ValueError('invalid branch metadata')
                if any(len(branches[key])!=count or not all(isinstance(tag,str) for tag in branches[key]) for key,count in (('soil',3),('vapor',2),('conductivity',3))):
                    raise ValueError('invalid branch metadata cardinality')
                if len(actual['dy_dz'])!=5 or len(actual['jacobian'])!=5 or any(len(row)!=5 for row in actual['dy_dz']+actual['jacobian']):
                    raise ValueError('invalid physical derivative shape')
                if len(actual['passive_derivatives'])!=len(names) or any(len(row)!=5 for row in actual['passive_derivatives']):
                    raise ValueError('invalid passive derivative shape')
                if not all(math.isfinite(x) for row in actual['dy_dz']+actual['jacobian']+actual['passive_derivatives'] for x in row):
                    raise ValueError('nonfinite derivative')
                derivative=0.
                if sample['role']=='smooth_timing_pool':
                    scales=[1.,1e5,10.,10.,10.]
                    mass={'ledger.liquid_in','ledger.liquid_out','ledger.ice_in','ledger.ice_out'}
                    row_scales=[1.,1e5,1e7,2e7,4e7,1e-3,1e3,1e3,1e3,1e3]+[1e-3 if name in mass else 1e3 for name in names]
                    jac=actual['dy_dz']+actual['jacobian']+actual['passive_derivatives']
                    for j,col_scale in enumerate(scales):
                        step=1e-5*col_scale
                        zp=list(sample['z']);zm=list(zp);zp[j]+=step;zm[j]-=step
                        plus=ref.expected(zp,sample['forcing'],sample.get('geometry'));minus=ref.expected(zm,sample['forcing'],sample.get('geometry'))
                        fp,fm=flatten(plus['receipts']),flatten(minus['receipts'])
                        vp=plus['y']+plus['f']+[fp[name] for name in names]
                        vm=minus['y']+minus['f']+[fm[name] for name in names]
                        for r,(p,m,scale) in enumerate(zip(vp,vm,row_scales,strict=True)):
                            independent=(p-m)/(2*step)*col_scale/scale
                            candidate=jac[r][j]*col_scale/scale
                            if not math.isfinite(candidate):raise ValueError('nonfinite derivative')
                            derivative=max(derivative,abs(candidate-independent)/(1e-7+2e-5*max(abs(candidate),abs(independent))))
                receipts=dict(zip(names,actual['receipts'],strict=True));f=actual['f']
                vapor_in=receipts['ledger.liquid_in']+receipts['ledger.ice_in']
                vapor_out=receipts['ledger.liquid_out']+receipts['ledger.ice_out']
                mass_error=abs(f[0]-(vapor_in-vapor_out))
                energy=receipts['q_sw']+receipts['q_lw']-receipts['sensible']+receipts['ledger.vapor_energy_in']-receipts['ledger.vapor_energy_out']
                energy_error=abs(sum(f[1:])-energy)
                row.update(value_normalized=worst,derivative_normalized=derivative,
                           derivative_checked=sample['role']=='smooth_timing_pool',
                           boundary_derivative_evidence='SEPARATE_RUST_CONTRACT_TESTS_REQUIRED' if sample['role']!='smooth_timing_pool' else 'NOT_APPLICABLE',
                           mass_closure=mass_error,energy_closure=energy_error,
                           status='PASS' if worst<=1 and derivative<=1 and mass_error<=1e-12 and energy_error<=1e-8 else 'FAIL')
            except (ValueError,KeyError,TypeError,ArithmeticError) as exc:
                row.update(status='FAIL',reason=str(exc))
            rows.append(row)
    unchanged=all(sha(Path(path))==value for path,value in ids.items())
    summary={'identities':ids,'identities_unchanged':unchanged,'cases':len(rows),
             'status':'PASS_VALUES_AND_SMOOTH_DERIVATIVES' if unchanged and all(row['status']=='PASS' for row in rows) else 'FAIL',
             'required_complementary_evidence':'Full independent selected-side Rust branch tests and exact tag assertions; this script cannot establish full derivative proof alone','rows':rows}
    (args.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(json.dumps({k:v for k,v in summary.items() if k not in ('rows','identities')}))
    return 0 if summary['status']=='PASS_VALUES_AND_SMOOTH_DERIVATIVES' else 1


if __name__=='__main__':
    raise SystemExit(main())
