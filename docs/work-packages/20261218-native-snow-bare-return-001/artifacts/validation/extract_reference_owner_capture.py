"""Reuse frozen owner-operand equations against a newly captured independent run."""
import hashlib,importlib.util,json,sys
from pathlib import Path
raw_path,prefix_path,source_path,arm,out=map(str,sys.argv[1:])
extractor=Path(__file__).resolve().parents[1]/'independent-audit/extract_r11_owner_operands.py'
spec=importlib.util.spec_from_file_location('owner_equations',extractor)
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
raw=json.loads(Path(raw_path).read_text());prefix=json.loads(Path(prefix_path).read_text())
result=module.extract(raw,prefix,arm)
assert result['status']=='PASS'
negative=module.negative(raw,prefix,arm)
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
record=dict(schema='openwepp.independent-owner-capture-reconstruction',execution='PASS',balance_status=result['status'],arm_s=float(arm),sources={str(p):sha(p) for p in (raw_path,prefix_path,source_path,extractor)},negative_operand_mutation=negative,**result)
Path(out).write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps(dict(status=result['status'],rows=len(result['rows']),worst=result['worst_computed_residual'])))
