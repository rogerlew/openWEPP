"""Audit support arithmetic in a retained schema2 cell; no physics verdict."""
import argparse,gzip,json,math,re
from pathlib import Path
parser=argparse.ArgumentParser();parser.add_argument('--raw',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
kind_re=re.compile(br'"record_kind":"([^"]+)"');dt_re=re.compile(br'"dt_s":([^,}]+)');rows=[];steps=[];naive=0.;start=None;cell=None
with gzip.open(args.raw,'rb') as source:
 for line in source:
  kind=kind_re.search(line).group(1)
  if kind==b'cell_start':cell=json.loads(line)
  elif kind==b'interval_start':start=json.loads(line);steps=[];naive=0.
  elif kind==b'step':
   dt=float(dt_re.search(line).group(1));steps.append(dt);naive+=dt
  elif kind==b'interval_end':
   duration=start['duration_s'];stable=math.fsum(steps);n=len(steps);u=2**-53;gamma=n*u/(1-n*u)
   rows.append(dict(case_id=cell['case_id'],profile_id=cell['profile_id'],interval_id=start['interval_id'],steps=n,duration_s=duration,naive_sum_s=naive,fsum_s=stable,naive_error_s=naive-duration,fsum_error_s=stable-duration,existing_checker_limit_s=max(1e-9,64*math.ulp(duration)),positive_sum_forward_error_bound_s=gamma*sum(abs(x) for x in steps)))
args.output.write_text(json.dumps(dict(raw=str(args.raw),intervals=rows),indent=2)+'\n')
print('intervals',len(rows));print('naive violations',[r for r in rows if abs(r['naive_error_s'])>r['existing_checker_limit_s']]);print('fsum violations',[r for r in rows if abs(r['fsum_error_s'])>r['existing_checker_limit_s']])
