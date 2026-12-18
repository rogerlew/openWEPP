#!/usr/bin/env python3
"""Execute the frozen late-optical two-phase day through the independent audit."""
import hashlib,json,os,sys
from pathlib import Path
A=Path(__file__).resolve().parent; R=A.parent; sys.path.insert(0,str(A))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
import numpy as np,scipy,mpmath
control=R/"physical-matrix-execution/late-optical.json"
producer=R/"functional-r7/two-phase/native-days/2026121701/lane-000/day-2.json"
day0=R/"functional-r7/two-phase/native-days/2026121701/lane-000/day-1.json"
thermal=Path("docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz")
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest(); dep=A/"fixtures/dependencies"; exe=Path(sys.executable).resolve()
paths={"daylight_oracle":dep/"native_b_daylight_oracle.py","daylight_optics":dep/"native_b_daylight_optics.py","solar_reference":dep/"solar_reference.py","v3_audit":A/"native_b_phase_v3_audit.py","adapter":dep/"native_b_phase_oracle.py","raw_basis_asset":ref.optics.ASSET}
manifest={"control":str(control),"producer_v3":str(producer),"thermal":str(thermal),"sha256":{"control":sha(control),"producer_v3":sha(producer),"thermal":sha(thermal)},"reference_sha256":sha(A/"native_b_phase_reference.py"),"adapter_sha256":sha(dep/"native_b_phase_oracle.py"),"dependency_sha256":{k:sha(v) for k,v in paths.items()},"numerical_environment":{"python_executable":sys.executable,"python_version":sys.version,"python_executable_sha256":sha(exe),"numpy":np.__version__,"scipy":scipy.__version__,"mpmath":mpmath.__version__,"ld_library_path":os.environ.get("LD_LIBRARY_PATH","")},"numerical_packages":{n:ref._package_custody(m) for n,m in (("numpy",np),("scipy",scipy),("mpmath",mpmath))},"python_abi":{"implementation":sys.implementation.name,"cache_tag":sys.implementation.cache_tag,"abiflags":sys.abiflags},"import_path":{"sys_path":sys.path,"pythonpath":os.environ.get("PYTHONPATH","")}}
(A/"r7-two-phase-execution-manifest.json").write_text(json.dumps(manifest,sort_keys=True,indent=2)+"\n")
ref.validate_execution_manifest(manifest,str(control),str(producer),str(thermal))
_,support,controls=ref.input_phase_day(control,1); sink=json.loads(producer.read_text())
initial,support0,controls0=ref.input_phase_day(control,0)
anchor=audit.anchor_thawed_initial_ground_from_input(json.loads(control.read_text()),json.loads(day0.read_text())["initial_state"])
carry=audit.verify_v2_bare_receipt_day(json.loads(day0.read_text()),controls0,support0)
# Each arm invokes one day-level integration; phase 94 then phase 95 are
# carried in that single invocation, never re-seeded between phase clocks.
coarse=ref.run_phase_reference(str(control),str(thermal),str(producer),1,10.)
fine=ref.run_phase_reference(str(control),str(thermal),str(producer),1,3.)
ref.compare_carried_arms(coarse,fine); ref.compare_reference_to_v3(coarse["phase_clocks"],sink); ref.compare_reference_to_v3(fine["phase_clocks"],sink)
daily=audit.reconstruct_v3_whole_daily(sink)
if len(sink["phase_continuation"]["phase_clocks"]) != 2: raise AssertionError("expected two carried phase clocks")
print(json.dumps({"status":"EXECUTED_TWO_PHASE_SEQUENTIAL_CARRY","manifest":manifest,"predecessor_v2":{"path":str(day0),"sha256":sha(day0)},"initial_anchor":anchor,"day0_carry":carry,"daily":daily,"coarse":coarse,"fine":fine},sort_keys=True))
