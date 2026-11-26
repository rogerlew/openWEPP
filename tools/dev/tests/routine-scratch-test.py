#!/usr/bin/env python3
"""Verify routine Nextest scratch is disposed after success and failure."""

import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock


TOOL = Path(__file__).resolve().parents[1] / "default-cargo.py"
LIFECYCLE = Path(__file__).resolve().parents[1] / "development-cache.py"
SPEC = importlib.util.spec_from_file_location("default_cargo", TOOL)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class RoutineScratch(unittest.TestCase):
    def exercise(self, result, phase):
        with tempfile.TemporaryDirectory() as root:
            cache = Path(root) / "cache"
            cache.mkdir()
            checkout = Path(root) / "checkout"
            checkout.mkdir()

            def fake_call(argv, **_kwargs):
                registry = Path(argv[argv.index("--registry") + 1])
                self.assertIn("--routine", argv)
                run = registry / "run-1"
                run.mkdir()
                (run / "run.json").write_text(json.dumps({"phase": phase}))
                (run / "stdout.log").write_text("stdout\n")
                (run / "stderr.log").write_text("stderr\n")
                return result

            with mock.patch.dict(os.environ, {"OPENWEPP_REPO_ROOT": str(checkout)}, clear=False), \
                    mock.patch.object(subprocess, "call", side_effect=fake_call):
                observed = MODULE.run_nextest(cache, ["cargo", "nextest", "run"])

            self.assertEqual(observed, result)
            if phase == "held":
                self.assertEqual(len(list(cache.iterdir())), 1)
            else:
                self.assertEqual(list(cache.iterdir()), [])

    def test_success_scratch_is_removed(self):
        self.exercise(0, "released")

    def test_failure_scratch_is_removed(self):
        self.exercise(1, "released")

    def test_held_scratch_is_preserved(self):
        self.exercise(125, "held")


class CargoScratch(unittest.TestCase):
    def test_real_child_receives_private_tmpdir_and_success_releases_it(self):
        with tempfile.TemporaryDirectory() as root:
            root_path = Path(root)
            pool = root_path / "pool"
            fake = root_path / "cargo"
            fake.write_text(
                f"#!{sys.executable}\n"
                "import os\n"
                "from pathlib import Path\n"
                "target = Path(os.environ['CARGO_TARGET_DIR'])\n"
                "(target / 'tmpdir.txt').write_text(os.environ['TMPDIR'])\n"
                "print(target, flush=True)\n"
            )
            fake.chmod(0o700)
            command = [sys.executable, str(LIFECYCLE), "init",
                       "--pool", str(pool), "--budget-bytes", str(8 * 1024 * 1024),
                       "--reserve-bytes", "0"]
            subprocess.run(command, check=True, capture_output=True)
            command = [sys.executable, str(LIFECYCLE), "run",
                       "--pool", str(pool), "--key", "tmp", "--growth-bytes", "0",
                       "--", str(fake), "check"]
            result = subprocess.run(command, check=True, capture_output=True, text=True)
            target = Path(result.stdout.strip())
            observed = Path((target / "tmpdir.txt").read_text())
            self.assertTrue(str(observed).startswith(str(target) + "/.openwepp-cargo-"))
            self.assertFalse(observed.exists())


if __name__ == "__main__":
    unittest.main()
