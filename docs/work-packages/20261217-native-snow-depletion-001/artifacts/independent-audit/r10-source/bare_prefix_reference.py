#!/usr/bin/env python3
"""Input-only May bare-prefix reconstruction.

This is deliberately an independent, compact implementation of the admitted
bare litter/soil ODE.  It neither imports Rust nor reads a produced state.
The sole external numerical inputs are the sealed V2 control and the declared
raw-basis asset identity (the bare prefix does not consume its spectral table).
"""
from __future__ import annotations
import hashlib, json, math
from pathlib import Path
import numpy as np
from scipy.integrate import solve_ivp

TF, LF, CW, CI, CPV, SIGMA = 273.15, 333600., 4218., 2100., 1846., 5.6703744191844294e-8
RAW = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"

def digest(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def qsat(t,p,ice):
    z=(9.550426-5723.265/t+3.53068*math.log(t)-.00728332*t if ice else
       54.842763-6763.22/t-4.210*math.log(t)+.000367*t+math.tanh(.0415*(t-218.8))*(53.878-1331.22/t-9.44523*math.log(t)+.014025*t))
    e=math.exp(z); return .622*e/(p-.378*e)
def soil_inverse(h,total,p,i):
    dry=p['soil_depth_m'][i]*(1-p['soil_porosity'][i])*p['soil_solid_heat_capacity_j_m3_k'][i]
    warm=TF+(h-LF*total)/(dry+CW*total)
    if warm >= TF: return warm,total,0.
    # These May layers remain warm; retain the authoritative frozen inverse as a hard boundary.
    raise ValueError('bare-prefix soil crossed freezing; independent frozen inverse required')
def soil_k(t,w,ice,p,i):
    d=p['soil_depth_m'][i]; phi=p['soil_porosity'][i]; tw=w/(1000*d); ti=ice/(917*d); sr=(tw+ti)/phi
    if not 0 <= sr <= 1: raise ValueError('soil saturation')
    if sr <= 1e-7: return p['soil_dry_k_w_m_k'][i]
    fw=tw/(tw+ti); ks=p['soil_solid_k_w_m_k'][i]**(1-phi)*.57**(phi*fw)*2.29**(phi*(1-fw))
    return p['soil_dry_k_w_m_k'][i] + max(0.,1+math.log10(sr))*(ks-p['soil_dry_k_w_m_k'][i])
def rates(y, par, force, boundary, water):
    cd=par['litter_depth_m']*par['litter_dry_density_kg_m3']*par['litter_specific_heat_j_kg_k']
    lt=TF+y[0]/cd; temp=np.empty(10); kval=np.empty(10)
    for i in range(10):
        temp[i],w,ice=soil_inverse(y[i+1],water[i],par,i); kval[i]=soil_k(temp[i],w,ice,par,i)
    rho=boundary['pressure_pa']/(287.05*force['boundary_temperature_k'])
    if boundary['pai_1'] != 0. or boundary['neutral'] is not True: raise ValueError('bare neutral PAI support')
    u=.4*boundary['wind_m_s']/math.log((boundary['reference_height_m']-boundary['displacement_m'])/boundary['momentum_roughness_m'])
    g=(.4/.13)*(boundary['ground_roughness_m']*u/1.5e-5)**(-.45)*u
    sw=(1-boundary['vis_albedo_1'])*(force['sw_direct_vis_w_m2']+force['sw_diffuse_vis_w_m2'])+(1-boundary['nir_albedo_1'])*(force['sw_direct_nir_w_m2']+force['sw_diffuse_nir_w_m2'])
    lw=boundary['emissivity_1']*(force['lw_down_w_m2']-SIGMA*lt**4)
    sensible=rho*1004.64*g*(lt-force['boundary_temperature_k'])
    # Dry litter has no phase mass.  Canonical phase selection then yields zero
    # only on the no-condensation branch q <= qsat_water(Tl); check it rather
    # than treating dry mass alone as proof.
    if force['specific_humidity_kg_kg'] > qsat(lt,boundary['pressure_pa'],False): raise ValueError('dry-litter condensation branch')
    kl=.1; face=np.empty(10); face[0]=(lt-temp[0])/(par['litter_depth_m']/kl+par['soil_depth_m'][0]/kval[0])
    for i in range(9): face[i+1]=(temp[i]-temp[i+1])/(par['soil_depth_m'][i]/(2*kval[i])+par['soil_depth_m'][i+1]/(2*kval[i+1]))
    return np.r_[sw+lw-sensible-face[0], face[0]-face[1], face[1:9]-face[2:10], face[9]]
def cover_after_endpoint(p,sigma):
    n=200./max(10.,sigma); f=math.tanh(.1*p); inverse=.5*(math.cos(math.pi*(1-max(f,1e-6))**(1/n))+1)
    return f,p/inverse+p
def integrate(y, par, water, request, cap):
    # Coordinate 11 is the independently integrated external-energy ledger;
    # all conductive faces cancel when summed over the litter + soil column.
    def rhs(_t,z):
        r=rates(z[:11],par,request['forcing'],request['boundary'],water)
        return np.r_[r, r.sum()]
    return solve_ivp(rhs,(0.,1800.),np.r_[y,0.],method='DOP853',rtol=3e-13,atol=1e-14,max_step=cap)
def run(control, asset):
    x=json.loads(Path(control).read_text()); assert digest(asset)==RAW and Path(asset).stat().st_size==9227603
    d=x['days'][0]; clocks=d['cold_snow']['clocks']; assert len(clocks)==48
    if any(c['clock_ordinal'] != i or c['start_epoch_s'] != 1800*i or c['end_epoch_s'] != 1800*(i+1) for i,c in enumerate(clocks)): raise ValueError('48-clock chronology')
    endpoints=[i for i,c in enumerate(clocks) if c['right_endpoint_dry_snow'] is not None]
    if not endpoints or endpoints[0] != 9: raise ValueError('first endpoint chronology')
    par=x['initial']['native_parameters']; seed=x['initial']['mass_temperature_seed']; water=np.array(seed['soil_total_water_kg_m2'],float)
    # The frozen hydraulic input places every layer exactly at field capacity;
    # no rain, snowmelt, or prior floor-drain receipt exists in this prefix.
    # Thus the canonical source hydrology has no liquid ingress/excess edge to
    # evolve here.  Treat a departure as a missing-input/authority boundary,
    # never as permission to manufacture an edge.
    for layer in x['hydraulics']['layers']:
        if abs(layer['theta_m']-layer['field_capacity_m']) > 1e-15 or layer['frozen_water_m'] != 0.: raise ValueError('bare hydraulic initial state')
    cd=par['litter_depth_m']*par['litter_dry_density_kg_m3']*par['litter_specific_heat_j_kg_k']
    y=np.r_[cd*(seed['litter_temperature_k']-TF), [water[i]*(LF+CW*(seed['soil_temperature_k'][i]-TF))+par['soil_depth_m'][i]*(1-par['soil_porosity'][i])*par['soil_solid_heat_capacity_j_m3_k'][i]*(seed['soil_temperature_k'][i]-TF) for i in range(10)]]
    rows=[]; arms=[]; carried={10.:y.copy(),3.:y.copy()}
    for k in range(10):
        c=clocks[k]; assert c['start_epoch_s']==1800*k and c['end_epoch_s']==1800*(k+1)
        req=d['requests'][k//2]; assert req['start_epoch_s'] <= c['start_epoch_s'] and c['end_epoch_s'] <= req['start_epoch_s']+req['duration_s']
        if req['forcing']['rain_kg_m2_s'] != 0. or req['forcing']['ground_snow_kg_m2'] != 0.: raise ValueError('bare hydraulic ingress')
        pair=[]
        for cap in (10.,3.):
            s=integrate(carried[cap],par,water,req,cap)
            if not s.success or s.t[-1] != 1800.: raise ValueError('DOP853 failure')
            pair.append(s.y[:,-1]); carried[cap]=s.y[:11,-1]
        delta=np.abs(pair[0][:11]-pair[1][:11]); closure=float(abs((pair[1][:11].sum()-y.sum())-pair[1][11]))
        if delta.max()>1e-6: raise ValueError(f'bare refinement failure clock {k}: {delta.max()}')
        endpoint=c['right_endpoint_dry_snow']; p=0. if endpoint is None else endpoint['mass_kg_m2']; h=0. if endpoint is None else endpoint['enthalpy_j_m2']
        rows.append({'clock':k,'end_s':c['end_epoch_s'],'litter_enthalpy_j_m2':float(pair[1][0]),'soil_enthalpy_j_m2':[float(v) for v in pair[1][1:11]],'coarse_fine_max_j_m2':float(delta.max()),'energy_closure_residual_j_m2':closure,'endpoint_mass_kg_m2':p,'endpoint_enthalpy_j_m2':h})
        y=pair[1][:11]
        if endpoint is not None:
            f,a=cover_after_endpoint(p,x['cold_support']['cover']['sigma_topo_m'])
            arrival={'mass_kg_m2':p,'enthalpy_j_m2':h,'fraction':f,'history_kg_m2':a,'prior_drainage_kg_m2':0.}
    # Retain each independently evolved terminal column.  The fine arm is not
    # permitted to become a seed for the coarse occupied continuation.
    arm_terminal={str(int(cap)): {'litter_enthalpy_j_m2':float(values[0]),
                                  'soil_enthalpy_j_m2':[float(v) for v in values[1:11]]}
                  for cap,values in carried.items()}
    return {'schema':'openwepp.independent-may-bare-prefix','version':2,'input_sha256':digest(control),'raw_basis_sha256':digest(asset),'arms_s':[10.,3.],'rows':rows,'arm_terminal':arm_terminal,'arrival':arrival,'hydraulic_assertion':'no rain, melt, or floor drainage receipt in clocks 0..9; no hydraulic mass source is admitted'}
if __name__=='__main__':
    import sys; print(json.dumps(run(sys.argv[1],sys.argv[2]),indent=2,sort_keys=True))
