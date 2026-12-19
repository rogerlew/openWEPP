"""Recover exact failed linear33 bytes from retained factors; not original author script."""
from pathlib import Path
import hashlib,importlib.util,json
HERE=Path(__file__).resolve().parent
source=HERE/'assemble_unresolved_sqrt65_order32.snapshot.py'
spec=importlib.util.spec_from_file_location('retained_assembler',source);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
m.THERMAL=HERE/'unresolved-common-node-thermal-order32.npz';m.MASS_COUNT=33;m.OUT=HERE/'quarantine-failed-linear33-v3.bin'
assert hashlib.sha256(m.THERMAL.read_bytes()).hexdigest()=='b979b0caf2744c58ba74f8db2635e4f3f80c05e70bc2f7930a904e6cfa686808'
assert hashlib.sha256(m.V1.read_bytes()).hexdigest()=='183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7'
m.main();digest=hashlib.sha256(m.OUT.read_bytes()).hexdigest();assert digest=='c2e2973f35e71bc941f93db5d75f4d0d54eb83651fae0e4edbe6c6acbff3ad8a'
(HERE/'failed-linear33-reconstruction.json').write_text(json.dumps({'status':'exact rejected asset reconstructed; no original assembly-source-byte claim','sha256':digest,'bytes':m.OUT.stat().st_size,'source_sha256':{str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in (Path(__file__),source,m.THERMAL,m.V1)}},indent=2)+'\n')
