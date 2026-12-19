from pathlib import Path
p=Path(__file__).resolve().parent;s=(p/'reconstruct_v4.py').read_text()
s=s.replace("w=end[41];vap=[prefix[k]-z[k]+end[k+6] for k in range(36,40)];liq=end[35:41]", "w=end[41];vap=[prefix[k]-z[k]+end[k+6] for k in range(36,40)];liq=end[35:41]\n    check(r['phase_onset_elapsed_s']+r['remainder_elapsed_s']-1800.,T,'R16 phase duration sum');require(r['phase_onset_elapsed_s']>=0. and r['remainder_elapsed_s']>=0.,'R16 phase duration signs')\n    check(r['integrals']['drainage_kg_m2']-liq[3],M,'R16 original drainage mass');check(r['integrals']['drainage_enthalpy_j_m2']-LF*liq[3],E,'R16 original drainage H')")
s=s.replace('v4.premeasurement','v5.premeasurement').replace('v4.arm','v5.arm')
(p/'reconstruct_v5.py').write_text(s)
s=(p/'validate_v4.py').read_text().replace('reconstruct_v4.py','reconstruct_v5.py').replace('v4-validation','v5-validation')
s=s.replace("add('R16 phase vapor'", "add('R16 raw drainage H',rr+[24,'integrals','drainage_enthalpy_j_m2'])\n add('R16 phase vapor'")
(p/'validate_v5.py').write_text(s)
