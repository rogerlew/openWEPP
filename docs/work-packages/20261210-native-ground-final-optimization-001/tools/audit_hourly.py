"""Independent uncancelled mass, phase, interface and energy receipt audit.

SC-NATIVEGROUND INV005 SI tolerances; operands come from complete incremental
hour receipts and adjacent states. This supplements, not replaces, stage audits.
"""
import math
from metrics import require, phase_metrics, state_metrics

def audit(initial, rows, expected_ends=None):
    checks=[]
    def check(name, terms, energy=False):
        require(all(type(t) in (int,float) and math.isfinite(t) for t in terms), name+': nonfinite operand')
        residual=math.fsum(terms)
        tolerance=(1e-6 if energy else 1e-9)+1e-8*math.fsum(abs(t) for t in terms)
        checks.append({'name':name,'residual':residual,'tolerance':tolerance,'ratio':abs(residual)/tolerance})
    before=initial
    for i,row in enumerate(rows,1):
        require(row['interval_id']==i and row['completed_s']==(3600*i if expected_ends is None else expected_ends[i-1]), 'audit chronology')
        after=row['poststate'];r=row['receipt'];v=r['ledger']
        state_metrics(before);state_metrics(after);phase_metrics(r)
        require(len(before['soil'])==len(after['soil'])==3,'soil count')
        prefix=f'hour.{i}.'
        owners_pre=[before['litter'],*before['soil']];owners_post=[after['litter'],*after['soil']]
        for j,(a,b) in enumerate(zip(owners_pre,owners_post)):
            melt=v['melt'] if j==0 else r['soil_melt'][j-1]
            freeze=v['freeze'] if j==0 else r['soil_freeze'][j-1]
            lin,lout,iin,iout=(v[k] for k in ('liquid_in','liquid_out','ice_in','ice_out')) if j==0 else (0.,0.,0.,0.)
            check(prefix+f'owner.{j}.mass',[b['liquid_kg_m2'],b['ice_kg_m2'],-a['liquid_kg_m2'],-a['ice_kg_m2'],-lin,lout,-iin,iout])
            check(prefix+f'owner.{j}.liquid',[b['liquid_kg_m2'],-a['liquid_kg_m2'],-melt,freeze,-lin,lout])
            check(prefix+f'owner.{j}.ice',[b['ice_kg_m2'],-a['ice_kg_m2'],melt,-freeze,-iin,iout])
        flux=[r['top_conduction'],*r['internal_conduction'],0.]
        require(len(flux)==4,'face count')
        a,b=before['litter'],after['litter']
        external=[-r['q_sw'],-r['q_lw'],r['sensible'],v['liquid_energy_out'],v['ice_energy_out'],-v['liquid_energy_in'],-v['ice_energy_in']]
        for direction in ('in','out'):
            check(prefix+'vapor.energy_binding.'+direction,[v['vapor_energy_'+direction],-v['liquid_energy_'+direction],-v['ice_energy_'+direction]],True)
        check(prefix+'litter.energy',[b['enthalpy_j_m2'],-a['enthalpy_j_m2'],*external,flux[0]],True)
        for j,(a,b) in enumerate(zip(before['soil'],after['soil'])):
            check(prefix+f'soil.{j}.energy',[b['enthalpy_j_m2'],-a['enthalpy_j_m2'],-flux[j],flux[j+1]],True)
        check(prefix+'top.interface',[r['top_litter_debit'],r['top_soil_credit']],True)
        check(prefix+'top.owner_binding',[r['top_litter_debit'],-flux[0]],True)
        require(len(r['internal_owner_debits'])==len(r['internal_receiver_credits'])==2,'internal face count')
        for j in range(2):
            check(prefix+f'internal.{j}.interface',[r['internal_owner_debits'][j],r['internal_receiver_credits'][j]],True)
            check(prefix+f'internal.{j}.owner_binding',[r['internal_owner_debits'][j],-flux[j+1]],True)
        internal=[r['top_litter_debit'],r['top_soil_credit'],*r['internal_owner_debits'],*r['internal_receiver_credits']]
        check(prefix+'system.energy',[*[b['enthalpy_j_m2'] for b in owners_post],*[-a['enthalpy_j_m2'] for a in owners_pre],*external,*internal],True)
        check(prefix+'system.mass',[*[b[k] for b in owners_post for k in ('liquid_kg_m2','ice_kg_m2')],*[-a[k] for a in owners_pre for k in ('liquid_kg_m2','ice_kg_m2')],-v['liquid_in'],-v['ice_in'],v['liquid_out'],v['ice_out']])
        before=after
    return {'status':'PASS' if all(c['ratio']<=1 for c in checks) else 'FAIL','checks':len(checks),'maximum_ratio':max((c['ratio'] for c in checks),default=0),'failures':[c for c in checks if c['ratio']>1]}
