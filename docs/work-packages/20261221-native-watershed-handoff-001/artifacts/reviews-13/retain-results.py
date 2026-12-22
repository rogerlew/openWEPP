from pathlib import Path
import hashlib,json,sys,shutil
source,destination=map(Path,sys.argv[1:3])
assert source.is_absolute() and source.is_dir()
destination.mkdir(exist_ok=False)
def sha(path):
    with path.open('rb') as stream: return hashlib.file_digest(stream,'sha256').hexdigest()
def keep(p):
    parts=p.parts
    if len(parts)==1: return True
    main=parts[0]
    if main=='supervisor':
        return (len(parts)==2 or (parts[1] in ('event','control') and
                (len(parts)==3 and p.name!='build-record' or parts[2]=='output' and 'native-wave1-composite' not in parts)))
    if main=='scientific-mutations':return True
    if main in ('inventory','parser','inventory-build','parser-build','receiver','late','restart','protected'):
        if len(parts)==2:
            return p.name not in ('build-record','build-record.json','probe','trusted-composite.restart.json') and p.suffix not in ('.py','.rs','.sh')
        return main=='protected' and p.name in ['day-1.json','day-2.json'] and 'native-days' in parts
    return False
files={}
for path in sorted(source.rglob('*')):
    assert not path.is_symlink(),path
    if not path.is_file():continue
    relative=path.relative_to(source)
    record=dict(size=path.stat().st_size,sha256=sha(path),retained_here=keep(relative))
    if record['retained_here']:
        assert record['size']<15000000 and path.read_bytes()[:4]!=b'\x7fELF',relative
        copy=destination/relative
        copy.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(path,copy)
        assert sha(copy)==record['sha256'],relative
    files[str(relative)]=record
summary=dict(durable_root=str(source),recorded=len(files),retained=sum(v['retained_here'] for v in files.values()),retained_size=sum(v['size'] for v in files.values() if v['retained_here']))
print(summary)
(destination/'inventory-of-execution.json').write_text(json.dumps({**summary,'files':files},indent=2)+'\n')
