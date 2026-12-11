"""Focused native crossings: actual driver, independent refs, closure and work."""
import argparse,copy,json,math,subprocess
from pathlib import Path
from audit_stages import R,audit as stage_audit
from audit_controller import audit as controller_audit
from freeze import P,sha
from metrics import require
from audit_events import audit as event_audit

def values(owners,melt,freeze,receipts):
    result={}
    for i,owner in enumerate(owners):
        for key in ('temperature_k','liquid_kg_m2','ice_kg_m2'):
            result[f'{i}.{key}']=(owner[key],.1)
        for key,v in (('melt',melt[i]),('freeze',freeze[i]),('signed_phase',melt[i]-freeze[i])):
            result[f'{i}.{key}']=(v,1.)
    for phase in ('liquid','ice'):
        for direction in ('in','out'):
            result[f'{phase}_{direction}']=(receipts[f'ledger.{phase}_{direction}'],1.)
        result['signed_'+phase]=(receipts[f'ledger.{phase}_in']-receipts[f'ledger.{phase}_out'],1.)
    require(len(result)==30,'focused observable inventory')
    return result

def validate_references(protocol,refs,receipt):
    require(receipt['status']=='PASS' and receipt['source_sha256']==sha(Path(R.__file__)),'independent reference source drift')
    require(receipt['physics_identities']==R.physics.IDENTITIES,'independent physics inventory')
    for name,identity in receipt['physics_identities'].items():
        require(sha(P.parents[2]/name)==identity,'independent physics drift '+name)
    widths=protocol['reference_widths_s']
    require(widths==[.2,.1,.05],'prospective refinement widths')
    expected={(row['support']['case_id'],width) for row in protocol['cases'] for width in widths}
    require(len(expected)==6 and len(refs)==6,'complete focused reference inventory')
    require({(r['case_id'],r['width_s']) for r in refs}==expected,'unique reference case/width pairs')
    cases={row['support']['case_id']:row for row in protocol['cases']}
    for r in refs:
        row=cases[r['case_id']];c=row['support'];duration=c['target_s']-c['start_s'];steps=math.ceil(duration/r['width_s'])
        require(r['source_kind']=='independent_reference' and r['closure']['status']=='PASS','reference class/closure')
        require(r['start_s']==c['start_s'] and r['target_s']==c['target_s'] and r['steps']==steps and r['actual_width_s']==duration/steps,'reference chronology/refinement')
        require(r['start_y']==R.initial(c,R.parameters(c)),'reference initial state')
        margin=r['observed_margins']['soil_tf.0']
        require(margin['min']<0<margin['max'] and row['direction']*(r['end_z'][2]-273.15)>0,'sampled reference crossing/direction')

def assess(inp,out,row,refs):
    require(out['status']=='SUCCESS' and out['completed_s']==60.,'complete focused trajectory')
    require(out['case_id']==inp['case_id'] and len(out['hourly'])==1,'focused lineage')
    state=out['final_state'];receipt=out['hourly'][0]['receipt']
    require(row['direction']*(state['soil'][0]['temperature_k']-273.15)>0,'outgoing native crossing')
    require(out['work']['event_brackets']>0,'missing event localization work')
    journal=[e for m in out['accepted_supports'] for e in m['events']]
    require(any(e['key']=={'owner':{'SoilLayer':0},'boundary':'SoilFreezing'} and e['direction']==row['direction'] for e in journal),'missing committed native Tf occurrence')
    a=values([state['litter'],*state['soil']],receipt['gross_melt_kg_m2'],receipt['gross_freeze_kg_m2'],dict(zip(out['receipt_names'],receipt['integrals'],strict=True)))
    rr=[values([r['projected']['litter'],*r['projected']['soil']],r['melt'],r['freeze'],r['receipts']) for r in refs]
    finest=min(range(len(refs)),key=lambda i:refs[i]['width_s']);comparisons={}
    for key,(actual,budget) in a.items():
        reference=[v[key][0] for v in rr];spread=max(reference)-min(reference);error=abs(actual-reference[finest])
        comparisons[key]={'error':error,'spread':spread,'budget':budget,'pass':spread<=.2*budget and error+spread<=budget}
    require(all(v['pass'] for v in comparisons.values()),'focused independent error/spread bounds')
    return {'status':'PASS','comparison':comparisons,'stage_audit':stage_audit(inp,out),'controller_audit':controller_audit(inp,out),'event_audit':event_audit(out),'work':out['work']}

def main():
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=Path);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    binary=args.binary.resolve();dest=args.output;dest.mkdir(exist_ok=False)
    protocol_path=P/'inputs/focused-crossings.json';raw=P/'artifacts/focused-crossing-reference.jsonl'
    reference_receipt=json.loads((P/'artifacts/focused-crossing-reference.json').read_text())
    require(reference_receipt['input_sha256']==sha(protocol_path) and reference_receipt['raw_sha256']==sha(raw),'reference identity drift')
    protocol=json.loads(protocol_path.read_text());refs=[json.loads(line) for line in raw.read_text().splitlines()]
    validate_references(protocol,refs,reference_receipt)
    sources=[binary,protocol_path,raw,Path(R.__file__),*[P.parents[2]/name for name in reference_receipt['physics_identities']],*sorted((P/'prototype').rglob('*.rs')),*sorted((P/'prototype').rglob('Cargo.*')),*sorted((P/'tools').glob('*.py'))]
    identities={str(p.resolve()):sha(p) for p in sources};results={}
    (dest/'source-identities.json').write_text(json.dumps(identities,indent=2)+'\n')
    for row in protocol['cases']:
        c=row['support'];inp={k:copy.deepcopy(c[k]) for k in ('case_id','geometry','z0')};inp.update(forcing=[c['forcing']],trace=True)
        path=dest/(c['case_id']+'-input.json');path.write_text(json.dumps(inp)+'\n')
        proc=subprocess.run([str(binary),'trajectory-eval','--input',str(path)],capture_output=True,text=True)
        (dest/(c['case_id']+'.json')).write_text(proc.stdout);(dest/(c['case_id']+'.stderr')).write_text(proc.stderr)
        try:
            require(proc.returncode==0,'candidate command failure')
            out=json.loads(proc.stdout)
            result=assess(inp,out,row,[r for r in refs if r['case_id']==c['case_id']])
        except (ValueError,KeyError,TypeError,IndexError) as error:
            result={'status':'FAIL','reason':str(error),'exit':proc.returncode,'raw_output_retained':True}
        results[c['case_id']]=result
    require(all(sha(Path(p))==identity for p,identity in identities.items()),'focused source drift')
    report={'status':'PASS' if all(r['status']=='PASS' for r in results.values()) else 'FAIL','cases':results,'scope':'native development crossings; not full-day qualification'}
    (dest/'summary.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
