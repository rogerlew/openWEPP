"""Exercise cache ownership and byte budgets with disposable Cargo stand-ins."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest

TOOL = Path(__file__).resolve().parents[1]/'development-cache.py'
MIB = 1024**2


class CacheBudget(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()
        self.pool = self.root/'pool'
        self.fake = self.root/'cargo'
        self.fake.write_text(f'#!{sys.executable}\n' + '''
import os,time,sys
from pathlib import Path
target = Path(os.environ['CARGO_TARGET_DIR'])
size = int(os.environ['DEV_TEST_BYTES'])
with (target/'blob').open('wb') as f:
    f.write(b'x'*size)
print(target, flush=True)
if os.getenv('DEV_TEST_HOLD'):
    time.sleep(60)
sys.exit(int(os.getenv('DEV_TEST_EXIT', '0')))
''')
        self.fake.chmod(0o700)
        self.call('init', '--budget-bytes', str(3*MIB), '--reserve-bytes', '0', check=True)

    def args(self, action, *args):
        return [sys.executable, str(TOOL), action, '--pool', str(self.pool), *args]

    def call(self, action, *args, **kwargs):
        return subprocess.run(self.args(action, *args), capture_output=True, text=True, timeout=10, **kwargs)

    def command(self, key, growth):
        return ['--key', key, '--growth-bytes', str(growth), '--', str(self.fake), 'check']

    def build(self, key, size, growth, exit_code=0):
        env = dict(os.environ, DEV_TEST_BYTES=str(size), DEV_TEST_EXIT=str(exit_code))
        return self.call('run', *self.command(key, growth), env=env)

    def state(self):
        return json.loads(self.call('status', check=True).stdout)

    def test_reuse_and_lru(self):
        a = self.build('a', MIB, MIB)
        self.assertEqual(a.returncode, 0, a.stderr)
        b = self.build('b', MIB, MIB)
        self.assertEqual(b.returncode, 0, b.stderr)
        again = self.build('a', MIB, 0)
        self.assertEqual(again.stdout, a.stdout)
        third = self.build('c', MIB, MIB)
        self.assertEqual(third.returncode, 0, third.stderr)
        self.assertEqual(set(self.state()['entries']), {'a', 'c'})
        self.assertFalse(Path(b.stdout.strip()).exists())

    def test_oversized_result_released_and_failure_code_kept(self):
        result = self.build('too-big', 4*MIB, MIB, exit_code=3)
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertFalse(Path(result.stdout.strip()).exists())
        self.assertEqual(self.state()['allocated_bytes'], 0)

    def test_build_total_forecast_reuses_warm_output(self):
        env = dict(os.environ, DEV_TEST_BYTES=str(2*MIB))
        command = ['--key', 'build', '--growth-bytes', str(MIB//4),
                   '--expected-target-bytes', str(2*MIB), '--', str(self.fake), 'build']
        first = self.call('run', *command, env=env)
        second = self.call('run', *command, env=env)
        self.assertEqual((first.returncode, second.returncode), (0, 0), second.stderr)
        self.assertEqual(first.stdout, second.stdout)
        self.assertIn(f'development-cache: target {first.stdout.strip()}', second.stderr)
        self.assertTrue((Path(first.stdout.strip())/'blob').is_file())

    def test_successful_build_reports_evicted_output_as_failure(self):
        env = dict(os.environ, DEV_TEST_BYTES=str(4*MIB))
        result = self.call('run', '--key', 'big-build', '--growth-bytes', str(MIB),
                           '--', str(self.fake), 'build', env=env)
        self.assertEqual(result.returncode, 125, result.stderr)
        self.assertIn('outputs exceeded storage policy', result.stderr)
        self.assertFalse(Path(result.stdout.strip()).exists())

    def test_undeclared_growth_evicted_to_fit(self):
        for key, size in [('a', MIB), ('b', 2*MIB)]:
            result = self.build(key, size, 0)
            self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(set(self.state()['entries']), {'b'})
        self.assertLessEqual(self.state()['allocated_bytes'], 3*MIB)

    def test_impossible_forecast_does_not_evict_requested_or_others(self):
        self.assertEqual(self.build('a', 2*MIB, 2*MIB).returncode, 0)
        self.assertEqual(self.build('b', MIB//2, MIB//2).returncode, 0)
        refused = self.build('a', 2*MIB, 2*MIB)
        self.assertEqual(refused.returncode, 125)
        self.assertEqual(set(self.state()['entries']), {'a', 'b'})

    def test_legacy_and_unknown_paths_are_untouched(self):
        legacy = self.root/'legacy'
        legacy.mkdir()
        (legacy/'sentinel').touch()
        init = self.call('init', '--pool', str(legacy), '--budget-bytes', str(MIB), '--reserve-bytes', '0')
        self.assertEqual(init.returncode, 125)
        self.assertTrue((legacy/'sentinel').exists())
        (self.pool/'unknown').mkdir()
        result = self.build('a', MIB, MIB)
        self.assertEqual(result.returncode, 125)
        self.assertTrue((self.pool/'unknown').is_dir())

    def test_prune_idle_only_and_refuse_unknown_pool_objects(self):
        for key in ('old', 'warm'):
            self.assertEqual(self.build(key, MIB, 0).returncode, 0)
        state_path = self.pool/'pool.json'
        state = json.loads(state_path.read_text())
        state['entries']['old']['used_ns'] -= 8 * 86_400_000_000_000
        state_path.write_text(json.dumps(state))
        args = ('prune', '--max-idle-days', '7')
        unknown = self.pool/'unregistered'
        unknown.touch()
        self.assertEqual(self.call(*args).returncode, 125)
        old = self.pool/state['entries']['old']['target']
        self.assertTrue(old.is_dir())
        unknown.unlink()
        with (old/'blob').open('rb'):
            self.assertEqual(self.call(*args).returncode, 125)
            self.assertTrue(old.is_dir())
        self.assertEqual(json.loads(self.call(*args, check=True).stdout)['evicted'], 1)
        self.assertFalse(old.exists())
        self.assertEqual(set(self.state()['entries']), {'warm'})
        self.assertEqual(json.loads(self.call(*args, check=True).stdout)['evicted'], 0)

    def test_lease_blocks_second_command_and_interrupted_cache_stays_held(self):
        env = dict(os.environ, DEV_TEST_BYTES='4096', DEV_TEST_HOLD='1')
        with subprocess.Popen(self.args('run', *self.command('a', MIB)),
                              env=env, text=True, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE) as wrapper:
            child = None
            try:
                active = Path(wrapper.stdout.readline().strip())
                self.assertTrue((active/'blob').exists())
                self.assertEqual(self.build('b', 4096, MIB).returncode, 75)
                self.assertEqual(self.call('prune', '--max-idle-days', '7').returncode, 75)
                child = int(Path(f'/proc/{wrapper.pid}/task/{wrapper.pid}/children').read_text().strip())
                wrapper.kill()
                wrapper.wait(timeout=5)
                self.assertEqual(self.build('b', 4096, MIB).returncode, 75)
                os.kill(child, 15)
                child = None
                for _ in range(100):
                    report = self.call('status')
                    if report.returncode != 75:
                        break
                    time.sleep(0.02)
                self.assertEqual(report.returncode, 125)
                row = json.loads(report.stdout)
                self.assertEqual(row['entries']['a']['phase'], 'running')
                self.assertTrue((active/'blob').exists())
            finally:
                if child is not None:
                    os.kill(child, 15)
                if wrapper.poll() is None:
                    wrapper.kill()


if __name__ == '__main__':
    unittest.main()
