"""Reduce retained primitive batches without empty-loop subtraction."""
import argparse
import json
import math
from freeze_proof import inventory,sha,ROOT
import statistics
from pathlib import Path

P=Path(__file__).resolve().parents[1]


def reduce(rows, protocol):
    for row in rows:
        if set(row)!=set(protocol['raw_row_fields']):raise ValueError('raw row schema mismatch')
        if row['iterations']>protocol['calibration_max_iterations']:raise ValueError('iteration cap exceeded')
        if row['schema_version']!=1 or row['kind'] not in ('calibration','measurement'):raise ValueError('invalid raw row kind/version')
        if not all(type(row[key]) is int and row[key]>0 for key in ('iterations','wall_ns')) or type(row['cpu_ns']) is not int or row['cpu_ns']<0 or not math.isfinite(row['checksum']):raise ValueError('nonfinite/invalid raw row')
        counts=row['pool_counts'];n=row['iterations']
        if any(type(x) is not int or x<0 for x in counts) or len(counts)!=16 or sum(counts)!=n or any(x not in (n//16,(n+15)//16) for x in counts):raise ValueError('timing pool coverage invalid')
    expected={(regime,op) for regime in ('warm','frozen') for op in protocol['operations']}
    observed={(row['regime'],row['operation']) for row in rows}
    if observed!=expected:raise ValueError('incomplete or unexpected benchmark inventory')
    summary={}
    for regime in ('warm','frozen'):
        costs={}
        for op in protocol['operations']:
            selected=[row for row in rows if row['regime']==regime and row['operation']==op]
            calibration=[row for row in selected if row['kind']=='calibration']
            if not calibration or calibration[0]['iterations']!=protocol['calibration_initial_iterations']:raise ValueError('missing initial calibration')
            for before,after in zip(calibration,calibration[1:]):
                if after['iterations']!=2*before['iterations']:raise ValueError('missing calibration observation')
            if calibration[-1]['cpu_ns']<protocol['calibration_target_cpu_ns']:raise ValueError('calibration did not reach timing floor')
            batches=[row for row in selected if row['kind']=='measurement']
            if len(batches)!=protocol['repetitions']:raise ValueError('incorrect repetition count')
            if {row['repetition'] for row in batches}!=set(range(protocol['repetitions'])):raise ValueError('duplicate repetition')
            if any(row['iterations']<=0 or row['cpu_ns']<protocol['minimum_batch_cpu_ns'] or row['wall_ns']<=0 for row in batches):
                raise ValueError('inadequate/nonpositive timing batch')
            if any(row.get('error') for row in selected):raise ValueError('primitive typed failure')
            cpu=[row['cpu_ns']/row['iterations']/1000 for row in batches]
            wall=[row['wall_ns']/row['iterations']/1000 for row in batches]
            costs[op]={'cpu_median_us':statistics.median(cpu),'cpu_max_us':max(cpu),
                       'wall_median_us':statistics.median(wall),'wall_max_us':max(wall)}
        components={op:count*costs[op]['cpu_max_us'] for op,count in protocol['daily_counts'].items()}
        subtotal=sum(components.values())
        reserve=sum(protocol['unmeasured_reserves_us'][regime].values())
        budget=protocol['generous_ground_remainder_us'][regime]
        overlap = min(20., components['prepare'])
        verdict = ('FAIL_MEASURED_SUBTOTAL' if subtotal>budget else
                   'PASS' if subtotal+reserve<=budget else
                   'UNRESOLVED_OVERLAP' if subtotal+reserve-overlap<=budget else 'FAIL_CONDITIONAL_LEDGER')
        summary[regime]={'operations':costs,'daily_measured_components_us':components,
                         'measured_subtotal_us':subtotal,'unmeasured_reserve_us':reserve,
                         'conditional_total_us':subtotal+reserve,'possible_preparation_reserve_overlap_us':overlap,
                         'conditional_lower_total_us':subtotal+reserve-overlap,'budget_us':budget,
                         'gap_us':subtotal+reserve-budget,
                         'conditional_cost':verdict}
    return summary


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('raw',type=Path)
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    frozen=json.loads((P/'inputs/freeze.json').read_text())
    receipt=json.loads((P/'artifacts/cost-run.json').read_text())
    if receipt['exit'] or not receipt['postrun_identity_unchanged'] or receipt['raw_sha256']!=sha(args.raw) or receipt['freeze_sha256']!=sha(P/'inputs/freeze.json'):
        raise ValueError('run identity/integrity failure')
    expected_argv=[str(ROOT/frozen['binary']),'benchmark','--input',str(P/'inputs/timing.json'),'--protocol',str(P/'inputs/cost-protocol.json')]
    if receipt['argv']!=expected_argv or receipt['stderr_sha256']!=sha(P/'artifacts/cost-stderr.log'):
        raise ValueError('benchmark command/stderr custody failure')
    if inventory(ROOT/frozen['binary'])!=frozen['files']:raise ValueError('frozen identity drift')
    rows=[json.loads(line) for line in args.raw.read_text().splitlines() if line.strip()]
    protocol=json.loads((P/'inputs/cost-protocol.json').read_text())
    result=reduce(rows,protocol)
    args.output.write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps({regime:{k:v for k,v in data.items() if k not in ('operations','daily_measured_components_us')} for regime,data in result.items()}))


if __name__=='__main__':main()
