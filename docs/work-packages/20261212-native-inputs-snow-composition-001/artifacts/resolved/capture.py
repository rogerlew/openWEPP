"""Reuse the reviewed full-spectrum slab calculation on the resolved mass domain."""
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import resolved_transport as transport
import numpy as np
HERE=Path(__file__).resolve().parent
M=7.5+3.5*np.cos(np.arange(33)*np.pi/32)
# transport.solve uses an explicit 0.4 divisor. Supply 0.4 times covered mass.
transport.MASS=tuple(.4*M)
if __name__=='__main__':
    nodes=transport.rule(16)
    assert np.array_equal(nodes,np.load(HERE.parent/'broadband/first/grid16.npz')['rule'])
    result=np.empty((len(nodes),2,len(M),4))
    with ProcessPoolExecutor(max_workers=8) as pool:
        for i,(meta,levels) in enumerate(pool.map(transport.solve,nodes[:,0],chunksize=3)):
            if i%300==0: print(i,len(nodes),flush=True)
            a=np.asarray(levels)
            assert meta[0]==nodes[i,0] and np.isfinite(a).all() and abs(a[:,:,5:]).max()<=1e-8
            r,d,absorb,t,face=np.moveaxis(a[:,:,:5],2,0)
            r=face
            den=1-.04*r
            result[i]=np.stack([(1-t-r)*(1+.04*t/den),.96*t/den,.96*(1-t-r)/den,absorb*(1+.04*t/(1-.04*face))],axis=-1)
    assert np.all((result>=0)&(result<=1))
    np.savez_compressed(HERE/'thermal.npz',mass=M,result=result,nodes=nodes)
    print('passive',result.shape)
