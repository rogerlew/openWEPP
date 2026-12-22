#!/usr/bin/env python3
"""Run frozen event/control and independent audits; no package-acceptance inference.

Invoke in the pinned environment for pyarrow. The build record must describe
the supplied executable bytes. Full qualification, fault tests and reviews are
separate requirements. Each destination is create-only.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('watershed', type=Path)
    parser.add_argument('hill', type=Path)
    parser.add_argument('build_record', type=Path)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--bundle', type=Path)
    args = parser.parse_args()
    watershed, hill, build = (p.resolve(strict=True) for p in
                              (args.watershed, args.hill, args.build_record))
    here = Path(__file__).resolve().parent
    package = here.parent
    qa = here / 'qa'
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    commands = []
    scripts = [here / 'run-bundle.py', here / 'native-carry-continuity.py',
               qa / 'native-hbp-independent-oracle.py',
               qa / 'raw-receipt-audit-v1.py', qa / 'raw-receipt-audit-v2.py',
               qa / 'hbp-raw-field-reconstruction.py',
               qa / 'connected-water-reconstruction-v3.py',
               qa / 'public-sediment-readback-v2.py',
               qa / 'native-loss-table-readback-v3.py',
               qa / 'receiver-reconstruction-v7.py', Path(__file__).resolve()]
    before = {str(p): sha(p) for p in scripts}
    (out / 'helpers.before.json').write_text(json.dumps(before, indent=2) + '\n')

    def run(label, argv):
        argv = [str(x) for x in argv]
        row = dict(label=label, argv=argv,
                   start_utc=datetime.now(timezone.utc).isoformat())
        with (out / (label + '.stdout')).open('wb') as stdout, \
                (out / (label + '.stderr')).open('wb') as stderr:
            result = subprocess.run(argv, stdout=stdout, stderr=stderr)
        row.update(exit=result.returncode,
                   end_utc=datetime.now(timezone.utc).isoformat())
        commands.append(row)
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        if result.returncode:
            raise RuntimeError(f'{label} failed; see retained stderr')

    cases = {}
    for label, runfile, source, receiver, run_id in [
        ('event', 'watershed/case.run', 'handoff-comparison', 'receiver', 2026122101),
        ('control', 'watershed-control/case.run', 'handoff-control', 'control-receiver', 2026122001),
    ]:
        destination = out / label
        run(label + '-execute', [sys.executable, here / 'run-bundle.py',
            watershed, build, args.bundle or package / 'inputs', runfile, destination,
            '--hill-binary', hill, '--argument=--policy', '--argument=compat'])
        job = destination / 'output/hillslope-jobs/H1'
        copied = destination / 'inputs'
        native = job / 'native-days' / str(run_id)
        profile = copied / receiver / 'receiver.json'
        hbp_report = out / (label + '-hbp.json')
        run(label + '-hbp', [sys.executable, qa / 'native-hbp-independent-oracle.py',
            '--hbp', job / 'H1.hbp', '--descriptor', copied / source / 'handoff.json',
            '--supplied-v4', copied / source / 'input.json',
            '--runfile', job / 'H1.run.toml', '--receiver-profile', profile,
            '--native-days', native, '--out', hbp_report])
        raw_report = out / (label + '-raw.json')
        run(label + '-raw', [sys.executable, qa / 'hbp-raw-field-reconstruction.py',
            '--oracle', qa / 'native-hbp-independent-oracle.py',
            '--hbp', job / 'H1.hbp', '--native-root', native, '--out', raw_report])
        for report in (hbp_report, raw_report):
            if json.loads(report.read_text()).get('status') != 'PASS':
                raise RuntimeError(f'Independent report did not pass: {report}')
        run(label + '-water-heat', [sys.executable,
            qa / 'connected-water-reconstruction-v3.py', '--candidate-dir', job,
            '--output', out / (label + '-water-heat.json'),
            '--manifest', job / 'H1.manifest.json',
            '--expected-run-id', run_id, '--expected-days', 2,
            '--expected-upper-area-m2', 100, '--expected-lower-area-m2', 250])
        run(label + '-carry-continuity', [sys.executable,
            here / 'native-carry-continuity.py', native, out / (label + '-carry-continuity.json')])
        receipts = out / (label + '-raw-receipts.json')
        run(label + '-raw-receipts', [sys.executable, qa / 'raw-receipt-audit-v2.py',
            '--native-days', native, '--slope', copied / 'erosion-sources/lane-0.slp',
            '--out', receipts])
        checked = json.loads(receipts.read_text())
        refused = 1 if label == 'control' else 0
        expected = [
            dict(ordinary_hours=24 - refused, refused_hours=refused, passby_hours=0),
            dict(ordinary_hours=0, refused_hours=0, passby_hours=24)]
        if (checked['status'] != 'PASS'
                or [day['checks'] for day in checked['days']] != expected
                or [day['refusal_hours'] for day in checked['days']] != [[1] if refused else [], []]):
            raise RuntimeError(f'{label} receipt chronology differs from frozen control')
        public = destination / 'output/interchange/chanwb.parquet'
        audit_argv = [sys.executable, qa / 'receiver-reconstruction-v7.py',
            '--profile', profile, '--receiver-dir', copied / receiver,
            '--receipt', job / 'receiver-receipt.json',
            '--hbp-oracle-report', hbp_report, '--public-chanwb', public]
        audit_report = out / (label + '-receiver.json')
        run(label + '-receiver', [*audit_argv, '--out', audit_report])
        audit = json.loads(audit_report.read_text())
        if audit.get('conservation_status') != 'PASS':
            raise RuntimeError(f'{label} receiver conservation not established')
        run(label + '-public-sediment', [sys.executable,
            qa / 'public-sediment-readback-v2.py', '--receipt', job / 'receiver-receipt.json',
            '--receiver-audit', audit_report, '--loss-chn',
            destination / 'output/interchange/loss_pw0.chn.parquet',
            '--expected-rows', 1, '--out', out / (label + '-public-sediment.json')])
        run(label + '-all-loss-tables', [sys.executable,
            qa / 'native-loss-table-readback-v3.py',
            '--interchange', destination / 'output/interchange',
            '--hbp-report', hbp_report, '--receiver-audit', audit_report,
            '--receiver-receipt', job / 'receiver-receipt.json',
            '--out', out / (label + '-all-loss-tables.json')])
        cases[label] = dict(public=public, report=audit_report, argv=audit_argv)

    comparison = out / 'signed-comparison.json'
    run('signed-comparison', [*cases['event']['argv'],
        '--control-chanwb', cases['control']['public'],
        '--control-audit-report', cases['control']['report'], '--out', comparison])
    if json.loads(comparison.read_text()).get('status') != 'PASS':
        raise RuntimeError('Signed outlet comparison did not pass')
    after = {str(p): sha(p) for p in scripts}
    (out / 'helpers.after.json').write_text(json.dumps(after, indent=2) + '\n')
    if before != after:
        raise RuntimeError('Reproduction helpers changed during execution')
    (out / 'result.json').write_text(json.dumps({
        'scope': 'event/control execution and independent reconstruction only',
        'status': 'PASS', 'package_acceptance': 'requires separate qualification and review',
        'signed_comparison': str(comparison), 'helpers_unchanged': True,
    }, indent=2) + '\n')


if __name__ == '__main__':
    main()
