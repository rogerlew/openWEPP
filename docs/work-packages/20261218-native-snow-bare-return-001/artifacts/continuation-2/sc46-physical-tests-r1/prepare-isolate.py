from pathlib import Path
import shutil,hashlib,json
root=Path('/workdir/openWEPP-ecohydrology-reset');d=Path(__file__).resolve().parent;iso=Path('/tmp/openwepp-sc46-certificate-revert-r1')
assert not iso.exists();iso.mkdir()
for p in root.iterdir():
 if p.name in ('crates','.git','target') or p.name.startswith('.target'):continue
 if p.is_file():shutil.copy2(p,iso/p.name)
 elif p.name in ('src','tests','docs','references','tools','fixtures'): (iso/p.name).symlink_to(p,target_is_directory=True)
shutil.copytree(root/'crates',iso/'crates')
source=Path('crates/openwepp-hillslope-orchestrator/src/native_ground.rs');current=(root/source).read_text();(d/'controlled-current.rs').write_text(current)
(d/'isolated-source-inputs.json').write_text(json.dumps({'scope':'Isolated dependency copy; only historical certificate function is substituted. Docs/tests/tools include inputs link read-only to current workspace. Not a historical checkout.','root':str(root),'isolate':str(iso),'files':{str(p.relative_to(iso)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((iso/'crates').rglob('*')) if p.is_file()},'current_native_ground_sha256':hashlib.sha256(current.encode()).hexdigest()},indent=2)+'\n')
print(iso)
