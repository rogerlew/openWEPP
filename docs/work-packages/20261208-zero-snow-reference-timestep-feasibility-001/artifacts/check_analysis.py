"""Focused false-admission and dimensional checks; executable under python -O."""
from pathlib import Path
import runpy

here=Path(__file__).resolve().parent
m=runpy.run_path(str(here/'analyze_study.py'))
require=m['require']
fields=['snow','litter_liquid','litter_ice','common_t_k','soil_t_k','cover','wmax','source_mass','source_heat_j_m2','external_heat_j_m2','snow_surface_heat_j_m2','soil_heat_j_m2',*m['PHASE']]
day={k:'0' for k in fields};day.update(events_truncated='false',snow='0.25',litter_ice='0.55')
a={'days':[day], 'events':[]}
b={'days':[dict(day,snow='0.26')], 'events':[]}
d=m['difference'](b,a)
require(abs(d['storage_mm']-.01)<1e-14,'kg/m2 to mm')
require(abs(d['water_error_percent_by_field']['snow']-1.25)<1e-12,'initial+input normalization')
require(d['events']['status']=='ABSENT_BOTH' and d['events']['time_error']=='NOT_ASSESSED','absent not zero error')
truncated={'days':[dict(day,events_truncated='true')],'events':[]}
require(m['difference'](truncated,a)['events']['status']=='EVENT_TRUNCATED','truncation must fail event claim')
zero=m['difference'](a,a);band=m['P']['screens'][0]
require(m['screen']({'status':'UNAVAILABLE'},[zero,zero],band)=='UNRESOLVED','missing reference')
require(m['screen'](zero,[zero,dict(zero,storage_mm=1)],band)=='UNRESOLVED','unconverged reference')
require(m['screen'](dict(zero,storage_mm=2),[zero,zero],band)=='FAIL','large candidate error')
require(m['screen'](zero,[zero,zero],band)=='PASS','resolved zero numeric difference')
costs={str(s):{r:{'medians':{'cpu_us_per_day':v}} for r,v in zip(m['REGIMES'],vector)} for s,vector in [(1,[1,2,3]),(10,[2,3,4]),(100,[2,1,2])]}
require(m['pareto']([1,10,100],costs)==[1,100],'no invented scalar minimum')
require(m['screen'](zero,[{'status':'UNAVAILABLE'},zero],band)=='UNRESOLVED','missing admission-refinement pair')
require(m['screen'](zero,[dict(zero,temperature_k=1),zero],band)=='UNRESOLVED','bad admission-refinement pair')
print('PASS: dimensions, per-field percent, absent/truncated events, missing/unconverged refs, numeric failure, Pareto tradeoff under optimized Python')
