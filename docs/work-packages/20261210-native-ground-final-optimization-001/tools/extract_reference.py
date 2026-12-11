"""Extract immutable prior hourly references; no solver execution or retuning."""
import gzip,hashlib,json,re
from pathlib import Path
P=Path(__file__).resolve().parents[1]
OLD=P.parent/'20261208-native-coupled-consumer-admission-001'
RAW=OLD/'artifacts/v2-correctness.jsonl.gz'
def sha(path):
    h=hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda:f.read(4*1024*1024),b''):h.update(block)
    return h.hexdigest()
def main():
    summary_path=OLD/'artifacts/v2-independent-reconstruction-recovered.json'
    summary=json.loads(summary_path.read_text())
    assert summary['status']=='PASS'
    raw_hash=sha(RAW)
    assert raw_hash==summary['raw_sha256'],'historical raw identity drift'
    protocol=OLD/'inputs/protocol.json'
    assert sha(protocol)==summary['protocol_sha256'],'historical input drift'
    output=P/'artifacts/inherited-hourly-reference.jsonl'
    assert not output.exists(),'refuse overwrite'
    counts={};steps=0
    with gzip.open(RAW,'rb') as source,output.open('wb') as target:
        for line in source:
            if b'"record_kind":"step"' in line:
                steps+=1
                if b'"event_keys":[]' in line:continue
            row=json.loads(line)
            key=(row['case_id'],row['profile_id'])
            if row['record_kind']=='interval_end':counts[key]=counts.get(key,0)+1
            target.write(line)
    assert len(counts)==20 and set(counts.values())=={168},counts
    assert steps==summary['accepted_fine_steps'],(steps,summary['accepted_fine_steps'])
    result={'status':'PASS','source':str(RAW),'raw_sha256':raw_hash,
       'protocol_sha256':sha(protocol),'independent_reconstruction_sha256':sha(summary_path),
       'extracted_sha256':sha(output),'cells':20,'hourly_records':3360,
       'observed_step_records':steps,'scope':'existing independently reconstructed Euler trajectories; reused, not rerun'}
    (P/'artifacts/inherited-reference-custody.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result))
if __name__=='__main__':main()
