"""Independent stage-physics/quadrature reconstruction for accepted fine halves.

Uses the previously retained Python physical reconstruction, never Rust output
rates or Jacobians. Event/gross behavior additionally needs chronological and
phase closure checks plus the independent multi-profile trajectory comparison.
"""
import importlib.util,math,sys
from pathlib import Path
from metrics import require
import enclosures as E
from normalize import receipt as normalize_receipt
from audit_hourly import audit as closure_audit
P=Path(__file__).resolve().parents[1]
source=P.parent/'20261209-native-ground-radau-optimization-001/tools/reference.py'
spec=importlib.util.spec_from_file_location('independent_radau_physics',source)
R=importlib.util.module_from_spec(spec);spec.loader.exec_module(R)
def stage_physics(z,case,parameters):
    """Reconstruct laws at the represented stage coordinates, without inversion drift."""
    litter=R.G.litter_inverse(z[0],z[1],parameters.litter_dry_capacity_j_m2_k,
                              parameters.litter_capacity_kg_m2)
    soil=[R.G.soil_phase_from_mass_temperature(m,t,p) for m,t,p in
          zip(case['geometry']['soil_total_water_kg_m2'],z[2:],parameters.soil,strict=True)]
    require(all(250<=s.temperature_k<=320 for s in [litter,*soil]),'stage thermal domain')
    y=[z[0],z[1],*[s.enthalpy_j_m2 for s in soil]]
    rates,receipt=R.physics.C.rates((litter,soil),case['forcing'],case['forcing'],parameters)
    receipts={k:v for k,v in R.flatten(receipt).items() if k not in
              ('accepted_steps','ledger.melt','ledger.freeze') and
              not k.startswith(('soil_melt.','soil_freeze.'))}
    return y,rates,receipts

