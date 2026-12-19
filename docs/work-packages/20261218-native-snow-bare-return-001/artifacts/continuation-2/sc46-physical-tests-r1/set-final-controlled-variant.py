from pathlib import Path
import sys,hashlib,json,difflib
base=Path(__file__).resolve().parent;variant=sys.argv[1];assert variant in ['pre-prefix','pre-rounding','current'];current=(base/'final-controlled-current.rs').read_text();s=current
if variant!='current':
 start=s.index('fn wet_thermal_candidate_certificate(');brace=s.index('{',start);end=brace+1;depth=1
 while depth:depth+=(s[end]=='{')-(s[end]=='}');end+=1
 replacement=(base/f'certificate-{variant}.rs').read_text().rstrip();s=s[:start]+replacement+s[end:]
p=Path('/tmp/openwepp-sc46-certificate-revert-r1/crates/openwepp-hillslope-orchestrator/src/native_ground.rs');p.write_text(s)
tests=s[s.index('    mod sc46_physical {'):];expected=current[current.index('    mod sc46_physical {'):];assert tests==expected
(base/f'final-controlled-{variant}-source.rs').write_text(s);(base/f'final-controlled-{variant}.patch').write_text(''.join(difflib.unified_diff(current.splitlines(True),s.splitlines(True),fromfile='current/native_ground.rs',tofile=f'{variant}/native_ground.rs')))
(base/f'final-controlled-{variant}-identity.json').write_text(json.dumps({'variant':variant,'source_sha256':hashlib.sha256(s.encode()).hexdigest(),'tests_sha256':hashlib.sha256(tests.encode()).hexdigest(),'scope':'Actual production function controlled revert on identical dependency copy and byte-identical tests'},indent=2)+'\n')
print(variant)
