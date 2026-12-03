#!/usr/bin/env python3
"""Frozen p313 legacy lane runner: release, observer-off, observer-on."""
import hashlib, json, os, resource, shutil, subprocess, time
from pathlib import Path

ROOT = Path('/workdir/.cache/openwepp/retained/r0-p313-prefix')
FIXTURE = ROOT / 'evidence'
RUNS = ROOT / 'runs-calendar1989'
RELEASE = Path('/workdir/wepp-forest_260430_baseline/release/wepp_260430_hill')
OBSERVER = ROOT / 'evidence/wepp_hill_p313_calendar1989_observer'

def sha(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''): h.update(chunk)
    return h.hexdigest()

def tree(path):
    return {str(p.relative_to(path)): sha(p) for p in sorted(path.rglob('*')) if p.is_file()}

def runfile():
    return '\n'.join(['m','Yes','1','1','Yes','../output/H313.pass.dat','1','No',
        '../output/H313.loss.dat','No','No','Yes',
        '../output/H313.soil.dat','Yes','../output/H313.plot.dat','No','Yes',
        '../output/H313.ebe.dat','Yes','../output/H313.element.dat','No','No','No',
        'p313.man','p313.slp','p313.cli','p313.sol','0','6','0',''])

def lane(name, binary, observe):
    root = RUNS / name
    if root.exists(): shutil.rmtree(root)
    work, output = root / 'runs', root / 'output'
    work.mkdir(parents=True); output.mkdir()
    for name in ('p313.cli','p313.man','p313.slp','p313.sol','pmetpara.txt','snow.txt','gwcoeff.txt'):
        shutil.copy2(FIXTURE / name, work / name)
    stdin = work / 'p313.run'
    stdin.write_text(runfile(), encoding='ascii')
    if observe: (work / 'p313_prefix.on').touch()
    start = time.monotonic()
    runtime = '/nix/store/x1dhxxbwyg11259s6iinby13f7cxm5kc-gfortran-15.2.0-lib/lib'
    env = dict(os.environ)
    env['LD_LIBRARY_PATH'] = runtime + ':' + env.get('LD_LIBRARY_PATH', '')
    proc = subprocess.run([str(binary)], cwd=work, input=stdin.read_text(), text=True, env=env,
        preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_STACK, (resource.RLIM_INFINITY, resource.RLIM_INFINITY)),
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    elapsed = time.monotonic() - start
    (root / 'stdout').write_text(proc.stdout, encoding='utf-8', errors='surrogateescape')
    (root / 'stderr').write_text(proc.stderr, encoding='utf-8', errors='surrogateescape')
    return {'rc': proc.returncode, 'seconds': elapsed, 'output': tree(output),
        'stdout_sha256': sha(root / 'stdout'), 'stderr_sha256': sha(root / 'stderr'),
        'trace_sha256': sha(work / 'p313_prefix.trace') if (work / 'p313_prefix.trace').exists() else None,
        'trace_lines': sum(1 for _ in (work / 'p313_prefix.trace').open()) if (work / 'p313_prefix.trace').exists() else 0}

prior = json.loads((ROOT / 'evidence/run-results-output-no.json').read_text())
results = {'release': prior['release'],
           'off': lane('off', OBSERVER, False),
           'on': lane('on', OBSERVER, True)}
same = lambda a,b: results[a]['rc'] == results[b]['rc'] and results[a]['output'] == results[b]['output'] and results[a]['stdout_sha256'] == results[b]['stdout_sha256'] and results[a]['stderr_sha256'] == results[b]['stderr_sha256']
results['equality'] = {'release_off': same('release','off'), 'off_on': same('off','on'),
    'all_standard_products_equal': same('release','off') and same('off','on')}
(ROOT / 'evidence/run-results.json').write_text(json.dumps(results, indent=2, sort_keys=True) + '\n')
print(json.dumps(results['equality'], sort_keys=True))
