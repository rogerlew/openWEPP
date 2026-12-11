"""Evidence controls where midpoint agreement would conceal uncertainty."""
import math,json
from enclosures import interval,add,subtract,absolute,midpoint,phase_closed
from metrics import require

require(midpoint((0.,0.))==0. and add((0.,0.),(0.,0.))==(0.,0.),'structural zero')
require(phase_closed([(1.,1.),(-1.,-1.),(0.,0.),(0.,0.)]),'exact phase balance')
require(phase_closed([(1.,1.),(-1.,-1.),(-1e-12,0.),(0.,1e-12)]),'small certified enclosure')
# Midpoint melt=freeze=1 would give zero residual while the whole phase range
# contains +/-2: this must not pass phase admission.
require(midpoint((0.,2.))-midpoint((0.,2.))==0.,'midpoint counterexample')
require(not phase_closed([(1.,1.),(-1.,-1.),(-2.,0.),(0.,2.)]),'midpoint cannot repair phase closure')
# The same scalar discrepancy is zero, yet the undivided interval upper bound
# exceeds a proposal quota. Admission must use the latter.
coarse=(0.,2.);fine=add((0.,1.),(0.,1.))
bound=absolute(subtract(coarse,fine));require(bound[1]>1.,'upper-bound indication rejects hidden uncertainty')
require(fine[0]<=0. and fine[1]>=2.,'outward fine half sum')
for bad in ((2.,1.),(-1.,1.),(0.,math.inf),(0.,math.nan)):
    try:interval(bad,nonnegative=True)
    except ValueError:pass
    else:raise ValueError('invalid gross enclosure accepted')
print(json.dumps({'status':'PASS','scope':'independent enclosure arithmetic and midpoint/closure/indication poison controls; no candidate execution'}))
