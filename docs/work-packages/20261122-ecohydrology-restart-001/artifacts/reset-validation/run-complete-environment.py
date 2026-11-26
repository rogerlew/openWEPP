import json, subprocess, time
from pathlib import Path
root=Path(__file__).resolve().parents[5]
out=Path(__file__).resolve().parent
commands=[("hphys0298-corrected",["cargo","nextest","run","--test","hphys0298_paired_lineage_partition_contract","--profile","full","--locked"]),("full-correctness-complete-environment",["cargo","nextest","run","--workspace","--profile","full","--no-fail-fast","--locked"])]
rows=[]
for name,argv in commands:
 print("START",name,flush=True);start=time.time()
 with (out/(name+".log")).open("w") as log:
  r=subprocess.run(argv,cwd=root,stdout=log,stderr=subprocess.STDOUT)
 rows.append({"name":name,"argv":argv,"exit":r.returncode,"elapsed_seconds":time.time()-start})
 (out/"complete-environment-results.json").write_text(json.dumps(rows,indent=2)+"\n")
 print("END",name,r.returncode,round(rows[-1]["elapsed_seconds"],3),flush=True)
 if r.returncode:raise SystemExit(r.returncode)
