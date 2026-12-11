"""Compare actual baseline constructor output to frozen candidate inputs; no solve."""
import argparse,json,subprocess
from pathlib import Path
from freeze import P,sha
from metrics import require

def main():
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=Path);args=parser.parse_args();binary=args.binary.resolve()
    manifest=json.loads((P/'inputs/workload-manifest.json').read_text());seeds={}
    for line in (P/'artifacts/inherited-hourly-reference.jsonl').open():
        r=json.loads(line)
        if r['record_kind']=='cell_start' and r['profile_id']=='practical':seeds[r['case_id']]=r['seed']
    reports=[]
    for case in manifest['cases']:
        inp=json.loads((P/case['path']).read_text());case_id=case['case_id']
        proc=subprocess.run([str(binary),'--describe',str(P/'inputs/baseline-protocol.json'),case_id],capture_output=True,text=True)
        raw=P/'artifacts'/('baseline-describe-'+case_id+'.json');raw.write_text(proc.stdout)
        require(proc.returncode==0,'baseline describe failed '+proc.stderr)
        r=json.loads(proc.stdout);require(r['mode']=='DESCRIBE_ONLY_NO_SIMULATION' and r['case_id']==case_id,'describe lineage')
        initial=r['projected_initial_state'];seed=seeds[case_id]
        require(initial['litter']==seed['litter'],'litter seed mismatch')
        require(len(initial['soil'])==3,'soil inventory')
        for a,b in zip(initial['soil'],seed['soil'],strict=True):
            require(set(a)>={'total_water_kg_m2','enthalpy_j_m2','temperature_k'},'missing conserved soil state')
            require(all(b[k]==v for k,v in a.items()),'soil seed mismatch')
        # M,H and canonical constitutive parameters uniquely determine soil W/I.
        g=inp['geometry'];expected={'litter_depth_m':g['litter_depth_m'],'litter_dry_density_kg_m3':g['litter_dry_density_kg_m3'],'litter_specific_heat_j_kg_k':g['litter_dry_specific_heat_j_kg_k'],'soil_depth_m':g['soil_layer_depths_m']}
        for name,key in [('soil_b','soil_clapp_hornberger_b'),('soil_dry_k_w_m_k','soil_dry_conductivity_w_m_k'),('soil_porosity','soil_porosity'),('soil_solid_heat_capacity_j_m3_k','soil_solid_volumetric_heat_capacity_j_m3_k'),('soil_solid_k_w_m_k','soil_solid_conductivity_w_m_k'),('soil_suction_m','soil_saturated_suction_m')]:expected[name]=[g[key]]*3
        require(r['parameters']==expected,'constitutive parameter mismatch')
        require(r['request_count']==len(r['requests'])==len(inp['forcing'])==168,'request inventory')
        for request,forcing in zip(r['requests'],inp['forcing'],strict=True):
            require(request['trace'] is False and request['forcing']['terminal_packet'] is False,'unexpected baseline source/trace')
            combined={**request['boundary'],**{k:v for k,v in request['forcing'].items() if k!='terminal_packet'}}
            combined.update({k:request[k] for k in ('interval_id','start_s','duration_s','provider_id','area_id')})
            require(combined==forcing,'request mismatch')
        reports.append({'case_id':case_id,'status':'PASS','requests':168,'candidate_input_sha256':sha(P/case['path']),'descriptor_sha256':sha(raw)})
    result={'status':'PASS','scope':'exact baseline/candidate conserved initial-state, constitutive parameter and168request equivalence; no simulation','baseline_binary_sha256':sha(binary),'baseline_protocol_sha256':sha(P/'inputs/baseline-protocol.json'),'cases':reports}
    (P/'artifacts/baseline-input-equivalence.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
if __name__=='__main__':main()
