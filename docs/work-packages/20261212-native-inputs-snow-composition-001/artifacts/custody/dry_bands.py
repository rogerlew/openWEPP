"""Read the native June export and bound dry solar receipts without selecting a spectrum."""
import hashlib
import sys
from dataclasses import replace
from pathlib import Path

import mpmath as mp
import netCDF4
from finite_optics import OpticalProperties
from slab import boundary_response

M = mp.mpf
mp.mp.dps = 70
tol = M("1e-40")
cover = M("0.4")
point = Path("crates/openwepp-runner/src/hillslope/tests03/rme_june.txt")
table = Path("docs/work-packages/20261210-native-ground-default-adoption-001/inputs/snicar/snicar_optics_5bnd_c090915.nc")


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def check_file(path, digest):
    require(hashlib.sha256(path.read_bytes()).hexdigest() == digest, path)


def hours(export):
    check_file(point, "780b2ab912b1c76eb578e7aa8406dab5167a6b069164cdc21d30b5c5df13cc0c")
    rows = [s.split() for s in export.read_text().splitlines() if s.startswith("hour ")]
    require(len(rows) == 24, "missing hours")
    for i, (row, original) in enumerate(zip(rows, point.read_text().splitlines(), strict=True), 1):
        values = tuple(map(M, row[7:11]))
        require(int(row[1]) == i and values == tuple(map(M, original.split()[7:11])), "hour or group mismatch")
        require(all(mp.isfinite(x) and x >= 0 for x in values), "bad shortwave")
        yield values


def optics():
    check_file(table, "a17f1b42616ce0b5c0534ccc0f92c33f0020db574bcc2888d326c7da6b69c305")
    with netCDF4.Dataset(table) as ds:
        for source in ("drc", "dfs"):
            arrays = []
            for key in ("ext_cff_mss", "ss_alb", "asm_prm"):
                var = ds.variables[f"{key}_ice_{source}"]
                require(var.dimensions == ("wvl", "radius_um") and var.shape == (5,1471), "band axes")
                require(not var[:].mask.any(), "missing optical entry")
                arrays.append([M(float(x)) for x in var[:,100-30]])
            yield tuple(zip(*arrays, strict=True))


def unit_response(coeffs, mass, direct, mu, alpha):
    extinction, omega, g = coeffs
    require(extinction > 0 and 0 <= omega <= 1 and 0 <= g < 1, "optics")
    layer = OpticalProperties(extinction*mass/cover, omega, g, cover)
    boundary = (mu, alpha, int(direct), int(not direct))
    result = boundary_response([layer] if mass else [], *boundary)
    half = replace(layer, tau=layer.tau/2)
    split = boundary_response([half,half], *boundary)
    # No interaction before the bare floor or after bare reflection
    # means identical fate. Every other path can change any share by <= 1.
    x = (1-omega*g*g)*layer.tau
    path = x/mu if direct else mp.sqrt(3)*x
    limit = cover*(-mp.expm1(-path) - alpha*mp.exp(-path)*mp.expm1(-mp.sqrt(3)*x))
    shares = (result.absorbed_integral, result.bottom_net, 1-result.top_net)
    require(min(shares)>=0 and abs(sum(shares)-1)<=tol, "tile closure")
    deviations = [a-b for a,b in zip(shares,(0,1-alpha,1-(1-alpha)),strict=True)]
    require(max(map(abs,deviations))<=limit+tol, "first-interaction bound")
    if mass == 0:
        require(result.absorbed_integral == 0 and result.bottom_net == result.top_net == 1-alpha, "bare limit")
    for field in ("absorbed_integral", "bottom_net", "top_net"):
        require(abs(getattr(result,field)-getattr(split,field))<=tol, "split changed response")
    return tuple(deviations)


def run(export):
    fields = list(hours(export))
    props = tuple(optics())
    maxima = []
    print("tile kg/m2, peak upper bounds on absolute snow, floor and reflection changes W/m2")
    for mass in map(M, ("0.1","1e-3","1e-6","1e-9","1e-12","0")):
        bounds = []
        for i, alpha in enumerate(map(M, ("0.10","0.10","0.18","0.18"))):
            direct = i%2 == 0
            cosines = ("0.01","0.6","1") if direct else ("1",)
            responses = [unit_response(c,mass,direct,M(mu),alpha)
                         for c in props[i%2] for mu in cosines]
            bounds.append(tuple(max(map(abs,col)) for col in zip(*responses, strict=True)))
        peaks = tuple(max(mp.fdot(row,column) for row in fields) for column in zip(*bounds,strict=True))
        print(mp.nstr(mass,6), *(mp.nstr(x,12) for x in peaks))
        maxima.append(peaks)
    for col in zip(*maxima[-4:], strict=True):
        require(col[0]>col[1]>col[2]>col[3] and col[3]==0, "thin convergence")
    print("PASS 240 band responses, independent layer integrals and equal splits, 24 runner hours")


if __name__ == "__main__":
    run(Path(sys.argv[1]))

