"""Exact collocation and finite-residual diagnostics; NOT a solver run."""
from fractions import Fraction as F
import itertools,json
from pathlib import Path
from audit_stages import R
from metrics import require
P=Path(__file__).resolve().parents[1]
def stages(y,h,a,b):return [y+h*(5*a-b)/12,y+h*(3*a+b)/4]
def valid(ys,fs):return all((rate==2 if y<0 else rate==1) for y,rate in zip(ys,fs,strict=True))
h=F(8,15);patterns=[]
for fs in itertools.product((F(2),F(1)),repeat=2):
    ys=stages(F(-1),h,*fs)
    patterns.append({'rates':list(map(str,fs)),'stages':list(map(str,ys)),'branch_consistent':valid(ys,fs)})
require(not any(r['branch_consistent'] for r in patterns),'exact no-root enumeration')
a=stages(F(-1),h/2,F(2),F(2));b=stages(a[-1],h/2,F(2),F(1))
require(valid(a,(2,2)) and valid(b,(2,1)) and b[-1]==0,'fine exact event')
finite=[]
for d in (F(1),F(1,100),F(1,10000)):
    hh=F(8,15)*d;guess=[-F(3,5)*d,F(0)]
    predicted=stages(-d,hh,F(2),F(1));residual=[x-y for x,y in zip(guess,predicted,strict=True)]
    tau=(1e-6+1e-8*1e7)/64
    finite.append({'distance_J_m2':float(d),'h_s':float(hh),'approximate_coarse_stages':list(map(str,guess)),'residuals_J_m2':list(map(float,residual)),'tau_J_m2':tau,'residual_test_passes':max(abs(float(x)) for x in residual)<=tau,'scope':'constructed approximate stage pair, not Newton execution'})
require(not finite[0]['residual_test_passes'] and finite[-1]['residual_test_passes'],'exact-versus-finite control')
case=json.loads((P.parent/'20261209-native-ground-radau-optimization-001/inputs/cases.json').read_text())['cases'][0];p=R.parameters(case)
litter=R.G.litter_seed_from_mass_temperature(1.,270.,p.litter_dry_capacity_j_m2_k,p.litter_capacity_kg_m2)
limits=[]
for side,temp in (('cold',R.G.TF_K-1e-7),('warm',R.G.TF_K+1e-7)):
    soil=[R.G.soil_phase_from_mass_temperature(m,temp if i==0 else 270.,sp) for i,(m,sp) in enumerate(zip(case['geometry']['soil_total_water_kg_m2'],p.soil,strict=True))]
    f,_=R.physics.C.rates((litter,soil),case['forcing'],case['forcing'],p)
    require(soil[0].ice_kg_m2==0.,'all-liquid capped state')
    limits.append({'side':side,'temperature_K':temp,'conductivity_W_m_K':R.G.soil_conductivity_w_m_k(soil[0],p.soil[0]),'cooling_normal_rate_W_m2':-f[2]})
require(limits[1]['conductivity_W_m_K']>limits[0]['conductivity_W_m_K'] and limits[1]['cooling_normal_rate_W_m2']>limits[0]['cooling_normal_rate_W_m2']>0,'native transverse rate decrease')
report={'status':'PASS','scope':'exact scalar + finite-residual possibility + independent native limiting rates; NOT candidate crossing evidence','coarse_exact_patterns':patterns,'fine_exact_stages':[list(map(str,a)),list(map(str,b))],'finite_residual_examples':finite,'native_one_sided_limits':limits,'conclusion':'Exact coarse nonsolvability and finite residual acceptance are both possible. Actual bounded coupled algorithm must be tested; no universal failure/success claim.'}
(P/'artifacts/discontinuity-diagnostic.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
