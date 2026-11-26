"""Verify storage attribution and incomplete-scan reporting."""
import importlib.util
import os
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('inventory', Path(__file__).resolve().parents[1]/'storage-inventory.py')
storage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(storage)


class Inventory(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name).resolve()
        self.a, self.b = self.base/'first', self.base/'second'
        self.a.mkdir()
        self.b.mkdir()
        self.config = {'roots': {'a': str(self.a), 'b': str(self.b)},
                       'devices': {'scratch': {'path': str(self.base), 'reserve_bytes': 10**30}}}

    def test_counts_hardlink_once_and_reports_capacity_floor(self):
        f = self.a/'file'
        f.write_bytes(b'X'*1048576)
        os.link(f, self.b/'link')
        result = storage.inventory(self.config)
        self.assertTrue(result['complete'])
        expected = sum(p.stat().st_blocks*512 for p in (f, self.a, self.b))
        self.assertEqual(result['measured_allocated_bytes'], expected)
        self.assertEqual(result['roots']['b']['allocated_bytes'], self.b.stat().st_blocks*512)
        self.assertTrue(result['devices']['scratch']['below_reserve'])

    def test_nested_roots_refused(self):
        nested = self.a/'nested'
        nested.mkdir()
        self.config['roots']['nested'] = str(nested)
        with self.assertRaisesRegex(ValueError, 'roots must be disjoint'):
            storage.inventory(self.config)

    def test_missing_and_symlink_are_visible(self):
        self.config['roots']['missing'] = str(self.base/'missing')
        alias = self.base/'alias'
        alias.symlink_to(self.a, target_is_directory=True)
        self.config['roots']['alias'] = str(alias)
        result = storage.inventory(self.config)
        self.assertFalse(result['complete'])
        self.assertIsNone(result['roots']['missing']['allocated_bytes'])
        self.assertIsNone(result['roots']['alias']['allocated_bytes'])

    @unittest.skipIf(os.geteuid() == 0, 'permission-denial test requires ordinary user')
    def test_unreadable_tree_explicitly_partial(self):
        hidden = self.a/'hidden'
        hidden.mkdir()
        (hidden/'file').write_bytes(b'X'*1048576)
        self.addCleanup(hidden.chmod, 0o700)
        hidden.chmod(0)
        result = storage.inventory(self.config)
        self.assertFalse(result['complete'])
        self.assertGreater(result['du_error_lines'], 0)
        self.assertIn('allocations are partial', result['errors'][0])


if __name__ == '__main__':
    unittest.main()
