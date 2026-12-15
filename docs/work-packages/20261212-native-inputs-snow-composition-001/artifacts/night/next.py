"""Screen the next clock before deposition. No hydraulic or material commit."""
import json
from reference import here, rhs, solve_ivp, tf

start = json.loads((here / 'reference.json').read_bytes())
for step in (10., 3.):
    result = solve_ivp(rhs, (1800, 3600), start, method='DOP853',
                       atol=1e-14, rtol=3e-13, max_step=step)
    assert result.success and result.t[-1] == 3600.
    mass, heat, litter = result.y[:3, -1]
    print('step s, mass kg/m2, heat J/m2, snow K, litter K',
          step, mass, heat, tf + heat / (2100 * mass), tf + litter / 2600.1)
