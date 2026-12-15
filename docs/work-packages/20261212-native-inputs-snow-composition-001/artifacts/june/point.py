"""Prepare the checked model column and the hourly surface operands for replay."""
from pathlib import Path
from fractions import Fraction as F
import json,sys
root=Path(__file__).resolve().parents[2]/'inputs/summer'
sys.path.insert(0,str(root))
from custody import verify
verify()
log=(root/'first.log').read_text().splitlines()
temps=[F(l.split()[-1]) for l in log if ':TSOIL:' in l]
depths=[0,5,10,20,30,50,70,90,105,122,142]
grid=[0,10,40,100,200]
assert len(temps)==4 and min(temps)>F('273.15')
print(next(l.split()[-1] for l in log if ':TMP:surface:' in l))
for top,base in zip(depths,depths[1:]):
    parts=[max(0,min(base,b)-max(top,a)) for a,b in zip(grid,grid[1:])]
    assert sum(parts)==base-top
    print(*[x for n,t in zip(parts,temps) if n for x in (n,float(t))])
series={l.split()[0]:list(map(F,l.split()[1:])) for l in log[-7:] if len(l.split())==25}
for i in range(24):
    row=json.loads((root/f'20240630/{i+1}.json').read_text())
    print(*(r['value'] for r in row[:5]),*[float(series[r['field']][i]) for r in row[5:11]])
