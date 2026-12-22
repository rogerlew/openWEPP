#!/usr/bin/env python3
"""Run the real native CLI, then inject a worker exit failure before routing.

The wrapper changes only process exit status after successful native execution.
It does not fabricate model output. This proves supervisor refusal/preservation,
not successful final publication repair or solver-counter no-replay.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shlex
import shutil
import subprocess
import time


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def inventory(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*')) if p.is_file()}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('watershed', type=Path)
    ap.add_argument('hill', type=Path)
    ap.add_argument('build_record', type=Path)
    ap.add_argument('bundle', type=Path)
    ap.add_argument('destination', type=Path)
    args = ap.parse_args()
    watershed, hill, build, source = (p.resolve(strict=True) for p in
                                     (args.watershed, args.hill, args.build_record, args.bundle))
    record = json.loads(build.read_text())
    bound = {item['sha256'] for item in record['binaries'].values()}
    require((record.get('source_stable') or record.get('source_unchanged'))
            and sha(watershed) in bound and sha(hill) in bound, 'Unbound production executables')
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    before = {str(p): sha(p) for p in (watershed, hill, build, Path(__file__).resolve())}
    source_before = inventory(source)
    shutil.copytree(source, out / 'inputs')
    shutil.copyfile(build, out / 'build-record.json')
    shutil.copyfile(Path(__file__), out / 'driver.executed.py')
    count = out / 'child-invocations.txt'
    wrapper = out / 'late-failure-worker.sh'
    wrapper.write_text('#!/bin/sh\n'
        + "printf 'entered\\n' >> " + shlex.quote(str(count)) + '\n'
        + 'if ' + shlex.quote(str(hill)) + ' "$@"; then\n'
        + "  printf 'completed\\n' >> " + shlex.quote(str(count)) + '\n'
        + "  printf 'NATIVE_TEST_LATE_FAILURE_AFTER_SUCCESS\\n' >&2\n"
        + '  exit 97\nelse\n  exit $?\nfi\n')
    wrapper.chmod(0o555)
    before[str(wrapper)] = sha(wrapper)
    protocol = dict(scope=__doc__, source_inputs=source_before, identities=before,
                    expected_first_error='CLIWAT-E-043', expected_retry_error='CLIWAT-E-044')
    (out / 'protocol.json').write_text(json.dumps(protocol, indent=2) + '\n')
    argv = [str(watershed), '--run-dir', str(out / 'inputs/watershed'), '--run-file', 'case.run',
            '--output-dir', str(out / 'output'), '--hillslope-binary', str(wrapper), '--policy', 'compat']
    commands = []

    def invoke(label, expected):
        require(datetime.now(timezone.utc) < datetime(2026, 12, 22, 0, 37, tzinfo=timezone.utc), 'Owner ceiling')
        row = dict(label=label, argv=argv, start_utc=datetime.now(timezone.utc).isoformat())
        commands.append(row)
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        started = time.monotonic()
        with (out / (label + '.stdout')).open('wb') as stdout, (out / (label + '.stderr')).open('wb') as stderr:
            process = subprocess.run(argv, stdout=stdout, stderr=stderr, check=False)
        row.update(exit=process.returncode, wall_seconds=time.monotonic() - started,
                   end_utc=datetime.now(timezone.utc).isoformat())
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        require(process.returncode != 0 and expected in (out / (label + '.stderr')).read_text(),
                f'{label}: wrong failure surface')
        require(not list((out / 'output').rglob('*.parquet')), 'Routing/publication exposed Parquet')
        require(not list((out / 'output').rglob('receiver-receipt.json')), 'Routing receipt exposed')

    invoke('late-failure', 'CLIWAT-E-043')
    job = out / 'output/hillslope-jobs/H1'
    require(count.read_text() == 'entered\ncompleted\n', 'Real child did not successfully finish exactly once')
    require('NATIVE_TEST_LATE_FAILURE_AFTER_SUCCESS' in (job / 'H1.stderr.log').read_text(), 'Missing fault marker')
    manifest = json.loads((job / 'H1.manifest.json').read_text())
    require(manifest['output_checksums']['native_hbp'] == sha(job / 'H1.hbp'), 'Actual native PASS/manifest join')
    require(manifest['binary_sha256'] == sha(hill), 'Manifest does not identify real CLI')
    protected = {str(p.relative_to(job)): sha(p) for p in job.rglob('*') if p.is_file()
                 and (p.name in ('H1.hbp', 'H1.manifest.json', 'H1.hbp.creation-utc') or 'native-days' in p.parts)}
    require(len(protected) >= 7, 'Incomplete native committed output set')
    (out / 'protected-before-retry.json').write_text(json.dumps(protected, indent=2) + '\n')
    invoke('supervisor-retry', 'CLIWAT-E-044')
    require(count.read_text() == 'entered\ncompleted\n', 'Rejected supervisor retry relaunched child')
    require(all(sha(job / name) == digest for name, digest in protected.items()), 'Committed output changed')
    require(inventory(source) == source_before and inventory(out / 'inputs') == source_before, 'Input changed')
    require(all(sha(Path(p)) == digest for p, digest in before.items()), 'Executable/driver identity changed')
    result = dict(status='PASS', scope=__doc__, real_child_success_before_fault=True,
                  supervisor_rejected_before_routing=True, committed_outputs_preserved=True,
                  retry_rejected_without_child_relaunch=True, identities_unchanged=True)
    (out / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
