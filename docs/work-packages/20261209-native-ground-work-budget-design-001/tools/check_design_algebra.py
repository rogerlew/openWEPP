"""Exact rational design checks, not a physical solver or performance evidence."""
from fractions import Fraction as F
import json


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check():
    a = ((F(5,12), F(-1,12)), (F(3,4), F(1,4)))
    b = (F(3,4), F(1,4)); c = (F(1,3), F(1))
    require(tuple(map(sum,a)) == c, 'stage consistency')
    require(sum(b)==1 and sum(x*y for x,y in zip(b,c))==F(1,2), 'order1/2')
    require(sum(x*y*y for x,y in zip(b,c))==F(1,3), 'order3 bush')
    require(sum(b[i]*a[i][j]*c[j] for i in range(2) for j in range(2))==F(1,6), 'order3 chain')
    require(a[1]==b, 'stiff accuracy')
    # Quadratic dense path agrees with both stages and final quadrature.
    dense=lambda t: (F(3,2)*t-F(3,4)*t*t, -t/2+F(3,4)*t*t)
    require(dense(c[0])==a[0] and dense(c[1])==a[1], 'dense stage interpolation and continuous order2 only')
    theta=F(1,2)
    require(sum(x*y for x,y in zip(dense(theta),c)) == theta**2/2, 'dense order2 moment')
    require(sum(x*y*y for x,y in zip(dense(theta),c)) != theta**3/3, 'dense extension must not claim order3')
    bhat=(F(1,4),F(3,8),F(3,8)); chat=(F(0),*c)
    require(sum(bhat)==1 and sum(x*y for x,y in zip(bhat,chat))==F(1,2), 'embedded order2')
    for z in (F(-1,10),F(-1),F(-3),F(-1000)):
        det=1-F(2,3)*z+z*z/6
        u=((1-z/3)/det,(1+z/3)/det)
        for i in range(2):
            require(u[i]-1-z*sum(a[i][j]*u[j] for j in range(2))==0, 'linear stage equations')
        low=1+z*(bhat[0]+bhat[1]*u[0]+bhat[2]*u[1])
        require(u[1]-low == -z**3/(24*det), 'raw embedded defect identity')
        filtered = (u[1]-low)/(1-z)**2
        require(filtered == -z**3/(24*det*(1-z)**2), 'two-filter scalar identity')
    allocations={
        'warm': {'stage_calls':480,'stage_us':F(1,4),'block_solves':192,'solve_us':F(2,25),'admission_calls':48,'admission_us':F(1),'extrema_calls':48,'extrema_us':F(1,10),'fixed_us':F(20),'event_us':F(10),'filter_proposals':60,'filter_us':F(3,10),'post_et_budget_us':F(250)},
        'frozen': {'stage_calls':480,'stage_us':F(3,5),'block_solves':192,'solve_us':F(3,25),'admission_calls':48,'admission_us':F(1),'extrema_calls':48,'extrema_us':F(4,5),'fixed_us':F(20),'event_us':F(30),'filter_proposals':60,'filter_us':F(3,10),'post_et_budget_us':F(500)}}
    costs={}
    for name,r in allocations.items():
        total=sum(r[n+'_calls']*r[n+'_us'] for n in ('stage','admission','extrema'))+r['block_solves']*r['solve_us']+r['fixed_us']+r['event_us']+r['filter_proposals']*r['filter_us']
        costs[name]={'conditional_us_per_day':float(total),'remaining_before_other_ofe_work_us':float(r['post_et_budget_us']-total),'measured':False}
    return {'status':'PASS_EXACT_ALGEBRA_ONLY','checks':['Radau order3 and stage consistency','dense stage interpolation and continuous order2 only','embedded order2','raw stiff-defect identity','two-filter scalar identity'],
            'raw_estimator_blocker':'R-high minus R-low = -z^3/(24*(1-2*z/3+z^2/6)), grows as -z/4; no stiff controller admission',
            'conditional_cost_allocation':costs,'filtered_estimator_limit':'scalar stiff decay does not prove reliability; filtered discrepancy underestimates Radau scalar local error by factor approaching 8 for z tending to negative infinity',
            'cost_model_limit':'unmeasured allocations include 60 extra physical-Jacobian factorizations, 120 filtering solves and passive receipt coupling via 60 composite calls; no feasibility or runtime qualification'}


if __name__=='__main__':
    print(json.dumps(check(),indent=2))
