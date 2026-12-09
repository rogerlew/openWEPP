"""Run the one frozen primitive benchmark, preserving stdout/stderr and identity."""
import json
import subprocess
from pathlib import Path
from freeze_proof import P,ROOT,inventory,sha


def main():
    freeze=P/'inputs/freeze.json'
    data=json.loads(freeze.read_text())
    binary=ROOT/data['binary']
    if inventory(binary)!=data['files']:raise ValueError('pre-run frozen identity drift')
    raw=P/'artifacts/cost-raw.jsonl'
    err=P/'artifacts/cost-stderr.log'
    receipt=P/'artifacts/cost-run.json'
    if any(path.exists() for path in (raw,err,receipt)):raise ValueError('refuse to overwrite evidence')
    argv=[str(binary),'benchmark','--input',str(P/'inputs/timing.json'),'--protocol',str(P/'inputs/cost-protocol.json')]
    with raw.open('wb') as out,err.open('wb') as error:
        result=subprocess.run(argv,stdout=out,stderr=error,check=False)
    post=inventory(binary)==data['files']
    record={'argv':argv,'exit':result.returncode,'freeze_sha256':sha(freeze),'raw_sha256':sha(raw),
            'stderr_sha256':sha(err),'postrun_identity_unchanged':post}
    receipt.write_text(json.dumps(record,indent=2)+'\n')
    print(json.dumps(record))
    if result.returncode or not post:raise ValueError('benchmark failed; raw evidence retained')


if __name__=='__main__':main()
