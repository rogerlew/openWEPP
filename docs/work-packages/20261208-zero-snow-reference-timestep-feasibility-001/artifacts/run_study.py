"""Frozen serial study; retain failed cells without converting them to timings."""
import hashlib
import json
import math
import resource
import re
import subprocess
import time
import sys
from pathlib import Path

ART = Path(__file__).resolve().parent
PKG = ART.parent
PROTOCOL = json.loads((ART/'protocol.json').read_text())
CUSTODY = json.loads((ART/'custody.json').read_text())


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def verify():
    for item in CUSTODY['files']:
        require(hashlib.sha256((PKG/item['path']).read_bytes()).hexdigest() == item['sha256'], 'custody changed: '+item['path'])


def fields(line):
    return dict(token.split('=', 1) for token in line.split() if '=' in token)


def parse(text):
    days, events, header = [], [], {}
    for line in text.splitlines():
        if line.startswith('daily_state '):
            days.append(fields(line))
        elif line.startswith('event '):
            events.append(fields(line))
        elif line.startswith('regime_id='):
            require(not header, 'duplicate header')
            header=fields(line)
    return days, events, header


def validate(cell, row):
    days, events, header = parse(row['stdout'])
    require(len(days) <= cell['days'], 'too many completed rows')
    for i, day in enumerate(days):
        require(int(day['day_index']) == i, 'day sequence')
        require(day['carried_state']==str(cell['regime']=='chronology').lower(), 'carry/reset mode identity')
        require(float(day['completed_seconds']) == 86400, 'partial day labeled complete')
        for field in ['snow','litter_ice','litter_liquid','common_t_k','soil_t_k','cover','wmax','source_mass','source_heat_j_m2','external_heat_j_m2','snow_surface_heat_j_m2','soil_heat_j_m2','gross_melt_mass','gross_refreeze_mass','phase_s_delta','phase_i_delta','phase_l_delta']:
            require(math.isfinite(float(day[field])), 'nonfinite '+field)
        require(min(float(day[k]) for k in ['snow','litter_ice','litter_liquid','cover','wmax','gross_melt_mass','gross_refreeze_mass']) >= 0, 'invalid nonnegative state')
        require(float(day['cover']) <= 1 and float(day['snow']) < 1, 'cover/unresolved domain')
        phase=[float(day[k]) for k in ['phase_s_delta','phase_i_delta','phase_l_delta']]
        require(abs(sum(phase)) <= 1e-9+1e-8*sum(abs(x) for x in phase), 'source-separated phase mass closure')
        accepted,rejected,calls=(int(day[k]) for k in ['accepted_trials','rejected_trials','carrier_calls'])
        require(accepted>0 and rejected>=0 and calls==3*(accepted+rejected), 'controller count identity')
        if cell['regime'] != 'chronology' and i:
            require({k:v for k,v in day.items() if k!='day_index'} == {k:v for k,v in days[0].items() if k!='day_index'}, 'reset drift')
    for event in events:
        require(event['kind'] in ['creation','exhaustion'], 'unknown event')
        require(0 <= int(event['day_index']) < cell['days'], 'event day')
        lo,hi=float(event['start_s']),float(event['end_s'])
        require(0 <= lo <= hi <= 86400, 'event bracket')
    for day in days:
        records=sum(int(e['day_index'])==int(day['day_index']) for e in events)
        total=int(day['creation_boundaries'])+int(day['exhaustion_boundaries'])
        require(0 <= records <= total and records==int(day['event_records']), 'event record count')
        require(int(day['omitted_events'])==total-records, 'omitted event count')
        require(day['events_truncated']==str(total>records).lower(), 'event truncation flag')
    require(header, 'missing terminal header (even failed cells must report completed count)')
    require(int(header['completed_days']) == len(days), 'header denominator')
    require(int(header['requested_days'])==cell['days'], 'requested support identity')
    require(header['chronology']==str(cell['regime']=='chronology').lower(), 'header chronology identity')
    require(float(header['multiplier']) == cell['multiplier'], 'multiplier identity')
    require(float(header['max_step_s']) == cell['max_step_s'], 'maximum-step identity')
    require(header['regime_id'] == cell['regime'] and header['observation_mode']=='on', 'regime/mode identity')
    if row['returncode'] == 0:
        require(not row['stderr'] and len(days)==cell['days'], 'successful cell incomplete/stderr')
        require(int(header['internal_wall_ns'])>0, 'missing clock')
    else:
        require(row['returncode']==1, 'unexpected execution failure')
        prefix='trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax\n'
        require(row['stderr'].startswith(prefix), 'missing exact failure metadata')
        match=re.fullmatch(r'error day_index=(\d+) typed_error=(adaptive timestep below minimum|64 consecutive adaptive rejections) at t=([0-9.eE+\-]+), dt=([0-9.eE+\-]+)\n?', row['stderr'][len(prefix):])
        require(match is not None, 'unexpected failure taxonomy; raw evidence retained')
        require(int(match.group(1))==len(days) and len(days)<cell['days'], 'failed support identity')
        failure_t,failure_dt=float(match.group(3)),float(match.group(4))
        require(math.isfinite(failure_t) and math.isfinite(failure_dt) and 0 <= failure_t < 86400 and failure_dt > 0, 'malformed failure support')
        if match.group(2)=='adaptive timestep below minimum':
            require(failure_dt < PROTOCOL['accuracy']['min_step_s'], 'minimum-step failure above threshold')
    return days,events,header


