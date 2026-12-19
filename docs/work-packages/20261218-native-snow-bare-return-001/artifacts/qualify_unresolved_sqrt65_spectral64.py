"""Independent sampled tensor checks for the prospectively frozen sqrt65 basis.

Uses barycentric tensor evaluation, distinct from Rust's coefficient solve.
This does not itself certify continuous polynomial signs or outside-band bounds.
"""
from pathlib import Path
import hashlib,json
import numpy as np
HERE=Path(__file__).resolve().parent
REPO=HERE.parents[3]
H=6.62607015e-34; C=299792458.; KB=1.380649e-23; SIGMA=5.6703744191844294e-8
TN=292.5+27.5*np.cos(np.arange(17)*np.pi/16)
TE=np.unique(np.r_[np.linspace(265.,320.,129),273.15])
ETA=np.linspace(-1.,1.,257)
COVER=.1

def planck(wave_um,temperatures):
    w=wave_um[None,:]*1e-6;t=np.asarray(temperatures)[:,None]
    return 2*np.pi*H*C*C/(w**5*np.expm1(H*C/(KB*w*t)))*1e-6

def bary(points,nodes):
    weights=(-1.)**np.arange(len(nodes));weights[[0,-1]]*=.5
    out=np.empty((len(points),len(nodes)))
    for i,p in enumerate(points):
        exact=np.flatnonzero(p==nodes)
        if exact.size:out[i]=0;out[i,exact[0]]=1
        else:
            row=weights/(p-nodes);out[i]=row/row.sum()
    return out

def capture(path,lws):
    with np.load(path) as data:
        mass=data['mass'];nodes=data['nodes'];v=data['primitive'];res=data['residuals']
        if not np.isfinite(v).all() or not np.isfinite(res).all():raise ValueError('nonfinite primitive')
        residual=float(np.abs(res).max())
        if residual>1e-8:raise ValueError(('primitive residual',residual))
        r,t,a=v[...,4],v[...,3],v[...,2]
        if np.any(r<0) or np.any(t<0) or np.any(a<0) or np.any(r+t>1):raise ValueError('raw passivity')
        den=1-.04*r
        factors=np.stack(((1-r-t)*(1+.04*t/den),.96*t/den-.96,.96*(1-r-t)/den,a*(1+.04*t/den)),axis=-1)
        temperatures=np.r_[TN,TE]
        spectrum=planck(nodes[:,0],np.r_[(lws/SIGMA)**.25,temperatures])*nodes[None,:,1]
        integ=(spectrum@factors.reshape(len(nodes),-1)).reshape(len(lws)+len(temperatures),2,len(mass),4)
        sky=integ[:len(lws)]; material=integ[len(lws):]
        powers=COVER*(sky[:,None]-material[None])
        return {'mass':mass,'eta':2*np.sqrt(mass)-1,'node':powers[:,:17], 'eval':powers[:,17:], 'raw_residual':residual}

def tensor(values,mass_matrix,temp_matrix):
    # values: LW x temp x mass x component; no receiver cancellation.
    return np.einsum('at,ltmc,bm->labc',temp_matrix,values,mass_matrix,optimize=True)

def measure(delta,limit):
    i=np.unravel_index(np.abs(delta).argmax(),delta.shape)
    value=float(np.abs(delta[i]))
    return {'max_w_m2':value,'limit_w_m2':limit,'worst_index':list(map(int,i)),'pass':value<=limit}

