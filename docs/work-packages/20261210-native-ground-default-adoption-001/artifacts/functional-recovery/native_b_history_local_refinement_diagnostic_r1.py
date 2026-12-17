import importlib.util,sys,json
from pathlib import Path
p=Path('docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native_b_oracle.py')
spec=importlib.util.spec_from_file_location('cover_diag',p);m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m)
orig=m.integrate_occupied_clock; adv=m.advance_cover; pairs=[];saved=None

def wrap(b,f,y,step):
 global saved
 z=orig(b,f,y,step)
 if step==10.:saved=z.copy()
 else:pairs.append((saved.copy(),z.copy()))
 return z
m.integrate_occupied_clock=wrap
case=m.frozen_case(p.with_name('native-b-original-comparison-manifest-r1.json'))
report=m.run_v2(case)
sink=json.load(open(case.output_path));cs=sink['cold_snow']['clocks']
for k in (11,13,15,17):
 x=cs[k];pre=x['pre_cover'];P=x['endpoint_receipt']['mass_kg_m2'];co,fi=pairs[k-1-10];frost=x['snow']['frost_kg_m2'];post=x['post_snow']['mass_kg_m2']
 # preceding clock has no endpoint deposit: local10/3 endpoint mass feeds next start.
 ac=adv(pre,float(co[0]),P,post,frost);af=adv(pre,float(fi[0]),P,post,frost)
 print(json.dumps({'clock':k,'previous_local10minus3_mass':float(co[0]-fi[0]),'history_local10':ac['history_kg_m2'],'history_local3':af['history_kg_m2'],'history_local_delta':ac['history_kg_m2']-af['history_kg_m2']}),flush=True)
print('same_original_failures',len(report['failed_predicates']),flush=True)
