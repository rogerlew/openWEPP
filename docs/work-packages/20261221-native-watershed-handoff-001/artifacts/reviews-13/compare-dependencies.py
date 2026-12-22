import hashlib,json,re,sys
from pathlib import Path
old=Path('docs/work-packages/20261220-native-connected-hillslope-001/artifacts/qualification-02/dependencies.log')
new=Path(sys.argv[1])/'dependencies.log'
def rows(path):
    result=[]
    for line in re.split(r'(?m)^error\[',path.read_text())[1:]:
        kind,tail=line.split(']: ',1)
        title=tail.splitlines()[0]
        dependency=re.search(r'(?m)^\s*\d+ │ (\S+) (\S+) registry\+',line)
        ids=re.findall(r'ID: (RUSTSEC-\d{4}-\d+)',line)
        result.append(dict(kind=kind,title=title,dependency=list(dependency.groups()),advisory=ids[0] if ids else None))
    return sorted(result,key=lambda x: (x['dependency'],x['title']))
prior=rows(old);actual=rows(new)
record=dict(scope='Retain original dependency findings as adoption and release holds. No exemption.',
            source_logs={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in [old,new]},
            diagnostics=dict(prior=prior,candidate=actual),identical=prior==actual)
print(json.dumps(record,indent=2))
assert len(prior)==10 and prior==actual
