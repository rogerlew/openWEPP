#!/usr/bin/env python3
"""Release only three generated verification restores, retaining every archive."""
import hashlib, importlib.util, json, os, shutil, stat, subprocess, sys, tarfile
from pathlib import Path, PurePosixPath
spec=importlib.util.spec_from_file_location('retirement',Path(__file__).with_name('retire-reviewed.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
RUN=m.RUN
ROOT=RUN/'python-continuation/restore'
PLAN=RUN/'restore-release-plan.json'
JOURNAL=RUN/'restore-release-journal.jsonl'

def metadata(root):
    rows={}
    for base,dirs,files in os.walk(root,followlinks=False):
        for p in [Path(base),*[Path(base)/n for n in files],*[Path(base)/n for n in dirs if (Path(base)/n).is_symlink()]]:
            s=p.lstat()
            rows[str(p.relative_to(root))]=[s.st_dev,s.st_ino,s.st_uid,s.st_gid,s.st_mode,s.st_nlink,s.st_size,s.st_blocks,s.st_mtime_ns,os.readlink(p) if p.is_symlink() else None]
    return rows

def compare(label):
    root=ROOT/label;m.safe(root);m.require(root.is_dir(),'missing restore')
    archives=sorted((RUN/'python-continuation'/label).glob('*.tar.zst'))
    m.require(bool(archives),'missing archives')
    members=set()
    for archive in archives:
        proc=subprocess.Popen(['zstd','-dc',str(archive)],stdout=subprocess.PIPE)
        try:
            with tarfile.open(fileobj=proc.stdout,mode='r|') as stream:
                for member in stream:
                    name=PurePosixPath(member.name)
                    m.require(not name.is_absolute() and '..' not in name.parts,'unsafe archived member')
                    normalized=str(name)
                    m.require(normalized not in members,'duplicate archived member '+normalized)
                    members.add(normalized)
            while proc.stdout.read(1024*1024): pass
            m.require(proc.wait()==0,'archive listing failed')
        finally:
            proc.stdout.close()
            if proc.poll() is None: proc.terminate();proc.wait()
        subprocess.run(['tar','--compare','--xattrs','--acls','--numeric-owner','--zstd','-f',str(archive),'-C',str(root)],check=True)
    m.require(members==set(metadata(root)),'restore contains missing or unarchived entries')

def prepare():
    m.require(not PLAN.exists() and not JOURNAL.exists(),'already prepared')
    rows=[]
    with m.locks():
        ev=m.evidence()
        for label in ('main','restart','successor'):
            root=ROOT/label;m.users([root]);before=metadata(root);compare(label)
            m.require(metadata(root)==before,'restore changed during comparison')
            rows.append(dict(label=label,path=str(root),metadata=before))
        m.write_new(PLAN,dict(rows=rows,evidence=ev,operator=m.digest(Path(__file__)),helper=m.digest(Path(spec.origin))))
    print('RESTORE RELEASE PREPARED '+m.digest(PLAN),flush=True)

def execute(expected):
    m.require(m.digest(PLAN)==expected and not JOURNAL.exists(),'plan/journal mismatch')
    plan=json.loads(PLAN.read_text())
    m.require(m.digest(Path(__file__))==plan['operator'] and m.digest(Path(spec.origin))==plan['helper'],'operator drift')
    with m.locks():
        m.require(m.evidence()==plan['evidence'],'archive evidence drift')
        with JOURNAL.open('x') as f:
            fd=os.open(JOURNAL.parent,os.O_RDONLY);os.fsync(fd);os.close(fd)
            def emit(row):
                row['plan']=expected;f.write(json.dumps(row)+'\n');f.flush();os.fsync(f.fileno())
            for row in plan['rows']:
                root=Path(row['path']);m.require(root==ROOT/row['label'] and row['label'] in ('main','restart','successor'),'scope changed')
                m.safe(root);m.users([root]);m.require(metadata(root)==row['metadata'],'restore drift')
                # Fresh byte comparison against the retained archives before deletion.
                compare(row['label']);m.users([root]);m.require(metadata(root)==row['metadata'],'fresh drift')
                emit(dict(action='intent',path=str(root)))
                shutil.rmtree(root)
                emit(dict(action='removed',path=str(root),free_bytes=os.statvfs('/workdir').f_bavail*os.statvfs('/workdir').f_frsize))
            m.require(m.evidence()==plan['evidence'],'archives changed')
            emit(dict(action='COMPLETE',archives='unchanged'))
            fd=os.open(JOURNAL.parent,os.O_RDONLY);os.fsync(fd);os.close(fd)
    print('RESTORE COPIES RELEASED',flush=True)

if __name__=='__main__':
    os.umask(0o077)
    if sys.argv[1:]==['prepare']:prepare()
    elif len(sys.argv)==3 and sys.argv[1]=='execute':execute(sys.argv[2])
    else:raise SystemExit('prepare | execute EXACT_PLAN_SHA256; interruption requires reviewed reconciliation, no replay')
