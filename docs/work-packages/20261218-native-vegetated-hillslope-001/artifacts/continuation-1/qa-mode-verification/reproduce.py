#!/usr/bin/env python3
"""Isolated real-Git reproduction for verify_file_mode positive/negative cases."""

import ast
import json
import os
from pathlib import Path
import subprocess
import tempfile


REPOSITORY = Path("/workdir/openWEPP-ecohydrology-reset")
VERIFIER = REPOSITORY / (
    "docs/work-packages/20261218-native-vegetated-hillslope-001/"
    "artifacts/validation/verify_evidence_commit.py"
)
RELATIVE = "docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/sample.txt"


def extracted_helpers():
    text = VERIFIER.read_text()
    module = ast.parse(text)
    pieces = []
    for node in module.body:
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            pieces.append(ast.get_source_segment(text, node))
        elif isinstance(node, ast.FunctionDef) and node.name in {"git", "verify_file_mode"}:
            pieces.append(ast.get_source_segment(text, node))
    namespace = {}
    exec("\n".join(pieces), namespace)
    return namespace


def run(command, **kwargs):
    return subprocess.run(command, check=True, **kwargs)


def main():
    helpers = extracted_helpers()
    with tempfile.TemporaryDirectory(prefix="qa-mode-", dir="/workdir") as temporary:
        root = Path(temporary)
        os.chdir(root)
        run(["git", "init", "-q"])
        run(["git", "config", "user.email", "qa@example.invalid"])
        run(["git", "config", "user.name", "QA"])
        sample = root / RELATIVE
        sample.parent.mkdir(parents=True)
        sample.write_text("evidence\n")
        run(["git", "add", "."])
        run(["git", "commit", "-qm", "ordinary"])
        ordinary = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        helpers["verify_file_mode"](ordinary, RELATIVE, 0o644)
        run(["git", "update-index", "--chmod=+x", RELATIVE])
        run(["git", "commit", "-qm", "mode-mutation"])
        executable = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        try:
            helpers["verify_file_mode"](executable, RELATIVE, 0o644)
        except SystemExit as error:
            message = str(error)
            if "Committed evidence mode differs from source inventory" not in message:
                raise
        else:
            raise RuntimeError("executable mode unexpectedly accepted")
    print(json.dumps({
        "status": "PASS_ISOLATED_MODE_NEGATIVE",
        "ordinary_commit": ordinary,
        "executable_commit": executable,
        "expected_rejection": message,
    }, indent=2))


if __name__ == "__main__":
    main()
