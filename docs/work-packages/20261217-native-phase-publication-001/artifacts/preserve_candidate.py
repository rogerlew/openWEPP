#!/usr/bin/env python3
"""Preserve candidate Rust patch and verify exact application to recorded base."""
import hashlib, io, json, pathlib, subprocess, tarfile, tempfile
root=pathlib.Path(__file__).resolve().parents[4]
out=pathlib.Path(__file__).resolve().parent/'recovery'
out.mkdir()
run=lambda *args:subprocess.check_output(args,cwd=root)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
base=run('git','rev-parse','HEAD').decode().strip()
paths=run('git','diff','--name-only','--','crates').decode().splitlines()
expected={p:sha(root/p) for p in paths}
patch=out/'source.patch';patch.write_bytes(run('git','diff','--binary','--','crates'))
archive=run('git','archive',base,'--',*paths)
with tempfile.TemporaryDirectory(prefix='openwepp-source-recovery-') as temporary:
    target=pathlib.Path(temporary)
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(target,filter='data')
    subprocess.run(['git','apply','--check',str(patch)],cwd=target,check=True)
    subprocess.run(['git','apply',str(patch)],cwd=target,check=True)
    recovered={p:sha(target/p) for p in paths}
    assert recovered==expected
assert expected=={p:sha(root/p) for p in paths}
(out/'source.json').write_text(json.dumps(dict(base=base,patch_sha256=sha(patch),files_sha256=expected,apply_check=True,recovered_hashes_equal=True,clean_clone_build_claim=False),indent=2)+'\n')
print('Exact recovery verified for',len(paths),'Rust files')
