"""Execute a fresh immutable-binary mechanical control and retain actual evidence."""
import argparse,hashlib,json,pathlib,shutil,subprocess,time
ap=argparse.ArgumentParser();ap.add_argument('--binary',type=pathlib.Path,required=True);ap.add_argument('--inputs',type=pathlib.Path,required=True);ap.add_argument('--out',type=pathlib.Path,required=True);a=ap.parse_args()
b=a.binary.resolve();out=a.out.resolve();shutil.copytree(a.inputs,out)
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
cmd=[str(b),'--run-dir',str(out),'--run-file','case.run','--output-dir',str(out/'output'),'--policy','compat']
sources={str(pathlib.Path(__file__).resolve()):sha(pathlib.Path(__file__)),str(b):sha(b)}
(out/'execution-inputs.json').write_text(json.dumps({'argv':cmd,'sources':sources,'inputs':{p.name:sha(p) for p in out.iterdir() if p.is_file()},'scope':'mechanical control; concurrent validation runtime is not a deployment benchmark'},indent=2)+'\n')
t=time.monotonic()
with (out/'stdout.log').open('wb') as o,(out/'stderr.log').open('wb') as e:r=subprocess.run(cmd,stdout=o,stderr=e)
assert all(sha(pathlib.Path(p))==v for p,v in sources.items())
(out/'execution-result.json').write_text(json.dumps({'exit':r.returncode,'wall_s':time.monotonic()-t},indent=2)+'\n');print('control exit',r.returncode);raise SystemExit(r.returncode)
