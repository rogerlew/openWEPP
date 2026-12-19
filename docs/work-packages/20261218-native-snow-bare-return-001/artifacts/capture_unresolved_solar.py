"""Fresh input-derived unresolved SW responses using retained 70-digit transport.

The authenticated five-band material triples are mass-independent. No existing
resolved mass response is read. Capture unit covered-area responses; the affine
snow/bare composition is checked separately at two tile cover fractions.
"""
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import hashlib
import importlib.util
import json
import platform
import sys
import mpmath
import numpy as np

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OLD = REPO / 'docs/work-packages/20261217-native-snow-depletion-001/artifacts'
def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod
low = load('unresolved_solar_material_source', OLD / 'transport-low-v2/capture_low_solar.py')
base = load('unresolved_solar_geometry_source', OLD / 'independent-audit/may_independent_reference.py')
MASS = (.5 + .5*np.cos(np.arange(64,-1,-1)*np.pi/64))**2
DENSE = np.unique(np.r_[(2*np.arange(64)+1)/128, [0,.03125,.0625,.125,.25,.5,.75,1], [1e-12,1e-9,1e-6,1e-4,1e-3]])

def solve(arg):
    mu, mass = arg
    triples = low.primitives()
    values = np.empty((2,5,3))
    for direction, direct in enumerate((True,False)):
        for band,triple in enumerate(triples[direction]):
            alpha = .1 if band==0 else .18
            values[direction,band] = low.response(float(mass),direct,triple,alpha,1.,float(mu))
    return values

def main():
    control = REPO/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
    wire = json.loads(control.read_text())
    initial,support,controls = base.daylight.extract_v2_control(wire)
    contexts=[]; by_hour={}
    for c in controls[52:]:
        hour = c['clock']['start_epoch_s']//3600
        if hour not in by_hour: by_hour[hour] = base.solar_context(c,initial,support)
        hourly,mask,mu = by_hour[hour]
        groups = base.optics.allocated_groups(hourly,mask)[c['clock']['clock_ordinal']%2]
        contexts.append({'clock_ordinal':c['clock']['clock_ordinal'],'mu':mu,'groups_w_m2':groups,'mask':mask})
    mus = sorted({row['mu'] for row in contexts if any(row['groups_w_m2'])})
    if not mus: raise ValueError('no illuminated continuation samples')
    sources=[Path(__file__),Path(low.__file__),Path(base.__file__),Path(sys.modules['slab'].__file__),Path(sys.modules['finite_optics'].__file__),low.V1,control]
    manifest={'python':platform.python_version(),'numpy':np.__version__,'mpmath':mpmath.__version__,'source_sha256':{str(p.relative_to(REPO)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources},'contexts':contexts,'mass_coordinate':'eta=2*sqrt(m/(1 kg m^-2))-1','mass_nodes':MASS.tolist(),'dense_nodes':DENSE.tolist(),'mu_nodes':mus,'fields':['snow_absorbed','litter_delta_from_bare','upward_reflected'],'precision_decimal_digits':70,'scope':'fixed authenticated five-band material; fresh mass responses; no new spectral quadrature'}
    (HERE/'unresolved-solar-source.json').write_text(json.dumps(manifest,indent=2)+'\n')
    result={}
    with ProcessPoolExecutor(max_workers=8) as pool:
        for label,masses in [('nodes',MASS),('dense',DENSE)]:
            args=[(mu,mass) for mu in mus for mass in masses]
            rows=[]
            for index,row in enumerate(pool.map(solve,args,chunksize=1)):
                rows.append(row)
                if index%50==0: print(label,index,len(args),flush=True)
            result[label]=np.asarray(rows).reshape(len(mus),len(masses),2,5,3)
    np.savez_compressed(HERE/'unresolved-solar-raw.npz',mass=MASS,dense_mass=DENSE,mu=mus,**result)
    worst=0.
    for values in result.values():
        if not np.isfinite(values).all() or np.any(values[...,[0,2]]<0): raise ValueError('passivity')
        closure=values.sum(axis=-1)-np.array([.1,.18,.18,.18,.18])
        worst=max(worst,float(np.abs(closure).max()))
    if worst>1e-12: raise ValueError(('boundary closure',worst))
    affine=0.
    for mu in mus:
        for mass in (0.,.5,1.):
            unit=solve((mu,mass))
            for f in (.019367890952278866,.1):
                for direction,direct in enumerate((True,False)):
                    for band,triple in enumerate(low.primitives()[direction]):
                        alpha=.1 if band==0 else .18
                        actual=np.asarray(low.response(mass,direct,triple,alpha,f,mu))
                        expected=unit[direction,band]*f
                        expected[2]+=(1-f)*alpha
                        affine=max(affine,float(np.abs(actual-expected).max()))
    if affine>1e-12: raise ValueError(('affine closure',affine))
    (HERE/'unresolved-solar-capture-checks.json').write_text(json.dumps({'raw_boundary_closure_max':worst,'affine_composition_max':affine,'status':'capture checks only; interpolation/omission qualification pending'},indent=2)+'\n')
    print('passive',result['nodes'].shape,result['dense'].shape,'closure',worst,'affine',affine,flush=True)

if __name__=='__main__': main()
