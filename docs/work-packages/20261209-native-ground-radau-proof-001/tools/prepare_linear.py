"""Freeze a finite, amplitude-resolved estimator witness set before execution."""
import json
from pathlib import Path

P=Path(__file__).resolve().parents[1]

def prepare():
    families=[]
    for z in (-1e-6,-1e-4,-.01,-.1,-1.,-3.,-10.,-100.,-1e4,-1e6):
        families.append((f'scalar_{z:g}',[[z]],1.,0))
    for a in (.01,1.,100.):
        for initial in range(2):families.append((f'exchange_{a:g}_{initial}',[[-a,a],[a,-a]],1.,initial))
    for a in (.01,1.,100.):
        for b in (1.,10.):
            for initial in range(2):families.append((f'rotation_{a:g}_{b:g}_{initial}',[[-a,-b],[b,-a]],1.,initial))
    for k in (0.,10.,1000.):
        for h in (.01,.1,1.):
            for initial in range(2):families.append((f'nonnormal_{k:g}_{h:g}_{initial}',[[-1.,k],[0.,-100.]],h,initial))
    cases=[]
    for name,small,h,initial in families:
        a=[[0.]*5 for _ in range(5)]
        for i,row in enumerate(small):a[i][:len(row)]=row
        k0=[1.,2. if len(small)>1 else 0.,0.,0.,0.]
        for amplitude in (1e-9,1e-6,1e-3,1.):
            y0=[0.]*5;y0[initial]=amplitude
            cases.append({'case_id':f'{name}_amp{amplitude:g}','family':name.split('_')[0],'h':h,
                          'a':a,'b':[0.]*5,'k_receipts':[k0,[1000*x for x in k0]],
                          'c_receipts':[0.,0.],'y0':y0,'a0':[0.,0.]})
    for name,a00,b0 in [('zero',0.,0.),('constant',0.,1.),('forced_decay',-2.,3.)]:
        a=[[0.]*5 for _ in range(5)];a[0][0]=a00
        cases.append({'case_id':name,'family':'consistency','h':2.,'a':a,'b':[b0,0.,0.,0.,0.],
                      'k_receipts':[[1.,0.,0.,0.,0.],[1000.,0.,0.,0.,0.]],'c_receipts':[2.,0.],
                      'y0':[.25,0.,0.,0.,0.],'a0':[.1,.2]})
    return {'schema_version':1,'estimator':'8*(I-h*J_aug)^-2*(Radau3-embedded2)',
            'scope':'finite dimensionless algebra witnesses, not physical trajectory qualification',
            'reference_precisions_decimal':[80,120],
            'scales':{'absolute':1e-6,'relative':1e-3,'operand':'max(abs(start),abs(reference))'},
            'reference_uncertainty_scaled_max':1e-8,'false_admission':'eta<=1 and E>1+1e-8',
            'acceptance':'zero false admissions; reference unresolved and nonfinite/typed failures prevent PASS; eta/E is diagnostic not a universal bound requirement',
            'cases':cases}

if __name__=='__main__':
    (P/'inputs/linear.json').write_text(json.dumps(prepare(),indent=2)+'\n')
