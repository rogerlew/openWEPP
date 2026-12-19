"""Sampled thermal power checks; not a continuous coefficient certificate.

Actual frozen clock52..95 LW inputs, 65 regular common temperatures265..Tf plus an interior value, both angular
levels, every prepared node and every independently solved dense mass. These
checks report distinct dimensional limits and retain worst-input indices.
"""
from pathlib import Path
import hashlib,json
import numpy as np
HERE=Path(__file__).resolve().parent
REPO=HERE.parents[3]
H=6.62607015e-34; C=299792458.; KB=1.380649e-23; SIGMA=5.6703744191844294e-8
TEMPERATURES=np.unique(np.r_[np.linspace(265.,273.15,65),269.7])
FRACTIONS=np.array([.019367890952278866,.1])

def planck(wavelength_um,t):
    wave=wavelength_um*1e-6
    return 2*np.pi*H*C*C/(wave**5*np.expm1(H*C/(KB*wave*t)))*1e-6

def bary(points,nodes):
    weights=(-1.)**np.arange(len(nodes));weights[[0,-1]]*=.5
    result=np.empty((len(points),len(nodes)))
    for i,p in enumerate(points):
        exact=np.flatnonzero(p==nodes)
        if exact.size: result[i]=0;result[i,exact[0]]=1
        else:
            row=weights/(p-nodes);result[i]=row/row.sum()
    return result

def powers(path,lws):
    with np.load(path) as data:
        nodes=data['nodes']; raw=data['primitive']; mass=data['mass']; residuals=data['residuals']
        if not np.isfinite(raw).all() or not np.isfinite(residuals).all():raise ValueError('nonfinite raw')
        if np.abs(residuals).max()>1e-8:raise ValueError('raw residual')
        r,t,a=raw[...,4],raw[...,3],raw[...,2]
        if np.any(r<0) or np.any(t<0) or np.any(a<0) or np.any(r+t>1):raise ValueError('passivity')
        d=1-.04*r
        factors=np.stack(((1-r-t)*(1+.04*t/d),.96*t/d,a*(1+.04*t/d)),axis=-1)
        spectra=np.array([nodes[:,1]*(planck(nodes[:,0],(lw/SIGMA)**.25)-planck(nodes[:,0],temp)) for lw in lws for temp in TEMPERATURES])
        values=(spectra@factors.reshape(len(nodes),-1)).reshape(len(lws),len(TEMPERATURES),2,len(mass),3)
        return mass,values,float(np.abs(residuals).max())

def measure(delta,limit):
    idx=np.unravel_index(np.abs(delta).argmax(),delta.shape);maximum=float(np.abs(delta[idx]))
    return {'max_w_m2':maximum,'limit_w_m2':limit,'worst_index':list(map(int,idx)),'pass':maximum<=limit}

def main():
    control=REPO/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
    wire=json.loads(control.read_text());lws=np.unique([r['forcing']['lw_down_w_m2'] for r in wire['days'][1]['requests'][2:]])
    paths=[HERE/f'unresolved-common-node-thermal-order{k}-raw.npz' for k in (16,32)]
    paths.append(HERE/'unresolved-common-node-dense-thermal-order32-raw.npz')
    low,high,dense=[powers(p,lws) for p in paths]
    if not np.array_equal(low[0],high[0]):raise ValueError('mass pair')
    dense_matrix=bary(dense[0],high[0]); prepared_dense=np.einsum('dm,ltamr->ltadr',dense_matrix,high[1])
    scale=FRACTIONS[:,None,None,None,None]
    checks={
      'spectral_receiver_pair':measure(scale*(low[1][:,:,1,:,:2]-high[1][:,:,1,:,:2])[None],1e-6/1800),
      'angular_receivers_prepared':measure(scale*(high[1][:,:,0,:,:2]-high[1][:,:,1,:,:2])[None],1e-6),
      'angular_receivers_dense':measure(scale*(dense[1][:,:,0,:,:2]-dense[1][:,:,1,:,:2])[None],1e-6),
      'dense_interpolation_receivers':measure(scale*(prepared_dense[:,:,1,:,:2]-dense[1][:,:,1,:,:2])[None],1e-4),
      'face_integral_absorption_prepared':measure(FRACTIONS[:,None,None,None]*(high[1][:,:,1,:,0]-high[1][:,:,1,:,2])[None],1e-8),
      'face_integral_absorption_dense':measure(FRACTIONS[:,None,None,None]*(dense[1][:,:,1,:,0]-dense[1][:,:,1,:,2])[None],1e-8),
    }
    result={'evidence':'sampled receiver-power qualification; coefficient truncation, continuous bounds, outside-band omission and trajectory remain separate','source_sha256':{str(p.relative_to(REPO)):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths+[control,Path(__file__)]},'lws_w_m2':lws.tolist(),'temperature_k':TEMPERATURES.tolist(),'cover_fraction':FRACTIONS.tolist(),'prepared_mass':high[0].tolist(),'dense_mass':dense[0].tolist(),'index_order_receivers':['cover','LW','temperature','mass','receiver'],'raw_max_residuals':[x[2] for x in (low,high,dense)],'checks':checks}
    (HERE/'unresolved-thermal-sampled-qualification.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(checks,indent=2),flush=True)
    if not all(c['pass'] for c in checks.values()):raise SystemExit(1)
if __name__=='__main__':main()
