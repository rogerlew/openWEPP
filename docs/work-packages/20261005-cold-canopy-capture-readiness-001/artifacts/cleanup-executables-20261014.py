#!/usr/bin/env python3
"""Manifest-bound cold archive, restore, and root-owned retirement helper."""
import argparse, fcntl, hashlib, json, os, re, stat, subprocess
from pathlib import Path

ROOTS=('/workdir/.cache/openwepp/targets/openWEPP-295c6e060aa9/debug/deps','/workdir/.cache/openwepp/targets/openWEPP-295c6e060aa9/debug/examples','/workdir/openWEPP/target/debug/deps','/home/roger/.cache/openwepp/targets/openWEPP-295c6e060aa9/debug/deps')
LOCKS=('/workdir/.cache/openwepp/locks','/home/roger/.cache/openwepp/locks')
HEX=re.compile(r'.*-[0-9a-f]{16}$')
def sha(p):
 h=hashlib.sha256(); n=0
 with open(p,'rb') as f:
  for b in iter(lambda:f.read(1048576),b''): h.update(b); n+=len(b)
 return h.hexdigest(),n
def sig(p):
 s=os.lstat(p); return {'path':str(p),'device':s.st_dev,'inode':s.st_ino,'mode':stat.S_IMODE(s.st_mode),'mtime_ns':s.st_mtime_ns,'size':s.st_size,'nlink':s.st_nlink,'type':stat.S_IFMT(s.st_mode)}
def guarded(p, root=True):
 p=Path(p); r=p.resolve(strict=True)
 if str(p)!=str(r) or not stat.S_ISREG(os.lstat(p).st_mode): raise RuntimeError(('symlink/nonregular',str(p)))
 if root and not any(str(p).startswith(x+'/') for x in ROOTS): raise RuntimeError(('outside-root',str(p)))
 return p
def match(p,w):
 g=sig(p)
 if any(g[k]!=w[k] for k in ('device','inode','mode','mtime_ns','size','nlink')): raise RuntimeError(('stat-drift',str(p)))
def idle():
 bad=[]
 for q in Path('/proc').iterdir():
  if not q.name.isdigit() or int(q.name)==os.getpid(): continue
  try:
   n=(q/'comm').read_text().strip()
   if n in {'cargo','rustc','cargo-nextest','nextest','rust-analyzer'} or n.startswith('openwepp'): bad.append((q.name,n))
   for x in list((q/'fd').iterdir())+[q/'cwd',q/'exe']:
    try: d=os.readlink(x)
    except OSError: continue
    if any(d==r or d.startswith(r+'/') for r in ROOTS): bad.append((q.name,d))
  except OSError: pass
 if bad: raise RuntimeError(('active-users',bad))
def locks():
 held=[]
 for d in LOCKS:
  if not Path(d).is_dir(): continue
  for p in Path(d).glob('*.lock'):
   f=p.open('r+'); fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB); held.append(f); b=f.read().split()
   if len(b)==2 and all(x.isdigit() for x in b):
    s=Path('/proc')/b[0]/'stat'
    if s.exists() and s.read_text().rsplit(')',1)[1].split()[19]==b[1]: raise RuntimeError(('live-owner',str(p),b))
 return held
def fsyncdir(d):
 fd=os.open(d,os.O_RDONLY|os.O_DIRECTORY); os.fsync(fd); os.close(fd)
def entries(plan, want, offset=0, limit=None):
 raw=plan.read_bytes()
 if hashlib.sha256(raw).hexdigest()!=want: raise RuntimeError('input-plan SHA256 mismatch')
 out=[]
 rows=json.loads(raw)['candidates']; selected=rows[offset:offset+limit] if limit is not None else rows
 for row in selected:
  m=row['stat']; p=guarded(m['path']); match(p,m)
  if p.suffix or not HEX.fullmatch(p.name) or open(p,'rb').read(4)!=b'\x7fELF': raise RuntimeError(('not-extensionless-cargo-elf',str(p)))
  out.append((p,m))
 return out,hashlib.sha256(raw).hexdigest()
