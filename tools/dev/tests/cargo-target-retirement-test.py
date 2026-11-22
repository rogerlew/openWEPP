"""Exercise the configured archive protocol against an isolated temporary target."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

TOOL = Path(__file__).resolve().parents[1]/'cargo-target-retirement.py'

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp).resolve()
    cache, cold, evidence = (root/name for name in ('cache', 'cold', 'evidence'))
    target = cache/'targets/frozen'
    deps = target/'debug/deps'
    deps.mkdir(parents=True)
    (target/'debug/examples').mkdir()
    (cache/'locks').mkdir()
    for lock in (target/'debug/.cargo-lock', cache/'locks/frozen.lock', cache/'locks/host-heavy.lock'):
        lock.touch()
    cold.mkdir()
    evidence.mkdir()
    cargo = deps/'fixture-0000000000000001'
    retained = deps/'fixture-0000000000000002'
    blob = b'\x7fELF\x02\x01' + bytes(10) + b'\x02\x00\x3e\x00' + b'archive bytes'
    for path in (cargo, retained):
        path.write_bytes(blob)
        path.chmod(0o750)
        os.utime(path, ns=(10**18, 10**18))
    refs = evidence/'refs.json'
    refs.write_text(json.dumps({'target': str(target), 'exact_target_scan_exit': 0,
                               'owner_scan_exit': 0, 'protected_generated': [retained.name]}))
    config = evidence/'config.json'
    config.write_text(json.dumps(dict(cache_root=str(cache), target_name='frozen', cold_root=str(cold),
                                 archive_name='archive', records_name='records', reference_file=refs.name,
                                 host_lock_paths=[str(cache/'locks/host-heavy.lock')])))
    digest = hashlib.sha256(config.read_bytes()).hexdigest()

    def invoke(action, *args, config_sha=digest, expected=0):
        result = subprocess.run([sys.executable, str(TOOL), action, '--config', str(config),
                                 '--config-sha256', config_sha, *args], capture_output=True, text=True,
                                timeout=20)
        assert result.returncode == expected, (result.stdout, result.stderr)
        return result

    invoke('prepare', config_sha='0'*64, expected=1)
    assert not (evidence/'records').exists()
    result = invoke('prepare')
    scope = json.loads(result.stdout)
    plan_path = evidence/'records/plan.json'
    manifest = json.loads(plan_path.read_text())
    assert [r['stat']['path'] for r in manifest['candidates']] == [str(cargo)]
    args = ('--plan-sha256', scope['plan_sha256'])
    invoke('archive', *args)
    journal = cold/'archive/batch-00/journal.jsonl'
    journal_sha = hashlib.sha256(journal.read_bytes()).hexdigest()
    invoke('retire', *args, '--journal-sha256', '0'*64, expected=1)
    assert cargo.is_file() and retained.is_file()
    args += ('--journal-sha256', journal_sha)
    invoke('retire', *args)
    reconcile = json.loads(invoke('reconcile', *args).stdout)
    assert not cargo.exists() and retained.is_file() and reconcile['protected_equal'] and reconcile['complete']
    # Exercise recovery even if the former target path has since moved.
    target.rename(target.with_name('moved'))
    restored = root/'fresh'
    invoke('restore', *args, '--index', '0', '--to', str(restored))
    assert restored.read_bytes() == blob and restored.stat().st_mode & 0o777 == 0o750
    invoke('restore', *args, '--index', '0', '--to', str(restored), expected=1)

print('configured selection, scope refusal, exact archive/retire, reconcile and detached restore PASS')
