import datetime,json,pathlib,subprocess
root=pathlib.Path('/workdir/openWEPP-ecohydrology-reset');pub=pathlib.Path('/workdir/openWEPP-vegetated-evidence-publication');pkg=pathlib.Path('docs/work-packages/20261218-native-vegetated-hillslope-001');art=pkg/'artifacts/continuation-1';py=str(root/'.venv/bin/python');scratch=pathlib.Path('/workdir/tmp-c1/publication-c1-r2');scratch.mkdir(exist_ok=False)
now=lambda:datetime.datetime.now(datetime.timezone.utc).isoformat()
(scratch/'driver.py').write_bytes(pathlib.Path(__file__).read_bytes())
def run(label,args,cwd=pub):
 r={'argv':list(map(str,args)),'cwd':str(cwd),'start_utc':now()}
 with (scratch/(label+'.stdout')).open('w') as so,(scratch/(label+'.stderr')).open('w') as se:
  c=subprocess.run(r['argv'],cwd=cwd,stdout=so,stderr=se)
 r.update(exit=c.returncode,end_utc=now());(scratch/(label+'.json')).write_text(json.dumps(r,indent=2)+'\n');print(label,c.returncode,flush=True)
 if c.returncode:raise SystemExit(c.returncode)
 return (scratch/(label+'.stdout')).read_text().strip()
base='823d7442ced6ee59328038b9a86593a600109a6f'
assert run('publication-head',['git','rev-parse','HEAD'])==base
status=run('publication-staged-evidence',['git','status','--porcelain','--untracked-files=all'])
assert all(line[3:] in ['.gitattributes','docs/ROADMAP.md'] or line[3:].startswith(str(pkg)+'/') for line in status.splitlines())
assert run('remote-before',['git','ls-remote','origin','refs/heads/main']).split()[0]==base
assert run('source-head',['git','rev-parse','HEAD'],root)==base
run('copy',[py,str(root/pkg/'artifacts/validation/copy_evidence.py'),str(pub),str(art/'publication-copy-r2')],root)
run('stage',['git','add','--','.gitattributes','docs/ROADMAP.md',str(pkg)])
run('whitespace',['git','diff','--cached','--check'])
names=run('scope',['git','diff','--cached','--name-only']).splitlines();assert all(n in ['.gitattributes','docs/ROADMAP.md'] or n.startswith(str(pkg)+'/') for n in names)
msg=scratch/'message.txt';msg.write_text('docs: preserve vegetated restart validation and exact recovery\n\nRetain the reviewed continuation, 3152-test regression, fresh CLI and restart\nevidence, and complete unqualified source patch. Scientific custody and\nordinary retry obligations remain HOLD; no runtime implementation is activated.\n')
run('commit',['git','commit','--file',str(msg)])
commit=run('commit-head',['git','rev-parse','HEAD'])
run('verify',[py,str(pub/pkg/'artifacts/validation/verify_evidence_commit.py'),str(pub/art/'terminal-recovery-r1'),commit,str(scratch/'verification'),str(pub/art/'publication-copy-r2/result.json')])
run('push',['git','push','origin','HEAD:main'])
remote=run('remote-after',['git','ls-remote','origin','refs/heads/main']).split()[0];assert remote==commit
assert run('source-head-after',['git','rev-parse','HEAD'],root)==base
assert not run('publication-clean-after',['git','status','--porcelain','--untracked-files=all'])
(scratch/'result.json').write_text(json.dumps({'status':'PUSHED_VERIFIED_EVIDENCE_ONLY','commit':commit,'remote_main':remote,'source_head_preserved':base,'end_utc':now()},indent=2)+'\n')
