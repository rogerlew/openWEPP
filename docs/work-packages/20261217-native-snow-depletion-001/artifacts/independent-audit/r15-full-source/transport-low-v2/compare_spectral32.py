"""Evaluate the prospectively frozen 16/32 spectral receiver criterion.

Reference-only NumPy calculation; does not invoke production numerical code.
The coefficient bound combines signed receiver contributions before taking the
absolute sum, on each receiver's declared temperature rectangle.
"""
from pathlib import Path
import hashlib
import json
import platform
import numpy as np

HERE = Path(__file__).resolve().parent
H, C, KB = 6.62607015e-34, 299792458.0, 1.380649e-23
SIGMA, TF = 5.6703744191844294e-8, 273.15

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def planck(nodes, temperatures):
    wavelength = nodes[:, 0, None] * 1e-6
    return 2*np.pi*H*C*C / (wavelength**5 * np.expm1(H*C/(KB*wavelength*np.asarray(temperatures)[None, :]))) * 1e-6

def bary(points, nodes):
    weights = (-1.)**np.arange(len(nodes))
    weights[[0, -1]] *= .5
    result = np.empty((len(points), len(nodes)))
    for i, point in enumerate(points):
        exact = np.flatnonzero(point == nodes)
        if len(exact):
            result[i] = 0
            result[i, exact[0]] = 1
        else:
            row = weights / (point-nodes)
            result[i] = row/row.sum()
    return result

def main():
    protocol_path = HERE/'spectral32-r3-pre-run.json'
    frozen = json.loads(protocol_path.read_text())
    p = frozen['protocol']
    files = [HERE/'thermal-low-v2.npz', HERE/'thermal-low-v2-order32.npz']
    if sha(files[0]) != '80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb':
        raise RuntimeError('order16 identity changed')
    raws = []
    expected_mass = 2.5+1.5*np.cos(np.arange(33)*np.pi/32)
    for path in files:
        with np.load(path) as source:
            nodes, factors, mass = (source[k].copy() for k in ('nodes', 'result', 'mass'))
        if not np.array_equal(mass, expected_mass) or not np.isfinite(factors).all():
            raise RuntimeError('invalid raw operand identity/domain')
        raws.append((nodes, factors))
    if [len(x[0]) for x in raws] != [4336, 8672]:
        raise RuntimeError('unexpected spectral node count')
    x = (expected_mass-2.5)/1.5
    z = np.cos(np.arange(17)*np.pi/16)
    xd = np.linspace(-1., 1., p['mass_kg_m2_grid'][2])
    bm = bary(xd, x)
    st = np.linspace(*p['snow_temperature_k_grid'])
    lt = np.linspace(*p['litter_temperature_k_grid'])
    sn = (265+TF)/2+(TF-265)/2*z
    ln = 292.5+27.5*z

    def component(raw, channel, offset, temperatures):
        nodes, factors = raw
        weights = p['cover_fraction']*nodes[:,1,None]*(planck(nodes, temperatures)-planck(nodes, [TF]))
        return (factors[:,1,:,channel]-offset).T @ weights

    def delta(channel, offset, temperatures):
        return component(raws[0], channel, offset, temperatures)-component(raws[1], channel, offset, temperatures)

    def fit(values):
        temp = np.polynomial.chebyshev.chebfit(z, values.T, 16).T
        return np.polynomial.chebyshev.chebfit(x, temp, 32)

    dense = {name: bm@delta(channel,offset,t) for name,channel,offset,t in
             [('as',0,0.,st), ('cs',2,0.,st), ('bl',1,.96,lt), ('cl',2,0.,lt)]}
    coeff = {name: fit(delta(channel,offset,t)) for name,channel,offset,t in
             [('as',0,0.,sn), ('cs',2,0.,sn), ('bl',1,.96,ln), ('cl',2,0.,ln)]}
    dense_max = dict(snow=0., litter=0.)
    norm_max = dict(snow=0., litter=0.)
    records = []
    for lw in p['actual_may_longwave_w_m2']:
        sky = (lw/SIGMA)**.25
        ba, bb = delta(0,0.,[sky])[:,0], delta(1,.96,[sky])[:,0]
        ca = np.polynomial.chebyshev.chebfit(x,ba,32)
        cb = np.polynomial.chebyshev.chebfit(x,bb,32)
        cs = np.zeros((33,17,17)); cl = np.zeros_like(cs)
        cs[:,0,0] += ca
        cs[:,:,0] -= coeff['as']+coeff['cs']
        cs[:,0,:] += coeff['cl']
        cl[:,0,0] += cb
        cl[:,0,:] -= coeff['bl']+coeff['cl']
        cl[:,:,0] += coeff['cs']
        norms = dict(snow=float(np.abs(cs).sum()), litter=float(np.abs(cl).sum()))
        ds = (bm@ba)[:,None,None]-dense['as'][:,:,None]-dense['cs'][:,:,None]+dense['cl'][:,None,:]
        dl = (bm@bb)[:,None,None]-dense['bl'][:,None,:]-dense['cl'][:,None,:]+dense['cs'][:,:,None]
        maxima = dict(snow=float(np.abs(ds).max()), litter=float(np.abs(dl).max()))
        for receiver in dense_max:
            dense_max[receiver] = max(dense_max[receiver], maxima[receiver])
            norm_max[receiver] = max(norm_max[receiver], norms[receiver])
        records.append(dict(lw_down_w_m2=lw, dense=maxima, coefficient_bound=norms))
    predicates = {receiver: dense_max[receiver] <= limit and norm_max[receiver] <= limit
                  for receiver, limit in p['receiver_limits_w_m2'].items()}
    report = dict(method=__doc__, protocol=p, protocol_sha256=sha(protocol_path),
                  script_sha256=sha(Path(__file__)), inputs_sha256={str(f):sha(f) for f in files},
                  environment=dict(python=platform.python_version(),numpy=np.__version__),
                  dense_receiver_max_w_m2=dense_max, coefficient_sum_bound_w_m2=norm_max,
                  per_forcing=records, predicate_pass=predicates,
                  spectral_status='PASS' if all(predicates.values()) else 'FAIL',
                  scope='Spectral criterion only; independent review and other numerical/physical predicates remain required.')
    print(json.dumps(report,indent=2,sort_keys=True))

if __name__ == '__main__':
    main()
