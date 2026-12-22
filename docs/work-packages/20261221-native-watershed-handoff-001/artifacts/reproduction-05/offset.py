from pathlib import Path
import runpy,sys,json
f=runpy.run_path(sys.argv[2]+'/qa/independent-reproduction-comparator.py')['hbp_scientific_bytes']
for arm in ['event','control']:
 roots=[Path(sys.argv[1])/'common-04'/n for n in ['qualified','fresh']]
 a,b=[f(p/arm/'output/hillslope-jobs/H1/H1.hbp') for p in roots]
 diffs=[i for i,(x,y) in enumerate(zip(a,b)) if x!=y]
 print(arm,len(a),len(b),len(diffs),diffs[:9],diffs[-6:])
 if diffs:
  print(a[max(0,diffs[0]-45):diffs[0]+75]);print(b[max(0,diffs[0]-45):diffs[0]+75])
 x,y=[json.load(open(p/(arm+'-hbp.json'))) for p in roots]
 for k in x:
  if x[k]!=y[k]: print(k, [i for i in x[k] if x[k][i]!=y[k][i]] if isinstance(x[k],dict) else 'diff')
