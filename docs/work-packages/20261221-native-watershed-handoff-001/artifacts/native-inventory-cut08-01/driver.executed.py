#!/usr/bin/env python3
"""Production supervisor inventory negatives; no routing/worker execution claim."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
from datetime import datetime, timezone


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('hbp', type=Path)
    ap.add_argument('manifest', type=Path)
    ap.add_argument('probe', type=Path)
    ap.add_argument('probe_build_record', type=Path)
    ap.add_argument('destination', type=Path)
    args = ap.parse_args()
    originals = [p.resolve(strict=True) for p in (args.hbp, args.manifest, args.probe, args.probe_build_record)]
    hbp, manifest, probe, build = originals
    before = {str(p): sha(p) for p in [*originals, Path(__file__).resolve()]}
    build_record = json.loads(build.read_text())
    if build_record['output_sha256'] != sha(probe) or build_record['exit'] != 0 or not build_record['inputs_unchanged']:
        raise RuntimeError('Probe is not bound to a stable successful build')
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(Path(__file__), out / 'driver.executed.py')
    (out / 'bin').mkdir()
    copied_probe = out / 'bin' / probe.name
    shutil.copy2(probe, copied_probe)
    copied_probe.chmod(0o555)
    for path, name in [(hbp, 'original.hbp'), (manifest, 'original.manifest.json'),
                       (build, 'probe-build-record.json')]:
        shutil.copyfile(path, out / name)
    probe_source = Path(__file__).with_name('native-inventory-probe.rs')
    if sha(probe_source) != build_record['source_sha256']:
        raise RuntimeError('Probe source does not match build record')
    shutil.copyfile(probe_source, out / 'probe.executed.rs')
    before[str(probe_source.resolve())] = sha(probe_source)
    before[str(copied_probe)] = sha(copied_probe)
    probe = copied_probe
    # Identity errors retain valid real scientific bytes; corrupt/truncated cases
    # update the manifest digest to reach the parser beyond the digest join.
    cases = [('valid', 'ordinary', None), ('valid-generated', 'generated', None),
             ('corrupt', 'ordinary', 'failed parsing required native'),
             ('truncated', 'ordinary', 'failed parsing required native'),
             ('stale', 'generated', 'stale relative to freshness marker'),
             ('duplicate', 'duplicate', 'duplicate hillslope id'),
             ('foreign', 'foreign', 'failed parsing required native'),
             ('partial-foreign', 'partial', 'failed parsing required native'),
             ('partial-missing', 'partial-missing', 'pass inventory missing hillslope 2'),
             ('missing-marker', 'generated', 'missing freshness marker'),
             ('missing-timing', 'generated', 'missing timing record'),
             ('missing-manifest', 'generated', 'missing manifest'),
             ('invalid-manifest', 'ordinary', 'invalid native worker manifest'),
             ('missing-checksum', 'ordinary', 'lacks output_checksums.native_hbp'),
             ('nonstring-checksum', 'ordinary', 'lacks output_checksums.native_hbp'),
             ('digest-mismatch', 'ordinary', 'digest differs from worker manifest')]
    (out / 'protocol.json').write_text(json.dumps(dict(cases=cases, inputs=before, scope=__doc__), indent=2) + '\n')
    rows = []
    for name, mode, expected in cases:
        if datetime.now(timezone.utc) >= datetime(2026, 12, 22, 0, 37, tzinfo=timezone.utc):
            raise RuntimeError('Owner execution ceiling reached')
        root = out / name
        root.mkdir()
        packet = bytearray(hbp.read_bytes())
        if name == 'corrupt':
            packet[len(packet) // 2] ^= 1
        elif name == 'truncated':
            packet = packet[:-13]
        (root / 'H1.hbp').write_bytes(packet)
        metadata = json.loads(manifest.read_text())
        if name in ('corrupt', 'truncated'):
            metadata['output_checksums']['native_hbp'] = sha(root / 'H1.hbp')
        elif name == 'digest-mismatch':
            metadata['output_checksums']['native_hbp'] = '0' * 64
        elif name == 'missing-checksum':
            del metadata['output_checksums']['native_hbp']
        elif name == 'nonstring-checksum':
            metadata['output_checksums']['native_hbp'] = 42
        (root / 'H1.manifest.json').write_text(json.dumps(metadata, indent=2) + '\n')
        if name == 'invalid-manifest':
            (root / 'H1.manifest.json').write_text('{')
        (root / 'freshness.marker').write_text('inventory-negative-fixture\n')
        (root / 'timing.json').write_text('{}\n')
        # Explicit nanosecond mtimes remove sleep/filesystem scheduling ambiguity.
        epoch = 1_800_000_000_000_000_000
        for p in root.iterdir():
            os.utime(p, ns=(epoch + 2_000_000_000, epoch + 2_000_000_000))
        marker_epoch = epoch + (4_000_000_000 if name == 'stale' else 0)
        os.utime(root / 'freshness.marker', ns=(marker_epoch, marker_epoch))
        absent = {'missing-marker': 'freshness.marker', 'missing-timing': 'timing.json',
                  'missing-manifest': 'H1.manifest.json'}.get(name)
        if absent:
            (root / absent).unlink()
        files_before = {p.name: sha(p) for p in root.iterdir()}
        argv = [str(probe), mode, str(root)]
        run = subprocess.run(argv, capture_output=True, text=True, check=False)
        files_after = {p.name: sha(p) for p in root.iterdir()}
        output = run.stdout + run.stderr
        passed = (run.returncode == 0 and output.strip() == 'ACCEPT days=2') if expected is None else (
            run.returncode == 2 and output.startswith('REJECT ') and expected in output and 'ACCEPT ' not in output)
        rows.append(dict(case=name, argv=argv, exit=run.returncode, stdout=run.stdout, stderr=run.stderr,
                         file_bytes_unchanged=files_before == files_after, passed=passed))
        (out / 'results.json').write_text(json.dumps(rows, indent=2) + '\n')
    unchanged = all(sha(Path(p)) == digest for p, digest in before.items())
    passed = unchanged and all(row['passed'] and row['file_bytes_unchanged'] for row in rows)
    result = dict(status='PASS' if passed else 'FAIL', scope=__doc__, inputs_unchanged=unchanged,
                  cases=len(rows), passed=sum(row['passed'] for row in rows))
    (out / 'summary.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if passed else 1)


if __name__ == '__main__':
    main()
