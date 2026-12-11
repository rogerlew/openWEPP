"""Independent outward arithmetic for gross/controller evidence, not physics."""
import math
from metrics import require

def interval(value,nonnegative=False):
    require(isinstance(value,(list,tuple)) and len(value)==2,'interval inventory')
    lo,hi=value
    require(all(type(v) in (float,int) and math.isfinite(v) for v in value) and lo<=hi,'finite ordered interval')
    require(not nonnegative or lo>=0,'nonnegative gross interval')
    return (lo,hi)

def add(a,b):
    a=interval(a);b=interval(b)
    if a==(0.,0.):return b
    if b==(0.,0.):return a
    return interval((math.nextafter(a[0]+b[0],-math.inf),math.nextafter(a[1]+b[1],math.inf)))

def negate(a):
    lo,hi=interval(a)
    return (-hi,-lo)

def subtract(a,b):
    a=interval(a);b=interval(b)
    if a[0]==a[1]==b[0]==b[1]:return (0.,0.)
    return add(a,negate(b))

def absolute(a):
    lo,hi=interval(a)
    return (0. if lo<=0<=hi else min(abs(lo),abs(hi)),max(abs(lo),abs(hi)))

def sum_intervals(terms):
    total=(0.,0.)
    for term in terms:total=add(total,term)
    return total

def midpoint(a):
    lo,hi=interval(a,nonnegative=True)
    value=lo+(hi-lo)*.5
    require(math.isfinite(value) and lo<=value<=hi,'enclosed deterministic gross representative')
    return value

def phase_closed(terms):
    """Sufficient whole-enclosure test using a lower bound on canonical norm.

    Each term is a signed mass operand. No uncertainty/width is added to the
    tolerance. This rectangle check is conservative if operands are correlated;
    callers must not claim failure of a tighter separately certified expression.
    """
    terms=[interval(t) for t in terms]
    residual=sum_intervals(terms)
    norm_lower=0.
    for term in terms:
        smallest=absolute(term)[0]
        norm_lower=max(0.,math.nextafter(norm_lower+smallest,-math.inf))
    # Round the admissible right hand side down: no upper denominator widening.
    relative=max(0.,math.nextafter(1e-8*norm_lower,-math.inf))
    limit=math.nextafter(1e-9+relative,-math.inf)
    return absolute(residual)[1]<=limit
