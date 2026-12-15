"""Reconstruct both hours from external records, including both sides of remap."""
from pathlib import Path
import json,math
from math import fsum
e=Path(__file__).resolve().parent
a,cross,old,b,meta=map(json.loads,(e/'readback.jsonl').read_text().splitlines())
assert a[0]==0 and a[1:]==json.loads((e.parent/'resolved/prefix.jsonl').read_text())[1:]
first=json.loads((e/'first.json').read_text())
reference=json.loads((e/'second.json').read_text())
assert len(first)==75 and len(cross)==10 and len(meta)==194
assert all(map(math.isfinite,a+cross+old+b+meta))
def compare(v,w):
    assert len(v)==len(w)==38
    error=[abs(x-y) for x,y in zip(v,w,strict=True)]
    water=[1,3,15,16,17,26]
    print('time, water, energy discrepancies',error[0],max(error[i] for i in water),max(x for i,x in enumerate(error) if i and i not in water))
    assert all(x<=(1e-9 if i in water else 1e-6) for i,x in enumerate(error))
compare(old,first[:38])
compare(b,reference)
u0,l0,hu,hl,t,u,l,dr,c,h=cross
assert hu==hl==old[2]==old[15]==0
assert t==old[0] and 0<t<1800 and 4<=old[1]/a[1]<7.25
assert 0<c<dr<old[17] and l0>l>0
assert l==a[1] and abs(u-6.25*a[1])<=1e-9
boundary=[first[0]]+first[38:]
mass=[u0+l0-.125,u0-u,l0-l-dr+c,dr-boundary[17],c-boundary[16],
      boundary[1]-u-l,old[1]-u-l+old[17]-dr-old[16]+c]
energy=[h-dr*333600,h-fsum(boundary[18:22])-boundary[27],
        fsum(old[18:22])+old[27]-h-333600*(old[17]-dr)]
print('remap s, start masses, limit masses, first hour survivor',t,u0,l0,u,l,old[1])
time,ice,deficit,litter,heat=b[:5]
frost,cond,drain=b[15:18]
vapor,contact=b[26:28]
s0,history,prior,f,terminal,paired,current=meta[:7]
assert old[1]==s0 and old[17]==prior and prior>0 and current==drain
expected=.125/(.5*(math.cos(math.pi*(1-a[1])**.125)+1))+.125+old[15]+old[16]
assert abs(history-expected)<=1e-9
assert f==1-(math.acos(2*s0/min(2000,history)-1)/math.pi)**8
assert deficit==0 and 0<time<1800 and 1<s0/f<=3 and 0<f<=.04 and drain>cond>0 and frost==0
assert ice==terminal==f and paired==333600*f
pre,end,mid,post,last=(meta[i:i+22] for i in range(7,117,22))
assert end[:2]==[litter,heat] and mid[1:]==end[1:]
assert pre[:2]==old[3:5]
initial,arrival=meta[117:139],meta[139:161]
assert arrival[:2]==a[2:4]
def delta(a,b,k):
    return fsum(x-y for x,y in zip(b[k::2],a[k::2],strict=True))
def external(i,duration,sw):
    qsw,qlw,loss,vin,vout,dout,win,wout,iin,iout,wd=meta[i:i+11]
    energy.append(qsw-sw*duration)
    return fsum([qsw,qlw,-loss,vin,-vout,-dout]),fsum([win,-wout,iin,-iout,-wd])
def check_prefix(start,stop,y,initial_snow):
    assert stop[:2]==y[3:5]
    faces=y[28:]+[0.]
    for i in range(10):
        j=2*i+2
        assert start[j]==stop[j] and stop[j+1]-start[j+1]==y[5+i]
        energy.append(fsum([y[5+i],-faces[i],faces[i+1]]))
    s=fsum(y[18:22])
    l=fsum(y[22:26])
    energy.extend([fsum([s,y[27],-333600*y[17]]),
        fsum([stop[1],-start[1],-l,y[27],faces[0],-333600*y[17]]),
        delta(start,stop,1)-s-l])
    mass.extend([y[1]-initial_snow-y[15]-y[16]+y[17],stop[0]-start[0]-y[17]-y[26]])
    return s+l,y[15]+y[16]+y[26]
ea,ma=external(183,1800,.9*(22.184+175)+.82*(26.752+163.808))
energy.append(delta(initial,arrival,1)-ea)
mass.append(delta(initial,arrival,0)-ma)
eb,mb=check_prefix(arrival,pre,old,.125)
ec,mc=check_prefix(pre,end,b,s0)
mass.append(mid[0]-end[0]-ice)
ext=ea+eb+ec
moist=ma+.125+mb+mc
sw=.9*(81.416+55.016)+.82*(118.192+27.024)
for left,right,duration,start in [(mid,post,1800-time,161),(post,last,1800,172)]:
    de,dm=external(start,duration,sw)
    ext+=de
    moist+=dm
    energy.extend([delta(left,right,1)-de,delta(initial,right,1)-ext])
    mass.extend([delta(left,right,0)-dm,delta(initial,right,0)-moist])
print('max energy and mass closure',max(map(abs,energy)),max(map(abs,mass)))
print('fraction, suspension seconds, resolved drain, terminal melt, liquid after contact, at hour end',f,time,drain,terminal,mid[0],last[0])
assert max(map(abs,energy))<=1e-6 and max(map(abs,mass))<=1e-9
