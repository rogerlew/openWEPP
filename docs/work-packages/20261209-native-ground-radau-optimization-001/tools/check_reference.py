"""Focused independent integrator and physical closure controls, not campaign data."""
import copy
import json
from pathlib import Path
import reference as R

P = Path(__file__).resolve().parents[1]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def main():
    cases = json.loads((P/'inputs/cases.json').read_text())['cases']
    equilibrium = copy.deepcopy(next(c for c in cases if c['case_id']=='forcing_jump_left'))
    equilibrium['target_s'] = 8.
    for width in (4.,2.,1.):
        row = R.reference(equilibrium, width)
        require(max(abs(x-y) for x,y in zip(row['start_y'],row['end_y'])) < 1e-8,
                'independent equilibrium integration drift')
        require(max(row['melt']+row['freeze']) < 1e-10, 'equilibrium invented phase')
    for case in cases:
        p = R.parameters(case)
        y = R.initial(case,p)
        f,a,_ = R.rates(y,case,p)
        mass = a['ledger.liquid_in']+a['ledger.ice_in']-a['ledger.liquid_out']-a['ledger.ice_out']
        energy = a['q_sw']+a['q_lw']-a['sensible']+a['ledger.vapor_energy_in']-a['ledger.vapor_energy_out']
        require(abs(f[0]-mass)<1e-12, 'reference initial mass RHS closure')
        require(abs(sum(f[1:])-energy)<1e-9, 'reference initial energy RHS closure')
    # Exercise RK4 weights and passive integration with an exact affine-in-time
    # system in an isolated fake projection; restore all physical functions.
    old = R.parameters, R.initial, R.project, R.rates, R.closures, R.observe
    try:
        R.closures = lambda row,case: {}
        R.observe = lambda *args: None
        R.parameters = lambda case: None
        R.initial = lambda case,p: [1.,2.,3.,4.,5.]
        def project(y,case,p):
            return (R.G.PhaseState(y[0],0.,y[1],280.),
                    [R.G.PhaseState(1.,0.,v,280.) for v in y[2:]])
        R.project = project
        def rates(y,case,p):
            # y0'=2, y1'=y0 has known y1(8)=74.
            return [2.,y[0],0.,0.,0.], {'ledger.liquid_in':2.,'ledger.liquid_out':0.,'integral_y0':y[0]}, project(y,case,p)
        R.rates = rates
        row = R.reference({'case_id':'analytic_control','start_s':0.,'target_s':8.}, 2.)
        require(row['end_y']==[17.,74.,3.,4.,5.], 'RK4 analytic affine solution')
        require(row['receipts']['integral_y0']==72., 'RK4 passive quadrature')
        require(row['melt']==[0.]*4 and row['freeze']==[0.]*4, 'RK4 conversion control')
    finally:
        R.parameters,R.initial,R.project,R.rates,R.closures,R.observe = old
    print(json.dumps({'status':'PASS','controls':['equilibrium_three_widths','13_initial_physical_closures','exact_affine_RK4_and_passive','phase_conversion_control']}))


if __name__=='__main__':
    main()
