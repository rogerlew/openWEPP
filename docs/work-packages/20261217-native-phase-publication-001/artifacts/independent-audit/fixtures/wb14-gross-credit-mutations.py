"""Additional QA component controls; no whole-trajectory claim."""
import copy, hashlib, json, runpy
from pathlib import Path
p=Path(__file__).resolve().parent
scope=runpy.run_path(str(p/'wb14-ingress-tie-component.py'))
for field,delta in [('receiver_credit_mass_kg_m2',.25),('receiver_credit_enthalpy_j_m2',875.)]:
    candidate=copy.deepcopy(scope['value'])
    candidate['diagnostics']['hourly'][7]['edges'][0][field]+=delta
    scope['reject']('gross-'+field,candidate)
print(json.dumps({'audit_sha256':hashlib.sha256((p.parent/'native_b_phase_v3_audit.py').read_bytes()).hexdigest(),'base_component_sha256':hashlib.sha256((p/'wb14-ingress-tie-component.py').read_bytes()).hexdigest(),'mutation_script_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'classification':'component controls, not physical trajectory'}))
