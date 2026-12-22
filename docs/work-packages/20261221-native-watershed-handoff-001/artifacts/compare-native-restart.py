#!/usr/bin/env python3
"""Actual fresh-process restart equivalence; no-replay needs instrumented tests.

Protocol: immutable build-bound CLI, identical frozen input copies, one full run,
one first-midnight stop and fresh-process resume. Compare public hydraulic and
erosion bytes, and independently decoded HBP values using IEEE bits. Only actual
creation UTC (header and context) and the consequent whole-packet digest differ
between independent executions. No scientific field or source identity is omitted.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import resource
import re
import shutil
import struct
import subprocess
import sys
import time
from datetime import datetime, timezone


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def inventory(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*')) if p.is_file()}


def bits(value):
    if isinstance(value, float):
        return ('f64', struct.pack('<d', value).hex())
    if isinstance(value, dict):
        return {key: bits(item) for key, item in value.items()}
    if isinstance(value, list):
        return [bits(item) for item in value]
    return value


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('binary', type=Path)
    ap.add_argument('build_record', type=Path)
    ap.add_argument('bundle', type=Path)
    ap.add_argument('destination', type=Path)
    ap.add_argument('--exercise-final-retry', action='store_true',
                    help='Retain/remove only the final manifest after marker publication, then retry normally')
    ap.add_argument('--exercise-terminal-partial', action='store_true',
                    help='Retain/remove final pair, erosion, HBP, terminal marker and manifest, then repair')
    args = ap.parse_args()
    binary = args.binary.resolve(strict=True)
    build = args.build_record.resolve(strict=True)
    source = args.bundle.resolve(strict=True)
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    oracle = Path(__file__).resolve().parent / 'qa/native-hbp-independent-oracle.py'
    identities = {str(p): sha(p) for p in (binary, build, oracle, Path(__file__).resolve())}
    source_before = inventory(source)
    record = json.loads(build.read_text())
    if record.get('source_unchanged') is True:
        source_record, patch = build.parent / 'source.json', build.parent / 'source.patch'
        require(sha(source_record) == record['source_record_sha256'], 'Source record differs')
        require(sha(patch) == record['patch_sha256'], 'Source patch differs')
        for p in (source_record, patch):
            identities[str(p)] = sha(p)
            shutil.copyfile(p, out / p.name)
    else:
        require(record.get('source_stable') is True and record['source_files']
                and re.fullmatch('[0-9a-f]{40}', record['source_commit']), 'Build source unstable/unbound')
    require(sha(binary) in {b.get('sha256') for b in record['binaries'].values()}, 'CLI not build-bound')
    shutil.copyfile(build, out / 'build-record.json')
    (out / 'bin').mkdir()
    copied_binary = out / 'bin' / binary.name
    shutil.copy2(binary, copied_binary)
    copied_binary.chmod(0o555)
    original_sidecar = binary.with_suffix('.json')
    if original_sidecar.is_file():
        identities[str(original_sidecar)] = sha(original_sidecar)
        shutil.copyfile(original_sidecar, copied_binary.with_suffix('.json'))
    copied_oracle = out / 'oracle.executed.py'
    shutil.copyfile(oracle, copied_oracle)
    shutil.copyfile(Path(__file__), out / 'driver.executed.py')
    binary, oracle = copied_binary, copied_oracle
    identities.update({str(p): sha(p) for p in (binary, oracle, out / 'driver.executed.py', out / 'build-record.json')})
    # The package retained six earlier produced files alongside its immutable
    # inputs. Preserve the original bundle; do not seed them into a fresh run.
    seeded_products = {'hbp-comparison/H1.hbp', 'hbp-comparison/H1.hbp.creation-utc'} | {
        f'hbp-comparison/native-days/2026122101/{family}/day-{day}.json'
        for family in ('connected-pair', 'native-wave1-erosion') for day in (1, 2)}
    excluded = {name: digest for name, digest in source_before.items() if name in seeded_products}
    input_files = {name: digest for name, digest in source_before.items() if name not in seeded_products}
    (out / 'input-materialization.json').write_text(json.dumps(dict(
        original_bundle=source_before, copied_inputs=input_files, excluded_prior_products=excluded), indent=2) + '\n')
    commands = []

    def invoke(label, argv):
        require(datetime.now(timezone.utc) < datetime(2026, 12, 22, 0, 37, tzinfo=timezone.utc),
                'Owner execution ceiling reached')
        entry = {'label': label, 'argv': list(map(str, argv)),
                 'start_utc': datetime.now(timezone.utc).isoformat()}
        commands.append(entry)
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        started = time.perf_counter()
        cpu = resource.getrusage(resource.RUSAGE_CHILDREN)
        with (out / f'{label}.stdout').open('wb') as stdout, (out / f'{label}.stderr').open('wb') as stderr:
            result = subprocess.run(argv, stdout=stdout, stderr=stderr, check=False)
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        entry.update(exit=result.returncode, wall_seconds=time.perf_counter() - started,
                     user_cpu_seconds=after.ru_utime - cpu.ru_utime,
                     system_cpu_seconds=after.ru_stime - cpu.ru_stime,
                     end_utc=datetime.now(timezone.utc).isoformat())
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        require(result.returncode == 0, f'{label} failed: {result.returncode}')
        require(all(sha(Path(p)) == digest for p, digest in identities.items()), 'Execution identity changed')
        return (out / f'{label}.stderr').read_text()

    roots = {}
    for arm in ('full', 'resumed'):
        root = out / arm / 'inputs'
        root.mkdir(parents=True)
        for name in input_files:
            target = root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source / name, target)
        require(inventory(root) == input_files, 'Copy differs')
        require(not (root / 'hbp-comparison/H1.hbp').exists()
                and not (root / 'hbp-comparison/H1.hbp.creation-utc').exists()
                and not (root / 'hbp-comparison/native-days').exists(), 'Seed includes produced outputs')
        roots[arm] = root

    def cli(arm, extra=()):
        return [binary, '--run-dir', roots[arm] / 'hbp-comparison', '--run-file', 'case.run',
                '--output-dir', out / arm / 'output', '--policy', 'compat', *extra]

    def raw(arm):
        return roots[arm] / 'hbp-comparison/native-days/2026122101'

    invoke('full', cli('full'))
    stopped = invoke('stop', cli('resumed', ['--supplied-native-stop-after-commit']))
    receipts = []
    for line in stopped.splitlines():
        if line.startswith('{'):
            value = json.loads(line)
            if value.get('schema') == 'openwepp.supplied-native-checkpoint-ready-v1':
                receipts.append(value)
    require(len(receipts) == 1, 'Missing unique external checkpoint receipt')
    receipt = receipts[0]
    (out / 'trusted-receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    require(set(receipt) == {'schema', 'checkpoint_sha256', 'committed_day_interval_id', 'committed_day_ordinal'},
            'Unexpected receipt fields')
    require(type(receipt['committed_day_interval_id']) is int and receipt['committed_day_interval_id'] == 1
            and type(receipt['committed_day_ordinal']) is int and receipt['committed_day_ordinal'] == 0,
            'Unexpected stop day')
    checkpoint_hash = receipt['checkpoint_sha256']
    require(isinstance(checkpoint_hash, str) and re.fullmatch('[0-9a-f]{64}', checkpoint_hash), 'Noncanonical digest')
    checkpoints = [p for p in raw('resumed').rglob('*.restart.json') if sha(p) == checkpoint_hash]
    require(len(checkpoints) == 1, 'Missing unique externally authenticated checkpoint')
    checkpoint = checkpoints[0]
    wrapper = json.loads(checkpoint.read_text())
    require(wrapper['schema'] == 'openwepp.supplied-native-wave1-composite' and wrapper['version'] == 1,
            'Expected composite checkpoint')
    require(wrapper['committed'] is True and wrapper['pending_transfer'] == [], 'Uncommitted checkpoint')
    for payload, digest in [('hydraulic_v5', 'hydraulic_v5_sha256'), ('erosion_day', 'erosion_day_sha256'),
                            ('hbp_prefix', 'hbp_prefix_sha256')]:
        require(hashlib.sha256(bytes(wrapper[payload])).hexdigest() == wrapper[digest], f'Composite digest: {payload}')
    require(not (roots['resumed'] / 'hbp-comparison/H1.hbp').exists(), 'Incomplete public PASS exposed')
    require(not (out / 'resumed/output/openwepp_hillslope_run_manifest.json').exists(), 'Premature final manifest')
    creation = roots['resumed'] / 'hbp-comparison/H1.hbp.creation-utc'
    require(creation.read_text().strip() == wrapper['created_utc'], 'Stopped creation custody differs')
    prefix = {}
    for family in ('connected-pair', 'native-wave1-erosion'):
        first = raw('resumed') / family / 'day-1.json'
        require(first.read_bytes() == (raw('full') / family / first.name).read_bytes(), 'Stopped day differs')
        require(not (first.parent / 'day-2.json').exists(), 'Stop advanced successor')
        require(set(inventory(first.parent)) == {'day-1.json'}, f'Unexpected stopped public files: {family}')
        prefix[str(first.relative_to(roots['resumed']))] = sha(first)
    require(checkpoint.parent.name == 'native-wave1-composite', 'Checkpoint not in private namespace')
    prefix.update({str(p.relative_to(roots['resumed'])): sha(p)
                   for p in checkpoint.parent.iterdir() if p.is_file()})
    prefix[str(creation.relative_to(roots['resumed']))] = sha(creation)
    marker = json.loads(checkpoint.with_name('day-1.restart.marker.json').read_text())
    transaction = json.loads(checkpoint.with_name('day-1.restart.transaction.json').read_text())
    envelope = json.loads(checkpoint.with_name('day-1.restart.envelope.json').read_text())
    require(marker['checkpoint_sha256'] == transaction['checkpoint_sha256'] == checkpoint_hash, 'Marker join')
    require(marker['context'] == transaction['context'], 'Transaction context join')
    require(bytes(envelope['checkpoint']) == checkpoint.read_bytes() and envelope['transaction'] == transaction,
            'Envelope checkpoint/transaction join')
    pair_digest = sha(raw('resumed') / 'connected-pair/day-1.json')
    require(transaction['sink_sha256'] == transaction['manifest_sha256'] == pair_digest
            and hashlib.sha256(bytes(envelope['sink'])).hexdigest() == pair_digest
            and hashlib.sha256(bytes(envelope['manifest'])).hexdigest() == pair_digest, 'Committed pair join')
    context = marker['context']
    require(context['committed_day_ordinal'] == 0 and context['committed_day_interval_id'] == 1
            and context['runfile_sha256'] == sha(roots['resumed'] / 'hbp-comparison/case.run')
            and context['supplied_sha256'] == sha(roots['resumed'] / 'handoff-comparison/input.json'), 'Marker source join')
    (out / 'stopped-files.json').write_text(json.dumps(inventory(roots['resumed']), indent=2) + '\n')
    shutil.copyfile(checkpoint, out / 'trusted-composite.restart.json')
    invoke('resume', cli('resumed', ['--supplied-native-resume', checkpoint,
                                  '--supplied-native-checkpoint-sha256', checkpoint_hash]))
    require(all(sha(roots['resumed'] / p) == digest for p, digest in prefix.items()), 'Committed prefix changed')
    for family in ('connected-pair', 'native-wave1-erosion'):
        for arm in roots:
            require(set(inventory(raw(arm) / family)) == {'day-1.json', 'day-2.json'}, 'Unexpected public daily set')
        for day in (1, 2):
            name = f'{family}/day-{day}.json'
            require((raw('full') / name).read_bytes() == (raw('resumed') / name).read_bytes(),
                    f'Raw scientific bytes differ: {name}')

    reports = {}
    for arm in roots:
        r = roots[arm]
        report = out / f'{arm}-hbp-audit.json'
        invoke(f'{arm}-oracle', [sys.executable, oracle, '--hbp', r / 'hbp-comparison/H1.hbp',
               '--descriptor', r / 'handoff-comparison/handoff.json',
               '--supplied-v4', r / 'handoff-comparison/input.json',
               '--runfile', r / 'hbp-comparison/case.run',
               '--receiver-profile', r / 'receiver/receiver.json',
               '--native-days', raw(arm), '--out', report])
        reports[arm] = json.loads(report.read_text())
        require(reports[arm]['status'] == 'PASS', 'Independent oracle failed')
        manifest_path = out / arm / 'output/openwepp_hillslope_run_manifest.json'
        manifest = json.loads(manifest_path.read_text())
        checksums = manifest['output_checksums']
        require(checksums['native_hbp'] == sha(r / 'hbp-comparison/H1.hbp'), 'Final manifest PASS join')
        require(manifest['binary_sha256'] == sha(binary), 'Final manifest executable join')
        for day in (1, 2):
            require(checksums[str(raw(arm) / f'connected-pair/day-{day}.json')]
                    == sha(raw(arm) / f'connected-pair/day-{day}.json'), 'Final manifest pair join')
            require(checksums[f'native_erosion_day_{day}'] == sha(raw(arm) / f'native-wave1-erosion/day-{day}.json'),
                    'Final manifest erosion join')
        (out / f'{arm}-files.json').write_text(json.dumps(inventory(out / arm), indent=2) + '\n')
    normalized = copy.deepcopy(reports)
    for report in normalized.values():
        report.pop('hbp_sha256')
        report['context']['created_utc'] = '<independent-generation-time>'
        report['header_strings'][2] = '<independent-generation-time>'
    require(bits(normalized['full']) == bits(normalized['resumed']), 'HBP scientific bits/identities differ')
    require(reports['resumed']['context']['created_utc'] == wrapper['created_utc'], 'Creation custody changed')
    if args.exercise_final_retry:
        completed = inventory(out / 'resumed')
        hbp_path = roots['resumed'] / 'hbp-comparison/H1.hbp'
        manifest_path = out / 'resumed/output/openwepp_hillslope_run_manifest.json'
        retained_hbp, retained_manifest = out / 'before-retry.hbp', out / 'before-retry.manifest.json'
        require(not retained_hbp.exists() and not retained_manifest.exists(), 'Retry custody path occupied')
        # A visible terminal marker requires every scientific target to exist.
        # Manifest-only failure occurs after marker publication; missing HBP
        # belongs to the separate pre-marker partial-publication protocol.
        shutil.copy2(hbp_path, retained_hbp)
        manifest_path.rename(retained_manifest)
        invoke('final-retry', cli('resumed'))
        require(hbp_path.read_bytes() == retained_hbp.read_bytes(), 'Same-generation retry changed HBP bytes')
        old_manifest, new_manifest = json.loads(retained_manifest.read_text()), json.loads(manifest_path.read_text())
        for name in ('input_checksums', 'output_checksums', 'binary_sha256', 'source_commit'):
            require(old_manifest[name] == new_manifest[name], f'Retry manifest {name} changed')
        after = inventory(out / 'resumed')
        require(set(completed) == set(after), 'Retry changed completed file membership')
        manifest_relative = str(manifest_path.relative_to(out / 'resumed'))
        require(all(after[name] == digest for name, digest in completed.items() if name != manifest_relative),
                'Retry mutated committed scientific/checkpoint/provenance files')
        (out / 'retry-files.json').write_text(json.dumps(after, indent=2) + '\n')
    if args.exercise_terminal_partial:
        completed = inventory(out / 'resumed')
        retained = out / 'terminal-partial-retained'
        retained.mkdir()
        targets = {
            'pair.json': raw('resumed') / 'connected-pair/day-2.json',
            'erosion.json': raw('resumed') / 'native-wave1-erosion/day-2.json',
            'H1.hbp': roots['resumed'] / 'hbp-comparison/H1.hbp',
            'marker.json': raw('resumed') / 'native-wave1-composite/final-native-capsule.marker.json',
            'manifest.json': out / 'resumed/output/openwepp_hillslope_run_manifest.json',
        }
        for name, path in targets.items():
            path.rename(retained / name)
        (out / 'terminal-partial-state.json').write_text(json.dumps(inventory(out / 'resumed'), indent=2) + '\n')
        invoke('terminal-partial-retry', cli('resumed'))
        after = inventory(out / 'resumed')
        require(set(completed) == set(after), 'Terminal repair changed output membership')
        manifest_relative = str(targets['manifest.json'].relative_to(out / 'resumed'))
        require(all(after[name] == digest for name, digest in completed.items() if name != manifest_relative),
                'Terminal repair changed exact scientific/capsule/marker/provenance bytes')
        old_manifest = json.loads((retained / 'manifest.json').read_text())
        new_manifest = json.loads(targets['manifest.json'].read_text())
        for name in ('input_checksums', 'output_checksums', 'binary_sha256', 'source_commit'):
            require(old_manifest[name] == new_manifest[name], f'Terminal repair manifest {name} changed')
        (out / 'terminal-repaired-files.json').write_text(json.dumps(after, indent=2) + '\n')
    require(inventory(source) == source_before, 'Frozen inputs changed')
    for root in roots.values():
        require(all(sha(root / p) == digest for p, digest in input_files.items()), 'Copied inputs changed')
    result = {'status': 'PASS', 'scope': __doc__, 'identities': identities,
              'source_inputs': source_before, 'raw_scientific_bytes_equal': True,
              'decoded_hbp_scientific_bits_equal': True, 'committed_prefix_preserved': True,
              'creation_custody_preserved': True,
              'actual_missing_manifest_after_terminal_marker_retry': args.exercise_final_retry,
              'actual_partial_terminal_publication_repair': args.exercise_terminal_partial,
              'execution_stream_hashes': {p.name: sha(p) for pattern in ('*.stdout', '*.stderr') for p in out.glob(pattern)},
              'not_proven': ['solver no-replay', 'late worker failure', 'malformed supervisor inventory']
                  + ([] if args.exercise_final_retry else ['final-only retry'])}
    (out / 'comparison.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
