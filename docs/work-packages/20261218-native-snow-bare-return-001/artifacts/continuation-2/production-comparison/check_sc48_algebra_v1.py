"""Development algebra only: no actual R6 or transformed historical wire."""
import ast,copy,hashlib,json,pathlib,sys
P=pathlib.Path(__file__).resolve().parent
sys.path.insert(0,str(P))
import audit_sc48_v1 as a
import aliases_sc48_v1 as aliases
import schema_sc48_v1 as schema
import compare_sc48_v1 as trajectory
from poisons_sc48_v1 import additions

def main():
 out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=False)
 sources=['check_sc48_algebra_v1.py','run_sc48_v1.py','audit_sc48_v1.py','aliases_sc48_v1.py','schema_sc48_v1.py','material_sc47_v1.py','compare_sc48_v1.py','poisons_sc48_v1.py','sc48-protocol-v1.md','sc47-protocol-v2.md','sc47-protocol-v1.md']
 paths=[P/x for x in sources]+[trajectory.REF/f'v5.arm{x}.json' for x in ('10','3')]+[trajectory.ROOT/'docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md']
 (out/'premeasurement.json').write_text(json.dumps({str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths},indent=2)+'\n')
 for name in sources:
  if name.endswith('.py'):ast.parse((P/name).read_text())
 receiver={}
 for arm in ('10','3'):
  j=next(x for x in json.load(open(trajectory.REF/f'v5.arm{arm}.json'))['rows'] if x['segment']=='joint')
  values={}
  for name in ('covered_sensible','bare_sensible'):
   ts=[v for nm,v,_ in j['terms']['joint.H'] if nm==name];assert len(ts)==1;values[name]=ts[0]
  receiver[arm]=values
 assert set(aliases.expected_ledger({name:0. for name,_ in aliases.LEDGER_MAP.values()} | {name:0. for pair in aliases.AGGREGATES.values() for name in pair}))==set(schema.LEDGER.split())
 book=a.Audit();folds=[]
 for step,(pre,post,snow,litter) in enumerate([(100.,105.,25.,-20.),(105.,110.,-30.,35.)]):
  offset=len(book.leaves);book.leaf('joint_surface',pre,post,[-(snow+litter)],'synthetic joint',[-snow,-litter])
  for i in range(10):book.leaf(f'soil{i}',0.,0.,[],'synthetic soil')
  fold=book.fold(book.leaves[offset:],[pre],[post],'synthetic interval');expected=abs(pre)+abs(post)+abs(snow)+abs(litter)
  assert fold['joint_surface']['scale_j_m2']==fold['system']['scale_j_m2']==expected
  folds.append(fold)
 whole=book.fold(book.leaves,[100.],[110.],'synthetic period');assert whole['joint_surface']['scale_j_m2']==whole['system']['scale_j_m2']==320.
 failures=[]
 for actual,expected in [(dict(residual_j_m2=0.,scale_j_m2=220.),whole['joint_surface']),(dict(residual_j_m2=0.,scale_j_m2=330.),whole['system'])]:
  try:a.assertion(actual,expected,'synthetic netted or double-counted sensible scale')
  except a.Failure as exc:failures.append(str(exc))
  else:raise AssertionError('bad scale admitted')
 # Build only the common-alias input from algebra operands; never a production day.
 g={name:0. for name,_ in aliases.LEDGER_MAP.values()} | {name:0. for pair in aliases.AGGREGATES.values() for name in pair}
 g.update(sensible_j_m2=5.,snow_sensible_j_m2=25.,litter_sensible_j_m2=-20.,soil_top_debit_j_m2=0.,soil_top_credit_j_m2=0.)
 ground={'ledger':aliases.expected_ledger(g),'top_litter_debit_j_m2':0.,'top_soil_credit_j_m2':0.,'snow_contact_out_j_m2':0.};r={'integrals':g,'common_ground':ground};aliases.validate(r,a.req,a.exact,a.close)
 alias_failures=[]
 for key in ground['ledger']:
  bad=copy.deepcopy(r);bad['common_ground']['ledger'][key]+=1.
  try:aliases.validate(bad,a.req,a.exact,a.close)
  except a.Failure as exc:alias_failures.append({'field':key,'first_failure':str(exc)})
  else:raise AssertionError('bad alias admitted '+key)
 result={'status':'PASS_DEVELOPMENT_ALGEBRA_ONLY','actual_R6':'NOT RUN','actual_wire_poisons':'NOT RUN','independent_receiver_operands':receiver,'synthetic_interval_folds':folds,'synthetic_period_fold':whole,'rejected_bad_scales':failures,'alias_inventory_count':len(ground['ledger']),'synthetic_alias_failures':alias_failures,'planned_added_wire_poisons':len(additions([],1,4,[1,'cold_snow','clocks',4,'common_node'],[1,'energy_accounting'])),'syntax':'PASS'}
 (out/'result.json').write_text(json.dumps(result,indent=2,allow_nan=False)+'\n');print(result['status'],len(alias_failures),'aliases',result['planned_added_wire_poisons'],'new planned wire poisons')
if __name__=='__main__':main()
