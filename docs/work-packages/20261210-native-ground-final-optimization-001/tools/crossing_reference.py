"""Independent RK4 refinement evidence for prospectively fixed crossing controls."""
import json
from pathlib import Path
from audit_stages import R
from freeze import P,sha
from metrics import require

def main():
    path=P/'inputs/focused-crossings.json';identity=sha(path)
    protocol=json.loads(path.read_text());raw=P/'artifacts/focused-crossing-reference.jsonl'
    require(not raw.exists(),'refuse overwrite independent crossing reference')
    summaries=[]
    with raw.open('x') as stream:
        for row in protocol['cases']:
            case=row['support'];results=[]
            for width in protocol['reference_widths_s']:
                result=R.reference(case,width)
                stream.write(json.dumps(result,allow_nan=False)+'\n');stream.flush()
                require(result['closure']['status']=='PASS','independent reference closure')
                margin=result['observed_margins']['soil_tf.0']
                require(margin['min']<0<margin['max'],'reference did not cross Tf')
                require(row['direction']*(result['end_z'][2]-R.G.TF_K)>0,'reference outgoing direction')
                results.append(result)
                print(case['case_id'],width,result['steps'],flush=True)
            summaries.append({'case_id':case['case_id'],'status':'PASS','reference_widths_s':protocol['reference_widths_s'],'end_temperature_K':[r['end_z'][2] for r in results]})
    require(sha(path)==identity,'crossing input drift')
    report={'status':'PASS','scope':'independent reference closure and sampled crossing; no candidate execution or certified event topology',
            'input_sha256':identity,'raw_sha256':sha(raw),'source_sha256':sha(Path(R.__file__)),
            'physics_identities':R.physics.IDENTITIES,'cases':summaries}
    (P/'artifacts/focused-crossing-reference.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report))
if __name__=='__main__':main()
