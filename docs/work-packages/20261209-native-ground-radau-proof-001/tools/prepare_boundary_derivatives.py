"""Independent one-sided numerical fixtures; never import candidate code.

The physical laws come from the pinned independent reconstruction. Selected
sides below are fixed by the canonical branch, not fitted to candidate outputs.
"""
import json
from pathlib import Path
import prepare_physical as ref

P=Path(__file__).resolve().parents[1]


def flatten(value,prefix=''):
    if isinstance(value,dict):
        return {k:v for name,x in value.items() for k,v in flatten(x,prefix+('.' if prefix else '')+name).items()}
    if isinstance(value,list):
        return {k:v for i,x in enumerate(value) for k,v in flatten(x,prefix+'.'+str(i)).items()}
    return {prefix:value}


def vector(z,sample,names):
    result=ref.expected(z,sample['forcing'],sample.get('geometry'))
    receipts=flatten(result['receipts'])
    return result['y']+result['f']+[receipts[name] for name in names]


def deadband(z,sample):
    state=ref.G.litter_inverse(z[0],z[1],ref.PARAMS.litter_dry_capacity_j_m2_k,ref.PARAMS.litter_capacity_kg_m2)
    qs=ref.G.saturation_specific_humidity(state.temperature_k,ref.PROTOCOL['boundary']['pressure_pa'],'liquid')
    import math
    availability=.5*(1-math.cos(math.pi*state.liquid_kg_m2/(ref.PARAMS.litter_capacity_kg_m2-state.ice_kg_m2)))
    q=sample['forcing']['specific_humidity_kg_kg']
    return availability*qs<=q<=qs


def prepare():
    data=json.loads((P/'inputs/physical.json').read_text())
    cases=[]
    for sample in data['samples']:
        if sample['role']!='correctness_only':continue
        name=sample['case_id'];z=sample['z'];scales=[1.,1e5,10.,10.,10.]
        flat=flatten(sample['expected']['receipts'])
        names=sorted(k for k in flat if not k.startswith(('soil_melt.','soil_freeze.')) and k not in ('accepted_steps','ledger.melt','ledger.freeze'))
        sides=[0]*5
        if name in ('dry','dry_frozen'):sides[0]=1
        if name=='litter_lower_kink':sides[1]=1
        if name=='litter_upper_kink':sides[0]=1;sides[1]=-1
        if name in ('soil_freezing_kink','soil_cap_onset'):sides[2:]=[1,1,1]
        if name.startswith('vapor_'):
            for j in (0,1):
                for sign in (-1,1):
                    v=list(z);v[j]+=sign*scales[j]*2e-6
                    if deadband(v,sample):sides[j]=sign;break
                else:raise ValueError('no selected deadband side '+name+str(j))
        f0=vector(z,sample,names)
        derivatives=[];uncertainties=[]
        for j,(scale,side) in enumerate(zip(scales,sides,strict=True)):
            estimates=[]
            for factor in (1.,.5):
                h=1e-6*scale*factor
                a=list(z);b=list(z)
                if side:
                    a[j]+=side*h;b[j]+=side*2*h
                    fa,fb=vector(a,sample,names),vector(b,sample,names)
                    estimates.append([side*(-3*x+4*y-w)/(2*h) for x,y,w in zip(f0,fa,fb,strict=True)])
                else:
                    a[j]+=h;b[j]-=h
                    fa,fb=vector(a,sample,names),vector(b,sample,names)
                    estimates.append([(x-y)/(2*h) for x,y in zip(fa,fb,strict=True)])
            derivatives.append(estimates[1]);uncertainties.append([abs(x-y) for x,y in zip(*estimates,strict=True)])
        tags={'litter':'Smooth','soil':['Smooth']*3,'vapor':['Smooth']*2,'conductivity':['Smooth']*3}
        if name in ('dry','dry_frozen'):tags['litter']='DryOneSided'
        if name=='litter_lower_kink':tags['litter']='LitterMixedAtZero'
        if name=='litter_upper_kink':tags['litter']='LitterMixedAtLatentLimit'
        if name=='soil_freezing_kink':
            tags['soil']=['SoilCappedAtFreezing']*3;tags['conductivity']=['ConductivityWarmAtFreezing']*3
        if name=='soil_cap_onset':tags['soil']=['SoilCappedAtWaterOnset']*3
        if name=='soil_dry_mass':tags['soil']=['SoilDryAtZeroMass']*3
        if name=='soil_dry_k_threshold':tags['conductivity']=['ConductivityDryAtSr1e7']*3
        if name=='soil_warm_kersten_kink':tags['conductivity']=['ConductivityWarmZeroAtSr01']*3
        if name=='vapor_lower_deadband':tags['vapor'][0]='VaporDeadBandLower'
        if name=='vapor_upper_deadband':tags['vapor'][0]='VaporDeadBandUpper'
        packet={'z':z,'forcing':sample['forcing'],'geometry':sample.get('geometry',data['geometry']),'boundary':data['boundary']}
        cases.append({'case_id':name,'input':packet,'expected_branches':tags,'receipt_names':names,'selected_sides':sides,'coordinate_scales':scales,
                      'jacobian_rows':list(map(list,zip(*derivatives))),
                      'step_refinement_differences':list(map(list,zip(*uncertainties)))})
    return {'scope':'independent numerical branch fixtures; step refinement is observational, not a rigorous uncertainty bound',
            'scaled_base_step':1e-6,'normalized_absolute':1e-7,'normalized_relative':2e-5,
            'row_scales_y':[1.,1e5,1e7,2e7,4e7],'row_scales_f':[1e-3,1e3,1e3,1e3,1e3],
            'receipt_mass_scale':1e-3,'receipt_energy_scale':1e3,'cases':cases}


if __name__=='__main__':
    (P/'inputs/boundary-derivatives.json').write_text(json.dumps(prepare(),indent=2)+'\n')
