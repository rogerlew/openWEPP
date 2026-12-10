"""Supplemental raw diagnostic audit; conjunction with the frozen comparator."""
import argparse,json,math,subprocess,sys
from pathlib import Path
import reference as R
from freeze import sha
from metrics import require
P=Path(__file__).resolve().parents[1]
FIELDS=('vapor_modes','dense_construction_enclosure','endpoint_closure','dense_residual_bound','converted_indicators','estimator_available','work')

def ordered_sum(values):
    total=0.
    for value in values:total+=value
    return total

def vector(x,n):
    require(isinstance(x,list) and len(x)==n,'diagnostic cardinality')
    require(all(isinstance(v,(float,int)) and not isinstance(v,bool) and math.isfinite(v) for v in x),'nonfinite diagnostic')
def near(a,b):
    require(math.isfinite(a) and math.isfinite(b) and abs(a-b)<=1e-12*max(1.,abs(a),abs(b)),'derived diagnostic discrepancy')
def work(w):
    caps={'stage_evaluations':131,'residual_assemblies':65,'nonlinear_factor_solves':8,'damping_candidates':64,'filter_factorizations':1,'filter_solves':2,'filter_solve_upper_bound':2,'exceptional_soil_inversions':3,'soil_inverse_iterations':288,'vapor_mode_evaluations':6}
    require(set(w)==set(caps),'work inventory')
    for k,cap in caps.items():require(type(w[k]) is int and 0<=w[k]<=cap,'work counter '+k)
    require(w['filter_solves']==0 or w['filter_solve_upper_bound']==0,'exact and upper-bound solve charges overlap')
