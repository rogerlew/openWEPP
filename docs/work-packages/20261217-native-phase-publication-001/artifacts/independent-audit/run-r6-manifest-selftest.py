#!/usr/bin/env python3
"""Create and exercise the exact local r6 execution-manifest contract."""
import copy, hashlib, json, os, sys
from pathlib import Path
AUDIT=Path(__file__).resolve().parent; ROOT=AUDIT.parent
# Direct execution already places this directory at sys.path[0].  Do not
# manufacture a duplicate: the generated manifest must bind the real CLI
# import sequence, not merely this selftest driver's sequence.
if str(AUDIT) not in sys.path:
    sys.path.insert(0,str(AUDIT))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
import numpy as np, scipy, mpmath
control=ROOT/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json"
producer=ROOT/"mixed-control/run-r6/native-days/2026121701/lane-000/day-2.json"
thermal=Path("docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz")
here=Path(ref.__file__); dep=AUDIT/"fixtures/dependencies"; adapter=dep/"native_b_phase_oracle.py"
paths={"daylight_oracle":dep/"native_b_daylight_oracle.py","daylight_optics":dep/"native_b_daylight_optics.py","solar_reference":dep/"solar_reference.py","v3_audit":AUDIT/"native_b_phase_v3_audit.py","adapter":adapter,"raw_basis_asset":ref.optics.ASSET}
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
exe=Path(sys.executable).resolve()
manifest={"control":str(control),"producer_v3":str(producer),"thermal":str(thermal),"sha256":{"control":sha(control),"producer_v3":sha(producer),"thermal":sha(thermal)},"reference_sha256":sha(here),"adapter_sha256":sha(adapter),"dependency_sha256":{k:sha(v) for k,v in paths.items()},"numerical_environment":{"python_executable":sys.executable,"python_version":sys.version,"python_executable_sha256":sha(exe),"numpy":np.__version__,"scipy":scipy.__version__,"mpmath":mpmath.__version__,"ld_library_path":os.environ.get("LD_LIBRARY_PATH","")},"numerical_packages":{n:ref._package_custody(m) for n,m in (("numpy",np),("scipy",scipy),("mpmath",mpmath))},"python_abi":{"implementation":sys.implementation.name,"cache_tag":sys.implementation.cache_tag,"abiflags":sys.abiflags},"import_path":{"sys_path":sys.path,"pythonpath":os.environ.get("PYTHONPATH","")}}
(AUDIT/"r6-execution-manifest.json").write_text(json.dumps(manifest,sort_keys=True,indent=2)+"\n")
ref.validate_execution_manifest(manifest,str(control),str(producer),str(thermal)); print("positive: PASS")
def reject(label, mutate):
    value=copy.deepcopy(manifest); mutate(value)
    try: ref.validate_execution_manifest(value,str(control),str(producer),str(thermal))
    except ref.PhaseUnsupported: print(label+": REJECT"); return
    raise AssertionError(label+" accepted")
reject("content-hash",lambda x:x["sha256"].__setitem__("producer_v3","0"*64))
reject("reference-source",lambda x:x.__setitem__("reference_sha256","0"*64))
reject("dependency-source",lambda x:x["dependency_sha256"].__setitem__("daylight_oracle","0"*64))
reject("import-binding",lambda x:x["import_path"].__setitem__("pythonpath","foreign"))
print("r6-manifest-selftest: PASS")
