"""Focused read-only tests for the legacy target inventory."""
import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock


spec = importlib.util.spec_from_file_location(
    'legacy_inventory', Path(__file__).resolve().parents[1]/'legacy-target-inventory.py')
inventory = importlib.util.module_from_spec(spec)
spec.loader.exec_module(inventory)


class LegacyTargetInventory(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()/'cache'
        (self.root/'targets').mkdir(parents=True)
        (self.root/'locks').mkdir()

    def target(self, name):
        path = self.root/'targets'/name
        path.mkdir()
        return path

    def report(self):
        return inventory.inventory([str(self.root)])

    def row(self, report, name):
        return next(item for item in report['pools'][0]['targets'] if item['name'] == name)

    def test_absent_stale_live_and_malformed_records(self):
        self.target('absent')
        self.target('stale')
        self.target('live')
        self.target('malformed')
        (self.root/'locks'/'stale.lock').write_text('999999999 1\n')
        start = inventory.proc_start(os.getpid())
        (self.root/'locks'/'live.lock').write_text(f'{os.getpid()} {start}\n')
        (self.root/'locks'/'malformed.lock').write_text('not an owner\n')
        report = self.report()
        self.assertEqual(self.row(report, 'absent')['owner']['status'], 'absent')
        self.assertEqual(self.row(report, 'stale')['owner']['status'], 'stale')
        self.assertEqual(self.row(report, 'live')['owner']['status'], 'live')
        self.assertEqual(self.row(report, 'malformed')['owner']['status'], 'ambiguous')

    def test_held_lock_and_observable_fd_user(self):
        target = self.target('held')
        start = inventory.proc_start(os.getpid())
        lock = self.root/'locks'/'held.lock'
        lock.write_text(f'{os.getpid()} {start}\n')
        child = subprocess.Popen(
            [sys.executable, '-c',
             'import fcntl,sys,time; f=open(sys.argv[1]); fcntl.flock(f, fcntl.LOCK_EX); '
             'print("locked", flush=True); time.sleep(20)', str(lock)],
            cwd=target, stdout=subprocess.PIPE, text=True)
        def stop_child():
            if child.poll() is None:
                child.kill()
            child.wait()
            child.stdout.close()
        self.addCleanup(stop_child)
        self.assertEqual(child.stdout.readline().strip(), 'locked')
        report = self.report()
        self.assertEqual(self.row(report, 'held')['owner']['status'], 'held')
        self.assertIn(child.pid, [item['pid'] for item in self.row(report, 'held')['observable_users']])

    def test_one_du_invocation_deduplicates_hardlinks_and_never_mutates(self):
        first, second = self.target('first'), self.target('second')
        data = first/'blob'
        data.write_bytes(b'x' * 1024 * 1024)
        os.link(data, second/'same-blob')
        before = {str(path.relative_to(self.root)): (path.lstat().st_ino, path.read_bytes())
                  for path in (self.root/'locks').iterdir()}
        report = self.report()
        after = {str(path.relative_to(self.root)): (path.lstat().st_ino, path.read_bytes())
                 for path in (self.root/'locks').iterdir()}
        direct = subprocess.run(['du', '-s', '-x', '-B1', '-0', '--', str(first), str(second)],
                                capture_output=True, check=True).stdout
        expected = sum(int(line.split(b'\t', 1)[0]) for line in direct.split(b'\0') if line)
        self.assertEqual(report['pools'][0]['allocated_bytes'], expected)
        self.assertEqual(before, after)
        self.assertEqual(report['retirement_decision'], 'not made')

    def test_symlink_leaf_is_visible_incomplete(self):
        actual = self.target('actual')
        (self.root/'targets'/'alias').symlink_to(actual, target_is_directory=True)
        report = self.report()
        self.assertFalse(report['complete'])
        self.assertTrue(any('alias: target leaf is not a physical directory' in item for item in report['errors']))

    def test_lock_path_swap_is_ambiguous(self):
        lock = self.root/'locks'/'swapped.lock'
        lock.write_text('1 1\n')
        replacement = self.root/'locks'/'replacement.lock'
        replacement.write_text('2 2\n')
        real_read, swapped = os.read, False

        def read_then_swap(fd, size):
            nonlocal swapped
            result = real_read(fd, size)
            if not swapped:
                swapped = True
                os.replace(replacement, lock)
            return result

        with mock.patch.object(inventory.os, 'read', side_effect=read_then_swap):
            _, status, reason = inventory.lock_observation(lock)
        self.assertEqual(status, 'ambiguous')
        self.assertIn('changed while reading', reason)


if __name__ == '__main__':
    unittest.main()