def audit(case,out):
    work(out['work'])
    admitted=out['physical_admission']=='Admitted';converged=out['algebraic_status']=='Converged'
    require(type(out['estimator_available']) is bool and out['estimator_available']==converged,'estimator availability')
    require(not admitted or converged,'admitted nonlinear failure')
    vector(out['endpoint_closure'],5);vector(out['dense_residual_bound'],5)
    for j in range(5):near(out['dense_residual_bound'][j],1.125*abs(out['residual'][0][j])+abs(out['residual'][1][j]))
    enclosure=out['dense_construction_enclosure'];modes=out['vapor_modes']
    require(not admitted or enclosure is not None and modes is not None,'missing admitted dense evidence')
    if enclosure is not None:
        require(len(enclosure)==5,'enclosure cardinality')
        for pair in enclosure:
            vector(pair,2);require(pair[0]<=0<=pair[1],'rounding enclosure ordering')
    if not converged:
        require(modes is None and enclosure is None and out['gross_melt_kg_m2'] is None and out['gross_freeze_kg_m2'] is None,'failed Newton ran dense assessment')
        require(out['work']['vapor_mode_evaluations']==out['work']['exceptional_soil_inversions']==out['work']['filter_factorizations']==0,'failed Newton postprocessing charge')
    if modes is not None:
        require(len(modes)==3 and all(len(v)==2 and all(m in ('Incoming','Outgoing','Deadband') for m in v) for v in modes),'mode cardinality')
        require(0<=out['work']['vapor_mode_evaluations']<=6,'additional mode work')
        if admitted:require(modes[0]==modes[1]==modes[2],'admitted mode crossing')
        params=R.parameters(case)
        for n,z in enumerate([case['z0'],*out['stage_z']]):
            litter=R.G.litter_inverse(z[0],z[1],params.litter_dry_capacity_j_m2_k,params.litter_capacity_kg_m2)
            for j,phase in enumerate(('liquid','ice')):
                theta=litter.ice_kg_m2/params.litter_capacity_kg_m2 if j else (litter.liquid_kg_m2/(params.litter_capacity_kg_m2-litter.ice_kg_m2) if params.litter_capacity_kg_m2>litter.ice_kg_m2 else 0.)
                upper=R.G.saturation_specific_humidity(litter.temperature_k,case['forcing']['pressure_pa'],phase)
                lower=.5*(1-math.cos(math.pi*theta))*upper
                humidity=case['forcing']['specific_humidity_kg_kg']
                expected='Outgoing' if humidity<lower else 'Incoming' if humidity>upper else 'Deadband'
                require(modes[n][j]==expected,'independent unmultiplied mode')

    values=dict(zip(out['receipt_names'],out['receipt_integrals'],strict=True))
    y0=out['initial_y'];y1=out['endpoint_y']
    closure=[ordered_sum([y1[0],-y0[0],-values['ledger.liquid_in'],-values['ledger.ice_in'],values['ledger.liquid_out'],values['ledger.ice_out']]),
        ordered_sum([y1[1],-y0[1],-values['q_sw'],-values['q_lw'],values['sensible'],values['top_litter_debit'],-values['ledger.liquid_energy_in'],-values['ledger.ice_energy_in'],values['ledger.liquid_energy_out'],values['ledger.ice_energy_out']])]
    for i in range(3):
        inc=values['top_soil_credit'] if i==0 else values[f'internal_receiver_credits.{i-1}']
        outgoing=values[f'internal_owner_debits.{i}'] if i<2 else 0.
        closure.append(ordered_sum([y1[i+2],-y0[i+2],inc,outgoing]))
    for reported,expected in zip(out['endpoint_closure'],closure,strict=True):near(reported,expected)
    eps=[abs(e)+abs(r) for e,r in zip(out['filtered_estimate_y'],out['residual'][1],strict=True)]
    g=case['geometry'];ci=out['converted_indicators'];vector(ci['soil_temperature_k'],3);vector(ci['soil_phase_kg_m2'],3)
    for i in range(3):
        cd=g['soil_layer_depths_m'][i]*(1-g['soil_porosity'])*g['soil_solid_volumetric_heat_capacity_j_m3_k']
        near(ci['soil_temperature_k'][i],eps[i+2]/(cd+2106*g['soil_total_water_kg_m2'][i]))
        near(ci['soil_phase_kg_m2'][i],eps[i+2]/(333600+(4218-2106)*(250-273.15)))
    near(ci['litter_phase_kg_m2'],eps[0]+eps[1]/333600)
    near(ci['litter_temperature_k'],(eps[1]+(333600+4218*(320-273.15))*eps[0])/(g['litter_depth_m']*g['litter_dry_density_kg_m3']*g['litter_dry_specific_heat_j_kg_k']))
    if admitted:
        for key in ('gross_melt_kg_m2','gross_freeze_kg_m2'):
            vector(out[key],4);require(all(v>=0 for v in out[key]),'negative gross')
    return {key:out[key] for key in FIELDS}

def main():
    parser=argparse.ArgumentParser();parser.add_argument('run',type=Path);args=parser.parse_args()
    subprocess.run([sys.executable,str(P/'tools/freeze.py'),'verify'],check=True)
    receipt=json.loads((args.run/'summary.json').read_text())
    require(receipt['raw_sha256']==sha(args.run/'raw.jsonl'),'raw identity')
    rows=[]
    for line in (args.run/'raw.jsonl').read_text().splitlines():
        raw=json.loads(line);case=json.loads((args.run/(raw['case_id']+'.json')).read_text())
        out=json.loads(raw['stdout'])
        if raw['exit']:
            error=out['error'];attempt=error.get('Numerical',{}).get('Attempted')
            if attempt is not None:work(attempt['work'])
            rows.append({'case_id':case['case_id'],'status':'TYPED_FAILURE_NOT_QUALIFIED','error':error,'attempted_work':None if attempt is None else attempt['work']})
        else:
            rows.append({'case_id':case['case_id'],'status':'PASS','diagnostics':audit(case,out)})
    result={'status':'PASS','scope':'diagnostic integrity; scientific proof requires original comparison PASS too','raw_sha256':sha(args.run/'raw.jsonl'),'freeze_sha256':sha(P/'inputs/freeze.json'),'cases':rows}
    (args.run/'supplemental-audit.json').write_text(json.dumps(result,indent=2,allow_nan=False)+'\n')
    print(json.dumps({'status':'PASS','cases':len(rows)}))
if __name__=='__main__':main()
