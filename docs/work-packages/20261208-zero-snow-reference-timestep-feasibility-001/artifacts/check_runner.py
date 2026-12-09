"""Real retained schema and typed-failure checks under optimized Python; no model runs."""
import ast
import re
from pathlib import Path

ART=Path(__file__).resolve().parent
source=ast.parse((ART/'run_study.py').read_text())
source.body=[n for n in source.body if not (isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='CUSTODY' for t in n.targets)) and not isinstance(n,ast.If)]
ns={'__file__':str(ART/'run_study.py')}
exec(compile(source,'run_study.py','exec'),ns)
complete_cell={'regime':'chronology','days':90,'multiplier':1,'max_step_s':60}
failed_cell={'regime':'chronology','days':90,'multiplier':.1,'max_step_s':60}
complete=(ART/'buildlogs/parent-chronology-scale1-cap60.stdout').read_text()
failed=(ART/'first-parser-failure/results/cell-003.stdout').read_text()
stderr=(ART/'first-parser-failure/results/cell-003.stderr').read_text()
ns['validate'](complete_cell,dict(stdout=complete,stderr='',returncode=0))
ns['validate'](failed_cell,dict(stdout=failed,stderr=stderr,returncode=1))
prefix='trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax\n'
poisons=[('wrong-failure-day',failed_cell,failed,stderr.replace('day_index=0','day_index=1'),1,'failed support identity'),('domain-not-adaptive',failed_cell,failed,prefix+'error day_index=0 typed_error=invalid diagnostic input: caloric projection closure\n',1,'unexpected failure taxonomy'),('cli',failed_cell,failed,'error CLI\n',2,'unexpected execution failure'),('nonfinite-support',failed_cell,failed,re.sub(r'at t=[0-9.]+','at t=NaN',stderr),1,'unexpected failure taxonomy'),('wrong-cap',complete_cell,complete.replace('max_step_s=60','max_step_s=300'),'',0,'maximum-step identity'),('reset-chronology',complete_cell,complete.replace('carried_state=true','carried_state=false'),'',0,'carry/reset mode'),('missing-day',complete_cell,'\n'.join(l for l in complete.splitlines() if not l.startswith('daily_state')),'',0,'header denominator'),('false-completion',failed_cell,failed.replace('completed_days=0','completed_days=90'),stderr,1,'header denominator'),('missing-metadata',failed_cell,failed,stderr.removeprefix(prefix),1,'missing exact failure metadata'),('wrong-norm',failed_cell,failed,stderr.replace('history_operand=shared_history_mass','history_operand=raw_wmax'),1,'missing exact failure metadata')]
for name,cell,stdout,err,code,reason in poisons:
    try:ns['validate'](cell,dict(stdout=stdout,stderr=err,returncode=code))
    except RuntimeError as exc:
        if reason not in str(exc):raise RuntimeError('wrong rejection reason '+name+': '+str(exc)) from exc
        print(name+': rejected by '+reason)
    else:raise RuntimeError('invalid evidence accepted: '+name)
print('PASS: real90day schema, retained realreferencefailure,10 exact malformed/taxonomy probes; no subprocess launched')
