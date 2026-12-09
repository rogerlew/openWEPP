"""One-shot continuation after QA-interrupted process; no scientific inputs changed."""
from run_study import *

def main():
    verify()
    out=ART/'results'
    expected={f'cell-{i:03d}.{suffix}' for i in range(123) for suffix in ['json','stdout','stderr']}
    require({f.name for f in out.iterdir()}==expected, 'unexpected retained set')
    prefix=json.loads((ART/'interrupted-prefix-identity.json').read_text())
    require(len(prefix)==369 and {item['path'] for item in prefix}=={'results/'+name for name in expected}, 'prefix manifest identity')
    for item in prefix:
        require(hashlib.sha256((ART/item['path']).read_bytes()).hexdigest()==item['sha256'], 'retained prefix byte drift')
    all_rows=[]
    for i in range(123):
        stem=out/f'cell-{i:03d}'
        row=json.loads(stem.with_suffix('.json').read_text())
        require(row['index']==i and row['cell']==PROTOCOL['cells'][i], 'retained identity')
        cell=row['cell']
        argv=[str(PKG/PROTOCOL['binary']),'--regime',cell['regime'],'--iterations',str(cell['days']),'--multiplier',str(cell['multiplier']),'--max-step',str(cell['max_step_s'])]
        require(row['argv']==argv, 'retained command identity')
        require(enrich(dict(row),stem.with_suffix('.stdout').read_text(),stem.with_suffix('.stderr').read_text())==row, 'retained derived data drift')
        all_rows.append(row)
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
    (out/'index.json').write_text(json.dumps(dict(cells=len(all_rows),complete=sum(r['status']=='COMPLETE' for r in all_rows),typed_failures=sum(r['status']=='TYPED_FAILURE' for r in all_rows),completed_days=sum(r['completed_days'] for r in all_rows),rows=[f'cell-{r["index"]:03d}.json' for r in all_rows],continuation='first4 retained after parser failure; cells4..122 executed by QA continuation, interrupted; parent preserved0..122 and executed123..131 only'),indent=2)+'\n')

if __name__=='__main__':
    main()
