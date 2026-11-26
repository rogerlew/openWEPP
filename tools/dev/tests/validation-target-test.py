"""Lifecycle tests using private test targets and an isolated evidence registry."""
import json
import importlib.util
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

TOOL = Path(__file__).resolve().parents[1]/'validation-target.py'


class Lifecycle(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix='.storage-test-', dir=Path.cwd())
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.registry, self.scratch = self.root/'registry', self.root/'scratch'
        self.registry.mkdir()
        self.scratch.mkdir()

    def invocation(self, source, *options):
        return [sys.executable, str(TOOL), 'run', '--registry', str(self.registry), '--scratch',
                str(self.scratch), *options, '--', sys.executable, '-c', source]

    def call(self, source, *options):
        return subprocess.run(self.invocation(source, *options), capture_output=True, text=True, timeout=10)

    def record(self, result):
        run = Path(result.stdout.strip())
        return run, json.loads((run/'run.json').read_text())

    def test_repeated_success_and_failure_release_with_logs(self):
        for code in (0, 3, 0):
            result = self.call('import os,sys; from pathlib import Path;'
                               'Path(os.environ["CARGO_TARGET_DIR"],"artifact").write_bytes(b"x"*8192);'
                               'print("result");print("details",file=sys.stderr);'
                               f'sys.exit({code})', '--retain', 'artifact')
            self.assertEqual(result.returncode, code, result.stderr)
            run, row = self.record(result)
            self.assertEqual((row['phase'], row['exit_code']), ('released', code))
            self.assertGreaterEqual(row['observed_peak_allocated_bytes'], 8192)
            self.assertEqual((run/'retained/artifact').read_bytes(), b'x'*8192)
            self.assertEqual((run/'stdout.log').read_text(), 'result\n')
            self.assertEqual((run/'stderr.log').read_text(), 'details\n')
            self.assertEqual(list(self.scratch.iterdir()), [])

    def test_low_capacity_refuses_before_allocation(self):
        result = self.call('raise AssertionError("must not launch")', '--minimum-free', str(10**30))
        self.assertEqual(result.returncode, 125)
        self.assertIn('below required', result.stderr)
        self.assertEqual(list(self.scratch.iterdir()), [])
        self.assertEqual(list(self.registry.iterdir()), [])

    def test_missing_evidence_holds_target(self):
        result = self.call('pass', '--retain', 'missing')
        self.assertEqual(result.returncode, 125)
        _, row = self.record(result)
        self.assertEqual(row['phase'], 'held')
        self.assertTrue(Path(row['target']).is_dir())

    def test_replaced_target_refuses_and_leaves_replacement(self):
        result = self.call('import os; from pathlib import Path;'
                           'p=Path(os.environ["CARGO_TARGET_DIR"]);'
                           'p.rename(p.with_name("old")); p.mkdir(); (p/"sentinel").touch()')
        self.assertEqual(result.returncode, 125)
        _, row = self.record(result)
        self.assertIn('identity changed', row['reason'])
        self.assertTrue((Path(row['target'])/'sentinel').exists())

    def test_symlink_inside_target_does_not_delete_destination(self):
        outside = self.root/'outside'
        outside.mkdir()
        (outside/'sentinel').touch()
        result = self.call('import os; from pathlib import Path;'
                           f'Path(os.environ["CARGO_TARGET_DIR"],"link").symlink_to({str(outside)!r})')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((outside/'sentinel').exists())

    def test_replacement_during_release_move_is_preserved(self):
        spec = importlib.util.spec_from_file_location('validation_target', TOOL)
        pilot = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(pilot)
        target, quarantine = self.scratch/'target', self.scratch/'quarantine'
        target.mkdir()
        quarantine.mkdir()
        record = {name + '_identity': pilot.identity(path.stat()) for name, path in
                  [('scratch', self.scratch), ('target', target), ('quarantine', quarantine)]}
        rename = os.rename

        def replace_before_move(source, destination, **fds):
            rename(target, self.scratch/'original')
            target.mkdir()
            (target/'keep').touch()
            rename(source, destination, **fds)

        with patch.object(pilot.os, 'rename', replace_before_move):
            with self.assertRaisesRegex(ValueError, 'changed during move'):
                pilot.release(self.scratch, target, quarantine, record)
        self.assertTrue((quarantine/'target/keep').exists())
        self.assertTrue((self.scratch/'original').exists())

    def test_live_child_after_command_exit_holds_target(self):
        result = self.call('import subprocess,sys;subprocess.Popen([sys.executable,"-c",'
                           '"import time; time.sleep(10)"])')
        self.assertEqual(result.returncode, 125)
        _, row = self.record(result)
        self.addCleanup(os.killpg, row['child_group'], signal.SIGTERM)
        self.assertIn('group still active', row['reason'])
        self.assertTrue(Path(row['target']).exists())

    def test_detached_descendant_holds_target(self):
        result = self.call('import subprocess,sys; from pathlib import Path;'
                           'import os; child=subprocess.Popen([sys.executable,"-c",'
                           '"import time; time.sleep(10)"],start_new_session=True);'
                           'Path(os.environ["CARGO_TARGET_DIR"],"detached").write_text(str(child.pid))')
        self.assertEqual(result.returncode, 125, result.stderr)
        _, row = self.record(result)
        pid = int((Path(row['target'])/'detached').read_text())
        self.addCleanup(os.kill, pid, signal.SIGTERM)
        self.assertIn('descendant still active', row['reason'])

    def test_interruption_retains_data_and_lease_is_reported(self):
        command = self.invocation('import os,time; from pathlib import Path;'
                                  'Path(os.environ["CARGO_TARGET_DIR"],"ready").touch(); time.sleep(10)')
        with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as wrapper:
            try:
                run = Path(wrapper.stdout.readline().strip())
                for _ in range(200):
                    row = json.loads((run/'run.json').read_text())
                    if 'child_group' in row and (Path(row['target'])/'ready').exists():
                        break
                    time.sleep(0.01)
                else:
                    self.fail('child failed to publish readiness')
                self.addCleanup(os.killpg, row['child_group'], signal.SIGTERM)
                wrapper.kill()
                wrapper.wait(timeout=5)
                report = subprocess.check_output([sys.executable, str(TOOL), 'report',
                                                  '--registry', str(self.registry)], text=True)
                observed = json.loads(report)
                self.assertEqual((observed['phase'], observed['lease']), ('running', 'active'))
                self.assertTrue((Path(row['target'])/'ready').exists())
            finally:
                if wrapper.poll() is None:
                    wrapper.kill()


if __name__ == '__main__':
    unittest.main()