def archive(es,dest,offset,limit,plan_sha):
 if dest.exists(): raise RuntimeError(('archive-exists',str(dest)))
 batch=es
 if not batch: raise RuntimeError('empty archive batch')
 if sum(m['size'] for _,m in batch)>20_000_000_000: raise RuntimeError('raw batch exceeds 20GB')
 # Admission uses a conservative incompressible bound; a batch never relies on
 # the observed zstd ratio to preserve the 125 GB safety floor.
 worst=int(sum(m['size'] for _,m in batch)*1.01)+1048576*len(batch)
 v=os.statvfs(dest.parent); available=v.f_bavail*v.f_frsize
 if available < 125000000000+worst: raise RuntimeError(('batch-capacity-admission-failed',available,worst))
 parent=dest.parent
 if not parent.is_dir() or parent.resolve(strict=True)!=parent: raise RuntimeError(('archive-symlink-or-missing-parent',str(parent)))
 dest.mkdir(); fsyncdir(parent)
 with (dest/'journal.jsonl').open('x') as j:
  j.write(json.dumps({'kind':'header','plan_sha256':plan_sha,'offset':offset,'count':len(batch)})+'\n'); j.flush(); os.fsync(j.fileno())
  member_hash=hashlib.sha256()
  for i,(p,m) in enumerate(batch,1):
   idle(); match(p,m)
   v=os.statvfs(dest); free=v.f_bavail*v.f_frsize
   if free < 125000000000+m['size']: raise RuntimeError(('below-safe-free-floor',free,m['size']))
   raw,n=sha(p); z=dest/(hashlib.sha256(str(p).encode()).hexdigest()[:16]+'-'+p.name+'.zst')
   # Exclusive fd, not zstd -f/path replacement.
   with os.fdopen(os.open(z,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'wb') as f:
    subprocess.run(['zstd','-q','-3','-T2','-c',str(p)],stdout=f,check=True); f.flush(); os.fsync(f.fileno())
   fsyncdir(dest); packed,pn=sha(z)
   zproc=subprocess.Popen(['zstd','-q','-d','-c',str(z)],stdout=subprocess.PIPE); h=hashlib.sha256(); dn=0
   for b in iter(lambda:zproc.stdout.read(1048576),b''): h.update(b); dn+=len(b)
   if zproc.wait()!=0 or (h.hexdigest(),dn)!=(raw,n): raise RuntimeError(('decompression-proof-failed',str(p)))
   match(p,m)
   row={'kind':'member','plan_index':offset+i-1,'original':m,'raw_sha256':raw,'raw_size':n,'archive':str(z),'compressed_sha256':packed,'compressed_size':pn,'decompressed_sha256':h.hexdigest(),'decompressed_size':dn,'restore':{'mode':m['mode'],'mtime_ns':m['mtime_ns'],'no_overwrite':True},'retired':False}
   encoded=json.dumps(row,sort_keys=True); member_hash.update((encoded+'\n').encode()); j.write(encoded+'\n'); j.flush(); os.fsync(j.fileno())
   if i%100==0 or i==len(batch): print(json.dumps({'archive_progress':i,'of':len(batch),'offset':offset}),flush=True)
  complete={'kind':'complete','count':len(batch),'member_sha256':member_hash.hexdigest()}; j.write(json.dumps(complete,sort_keys=True)+'\n'); j.flush(); os.fsync(j.fileno())
 fsyncdir(dest)
def proof(row):
 z=guarded(row['archive'],False)
 if sig(z)['size']!=row['compressed_size'] or sha(z)[0]!=row['compressed_sha256']: raise RuntimeError('archive-hash-size-mismatch')
 p=subprocess.Popen(['zstd','-q','-d','-c',str(z)],stdout=subprocess.PIPE); h=hashlib.sha256(); n=0
 for b in iter(lambda:p.stdout.read(1048576),b''): h.update(b); n+=len(b)
 if p.wait()!=0 or (h.hexdigest(),n)!=(row['decompressed_sha256'],row['decompressed_size']) or (row['raw_sha256'],row['raw_size'])!=(row['decompressed_sha256'],row['decompressed_size']): raise RuntimeError('archive-decompression-proof-mismatch')
 expected=Path(row['archive']).parent/(hashlib.sha256(row['original']['path'].encode()).hexdigest()[:16]+'-'+Path(row['original']['path']).name+'.zst')
 if Path(row['archive'])!=expected: raise RuntimeError('archive filename binding mismatch')
def restore(row,to):
 to=Path(to)
 if to.exists() or to.is_symlink(): raise RuntimeError(('restore-overwrite',str(to)))
 if not to.parent.is_dir() or to.parent.resolve(strict=True)!=to.parent: raise RuntimeError(('restore-symlink-or-missing-parent',str(to.parent)))
 z=guarded(row['archive'],False)
 proof(row)
 tmp=to.parent/('.'+to.name+'.partial')
 if tmp.exists(): raise RuntimeError(('restore-temp-exists',str(tmp)))
 with tmp.open('xb') as f: subprocess.run(['zstd','-q','-d','-c',str(z)],stdout=f,check=True); f.flush(); os.fsync(f.fileno())
 if sha(tmp)!=(row['raw_sha256'],row['raw_size']): raise RuntimeError('restore-hash-mismatch')
 os.chmod(tmp,row['restore']['mode']); os.utime(tmp,ns=(row['original']['mtime_ns'],row['restore']['mtime_ns']))
 with tmp.open('rb') as f: os.fsync(f.fileno())
 os.link(tmp,to); os.unlink(tmp); fsyncdir(to.parent)
 if sha(to)!=(row['raw_sha256'],row['raw_size']) or sig(to)['mode']!=row['restore']['mode'] or sig(to)['mtime_ns']!=row['restore']['mtime_ns']: raise RuntimeError('restore-final-proof-failed')
 fsyncdir(to.parent)
def retire(rows):
 receipt=Path(rows[0]['archive']).parent/'retirement.jsonl'
 if receipt.exists(): raise RuntimeError(('retirement-journal-exists',str(receipt)))
 stream=receipt.open('x')
 for i,r in enumerate(rows,1):
  p=guarded(r['original']['path']); match(p,r['original'])
  if sha(p)!=(r['raw_sha256'],r['raw_size']): raise RuntimeError(('retirement-raw-proof-failed',str(p)))
  proof(r); stream.write(json.dumps({'kind':'verified','original':r['original']},sort_keys=True)+'\n'); stream.flush(); os.fsync(stream.fileno()); idle(); os.unlink(p); fsyncdir(p.parent); stream.write(json.dumps({'kind':'retired','original':r['original']},sort_keys=True)+'\n'); stream.flush(); os.fsync(stream.fileno())
  if i%100==0 or i==len(rows): print(json.dumps({'retire_progress':i,'of':len(rows)}),flush=True)
 stream.close(); fsyncdir(receipt.parent)
def journal_rows(journal,plan,want):
 raw=plan.read_bytes()
 if hashlib.sha256(raw).hexdigest()!=want: raise RuntimeError('input-plan SHA256 mismatch')
 allowed={x['stat']['path']:x['stat'] for x in json.loads(raw)['candidates']}
 lines=[json.loads(q) for q in journal.read_text().splitlines() if q]
 if len(lines)<2 or lines[0].get('kind')!='header' or lines[0].get('plan_sha256')!=want or lines[-1].get('kind')!='complete': raise RuntimeError('journal plan/complete binding mismatch')
 header,complete=lines[0],lines[-1]; rows=lines[1:-1]; offset,count=header.get('offset'),header.get('count')
 if not isinstance(offset,int) or not isinstance(count,int) or offset<0 or count<=0: raise RuntimeError('invalid journal offset/count')
 planned=json.loads(raw)['candidates'][offset:offset+count]
 if len(rows)!=count or len(planned)!=count or complete.get('count')!=count: raise RuntimeError('journal count mismatch')
 h=hashlib.sha256()
 for i,r in enumerate(rows):
  encoded=json.dumps(r,sort_keys=True); h.update((encoded+'\n').encode())
  arc=Path(r.get('archive','')); expected=journal.parent/(hashlib.sha256(r['original']['path'].encode()).hexdigest()[:16]+'-'+Path(r['original']['path']).name+'.zst')
  restore_meta=r.get('restore',{})
  if r.get('kind')!='member' or r.get('plan_index')!=offset+i or planned[i]['stat']!=r['original'] or allowed.get(r['original']['path'])!=r['original'] or arc!=expected or restore_meta.get('mode')!=r['original']['mode'] or restore_meta.get('mtime_ns')!=r['original']['mtime_ns'] or restore_meta.get('no_overwrite') is not True: raise RuntimeError('journal entry outside exact pinned slice')
 if h.hexdigest()!=complete.get('member_sha256'): raise RuntimeError('journal member digest mismatch')
 return rows
def main():
 a=argparse.ArgumentParser(); a.add_argument('--input-plan',type=Path,required=True); a.add_argument('--input-sha256',required=True); a.add_argument('--archive-dir',type=Path); a.add_argument('--archive',action='store_true'); a.add_argument('--offset',type=int,default=0); a.add_argument('--limit',type=int,default=0); a.add_argument('--restore-journal',type=Path); a.add_argument('--restore-index',type=int); a.add_argument('--restore-to',type=Path); a.add_argument('--retire-journal',type=Path); x=a.parse_args()
 if sum(bool(q) for q in (x.archive,x.restore_journal,x.retire_journal))!=1: a.error('select one mode')
 hold=locks(); idle()
 if x.archive:
  if not x.archive_dir: a.error('--archive-dir required')
  if x.offset < 0 or x.limit <= 0: a.error('--archive requires nonnegative --offset and positive --limit')
  es,plan_sha=entries(x.input_plan,x.input_sha256,x.offset,x.limit); archive(es,x.archive_dir,x.offset,x.limit,plan_sha)
 else:
  rows=journal_rows(x.restore_journal or x.retire_journal,x.input_plan,x.input_sha256)
  if x.restore_journal:
   if x.restore_index is None or not x.restore_to: a.error('restore needs index/to')
   restore(rows[x.restore_index],x.restore_to)
  else: retire(rows)
if __name__=='__main__': main()
