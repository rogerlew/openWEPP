"""Negative timing-reducer controls (synthetic, not measured costs)."""
import copy
import json
from cost import reduce, require

protocol={'repetitions':7,'calibration_target_cpu_ns':100000000,'minimum_measurement_cpu_ns':50000000}
base={'case_id':'control','exit':0,'stderr':'','iterations':256,'kind':'calibration',
      'result':{'iterations':256,'cpu_ns':100000000,'wall_ns':101000000,'checksum':256.,'algebraic_status':'Converged','physical_admission':'Admitted','work':dict(stage_evaluations=1,residual_assemblies=1,nonlinear_factor_solves=0,damping_candidates=0,filter_factorizations=1,filter_solves=2,filter_solve_upper_bound=0,exceptional_soil_inversions=0,soil_inverse_iterations=0,vapor_mode_evaluations=6)}}
rows=[base]+[{**copy.deepcopy(base),'kind':'measurement','repetition':i} for i in range(7)]
require(reduce(rows,protocol)['control']['cpu_max_us']==390.625,'synthetic reduction')
for mutation in ('rep','clock','iterations','calibration','status','work','checksum','profile','profile_shape','profile_bool'):
    bad=copy.deepcopy(rows)
    if mutation=='rep':bad[-1]['repetition']=0
    elif mutation=='clock':bad[-1]['result']['cpu_ns']=0
    elif mutation=='iterations':bad[-1]['iterations']=512
    elif mutation=='calibration':bad[0]['result']['cpu_ns']=0
    elif mutation=='status':bad[-1]['result']['physical_admission']='DenseAdmissionRejected'
    elif mutation=='work':bad[-1]['result']['work']['stage_evaluations']=999
    elif mutation=='profile':bad[-1]['result']['profile_phase_nanoseconds']=[1,0,0,0,0,0]
    elif mutation=='profile_shape':bad[-1]['result']['profile_phase_nanoseconds']=[0]
    elif mutation=='profile_bool':bad[-1]['result']['profile_phase_nanoseconds']=[False]*6
    else:bad[-1]['result']['checksum']=float('nan')
    try:reduce(bad,protocol)
    except ValueError:pass
    else:raise ValueError('bad cost row admitted '+mutation)
print(json.dumps({'status':'PASS','scope':'synthetic reducer controls; no measured CPU result'}))
