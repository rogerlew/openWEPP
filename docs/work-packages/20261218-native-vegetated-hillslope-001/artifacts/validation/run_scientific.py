#!/usr/bin/env python3
"""One comparison pair; no retries, tuning or acceptance declaration."""
import argparse, hashlib, json, shutil, subprocess
from datetime import datetime, timezone
from pathlib import Path
ROOT = Path(__file__).resolve().parents[5]
PKG = Path(__file__).resolve().parents[2]
BASE = '44f07f194e4905eba2d18ee423701b548e5ce2ac'
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
def diff():
    return subprocess.check_output(['git','diff','--binary',BASE,'--','.',':!docs/work-packages/20261218-native-vegetated-hillslope-001/package.md'],cwd=ROOT)
def main():
    ap=argparse.ArgumentParser(); ap.add_argument('binary',type=Path); ap.add_argument('candidate_directory',type=Path); args=ap.parse_args()
    untracked=subprocess.check_output(['git','ls-files','--others','--exclude-standard','--','crates','tests','docs/work-packages/20261218-native-vegetated-hillslope-001/inputs','docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/*golden.json','docs/work-packages/20261218-native-vegetated-hillslope-001/runs/native-full-v5-r1/limited/native-days/2026121801/lane-000/day-1.json'],cwd=ROOT)
    if untracked.strip(): raise SystemExit('Stage intended new build inputs before source capture')
    out=args.candidate_directory.resolve(); out.mkdir(parents=True,exist_ok=False)
    before=diff(); (out/'source.before.diff').write_bytes(before)
    binary=out/'openwepp-cli-hill'; shutil.copy2(args.binary,binary)
    record=dict(base=BASE,head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),binary_sha256=sha(binary),source_diff_sha256=hashlib.sha256(before).hexdigest(),binary_custody='Local recovery copy; do not stage executable for Git',status='Execution only; independent acceptance pending',arms={})
    failed=False
    for arm in ('limited','sufficient'):
        run=out/arm; run.mkdir(); hashes={}
        for name in ('case.run','input.json'):
            shutil.copy2(PKG/'inputs'/arm/name,run/name); hashes[name]=sha(run/name)
        cmd=['/usr/bin/time','-v','-o',str(run/'time.txt'),str(binary),'--run-dir',str(run),'--run-file','case.run','--output-dir',str(run/'output'),'--policy','compat']
        (run/'command.json').write_text(json.dumps(cmd,indent=2)+'\n'); start=datetime.now(timezone.utc).isoformat()
        with (run/'stdout.log').open('wb') as stdout,(run/'stderr.log').open('wb') as stderr:
            result=subprocess.run(cmd,cwd=ROOT,stdout=stdout,stderr=stderr)
        (run/'exit').write_text(str(result.returncode)+'\n')
        record['arms'][arm]=dict(inputs=hashes,exit=result.returncode,start_utc=start,end_utc=datetime.now(timezone.utc).isoformat())
        if result.returncode: failed=True; break
    after=diff(); (out/'source.after.diff').write_bytes(after)
    record['source_unchanged']=before==after; record['retained_binary_unchanged']=sha(binary)==record['binary_sha256']
    (out/'execution.json').write_text(json.dumps(record,indent=2)+'\n'); print(json.dumps(record,indent=2))
    raise SystemExit(1 if failed or not record['source_unchanged'] or not record['retained_binary_unchanged'] else 0)
if __name__=='__main__': main()
