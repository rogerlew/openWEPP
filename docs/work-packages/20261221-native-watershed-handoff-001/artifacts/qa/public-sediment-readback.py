#!/usr/bin/env python3
"""QA aggregate outlet-sediment readback (loss_pw0.chn tonne vs receipt kg)."""
import argparse, hashlib, json
from pathlib import Path
import pyarrow.parquet as pq

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser(); p.add_argument('--receipt',type=Path,required=True); p.add_argument('--loss-chn',type=Path,required=True); p.add_argument('--out',type=Path,required=True); a=p.parse_args()
 r=json.loads(a.receipt.read_text()); kg=sum(sum(d['class_egress_kg']) for d in r['days'])
 rows=pq.read_table(a.loss_chn).to_pylist(); tonnes=sum(x['Sediment Yield'] or 0.0 for x in rows if x['Type']=='watershed')
 if abs(kg/1000.0-tonnes)>1e-12: raise ValueError('aggregate outlet sediment mismatch')
 a.out.write_text(json.dumps({'audit':'public-sediment-readback-v1','status':'PASS','receipt_sha256':sha(a.receipt),'loss_chn_sha256':sha(a.loss_chn),'receipt_egress_kg':kg,'public_sediment_yield_tonne':tonnes,'conversion':'writers.rs:2241 kg/1000; schema writers.rs:1927/1957 tonne','limitation':'loss_pw0.chn has no day columns; aggregate only, no row-order chronology claim'},indent=2)+'\n')
if __name__=='__main__': main()
