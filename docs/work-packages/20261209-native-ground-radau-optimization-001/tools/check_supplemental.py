"""Synthetic controls for supplemental diagnostic integrity, no candidate run."""
import copy,json
from audit_support_evidence import audit,work,P
case=json.loads((P/'inputs/cases.json').read_text())['cases'][0]
names=['ledger.liquid_in','ledger.ice_in','ledger.liquid_out','ledger.ice_out','q_sw','q_lw','sensible','top_litter_debit','ledger.liquid_energy_in','ledger.ice_energy_in','ledger.liquid_energy_out','ledger.ice_energy_out','top_soil_credit','internal_receiver_credits.0','internal_receiver_credits.1','internal_owner_debits.0','internal_owner_debits.1']
w=dict(stage_evaluations=1,residual_assemblies=1,nonlinear_factor_solves=0,damping_candidates=0,filter_factorizations=0,filter_solves=0,filter_solve_upper_bound=0,exceptional_soil_inversions=0,soil_inverse_iterations=0,vapor_mode_evaluations=0)
base=dict(work=w,physical_admission='DenseAdmissionRejected',algebraic_status='NonlinearSupportFailure',estimator_available=False,
endpoint_closure=[0.]*5,dense_residual_bound=[0.]*5,residual=[[0.]*5,[0.]*5],dense_construction_enclosure=None,vapor_modes=None,
gross_melt_kg_m2=None,gross_freeze_kg_m2=None,receipt_names=names,receipt_integrals=[0.]*len(names),initial_y=[0.]*5,endpoint_y=[0.]*5,
filtered_estimate_y=[0.]*5,converted_indicators=dict(soil_temperature_k=[0.]*3,soil_phase_kg_m2=[0.]*3,litter_phase_kg_m2=0.,litter_temperature_k=0.))
audit(case,base)
for mutation in ('admitted','indicator','closure','bound','work','mode'):
    bad=copy.deepcopy(base)
    if mutation=='admitted':bad['physical_admission']='Admitted'
    elif mutation=='indicator':bad['converted_indicators']['litter_temperature_k']=float('nan')
    elif mutation=='closure':bad['endpoint_closure'][0]=1.
    elif mutation=='bound':bad['dense_residual_bound'][0]=1.
    elif mutation=='work':bad['work']['stage_evaluations']=999
    else:bad['vapor_modes']=[['Deadband']*2]*3
    try:audit(case,bad)
    except ValueError:pass
    else:raise ValueError('poison admitted '+mutation)
print(json.dumps({'status':'PASS','negative_controls':6,'scope':'synthetic diagnostic audit'}))
