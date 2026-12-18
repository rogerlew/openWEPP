"""Independent raw-operand daily fold; not an independent trajectory solve."""
from pathlib import Path
import copy
import hashlib
import json
import sys

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE/'dependencies'))
import native_b_daylight_oracle as audit
import native_b_phase_v3_audit as phase

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    input_path, output_path = map(Path,sys.argv[1:3])
    source=json.loads(input_path.read_text())
    sink=json.loads(output_path.read_text())
    _,support,controls=audit.extract_v2_control(source)
    def check(value):
        if value['version']==3:
            return dict(clock_count=len(value['cold_snow']['clocks']),
                        initial_anchor=phase.anchor_thawed_initial_ground_from_input(source,value['initial_state']),
                        independent_clock_daily=phase.reconstruct_independent_daily(value,controls,support),
                        daily=phase.reconstruct_v3_whole_daily(value))
        clocks=audit.check_v2_cold_sink(value)
        audit.validate_v2_join(controls,clocks,support)
        for i,(clock,control) in enumerate(zip(clocks,controls,strict=True)):
            audit.assert_daylight_radiation(clock,i,control['request'],control['binding'],control['day'])
        return dict(clock_count=len(clocks),ground=audit.v2_ground_fold(value,clocks),daily=audit.fold_published_v2(value,clocks))
    result=check(sink)
    mutations={}
    for name in ('chronology','wrong_area','double_contact','altered_snow_scale','altered_ground_scale'):
        changed=copy.deepcopy(sink)
        wires=changed['cold_snow']['clocks']
        clocks=[w['cold'] if w['kind']=='cold_v2' else w['phase'] for w in wires] if changed['version']==3 else wires
        if name=='chronology':clocks[47]['identity']['exact_start_seconds']+=1
        elif name=='wrong_area':clocks[47]['identity']['tile']+=1
        elif name=='double_contact':
            row=next(c for c in clocks if c['ground']['snow_contact_out_j_m2']!=0.)
            row['ground']['snow_contact_out_j_m2']*=2.
        elif name=='altered_snow_scale':changed['cold_snow']['snow_residuals']['energy_scale_j_m2']*=2.
        else:changed['residuals']['energy_scale_j_m2']*=2.
        try:check(changed)
        except (ValueError,AssertionError,phase.PhaseUnsupported) as error:mutations[name]=dict(rejected=True,reason=str(error))
        else:mutations[name]=dict(rejected=False)
    report=dict(claim=__doc__,input_sha256=digest(input_path),output_sha256=digest(output_path),
                source_sha256={str(p.relative_to(HERE)):digest(p) for p in [*sorted(HERE.glob('*.py')),*sorted((HERE/'dependencies').glob('*.py'))]},
                result=result,mutations=mutations,
                status='PASS' if all(m['rejected'] for m in mutations.values()) else 'FAIL')
    print(json.dumps(report,indent=2,sort_keys=True))

if __name__=='__main__':main()
