"""Independent full-basis solar checks under frozen NG45 sqrt65 protocol."""
from pathlib import Path
import hashlib,json,struct
import numpy as np
from qualify_unresolved_sqrt65 import bary
HERE=Path(__file__).resolve().parent
REPO=HERE.parents[3]
def metric(delta,limit):
    i=np.unravel_index(np.abs(delta).argmax(),delta.shape)
    value=float(np.abs(delta[i]))
    return dict(max_w_m2=value,limit_w_m2=limit,worst_index=list(map(int,i)),passed=value<=limit)
def main():
    source=HERE/'unresolved-solar-source.json'; raw=HERE/'unresolved-solar-raw.npz'
    contexts=json.loads(source.read_text())['contexts']
    asset=REPO/'crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin'
    data=asset.read_bytes()
    if hashlib.sha256(data).hexdigest()!='183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7': raise ValueError('V1 custody')
    weights=np.array(struct.unpack('<8d',data[-64:])).reshape(2,4)
    with np.load(raw) as z:
        mass=z['mass']; dense=z['dense_mass']; mus=z['mu']; nodes=z['nodes']; hold=z['dense']
    eta=2*np.sqrt(mass)-1; de=2*np.sqrt(dense)-1; xe=np.linspace(-1,1,1025)
    evaluate=lambda b,v:np.einsum('xm,umdbc->uxdbc',b,v)
    fine=evaluate(bary(xe,eta),nodes)
    coarse=evaluate(bary(xe,eta[::2]),nodes[:,::2])
    densefit=evaluate(bary(de,eta),nodes)
    checks={}; rows=[]
    for context in contexts:
        groups=np.asarray(context['groups_w_m2'])
        if not np.any(groups):continue
        ui=np.flatnonzero(mus==context['mu'])
        if len(ui)!=1:raise ValueError('solar context identity')
        ui=int(ui[0]); power=np.empty((2,5))
        power[:,0]=groups[:2];power[:,1:]=groups[2:,None]*weights
        scale=.1*power[None,:,:,None]
        rows.append({'clock_ordinal':context['clock_ordinal'],'mass_axis':metric((fine[ui]-coarse[ui])*scale,1e-4),'dense':metric((densefit[ui]-hold[ui])*scale,1e-4)})
    checks['all_node_readback']=metric(evaluate(bary(eta,eta),nodes)-nodes,1e-12)
    checks['bare_endpoint']=metric(nodes[:,0,:,:,:2],1e-12)
    checks['unitmass_endpoint']=metric(evaluate(bary([1.],eta),nodes)[:,0]-nodes[:,-1],1e-12)
    checks['closure']=metric(fine.sum(axis=-1)-np.array([.1,.18,.18,.18,.18])[None,None,None,:],1e-12)
    result={'evidence':'sampled independent barycentric reconstruction; continuous sign and deployed Rust comparison remain separate','source_sha256':{str(p.relative_to(REPO)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (source,raw,asset,Path(__file__))},'cover_fraction':.1,'dimension_order':['mass','direction','band','receiver'],'receiver':['snow','litter_delta','reflected'],'nir_weights':weights.tolist(),'per_clock':rows,'checks':checks,'coefficient_omission':'zero: full degree64 retained','sampled_min_snow_reflected':float(fine[...,[0,2]].min())}
    result['passed']=all(v['passed'] for v in checks.values()) and all(r[k]['passed'] for r in rows for k in ('mass_axis','dense'))
    (HERE/'unresolved-solar-sampled-qualification.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))
    if not result['passed']:raise SystemExit(1)
if __name__=='__main__':main()
