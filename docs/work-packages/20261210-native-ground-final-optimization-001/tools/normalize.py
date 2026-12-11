"""Explicit SI receipt-array mapping, without netting or unit conversion."""
from metrics import require
NAMES={'internal_conduction.0','internal_conduction.1','internal_owner_debits.0','internal_owner_debits.1','internal_receiver_credits.0','internal_receiver_credits.1','ledger.ice_energy_in','ledger.ice_energy_out','ledger.ice_in','ledger.ice_out','ledger.liquid_energy_in','ledger.liquid_energy_out','ledger.liquid_in','ledger.liquid_out','ledger.vapor_energy_in','ledger.vapor_energy_out','q_lw','q_sw','sensible','top_conduction','top_litter_debit','top_soil_credit'}
def receipt(raw,names):
    require(len(names)==22 and set(names)==NAMES and len(raw['integrals'])==22,'receipt inventory')
    values=dict(zip(names,raw['integrals'],strict=True))
    r={k:values[k] for k in ('q_lw','q_sw','sensible','top_conduction','top_litter_debit','top_soil_credit')}
    for name in ('internal_conduction','internal_owner_debits','internal_receiver_credits'):r[name]=[values[f'{name}.{i}'] for i in range(2)]
    r['ledger']={k.split('.')[1]:v for k,v in values.items() if k.startswith('ledger.')}
    for phase in ('melt','freeze'):
        a=raw['gross_'+phase+'_kg_m2'];require(len(a)==4,'gross inventory')
        r['ledger'][phase]=a[0];r['soil_'+phase]=a[1:]
    return r

