"""Direct declared final checks, run inside the pinned developer environment."""
import subprocess,sys,json
from pathlib import Path
P=Path(__file__).resolve().parents[1]
manifest=str(P/'prototype/Cargo.toml')
checks=[
('format-final.log',[['cargo','fmt','--manifest-path',manifest,'--all'],['cargo','fmt','--manifest-path',manifest,'--all','--check']]),
('focused-final.log',[['cargo','test','--manifest-path',manifest,'--workspace'],['cargo','test','--manifest-path',manifest,'--workspace','--release']]),
('clippy-final.log',[['cargo','clippy','--manifest-path',manifest,'--workspace','--all-targets','--','-D','warnings']]),
('cargo-deny.log',[['cargo','deny','--manifest-path',m,'check'] for m in [manifest,str(P/'prototype/baseline/Cargo.toml')]]),
('authority-final.log',[['bash','tools/release/check_science_contract_admission.sh','--base-ref','61dd53ada','--worktree']]),
('units-final.log',[['bash','tools/release/check_sc_unit_compliance.sh','--path','docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md']]),
('authority-contract-tests-final.log',[['cargo','nextest','run','--test','joint_native_enthalpy_authority_contract','--test','land_surface_energy_balance_authority_contract']]),
('controls-final.log',[[sys.executable,str(P/'tools'/name)] for name in ['check_reference.py','check_metrics.py','check_cost_controls.py','check_supplemental.py']]),
('release-build.log',[['cargo','build','--manifest-path',manifest,'--release','--no-default-features']]),
]
start=sys.argv[1] if len(sys.argv)>1 else checks[0][0]
offset=next(i for i,(name,_) in enumerate(checks) if name==start)
for name,commands in checks[offset:]:
    with (P/'artifacts'/name).open('w') as log:
        for argv in commands:
            log.write(json.dumps({'argv':argv})+'\n');log.flush()
            result=subprocess.run(argv,stdout=log,stderr=subprocess.STDOUT)
            log.write(json.dumps({'exit':result.returncode})+'\n');log.flush()
            if result.returncode:raise SystemExit(f'FAIL {name}: {result.returncode}')
    print('PASS',name,flush=True)
