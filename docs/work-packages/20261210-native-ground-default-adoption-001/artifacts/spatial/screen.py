"""Exact feasibility of two dark hours at a bilinearly sampled GFS site."""
from fractions import Fraction as F
from pathlib import Path
import json

ROOT = Path(__file__).resolve().parent
SITE = (F('43.068584402488334'), F('243.24110665529216'))


class Invalid(ValueError):
    """Bad source metadata or grid."""


class Infeasible(ValueError):
    """Strict source cells do not admit the prescribed site integral."""


def geometry(grid):
    axes = [sorted({F(str(p[j])) for p in grid}) for j in range(2)]
    if len(grid) != 4 or len(set(grid)) != 4 or any(len(axis) != 2 for axis in axes):
        raise Invalid('grid')
    weights = [F(1)] * 4
    for j, (lo, hi) in enumerate(axes):
        if not lo < SITE[j] < hi:
            raise Invalid('site outside cell')
        t = (SITE[j] - lo) / (hi - lo)
        for i, point in enumerate(grid):
            weights[i] *= t if F(str(point[j])) == hi else 1 - t
    return weights


def solve(weights, series):
    # Integral unit is one GRIB quantum times one hour.
    if (len(weights) != 4 or sum(weights) != 1 or min(weights) <= 0
            or len(series) != 4 or any(len(row) != 3 or min(row) < 0 for row in series)):
        raise Invalid('support')
    radii = [F(h, 2) for h in (4, 5, 6)]
    floors, ceilings = [], []
    for row in series:
        lower = max(x - r for x, r in zip(row, radii))
        upper = min(x + r for x, r in zip(row, radii))
        if lower >= upper:
            raise Infeasible('disjoint node cells')
        floors.append(max(F(0), lower))
        ceilings.append(upper)

    def site(values):
        return sum(w * v for w, v in zip(weights, values, strict=True))

    target = site(row[2] for row in series)
    low, high = site(floors), site(ceilings)
    if not low <= target < high:
        raise Infeasible('site outside feasible interval')
    t = F(target - low, high - low)
    solution = [a + t * (b - a) for a, b in zip(floors, ceilings)]
    if any(abs(value-x) >= r for row, value in zip(series, solution)
           for x, r in zip(row, radii)):
        raise Infeasible('open lower boundary')
    if site(solution) != target:
        raise ArithmeticError('failed exact conservation')
    return solution


# Decoded grid identity of the retained June analysis. Do not accept a
# different resolution, a different Gaussian parallel, or a node swap.
NODES = {
    1230876: (43.05238896541755, 243.2812503379874),
    1230875: (43.05238896541755, 243.1640628378246),
    1227804: (43.16953831921985, 243.2812503379874),
    1227803: (43.16953831921985, 243.1640628378246),
}
BANDS = ('VBDSF', 'VDDSF', 'NBDSF', 'NDDSF')
WEIGHTS = geometry(list(NODES.values()))


def code(value, exponent):
    # Require exact inverse decoding and uniqueness of the packed integer.
    step = 2**exponent
    n = round(F(value)*1000/step)
    if (n < 0 or n * step * 0.001 != value
            or any((n+j)*step*0.001 == value for j in (-1,1))):
        raise Invalid('off lattice')
    return n * (step//8)


def unpack(row, day, band, h):
    import re
    start = (h-1)//6*6
    required = dict(Ni=3072, Nj=1536, gridType='regular_gg', iScansNegatively=0,
                    jScansPositively=0, dataDate=int(day), dataTime=0, discipline=0,
                    startStep=start, endStep=h, stepType='avg', parameterCategory=4,
                    parameterNumber=200+BANDS.index(band), units='W m**-2',
                    packingType='grid_complex_spatial_differencing', binaryScaleFactor=3,
                    decimalScaleFactor=3, referenceValue=0)
    exponent = row['metadata']['binaryScaleFactor']
    if exponent not in (3,4) or (h in (4,5,6,28,29,30) and exponent != 3):
        raise Invalid('scale')
    required['binaryScaleFactor'] = exponent
    source = f'https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.{day}/00/atmos/gfs.t00z.sfluxgrbf{h:03}.grib2'
    a, b = row['span']
    if (row['url'] != source or b-a+1 != row['payload_bytes'] or b <= a
            or row['field'] != band or row['field_kind'] != 'mean'
            or not row['index_line'].endswith(f':{a}:d={day}00:{band}:surface:{start}-{h} hour ave fcst:')
            or any(row['metadata'][k] != v for k,v in required.items())
            or any(not re.fullmatch('[0-9a-f]{64}',row[k]) for k in ('index_sha256','payload_sha256'))):
        raise Invalid((day,band,h))
    nodes = row['points']
    if len(nodes) != 4 or {pt['index'] for pt in nodes} != NODES.keys():
        raise Invalid('node set')
    values = {}
    for pt in nodes:
        idx = pt['index']
        if (NODES[idx] != (pt['latitude_deg'], pt['longitude_deg_east'])
                or divmod(idx, 3072) != (pt['y'], pt['x'])):
            raise Invalid('node position')
        values[idx] = code(pt['value'], exponent)
    return [values[idx] for idx in NODES]


def daylight(day):
    # Same NOAA GML fractional-year geometry as the June control. Use the
    # following UTC date for the second day, including the endpoint at 24 h.
    from math import pi, sin, cos, radians, degrees, asin
    from datetime import datetime, timedelta
    from calendar import isleap
    base = datetime.strptime(day,'%Y%m%d')
    def elevation(minute, lat, lon):
        t = base + timedelta(minutes=minute)
        m = t.hour*60 + t.minute
        g = 2*pi/(365+isleap(t.year))*(t.timetuple().tm_yday-1+(m/60-12)/24)
        correction = 229.18*(.000075+.001868*cos(g)-.032077*sin(g)-.014615*cos(2*g)-.040849*sin(2*g))
        d = (.006918-.399912*cos(g)+.070257*sin(g)-.006758*cos(2*g)
             +.000907*sin(2*g)-.002697*cos(3*g)+.00148*sin(3*g))
        a = radians((m+correction+4*(lon-360))/4-180)
        return degrees(asin(sin(radians(lat))*sin(d)+cos(radians(lat))*cos(d)*cos(a)))
    maxima = []
    for offset in (0,1440):
        peak = -90.
        for coords in [*NODES.values(), tuple(map(float,SITE))]:
            # On either side of local midnight the altitude decreases then
            # increases. Sample the dark span at one-minute resolution.
            peak = max(peak,max(elevation(offset+m,*coords) for m in range(240,721)))
            for h in (*range(4), *range(12,24)):
                if max(elevation(offset+m,*coords) for m in (60*h,60*(h+1))) <= 0:
                    raise Invalid(('daylight support', day,offset,h,coords))
        if peak >= -0.833:
            raise Invalid(('unsupported darkness',day,offset,peak))
        maxima.append(peak)
    return maxima


def check(day, source):
    daylight(day)
    result = []
    for start in (0,24):
        for band in BANDS:
            rows = []
            for h in range(4,7):
                key = f'gfs-{day}-00-f{start+h:03}-{band}.json'
                rows.append([h*x for x in unpack(source(key), day, band, start+h)])
            try:
                solve(WEIGHTS, list(zip(*rows, strict=True)))
                result.append('Y')
            except Infeasible as exc:
                result.append('D' if str(exc).startswith('disjoint') else 'X')
    return ''.join(result)


if __name__ == '__main__':
    import sys
    for date in sys.argv[1:]:
        print(date, check(date, lambda key: json.loads((ROOT/'cache'/key).read_bytes())))
