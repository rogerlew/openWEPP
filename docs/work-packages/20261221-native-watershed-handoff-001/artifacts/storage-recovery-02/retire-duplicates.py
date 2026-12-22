from pathlib import Path
import os,stat,json,hashlib,fcntl
out=Path('/home/roger/.cache/openwepp/native-watershed-20261221-recovery-02');mp=out/'duplicate-test-binaries-manifest.json';m=json.loads(mp.read_text());root=Path(m['root']);selected={r['path']:r for r in m['selected']}
def digest(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(4*1024*1024),b''):h.update(b)
 return h.hexdigest()
def syncwrite(p,value):
 with p.open('x') as f:json.dump(value,f,indent=2);f.write('\n');f.flush();os.fsync(f.fileno())
def free():return {p:os.statvfs(p).f_bavail*os.statvfs(p).f_frsize for p in ['/workdir','/tmp','/home/roger']}
def users():
 hits=[]
 for proc in Path('/proc').iterdir():
  if not proc.name.isdigit() or int(proc.name)==os.getpid():continue
  try:
   exe=os.readlink(proc/'exe');cwd=os.readlink(proc/'cwd')
   if Path(exe).name.startswith(('cargo','rustc','openwepp','open_wepp')) or exe in selected or cwd==str(root) or cwd.startswith(str(root)+'/'):hits.append({'pid':proc.name,'exe':exe,'cwd':cwd})
   for fd in (proc/'fd').iterdir():
    try:target=os.readlink(fd)
    except FileNotFoundError:continue
    if target in selected:hits.append({'pid':proc.name,'fd':str(fd),'selected':target})
  except FileNotFoundError:continue
  except PermissionError:raise RuntimeError('Ambiguous process '+proc.name)
 return hits
def protected():
 rows={}
 for base,dirs,files in os.walk(root,followlinks=False):
  for name in files:
   p=Path(base)/name
   if str(p) in selected:continue
   s=p.lstat();rows[str(p)]={'device':s.st_dev,'inode':s.st_ino,'mode':s.st_mode,'nlink':s.st_nlink,'size':s.st_size,'mtime_ns':s.st_mtime_ns,'sha256':digest(p) if stat.S_ISREG(s.st_mode) else None,'link':os.readlink(p) if p.is_symlink() else None}
 return rows
with Path('/workdir/.cache/openwepp/locks/host-heavy.lock').open('a+') as lock:
 fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
 target_lock=Path('/workdir/.cache/openwepp/locks/nwh-hold-qualification-02.lock').open('r')
 fcntl.flock(target_lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
 pid,start=target_lock.read().split()
 proc=Path('/proc')/pid/'stat'
 assert not proc.exists() or proc.read_text().rsplit(')',1)[1].split()[19]!=start
 assert not users(),users()
 for p in [root,*root.parents]:assert not p.is_symlink()
 canonical=Path(m['canonical_live_copy']);proof=json.loads((out/'restore-proof.json').read_text());restored=Path(proof['destination'])
 assert digest(canonical)==m['canonical_sha256']==digest(restored)
 assert restored.stat().st_mode==proof['mode'] and restored.stat().st_mtime_ns==proof['mtime_ns']
 before=protected();syncwrite(out/'protected.before.json',before);syncwrite(out/'cleanup-before.json',{'free_bytes':free(),'manifest_sha256':digest(mp),'live_users':users(),'process_scope':'all readable processes with privileged proc inspection; host-heavy lock held'})
 journal=(out/'deletion-journal.jsonl').open('x')
 for path,r in selected.items():
  p=Path(path);s=p.lstat()
  for ancestor in p.parents:
   assert not ancestor.is_symlink()
   if ancestor==root:break
  observed={'device':s.st_dev,'inode':s.st_ino,'uid':s.st_uid,'gid':s.st_gid,'mode':s.st_mode,'nlink':s.st_nlink,'size':s.st_size,'mtime_ns':s.st_mtime_ns}
  assert all(observed[k]==r[k] for k in observed),path
  assert stat.S_ISREG(s.st_mode) and s.st_nlink==1 and s.st_blocks*512==r["allocated"] and digest(p)==r['sha256']==m['canonical_sha256']
  assert not users()
  journal.write(json.dumps({'action':'verified-retirement-intent','path':path,'identity':observed,'sha256':r['sha256']})+'\n');journal.flush();os.fsync(journal.fileno())
  p.unlink();d=os.open(p.parent,os.O_RDONLY|os.O_DIRECTORY);os.fsync(d);os.close(d)
  journal.write(json.dumps({'action':'retired','path':path})+'\n');journal.flush();os.fsync(journal.fileno())
 journal.close();after=protected();syncwrite(out/'protected.after.json',after);assert before==after
 syncwrite(out/'cleanup-after.json',{'free_bytes':free(),'retired':len(selected),'protected_unchanged':before==after,'canonical_sha256':digest(canonical)})
 print(json.dumps({'retired':len(selected),'protected_unchanged':True,'free_bytes':free()}))
