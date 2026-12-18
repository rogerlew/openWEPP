import sys,json,pathlib,inspect,dataclasses,hashlib
root=pathlib.Path('docs/work-packages/20261217-native-phase-publication-001/artifacts')
sys.path.insert(0,str(root/'independent-audit'))
import native_b_phase_reference as r
thermal=pathlib.Path('docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz')
print('thermal',r.daylight.sha256(thermal),flush=True)
original=r.exact_tf_surface_rates
if '--wet' in sys.argv:
 def corrected(*args,**kwargs):
  surface=original(*args,**kwargs); forcing=args[1]
  def rhs(t,y):
   s=surface(t,y); depth=forcing.contact_resistance_m2_k_w*.1; water=float(y[r.LITTER_WATER]); covered=float(y[0])/forcing.cover
   kl=.1+.03*water/(1000.*depth)
   contact=2.*forcing.cover*(s.litter_temperature_k-r.TF)/(depth/kl+covered/100./r.daylight.snow_conductivity(r.TF,forcing.pressure_pa))
   return dataclasses.replace(s,contact=contact)
  return rhs
 r.exact_tf_surface_rates=corrected
result=r.run_phase_reference(root/'mixed-control/ng40-late-arrival-v2-r3.json',thermal,root/'mixed-control/run-r5/native-days/2026121701/lane-000/day-2.json',1,3.)
out=root/'discrepancy'/('wet-result.json' if '--wet' in sys.argv else 'baseline-result.json'); out.write_text(json.dumps(result))
p=result['phase_clocks'][0]; print(json.dumps({'onset':p['phase_onset_elapsed_s'],'integrals':p['integrals']}),flush=True)
