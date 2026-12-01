#!/usr/bin/env python3
"""One-shot QA2 p313 observer OFF/ON runner; release control is reused."""
import hashlib
import json
import os
import resource
import shutil
import subprocess
import time
from pathlib import Path

ROOT = Path('/workdir/.cache/openwepp/retained/r0-p313-prefix')
FIXTURE = ROOT / 'evidence'
RUNS = ROOT / 'runs-qa2-repaired'
OBSERVER = ROOT / 'evidence/wepp_hill_p313_qa2_repaired_observer'
RELEASE_RESULTS = (Path('/workdir/openWEPP-ecohydrology-reset') /
    'docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/' /
    'completion/resume-p313-prefix/run-results-output-no.json')
RESULTS = (Path('/workdir/openWEPP-ecohydrology-reset') /
    'docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/' /
    'completion/resume-p313-prefix/run-results-qa2-repaired.json')
RUNTIME = '/nix/store/x1dhxxbwyg11259s6iinby13f7cxm5kc-gfortran-15.2.0-lib/lib'


def sha(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def tree(path):
    return {str(p.relative_to(path)): sha(p) for p in sorted(path.rglob('*'))
            if p.is_file()}


def runfile():
    return '\n'.join(['m', 'Yes', '1', '1', 'Yes', '../output/H313.pass.dat',
        '1', 'No', '../output/H313.loss.dat', 'No', 'No', 'Yes',
        '../output/H313.soil.dat', 'Yes', '../output/H313.plot.dat', 'No',
        'Yes', '../output/H313.ebe.dat', 'Yes', '../output/H313.element.dat',
        'No', 'No', 'No', 'p313.man', 'p313.slp', 'p313.cli', 'p313.sol',
        '0', '6', '0', ''])


def lane(name, observe):
    root = RUNS / name
    if root.exists():
        raise RuntimeError('refusing to clobber existing lane: ' + str(root))
    work, output = root / 'runs', root / 'output'
    work.mkdir(parents=True)
    output.mkdir()
    for item in ('p313.cli', 'p313.man', 'p313.slp', 'p313.sol',
                 'pmetpara.txt', 'snow.txt', 'gwcoeff.txt'):
        shutil.copy2(FIXTURE / item, work / item)
    stdin = work / 'p313.run'
    stdin.write_text(runfile(), encoding='ascii')
    if observe:
        (work / 'p313_prefix.on').touch()
    env = dict(os.environ)
    env['LD_LIBRARY_PATH'] = RUNTIME + ':' + env.get('LD_LIBRARY_PATH', '')
    start = time.monotonic()
    proc = subprocess.run([str(OBSERVER)], cwd=work, input=stdin.read_text(),
        text=True, env=env,
        preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_STACK,
            (resource.RLIM_INFINITY, resource.RLIM_INFINITY)),
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    elapsed = time.monotonic() - start
    (root / 'stdout').write_text(proc.stdout, encoding='utf-8',
        errors='surrogateescape')
    (root / 'stderr').write_text(proc.stderr, encoding='utf-8',
        errors='surrogateescape')
    trace = work / 'p313_prefix.trace'
    return {'rc': proc.returncode, 'seconds': elapsed, 'output': tree(output),
            'stdout_sha256': sha(root / 'stdout'),
            'stderr_sha256': sha(root / 'stderr'),
            'stdin_sha256': sha(stdin), 'fixture_sha256': tree(work),
            'trace_sha256': sha(trace) if trace.exists() else None,
            'trace_lines': sum(1 for _ in trace.open()) if trace.exists() else 0}


prior = json.loads(RELEASE_RESULTS.read_text())
results = {'release': prior['release'], 'off': lane('off', False),
           'on': lane('on', True),
           'observer_sha256': sha(OBSERVER), 'runtime_library_path': RUNTIME,
           'runfile_sha256': hashlib.sha256(runfile().encode('ascii')).hexdigest()}
same = lambda a, b: (results[a]['rc'] == results[b]['rc'] and
    results[a]['output'] == results[b]['output'] and
    results[a]['stdout_sha256'] == results[b]['stdout_sha256'] and
    results[a]['stderr_sha256'] == results[b]['stderr_sha256'])
results['equality'] = {'release_off': same('release', 'off'),
    'off_on': same('off', 'on'),
    'all_standard_products_equal': same('release', 'off') and
        same('off', 'on')}
RESULTS.write_text(json.dumps(results, indent=2, sort_keys=True) + '\n')
print(json.dumps(results['equality'], sort_keys=True))
