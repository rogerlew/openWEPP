"""Dry, fixed-state common-node radiation readback on the June runner hours."""
import contextlib
import io
import json
import math
import re
import runpy
import sys
from functools import lru_cache
from pathlib import Path

import mpmath as mp
from dry_bands import M, check_file, hours, optics, require, tol, unit_response

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[2]/"20261208-fractional-snow-thin-snow-coupled-feasibility-001/artifacts/primary-sources/SnowSnicarMod.F90"
THERMAL = HERE.parent/"broadband/energy1/heat.jsonl"
SUN = HERE.parent/"june/daylight.py"
MASSES = (0.,1e-12,1e-9,1e-6,.001,.1)
ALPHA = tuple(map(M, ("0.10","0.10","0.18","0.18")))


def weights():
    check_file(SOURCE, "b88800d933c158ee4416d397ead0c067dbb20c5bfab28ca835c73848a9836a7a")
    rows = SOURCE.read_text().splitlines()
    for first in (463,470):
        values = []
        for j in range(5):
            match = re.fullmatch(r"\s*flx_wgt\((\d)\) = ([0-9.]+)_r8", rows[first+j-1])
            require(match and int(match[1]) == j+1, "CTSM flux weights")
            values.append(M(match[2]))
        require(values[0]==1 and min(values)>0, "nonpositive weight")
        yield tuple(w/sum(values[1:]) for w in values[1:])


def direction(elevation, hour, samples_per_sec):
    # Effective cosine for uniform direct normal irradiance during daylight.
    n = 3600*samples_per_sec
    mus = [math.sin(math.radians(elevation(60*(hour+(i+.5)/n)))) for i in range(n)]
    daylight = [mu for mu in mus if mu>0]
    require(daylight, "beam without daylight")
    return M(math.fsum(mu*mu for mu in daylight)/math.fsum(daylight))


def validate_tails(record):
    bounds = record["tail_bounds"]
    sky = record["sky_tails"]
    node = record["node_tails"]
    require(len(bounds)==len(sky)==len(node)==2, "tail count")
    for a,b,triplet in zip(sky,node,bounds,strict=True):
        require(len(triplet)==3 and all(mp.isfinite(M(x)) and M(x)>=0 for x in (a,b)), "tail support")
        d = M(".4")*(M(a)-M(b)) if record["mass"] else M(0)
        expected = [(0,d),(-M(".96")*d,M(".04")*d),(-M(".96")*d,M(".04")*d)]
        for pair, endpoints in zip(triplet,expected,strict=True):
            require(len(pair)==2, "tail pair")
            low,high = map(M,pair)
            require(mp.isfinite(low) and mp.isfinite(high) and low<=0<=high, "tail interval")
            require(abs(low-min(endpoints))<=tol and abs(high-max(endpoints))<=tol, "tail containment")


def validate_inventory(records):
    expected = {(i,m,t) for i in range(24) for m in MASSES for t in (M(265), M("273.15"))}
    require(set(records)==expected, "thermal inventory")


def thermal(lw):
    check_file(THERMAL, "a357bcd4495d157f2ff299760c83f2b6409e66705485b5ea17ac1d12698a3f18")
    records = {}
    for line in THERMAL.read_text().splitlines():
        r = json.loads(line)
        i = r["index"]
        if r["order"]!=16 or r["level"]!=1 or i>=24:
            continue
        key = (i, r["mass"], M(r["target"]))
        require(key not in records and abs(M(r["lw"])-lw[i])<tol, "LW clock")
        validate_tails(r)
        records[key] = r
    validate_inventory(records)
    return records


def run(export, output):
    check_file(SUN,"c6f3957882c8f968ff3766dccc350bb83d25e6a16ae71670bfee101284bd17d2")
    with contextlib.redirect_stdout(io.StringIO()):
        elevation = runpy.run_path(str(SUN))["elevation"]
    fields = list(hours(export))
    lw = [M(float(s.split()[6])) for s in export.read_text().splitlines() if s.startswith("hour ")]
    heat = thermal(lw)
    props = tuple(optics())
    nir = tuple(weights())
    sigma = 2*mp.pi**5*M("1.380649e-23")**4/(15*M("6.62607015e-34")**3*299792458**2)

    @lru_cache(maxsize=None)
    def group(mass, j, mu):
        # Keep beam and diffuse lookup tables separate, including VIS.
        w = (M(1),) if j<2 else nir[j%2]
        bands = props[j%2][:1] if j<2 else props[j%2][1:]
        parts = [unit_response(c, M(mass), j%2==0, mu, ALPHA[j]) for c in bands]
        delta = tuple(mp.fdot(w,col) for col in zip(*parts, strict=True))
        shares = (delta[0],1-ALPHA[j]+delta[1],ALPHA[j]+delta[2])
        require(min(shares)>=0 and abs(sum(shares)-1)<tol, "group allocation")
        return shares

    def solar(row, mass, mu):
        terms = [M(0)]*3
        for j, flux in enumerate(row):
            if flux==0:
                continue
            shares = group(mass, j, mu if j%2==0 else M(1))
            require(abs(flux*sum(shares)-flux)<tol, "group closure")
            for k, share in enumerate(shares):
                terms[k] += flux*share
        return terms

    direction_error = receipt_error = closure = M(0)
    peaks = {m:[M(0)]*3 for m in MASSES}
    with output.open("x") as out:
        for i, values in enumerate(fields):
            row = tuple(M(float(x)) for x in values)
            beam = row[0]+row[2]
            coarse, fine = (tuple(direction(elevation,i,n) for n in (1,2))
                            if beam else (None,None))
            if beam:
                direction_error = max(direction_error,abs(coarse-fine))
            base = mp.fdot(row, [1-a for a in ALPHA])
            for m in MASSES:
                sw = solar(row,m,fine)
                trial = solar(row,m,coarse)
                receipt_error = max(receipt_error, *(abs(x-y) for x,y in zip(sw,trial,strict=True)))
                for t in (M(265),M("273.15")):
                    r = heat[i,m,t]
                    ls,ll,ln = map(M,r["power"])
                    bare = base+M(".96")*(lw[i]-sigma*t**4)
                    offset = M(".96")*(M("5.670374419e-8")-sigma)*t**4
                    snow,floor,net = sw[0]+ls,sw[1]+ll,sum(row)-sw[2]+ln
                    closure = max(closure,abs(snow+floor-net),abs(bare-base-M(r["bare"])))
                    if m==0:
                        require(snow==0 and abs(floor-bare)<tol,"dry absence")
                    for k, value in enumerate((snow, floor-bare, net-bare)):
                        peaks[m][k] = max(peaks[m][k],abs(value))
                    print(json.dumps(dict(hour=i+1,kg_m2=m,node_K=str(t),beam_cosine=str(fine) if beam else None,
                         solar=list(map(str,sw)), central=list(map(str,(snow,floor,net))),tail_bounds=r["tail_bounds"],
                         si_minus_native_bare=str(offset)),sort_keys=True),file=out)
    print("peak cosine refinement",float(direction_error),"recipient W/m2",float(receipt_error),"closure W/m2",float(closure))
    require(direction_error<M("1e-7") and receipt_error<M("1e-4") and closure<tol,"boundary verification")
    for m in MASSES:
        print(m,*(mp.nstr(x,10) for x in peaks[m]))
    for k in range(3):
        require(peaks[1e-12][k]<peaks[1e-9][k]<peaks[1e-6][k],"thin response")
    print("PASS 288 dry states, central fluxes with separate thermal tail intervals")


if __name__ == "__main__":
    run(Path(sys.argv[1]),Path(sys.argv[2]))