def main():
    control=REPO/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
    wire=json.loads(control.read_text())
    lws=np.unique([r['forcing']['lw_down_w_m2'] for r in wire['days'][1]['requests'][2:]])
    paths=[HERE/f'unresolved-common-node-sqrt65-thermal-order{k}-raw.npz' for k in (32,64)]
    paths.append(HERE/'unresolved-common-node-dense-thermal-order32-raw.npz')
    low,high,dense=[capture(p,lws) for p in paths]
    expected=(.5+.5*np.cos(np.arange(64,-1,-1)*np.pi/64))**2
    if not np.array_equal(low['mass'],high['mass']) or not np.array_equal(expected,high['mass']):raise ValueError('canonical grid identity')
    bm=bary(ETA,high['eta']);bc=bary(ETA,high['eta'][::2]);bt=bary(TE,TN);btc=bary(TE,TN[::2])
    fine=tensor(high['node'][:,:,1],bm,bt)
    mass_coarse=tensor(high['node'][:,:,1,::2],bc,bt)
    temp_coarse=tensor(high['node'][:,::2,1],bm,btc)
    both_coarse=tensor(high['node'][:,::2,1,::2],bc,btc)
    dense_prepared=tensor(high['node'][:,:,1],bary(dense['eta'],high['eta']),bt)
    on_grid=np.any(dense['mass'][:,None]==high['mass'][None,:],axis=1)
    checks={
      'mass_axis':measure(fine-mass_coarse,1e-4),
      'temperature_axis':measure(fine-temp_coarse,1e-4),
      'combined_diagnostic':measure(fine-both_coarse,1e-4),
      'spectral_pair':measure(low['eval'][:,:,1]-high['eval'][:,:,1],1e-6/1800),
      'angular_prepared_nodes':measure(high['eval'][:,:,0]-high['eval'][:,:,1],1e-6),
      'angular_independent_dense':measure(dense['eval'][:,:,0]-dense['eval'][:,:,1],1e-6),
      'dense_tensor_all':measure(dense_prepared-dense['eval'][:,:,1],1e-4),
      'dense_tensor_off_grid':measure((dense_prepared-dense['eval'][:,:,1])[:,:,~on_grid],1e-4),
      'face_integral_prepared':measure(high['eval'][:,:,1,:,0]-high['eval'][:,:,1,:,3],1e-8),
      'face_integral_dense':measure(dense['eval'][:,:,1,:,0]-dense['eval'][:,:,1,:,3],1e-8),
    }
    node_readback=tensor(high['node'][:,:,1],bary(high['eta'],high['eta']),bary(TN,TN))-high['node'][:,:,1]
    checks['all_node_readback']=measure(node_readback,1e-12)
    result={'evidence':'sampled independent tensor reconstruction, not continuous sign/outside-band certification or production execution','source_sha256':{str(p.relative_to(REPO)):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths+[control,Path(__file__)]},'components':['snow','floor_change_from_bare','exchange_kernel','integral_snow'],'receiver_index_order':['LW','temperature','mass','component'],'cover_fraction':COVER,'lws_w_m2':lws.tolist(),'temperature_evaluation_k':TE.tolist(),'eta_evaluation':ETA.tolist(),'dense_mass':dense['mass'].tolist(),'dense_off_grid_mask':(~on_grid).tolist(),'raw_residuals':[x['raw_residual'] for x in (low,high,dense)],'checks':checks}
    (HERE/'unresolved-sqrt65-spectral64-qualification.json').write_text(json.dumps(result,indent=2)+'\n')
    # Compact independent prepared receiver fixtures for a Rust evaluator check.
    rows=[]
    physical_indices=np.flatnonzero(TE<=273.15)
    golden_temperatures=(physical_indices[0],physical_indices[len(physical_indices)//2],physical_indices[-1])
    for li in sorted({0,len(lws)//2,len(lws)-1}):
        for ti in golden_temperatures:
            for mi in (0,1,32,128,255,256):
                m=((ETA[mi]+1)/2)**2
                snow,delta=fine[li,ti,mi,:2]
                if m==0.:snow=delta=0.
                bare=.96*(lws[li]-SIGMA*TE[ti]**4)
                rows.append({'lw_down_w_m2':float(lws[li]),'node_temperature_k':float(TE[ti]),'covered_mass_kg_m2':float(m),'cover_fraction':COVER,'snow_w_m2':float(snow),'litter_delta_w_m2':float(delta),'litter_total_w_m2':float(bare+delta)})
    (HERE/'unresolved-sqrt65-spectral64-prepared-golden.json').write_text(json.dumps({'status':'reference fixture; production comparison pending','rows':rows},indent=2)+'\n')
    print(json.dumps(checks,indent=2),flush=True)
    if not all(x['pass'] for x in checks.values()):raise SystemExit(1)
if __name__=='__main__':main()
