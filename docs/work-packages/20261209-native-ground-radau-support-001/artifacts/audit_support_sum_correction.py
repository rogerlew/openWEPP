"""Post-run reporting correction; no candidate/reference/predicate changes.

Python 3.12 built-in sum uses compensated summation. The frozen diagnostic
auditor compares the *reported Rust left-fold residual*, so its operand order
must use an explicit left fold. Independent physical closure and scientific
acceptance remain in the unchanged frozen comparator. No tolerance is changed.
"""
import hashlib,json,sys
from pathlib import Path
P=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(P/'tools'))
import audit_support_evidence as A

def left_sum(values):
    total=0.
    for value in values:total+=value
    return total

assert sum([1e16,1.,-1e16])==1.
assert left_sum([1e16,1.,-1e16])==0.
A.sum=left_sum
# Reapply all six original poison controls under corrected accumulation.
import check_supplemental
A.main()
run=Path(sys.argv[1]);path=run/'supplemental-audit.json'
value=json.loads(path.read_text())
value['reporting_correction']={'source':str(Path(__file__).relative_to(P)),
    'sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    'reason':'Python 3.12 compensated sum replaced with Rust ordered left fold for reported residual reconstruction only',
    'unchanged_scientific_comparator_sha256':A.sha(P/'tools/compare.py')}
path.write_text(json.dumps(value,indent=2,allow_nan=False)+'\n')
