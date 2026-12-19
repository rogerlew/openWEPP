"""Epoch/period endpoint folds from v5 original operands, never residuals."""
import hashlib,json,math,pathlib
P=pathlib.Path(__file__).resolve().parent
M,E=1e-9,1e-6
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
identity={'source_sha256':sha(pathlib.Path(__file__)),'inputs':{a:sha(P/f'v5.arm{a}.json') for a in ('10','3')}}
(P/'epoch-folds.premeasurement.json').write_text(json.dumps(identity,indent=2)+'\n')
out={}
for arm in ('10','3'):
 rows=json.load(open(P/f'v5.arm{arm}.json'))['rows'];joint=next(i for i,r in enumerate(rows) if r['segment']=='joint');ingress=joint-1;retirement=joint+1
 epochs={'separate_snow_litter':rows[:ingress],'joint':rows[joint:joint+1],'ordinary_bare_litter':rows[retirement+1:],'joint_ingress_transaction':rows[ingress:ingress+1],'retirement_transaction':rows[retirement:retirement+1]};armout={}
 for epoch,rs in epochs.items():
  for period,lo,hi in [('day1',0,48),('day2',48,96),('two_day',0,96)]:
   subset=[r for r in rs if lo<=r['clock']<hi]
   if not subset:continue
   pre,post=subset[0]['pre'],subset[-1]['post'];owners={}
   for key in pre:
    terms=[{'clock':r['clock'],'segment':r['segment'],'name':n,'value':v,'scope':s} for r in subset for n,v,s in r['terms'].get(key,[])]
    operands=[post[key],-pre[key]]+[-x['value'] for x in terms];residual=math.fsum(operands)
    if not math.isfinite(residual) or abs(residual)>(E if key.endswith('.H') else M):raise ValueError((arm,epoch,period,key,residual))
    owners[key]={'start':pre[key],'end':post[key],'original_terms':terms,'residual':residual,'gross_scale':math.fsum(abs(x) for x in operands)}
   armout[epoch+'/'+period]={'start_s':subset[0]['start_s'],'end_s':subset[-1]['end_s'],'records':len(subset),'owners':owners}
 out[arm]=armout
(P/'epoch-folds.result.json').write_text(json.dumps({'status':'PASS','identity':identity,'arms':out},indent=2)+'\n')
print(json.dumps({'status':'PASS','epoch_period_folds':{a:len(x) for a,x in out.items()}}))
