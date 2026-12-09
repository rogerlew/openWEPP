"""Validate prospective 4 x 9 x 32 completed seven-day candidate timing records.

Failed repetitions retain raw cost and attempted/completed counts but have no
successful per-day cost: their elapsed time includes the failed attempt.
"""
import argparse
import copy
import json
import math
import statistics
from pathlib import Path
from compare_reference import PROTOCOL, require
from run_candidate import verify_run


def check(rows):
    cases={case['id'] for case in PROTOCOL['cases']}
    indexed={}
    for row in rows:
        case=row['case_id']; repetition=row['repetition']
        require(case in cases and type(repetition) is int and 0<=repetition<9,'timing identity')
        key=(case,repetition)
        require(key not in indexed,'duplicate timing repetition')
        require(row['execution_mode']=='timing' and row['trace_enabled'] is False,'timing mode/trace')
        require(row['requested_repetitions']==9 and row['requested_batches']==32,'timing scope drift')
        n=row['completed_batches']; attempted=row['attempted_batches']
        require(type(n) is int and 0<=n<=32 and type(attempted) is int,'timing batch counts')
        require(row['completed_days']==n*7 and row['completed_intervals']==n*168,'completed support denominator')
        for field in ('cpu_ns','wall_ns'):
            require(isinstance(row[field],(int,float)) and math.isfinite(row[field]) and row[field]>=0,'timing clock')
        require(row['cpu_clock']=='Linux /proc/thread-self/schedstat runtime','CPU clock drift')
        if row['status']=='SUCCESS':
            require(n==32 and attempted==32 and row['failure'] is None,'incomplete successful timing')
        else:
            require(row['status']=='TYPED_FAILURE' and n<32 and attempted==n+1,'failed attempt count')
            require(row['failure']['code'] in ('NG-E-001','NG-E-002','NG-E-003','NG-E-004'),'untyped timing failure')
        indexed[key]=row
    require(set(indexed)=={(case,r) for case in cases for r in range(9)},'incomplete timing matrix')
    result={}
    aims={'dry_warm':200.,'wet_warm':200.,'frozen_ground':450.,'freeze_thaw':2000.}
    whole={'dry_warm':500.,'wet_warm':500.,'frozen_ground':750.,'freeze_thaw':2500.}
    for case in sorted(cases):
        selected=[indexed[(case,r)] for r in range(9)]
        failed=[row for row in selected if row['status']!='SUCCESS']
        record={'status':'UNRESOLVED' if failed else 'COMPLETE','attempted_batches':sum(r['attempted_batches'] for r in selected),
                'completed_batches':sum(r['completed_batches'] for r in selected),
                'completed_days':sum(r['completed_days'] for r in selected),'failed_repetitions':failed,
                'engineering_ground_aim_us_cpu':aims[case],'whole_ofe_budget_us_cpu':whole[case],'et_reserved_us_cpu':250.}
        if not failed:
            for clock in ('cpu','wall'):
                costs=[r[clock+'_ns']/1000/r['completed_days'] for r in selected]
                record[clock+'_us_per_completed_ground_day']={'median':statistics.median(costs),'min':min(costs),'max':max(costs),'all_repetitions':costs}
            median=record['cpu_us_per_completed_ground_day']['median']
            record['engineering_aim']='PASS' if median<=aims[case] else 'MISS'
            record['remaining_us_cpu_after_ground_and_et']=whole[case]-250.-median
            record['whole_ofe_qualified']=False
        result[case]=record
    return {'status':'COMPLETE' if all(r['status']=='COMPLETE' for r in result.values()) else 'UNRESOLVED',
            'scope':'ground-only single-threaded consumer; excludes native ET and other OFE work; not release/whole-run qualification','cases':result}


def self_test():
    rows=[{'case_id':case['id'],'repetition':r,'execution_mode':'timing','trace_enabled':False,
           'requested_repetitions':9,'requested_batches':32,'completed_batches':32,'attempted_batches':32,
           'completed_days':224,'completed_intervals':5376,'cpu_ns':22400000,'wall_ns':24640000,
           'cpu_clock':'Linux /proc/thread-self/schedstat runtime','status':'SUCCESS','failure':None}
          for case in PROTOCOL['cases'] for r in range(9)]
    require(check(rows)['status']=='COMPLETE','complete control')
    for kind in ('denominator','partial_success','missing','duplicate'):
        bad=copy.deepcopy(rows)
        if kind=='denominator': bad[0]['completed_days']+=1
        elif kind=='partial_success': bad[0].update(completed_batches=31,completed_days=217,completed_intervals=5208)
        elif kind=='missing': bad.pop()
        else: bad.append(bad[0])
        try: check(bad)
        except ValueError: pass
        else: raise ValueError('missed '+kind)
    failed=copy.deepcopy(rows)
    failed[0].update(status='TYPED_FAILURE',completed_batches=2,attempted_batches=3,completed_days=14,completed_intervals=336,failure={'code':'NG-E-004'})
    result=check(failed)
    require(result['status']=='UNRESOLVED' and 'cpu_us_per_completed_ground_day' not in result['cases'][failed[0]['case_id']],'failed cost entered denominator')
    return {'status':'PASS','checks':['complete control','denominator mutation','partial success','missing/duplicate repetitions','failed attempt excluded from cost']}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test',action='store_true')
    parser.add_argument('timing',nargs='?',type=Path)
    parser.add_argument('--run-receipt',type=Path)
    args=parser.parse_args()
    if args.self_test: result=self_test()
    else:
        require(args.timing is not None,'timing JSONL required')
        require(args.timing.suffix != '.gz','timing evidence must remain uncompressed JSONL')
        require(args.run_receipt is not None,'frozen timing run receipt required')
        provenance=verify_run(args.timing,'timing',args.run_receipt)
        result=check(json.loads(line) for line in args.timing.read_text().splitlines() if line.strip())
        result['provenance']=provenance
    print(json.dumps(result,indent=2))
