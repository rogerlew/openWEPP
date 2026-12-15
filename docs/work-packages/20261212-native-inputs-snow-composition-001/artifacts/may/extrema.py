"""Acquire or replay the original GFS node's interval extrema."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import sys
import eccodes as ec
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[3] / "20261210-native-ground-default-adoption-001/artifacts/spatial"))
import acquire as a

day = sys.argv[1]
root = Path(__file__).resolve().parent
a.CACHE = root.parent/"snow-input"/"cache"
root.mkdir(exist_ok=True)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def extract(hour):
    idx = root / f'{hour}.idx'
    if '--fetch' in sys.argv:
        idx.write_bytes(a.get_index(day, hour)[0])
    lines = idx.read_text().splitlines()
    offsets = [int(row.split(':')[1]) for row in lines]
    blocks = []
    for kind in ('max', 'min'):
        tail = f':T{kind.upper()}:2 m above ground:{hour-6}-{hour} hour {kind} fcst:'
        pos, = [i for i, line in enumerate(lines) if line.endswith(tail)]
        blocks.append((f'{hour}-{kind}', pos, pos+1))
    output = []
    for name, start, stop in blocks:
        path = root / (name+'.grib2')
        if '--fetch' in sys.argv:
            path.write_bytes(a.range_get(a.source_url(day, hour), offsets[start], offsets[stop]-1))
        if path.stat().st_size != offsets[stop]-offsets[start]:
            raise ValueError(path)
        output.append((name, digest(path.read_bytes()), digest(idx.read_bytes())))
        with path.open('rb') as file:
            for i in range(start, stop):
                msg = ec.codes_grib_new_from_file(file)
                try:
                    nearest = ec.codes_grib_find_nearest(msg, a.LAT, a.LON_EAST)[0]
                    metadata = [ec.codes_get(msg,k) for k in ('dataDate','dataTime','startStep','endStep','stepType')]
                    if (nearest.index != 1230876 or nearest.value == ec.codes_get(msg,'missingValue')
                            or metadata != [int(day),0,max(0,hour-6),hour,kind_from(name)]):
                        raise ValueError((i,metadata))
                    output.append((lines[i], nearest.value))
                finally:
                    ec.codes_release(msg)
            if file.read(1):
                raise ValueError('trailing bytes')
    return output


def kind_from(name):
    return name.split('-')[1]


with ThreadPoolExecutor(4) as pool:
    for result in pool.map(extract, range(6,25,6)):
        for row in result:
            print(*row)