def audit(inp,out):
    parameters=R.parameters(inp);before=R.initial(inp,parameters);cursor=0.;checks=0;worst=0.
    fine_rows=[];hourly_expected={};before_view=out['initial_state']
    names=out['receipt_names'];forcings={r['interval_id']:r for r in inp['forcing']}
    def check(actual,expected,absolute,relative,label):
        nonlocal checks,worst
        require(math.isfinite(actual) and math.isfinite(expected),label+' nonfinite')
        tolerance=absolute+relative*(abs(actual)+abs(expected));ratio=abs(actual-expected)/tolerance
        checks+=1;worst=max(worst,ratio)
        require(ratio<=1,label+' physical reconstruction mismatch '+str(ratio))
    require('initial_state' in out and len(out['initial_state']['soil'])==3,'initial state evidence')
    initial_projection=R.project(before,inp,parameters)
    for actual,expected in zip([out['initial_state']['litter'],*out['initial_state']['soil']],[initial_projection[0],*initial_projection[1]],strict=True):
        for field in ('temperature_k','liquid_kg_m2','ice_kg_m2','enthalpy_j_m2'):
            check(actual[field],getattr(expected,field),1e-6 if field=='enthalpy_j_m2' else 1e-9,1e-8,'initial projection '+field)
    source_before=[inp['z0'][0],inp['z0'][1],*[v['enthalpy_j_m2'] for v in out['initial_state']['soil']]]
    for macro in out['accepted_supports']:
        require(macro['start_s']==cursor and len(macro['fine_halves'])==2,'fine commit chronology')
        require(macro['coarse_initial_y']==source_before,'coarse immutable source binding')
        for half in macro['fine_halves']:
            start,end=half['start_s'],half['end_s'];require(start==cursor and end>start,'half chronology')
            require(half['initial_y']==source_before,'fine immutable source binding')
            matches=[f for f in forcings.values() if f['start_s']<=start and end<=f['start_s']+f['duration_s']]
            require(len(matches)==1,'fine forcing identity')
            case={**inp,'forcing':matches[0]};h=end-start
            stages=[]
            for z in half['stage_z']:
                stages.append(stage_physics(z,case,parameters))
            require(len(half['tau'])==5 and len(half['residual'])==2 and all(len(row)==5 for row in half['residual']),'actual solver residual evidence inventory')
            for j,tau in enumerate(half['tau']):
                expected=((1e-9 if j==0 else 1e-6)+1e-8*abs(before[j]))/64
                require(math.isfinite(tau) and tau>0 and abs(tau-expected)<=1e-12*expected,'canonical nonlinear tau')
            for si,coeff in enumerate(((5/12,-1/12),(.75,.25))):
                for j in range(5):
                    terms=[stages[si][0][j],-before[j],-h*coeff[0]*stages[0][1][j],-h*coeff[1]*stages[1][1][j]]
                    residual=math.fsum(terms);tol=(1e-9 if j==0 else 1e-6)+1e-8*math.fsum(abs(x) for x in terms)
                    require(abs(residual)<=tol,'independent Radau stage residual')
                    actual=half['residual'][si][j]
                    require(math.isfinite(actual) and abs(actual)<=half['tau'][j],'actual nonlinear residual admission')
                    # Cross-implementation reconciliation allowance, not a
                    # certified error bound for Python/Rust physical primitives.
                    reconciliation=max(1e-15,64*math.ulp(1.)*math.fsum(abs(x) for x in terms))
                    require(abs(actual-residual)<=reconciliation,'independently reconstructed solver residual')
                    checks+=1;worst=max(worst,abs(residual)/tol)
            for j,y in enumerate(half['endpoint_y']):check(y,stages[1][0][j],1e-9 if j==0 else 1e-6,1e-8,'endpoint projection')
            require(len(half['receipt']['integrals'])==len(names)==22,'fine receipt cardinality')
            for name,actual in zip(names,half['receipt']['integrals'],strict=True):
                expected=h*math.fsum((.75*stages[0][2][name],.25*stages[1][2][name]))
                check(actual,expected,1e-8,2e-11,'stage quadrature '+name)
            require('endpoint_state' in half,'missing fine phase state')
            if 'endpoint_state' in half:
                projected=R.project(half['endpoint_y'],case,parameters)
                for actual,expected in zip([half['endpoint_state']['litter'],*half['endpoint_state']['soil']],[projected[0],*projected[1]],strict=True):
                    for field in ('temperature_k','liquid_kg_m2','ice_kg_m2','enthalpy_j_m2'):
                        check(actual[field],getattr(expected,field),1e-6 if field=='enthalpy_j_m2' else 1e-9,1e-8,'fine projected '+field)
                fine_rows.append({'interval_id':len(fine_rows)+1,'completed_s':end,'poststate':half['endpoint_state'],'receipt':normalize_receipt(half['receipt'],names)})
            # Independently certify every value in the gross interval rectangle,
            # then the scalar audit below rechecks the published midpoint operands.
            gross=half['gross_enclosures'];v=dict(zip(names,half['receipt']['integrals'],strict=True))
            require(all(len(gross[phase])==4 for phase in ('melt','freeze')),'fine gross interval inventory')
            for j,(pre,post) in enumerate(zip([before_view['litter'],*before_view['soil']],[half['endpoint_state']['litter'],*half['endpoint_state']['soil']],strict=True)):
                melt=E.interval(gross['melt'][j],nonnegative=True);freeze=E.interval(gross['freeze'][j],nonnegative=True)
                require(half['receipt']['gross_melt_kg_m2'][j]==E.midpoint(melt) and half['receipt']['gross_freeze_kg_m2'][j]==E.midpoint(freeze),'published gross midpoint')
                for phase in ('liquid','ice'):
                    a=post[phase+'_kg_m2'];b=pre[phase+'_kg_m2']
                    incoming=v['ledger.'+phase+'_in'] if j==0 else 0.
                    outgoing=v['ledger.'+phase+'_out'] if j==0 else 0.
                    conversion=[E.negate(melt),freeze] if phase=='liquid' else [melt,E.negate(freeze)]
                    require(E.phase_closed([(a,a),(-b,-b),*conversion,(-incoming,-incoming),(outgoing,outgoing)]),'entire fine '+phase+' closure enclosure')
            before_view=half['endpoint_state']
            interval=matches[0]['interval_id']
            if interval not in hourly_expected:
                hourly_expected[interval]={'poststate':half['endpoint_state'],'completed_s':end,'receipt':{k:[0.]*len(v) for k,v in half['receipt'].items()}}
            group=hourly_expected[interval];group['poststate']=half['endpoint_state'];group['completed_s']=end
            for key,values in half['receipt'].items():
                group['receipt'][key]=[a+b for a,b in zip(group['receipt'][key],values,strict=True)]
            before=half['endpoint_y'];source_before=before;cursor=end
        require(cursor==macro['end_s'],'macro fine endpoint')
    require(cursor==out['completed_s'],'trace completion')
    if 'hourly' in out:
        require(len(out['hourly'])==len(hourly_expected),'fine/hour inventory')
        for row in out['hourly']:
            group=hourly_expected[row['interval_id']]
            require(row['poststate']==group['poststate'] and row['completed_s']==group['completed_s'],'fine/hour state publication')
            for key,values in group['receipt'].items():
                for actual,expected in zip(row['receipt'][key],values,strict=True):
                    check(actual,expected,1e-9 if key!='integrals' else 1e-6,1e-12,'fine/hour receipt publication')
    closure=None
    if fine_rows:
        require(len(fine_rows)==2*len(out['accepted_supports']),'partial fine state evidence')
        require('initial_state' in out,'missing initial state')
        closure=closure_audit(out['initial_state'],fine_rows,[r['completed_s'] for r in fine_rows])
        require(closure['status']=='PASS','fine phase/energy closure')
    return {'status':'PASS','fine_closure':closure,'checks':checks,'maximum_ratio':worst,'scope':'independent accepted-stage physical laws, Radau residuals, positive-weight receipt quadrature and entire phase-enclosure closure'}
