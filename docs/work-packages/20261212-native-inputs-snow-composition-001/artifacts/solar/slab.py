"""Boundary form of the finite-layer NIR reference, including absorption."""
import mpmath as mp
from finite_optics import OpticalDomainError, TransportResult


def require(ok, message):
    if not ok:
        raise OpticalDomainError(message)


def join(upper, lower):
    """Return combined response and both incident-field maps."""
    denominator = 1-(lower[2,:2]*upper[:2,2])[0]
    require(denominator > 0, 'nonpositive multiple-reflection denominator')
    # Solve the internal interface for each of three external unit inputs.
    top = mp.eye(3)
    top[2,:2] = lower[2,:2]*upper[:2,:2]/denominator
    top[2,2] = lower[2,2]/denominator
    bottom = mp.eye(3)
    bottom[:2,:] = upper[:2,:]*top
    result = mp.matrix(4,3)
    result[:2,:] = lower[:2,:]*bottom
    result[2,:] = upper[2,:]*top
    result[3,:] = upper[3,:]*top + lower[3,:]*bottom
    return result,top,bottom


def response(layer, mu):
    tau,w,g = map(mp.mpf,(layer.tau,layer.omega,layer.g))
    require(all(mp.isfinite(v) for v in (tau,w,g)) and tau>=0 and 0<=w<=1 and 0<=g<1,
            'unsupported layer')
    a = 1-w*g*g
    require(a>0,'delta scaling')
    x,o,b = a*tau,w*(1-g*g)/a,g/(1+g)
    root = mp.sqrt(3)
    p,q,c = root*(2-o*(1+b))/2,root*o*(1-b)/2,(1-root*b*mu)/2
    # Transfer order D, B, U, cumulative absorption.
    G = mp.matrix([[-p,o*(1-c)/mu,q,0],
                   [0,-1/mu,0,0],
                   [-q,-o*c/mu,p,0],
                   [root*(1-o),(1-o)/mu,root*(1-o),0]])*x
    norm = mp.mnorm(G,mp.inf)
    count = 0
    while norm>1:
        norm /= 2
        count += 1
    T = mp.expm(G/(2**count))
    require(T[2,2]>0,'singular upward transfer')
    # Recover top U from prescribed base U before composing slabs.
    incident = mp.eye(3)
    incident[2,:2] = -T[2,:2]/T[2,2]
    incident[2,2] = 1/T[2,2]
    out = T[:,:3]*incident
    out[2,:] = incident[2,:]
    for _ in range(count):
        out,_,_ = join(out,out)
    return out


@mp.workdps(70)
def boundary_response(layers,mu,albedo,direct_top,diffuse_top):
    mu,alpha,beam,diffuse = map(mp.mpf,(mu,albedo,direct_top,diffuse_top))
    require(all(mp.isfinite(x) for x in (mu,alpha,beam,diffuse)) and
            0<mu<=1 and 0<=alpha<=1 and min(beam,diffuse)>=0,'boundary')
    layers = tuple(layers)
    f = mp.mpf(layers[0].fraction) if layers else mp.mpf(1)
    require(0<f<=1 and all(layer.fraction==f for layer in layers),'cover')
    for layer in layers:
        wave = layer.wavelength_m
        require(wave==layers[0].wavelength_m and
                (wave is None or (mp.isfinite(wave) and .9e-6<=wave<=1.7e-6)), 'wavelength')
    # Downward rows at the floor are readbacks before surface absorption.
    stack = mp.matrix([[1,0,0],[0,1,0],[alpha,alpha,0],[0,0,0]])
    maps = []
    for layer in reversed(layers):
        slab = response(layer,mu)
        stack,top,bottom = join(slab,stack)
        maps.append((slab,top,bottom))
    incoming = mp.matrix([diffuse,beam,0])
    down,unscattered,up,integral = stack*incoming
    total = diffuse+beam
    receipts = []
    tol = mp.mpf('1e-40')
    for slab,top,bottom in reversed(maps):
        d,b,u = top*incoming
        out_d,out_b,out_u,absorbed = slab*top*incoming
        require(all(mp.isfinite(v) and v>=0 for v in (d,b,u,out_d,out_b,out_u,absorbed)),
                'negative or nonfinite radiation')
        power = f*((d+b-out_u)-(out_d+out_b-u))
        require(abs(power-f*absorbed)<=tol,'layer energy')
        receipts.append((power,f*absorbed))
        incoming = bottom*incoming
    covered = down+unscattered
    bare = (1-alpha)*total
    floor = f*covered+(1-f)*total
    net = f*(total-up)+(1-f)*bare
    floor_net = (1-alpha)*floor
    absorbed = mp.fsum(x for _,x in receipts)
    require(abs(net-floor_net-absorbed)<=tol and abs(absorbed-f*integral)<=tol,'stack energy')
    return TransportResult(net,floor_net,floor,net-floor_net,absorbed,alpha*floor,tuple(receipts))
