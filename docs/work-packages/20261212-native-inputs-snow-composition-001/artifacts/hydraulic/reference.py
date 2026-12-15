"""Compute the declared June sensitivity inputs independently in decimal."""
from decimal import Decimal as D, getcontext
from pathlib import Path

getcontext().prec = 55
rows = [list(map(D, line.split())) for line in
        (Path(__file__).resolve().parents[1]/'june/point.txt').read_text().splitlines()[11:]]
assert len(rows) == 24 and all(len(r) == 11 for r in rows)
vis = sum(r[7]+r[8] for r in rows)*3600
nir = sum(r[9]+r[10] for r in rows)*3600
temps = [r[0]-D('273.15') for r in rows]
tk = (min(temps)+max(temps))/2+273
delta = (D('21.255')-5304/tk).exp()*5304/tk**2
net = (vis*D('.90')+nir*D('.82'))/41840
eu = D('.00128')*net/D('58.3')*delta/(delta+D('.68'))
print('sample C',min(temps),max(temps),'VIS NIR J/m2',vis,nir)
print('salb',1-net*41840/(vis+nir),'Eu m',eu)
