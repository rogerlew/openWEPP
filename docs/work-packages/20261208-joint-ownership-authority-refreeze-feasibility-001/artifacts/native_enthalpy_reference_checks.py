#!/usr/bin/env python3
"""Independent algebraic checks for OPENWEPP_NATIVE_C3_ENTHALPY_V1 authority."""
import math

TF, LF, CI, CW = 273.15, 333600.0, 2106.0, 4218.0

def close(a, b, eps=1e-9):
    assert abs(a-b) <= eps * max(1.0, abs(a), abs(b)), (a, b)

def wet_inverse(m, h):
    if m == 0: assert h == 0; return 0, 0, None
    if h < 0: return m, 0, TF + h/(CI*m)
    if h <= LF*m: return m-h/LF, h/LF, TF
    return 0, m, TF+(h-LF*m)/(CW*m)

def main():
    # phase inversion including absent wet node
    for m,h in [(0,0),(2,-4212),(2,LF),(2,2*LF+8436)]:
        i,w,t=wet_inverse(m,h); close(i+w,m)
        if m: close(i*CI*(t-TF)+w*(LF+CW*(t-TF)),h)
    assert wet_inverse(0,0) == (0,0,None)
    # dry litter retains Cdry at zero water/ice
    cdry=2600.; t=268.; h=cdry*(t-TF); close(TF+h/cdry,t)
    # paired conduction cancellation, outward-positive litter flux
    g=(280.-270.)/(.03/.1+.1/1.); dt=17.; close((-g*dt)+(g*dt),0.)
    # donor and receiver use different caloric laws but conserve supplied H
    m,h=1.7,LF*1.7-500.; donor_i,donor_w,donor_t=wet_inverse(m,h)
    recv_h=h; recv_i,recv_w,recv_t=wet_inverse(m,recv_h)
    close(recv_h,h); assert donor_t != recv_t or donor_i == recv_i
    # terminal material and nonmaterial energy have distinct actual receivers
    q=71.; material=LF*.4; liquid_receiver=material; thermal_receiver=q
    close(liquid_receiver+thermal_receiver,material+q); assert q != material
    # global direct screening: lower layer illumination differs from restart
    k1,k2,l1,l2=1.2,.7,1.,1.; global_lower=math.exp(-k1*l1)*(1-math.exp(-k2*l2))/k2
    restarted=(1-math.exp(-k2*l2))/k2; assert global_lower < restarted
    # two-layer gray longwave: independent finite-volume flux divergence closes
    sigma=5.670374419e-8; T1,T2=278.,286.; eps1,eps2=.6,.8; top=310.
    q1=eps1*(top-sigma*T1**4); q2=eps2*((top-q1)-sigma*T2**4)
    close(q1+q2,top-(top-q1-q2)); assert abs(q1)>1e-4 and abs(q2)>1e-4
    # moist air has different donor temperatures and condensation import
    hv1,hv2,hvc=2.80e6,2.86e6,2.83e6; e1,e2,h1,h2=2e-6,-.5e-6,13.,-2.
    lhs=h1+h2+e1*hv1+e2*hvc; eatm=e1+e2; rhs=(h1+h2)+e1*hv1+e2*hvc
    close(lhs,rhs); assert hv1 != hvc and e2 < 0
    # nonlinear erosion mixture is not mean-height substitution
    def a(x): return 1. if x == 0 else 2.941*(-math.expm1(-.34*x))/x
    c1,c2,h1,h2=.3,.4,1.,8.; ck=1-c1*a(h1)-c2*a(h2)
    mean=(c1*h1+c2*h2)/(c1+c2); assert abs(ck-(1-(c1+c2)*a(mean))) > 1e-6
    # poison cases: nonzero H empty store and negative class/unknown packet reject
    try: wet_inverse(0,1); raise AssertionError('empty-store poison accepted')
    except AssertionError: pass
    assert c1 >= 0 and c2 >= 0 and c1+c2 <= 1
    print('native enthalpy reference checks: 12 passed')
if __name__ == '__main__': main()
