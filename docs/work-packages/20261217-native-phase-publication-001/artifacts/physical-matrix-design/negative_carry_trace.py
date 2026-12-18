exec(open('docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-design/inverse_boundary.py').read().split('# Prospective fixed-forcing')[0])
import hashlib
ex=root/'physical-matrix-execution';inp=ex/'late-optical-timing.json';positive=next((ex/'r6-recooling-timing/native-days').glob('*/lane-000/day-2.json'))
initial,support,controls=r.input_phase_day(inp,1);sink=json.loads(positive.read_text());wire=sink['cold_snow']['clocks'][44]['cold'];column=wire['ground']['post_state']
assert wire['identity']['ordinal']==92
f0=math.tanh(.016);history=.16/(.5*(math.cos(math.pi*(1-f0)**(1/8))+1))+.16
f,_=r.daylight.forcing_from_v2(initial,controls[45]['request'],f0,.16,column)
base_h=-64.67890598000234;g=np.array([column['litter']['enthalpy_j_m2']]+[x['enthalpy_j_m2'] for x in column['soil']]);y0=np.r_[0.,base_h,g,np.zeros(22)]
c0=r.daylight.cold_rhs(basis,f,.16)
def cold(t,y): return np.r_[c0(t,y[:33]),0.,0.]
rhs=r.cold_one_sided_rhs(cold,r.exact_tf_endpoint_rhs(r.exact_tf_surface_rates(basis,f),.16,f));offset=np.zeros(35);offset[2:13]=g
cl=r._cold_receiver_closure(y0,.16)
onset=r.endpoint.guarded_endpoint(lambda t,z:rhs(t,z+offset),0.,y0-offset,1800.,3.,lambda z:cl(z+offset),r.endpoint.NATIVE_B_PHASE_SCHEMA)
prefix=onset.second.y+offset
phase=np.zeros(r.PHASE_SIZE);phase[:35]=prefix;phase[0]=.16+prefix[0]
def advance(y,t0):
 off=np.zeros(r.PHASE_SIZE);off[2:13]=y[2:13];rhs=r.liquid_rhs(r.exact_tf_surface_rates(basis,f));z=r._integrate_liquid(lambda t,z:rhs(t,z+off),y-off,t0,1800.,3.)+off
 closure=r.phase_closure(y,z);assert max(abs(a)/b for a,b in zip(closure['residuals'],closure['tolerances']))<=1
 return z,closure
end93,closure93=advance(phase,onset.second.t)
next94=np.zeros(r.PHASE_SIZE);next94[:13]=end93[:13];next94[r.LITTER_WATER]=end93[r.LITTER_WATER];next94[32]=end93[32]
end94,closure94=advance(next94,0.)
cover0={'fraction':f0,'history_kg_m2':history,'prior_drainage_kg_m2':0.,'shape_exponent':8.,'sigma_topo_m':25.}
post93=r.phase_cover_complete(cover0,.16,0.,end93[0],0.,end93[r.DRAIN],())
post94=r.phase_cover_complete(post93,end93[0],0.,end94[0],end93[r.DRAIN],end94[r.DRAIN],())
result={'negative_input_sha256':hashlib.sha256(inp.read_bytes()).hexdigest(),'seed_source':str(positive),'seed_source_sha256':hashlib.sha256(positive.read_bytes()).hexdigest(),'seed_scope':'actual bare postground92 from positive control, common forcing/parameters through92; endpoint arrival affects snow only after bare advance; no independent bare numerical trajectory claim','onset93_s':onset.second.t,'post93_mass':end93[0],'post94_mass':end94[0],'post93_cover':post93,'post94_cover':post94,'clock95_used_fraction':post94['fraction'],'clock95_covered_mass':end94[0]/post94['fraction'],'clock95_first_expected_failure':'ColdThermalPrepared::from_actual_longwave cover fraction > .04, mapped NG-E-001 generic cold clock custody before solar/mass stages','closure93':closure93,'closure94':closure94}
assert post94['fraction']>.04
(root/'physical-matrix-design/negative-carry-trace.json').write_text(json.dumps(result,indent=2));print(json.dumps(result),flush=True)