def enrich(row, stdout, stderr):
    days,events,header=validate(row['cell'],dict(row,stdout=stdout,stderr=stderr))
    require(row['user_cpu_s']>=0 and row['system_cpu_s']>=0 and row['process_wall_ns']>0, 'invalid raw clocks')
    row.update(completed_days=len(days),days=days,events=events,header=header,status='COMPLETE' if row['returncode']==0 else 'TYPED_FAILURE')
    if row['returncode']==0:
        row['cost']={'cpu_us_per_day':(row['user_cpu_s']+row['system_cpu_s'])*1e6/len(days),'internal_wall_us_per_day':int(header['internal_wall_ns'])/1000/len(days),'process_wall_us_per_day':row['process_wall_ns']/1000/len(days)}
    return row


def main():
    verify()
    require(sys.argv[1:] in [[],['--resume-retained']], 'invalid runner invocation')
    resume=bool(sys.argv[1:])
    out=ART/'results'
    all_rows=[]
    if resume:
        manifest=json.loads((ART/'resume-manifest.json').read_text())
        require(manifest['prefix_count']==4 and manifest['first_unexecuted_cell']==4, 'unexpected retained prefix')
        expected={f'cell-{i:03d}.{suffix}' for i in range(4) for suffix in ['json','stdout','stderr']}
        require({f.name for f in out.iterdir()}==expected, 'resume would overwrite or skip results')
        for item in manifest['files']:
            require(hashlib.sha256((PKG/item['archive_path']).read_bytes()).hexdigest()==item['sha256'], 'archive mutation')
            require((PKG/item['live_path']).read_bytes()==(PKG/item['archive_path']).read_bytes(), 'live prefix differs from archive')
        old=json.loads((PKG/manifest['old_custody']).read_text())
        new_hashes={f['path']:f['sha256'] for f in CUSTODY['files']}
        for item in old['files']:
            if item['path']!='artifacts/run_study.py':
                require(new_hashes[item['path']]==item['sha256'], 'non-parser input changed across epochs')
        for i in range(4):
            stem=out/f'cell-{i:03d}'
            original=json.loads(stem.with_suffix('.json').read_text())
            require(original['index']==i and original['cell']==PROTOCOL['cells'][i], 'prefix cell identity')
            cell=original['cell']
            argv=[str(PKG/PROTOCOL['binary']),'--regime',cell['regime'],'--iterations',str(cell['days']),'--multiplier',str(cell['multiplier']),'--max-step',str(cell['max_step_s'])]
            require(original['argv']==argv, 'prefix command identity')
            row=enrich(dict(original),stem.with_suffix('.stdout').read_text(),stem.with_suffix('.stderr').read_text())
            if i<3:
                require(row==original, 'previous finalized result changed')
            else:
                row['parse_recovery']='Derived from immutable first-parser-failure cell003 raw streams and original clocks; not rerun.'
                stem.with_suffix('.json').write_text(json.dumps(row,indent=2)+'\n')
            all_rows.append(row)
        print('Revalidated retained cells000-003 without subprocess launch; cell003 remains TYPED_FAILURE',flush=True)
    else:
        out.mkdir(exist_ok=False)
    first=len(all_rows)
    for index,cell in enumerate(PROTOCOL['cells']):
        if index<first:
            continue
        verify()
        argv=[str(PKG/PROTOCOL['binary']),'--regime',cell['regime'],'--iterations',str(cell['days']),'--multiplier',str(cell['multiplier']),'--max-step',str(cell['max_step_s'])]
        before=resource.getrusage(resource.RUSAGE_CHILDREN)
        start=time.perf_counter_ns()
        proc=subprocess.run(argv,cwd=PKG,text=True,capture_output=True,check=False)
        wall=time.perf_counter_ns()-start
        after=resource.getrusage(resource.RUSAGE_CHILDREN)
        stem=out/f'cell-{index:03d}'
        require(not any(stem.with_suffix('.'+suffix).exists() for suffix in ['json','stdout','stderr']), 'result overwrite refused')
        stem.with_suffix('.stdout').write_text(proc.stdout)
        stem.with_suffix('.stderr').write_text(proc.stderr)
        row=dict(index=index,cell=cell,argv=argv,returncode=proc.returncode,user_cpu_s=after.ru_utime-before.ru_utime,system_cpu_s=after.ru_stime-before.ru_stime,process_wall_ns=wall,cumulative_child_peak_rss_kib=after.ru_maxrss)
        stem.with_suffix('.json').write_text(json.dumps(row,indent=2)+'\n')
        row=enrich(row,proc.stdout,proc.stderr)
        stem.with_suffix('.json').write_text(json.dumps(row,indent=2)+'\n')
        all_rows.append(row)
        verify()
        print(f"{index+1}/{len(PROTOCOL['cells'])} {cell['lane']} {cell['regime']} x{cell['multiplier']} cap={cell['max_step_s']} {row['status']} completed={row['completed_days']}",flush=True)
    (out/'index.json').write_text(json.dumps(dict(cells=len(all_rows),complete=sum(r['status']=='COMPLETE' for r in all_rows),typed_failures=sum(r['status']=='TYPED_FAILURE' for r in all_rows),completed_days=sum(r['completed_days'] for r in all_rows),rows=[f'cell-{r["index"]:03d}.json' for r in all_rows],continuation='first4 retained, remaining128 executed after exact-metadata parser repair' if resume else None),indent=2)+'\n')


if __name__=='__main__':
    main()
