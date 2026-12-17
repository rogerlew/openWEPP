"""Non-isothermal passive Planck-tail bounds; standalone qualification evidence."""
import json
from mpmath import mp
mp.dps=80
H=mp.mpf('6.62607015e-34'); C=mp.mpf('299792458'); K=mp.mpf('1.380649e-23')
SIG=2*mp.pi**5*K**4/(15*H**3*C**2)
def tails(t):
 q=2*mp.pi*(K*t)**4/(H**3*C**2); f=lambda x:x**3/mp.expm1(x)
 return q*mp.quad(f,[H*C/(mp.mpf('2.5e-6')*K*t),mp.inf]),q*mp.quad(f,[0,H*C/(mp.mpf('1000e-6')*K*t)])
def iv(coefficient,delta,f):
 a,b=coefficient; return [mp.nstr(min(a*f*delta,b*f*delta),30),mp.nstr(max(a*f*delta,b*f*delta),30)]
def add(*pairs): return [mp.nstr(sum(mp.mpf(p[i]) for p in pairs),30) for i in (0,1)]
def bound(sky,snow,litter,f):
 # Qs=f[a(Bsky-Bs)+c(Bl-Bs)], a in[0,1], c in[0,.96].
 # Ql=f[(b-.96)(Bsky-Bl)-c(Bl-Bs)], b-.96 in[-.96,.04], -c in[-.96,0].
 ts,tn,tl=tails(sky),tails(snow),tails(litter); out=[]
 for side in (0,1):
  dsn=ts[side]-tn[side]; dln=tl[side]-tn[side]; dsl=ts[side]-tl[side]
  qs=add(iv((0,1),dsn,f),iv((0,.96),dln,f)); ql=add(iv((-.96,.04),dsl,f),iv((-.96,0),dln,f))
  out.append({'band':'short' if side==0 else 'long','delta_sky_snow':mp.nstr(dsn,30),'delta_litter_snow':mp.nstr(dln,30),'delta_sky_litter':mp.nstr(dsl,30),'snow_qs_bound':qs,'floor_ql_bound':ql})
 return out
def main():
 sky213=mp.root(mp.mpf('213.7')/SIG,4); vectors=[]
 for sky in (mp.mpf(250),mp.mpf(300)):
  for litter in (mp.mpf(265),mp.mpf(270),mp.mpf(280)):
   vectors.append({'sky_k':str(sky),'snow_k':'270','litter_k':str(litter),'f0125':bound(sky,mp.mpf(270),litter,mp.mpf('.0125')),'f004':bound(sky,mp.mpf(270),litter,mp.mpf('.04'))})
 control={'lw_down_w_m2':'213.7','sky_k':mp.nstr(sky213,30),'snow_k':'270','litter_k':['265','270','280'],'f004':[bound(sky213,mp.mpf(270),mp.mpf(t),mp.mpf('.04')) for t in (265,270,280)]}
 print(json.dumps({'method':'mpmath80 Planck tails from pinned broadband/planck.py::tails; passive reciprocal coefficient intervals a:[0,1], c:[0,.96], b-e:[-.96,.04]','six_bilateral_nonisothermal':vectors,'actual_lw213_7':control},indent=2))
if __name__=='__main__': main()
