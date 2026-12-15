"""Diagnose only the sign of the first occupied vapor flux at 05 UTC."""
from math import exp, hypot, log
from pathlib import Path
import json
import sys

raw = Path(sys.argv[1])
snow = json.loads(raw.read_bytes())['snow']
forcing = Path(__file__).resolve().parent.parent / 'snow-input/point.txt'
air, q, u, v, p, rate, lw, *sw = map(float, forcing.read_text().splitlines()[5].split())
# Match native_ground.rs qsat over ice at the stored layer temperature.
t = 273.15 + snow['layer_temperature_c']
e = exp(9.550426 - 5723.265/t + 3.53068*log(t) - .00728332*t)
saturation = .622*e/(p-.378*e)
transfer = snow['cover_fraction']*p/(287.05*air)*hypot(u,v)*(.4/log(1000))**2
flux = transfer*(q-saturation)
print('05 UTC initial ice K',t,'q',q,'qsat',saturation,'tile vapor in kg/m2/s',flux)
print('SW W/m2',sum(sw),'LW W/m2',lw,'hour six integrated precipitation kg/m2',rate*3600)
if flux >= 0 or any(sw):
    raise ValueError('revisit occupied-clock domain')
