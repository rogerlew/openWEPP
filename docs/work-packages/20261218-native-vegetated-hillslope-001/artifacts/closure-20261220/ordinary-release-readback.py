"""Read the exact candidate V6 public history through ordinary release retry.

This checks release reader admission and byte preservation. Actual solver-entry
zero-call evidence is separately provided by instrumented Rust workflow tests.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shutil
import subprocess


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def inventory(root):
    result = {}
    for path in root.rglob("*"):
        require(not path.is_symlink(), f"Symlink in generated run: {path}")
        if path.is_file():
            result[str(path.relative_to(root))] = sha(path)
        else:
            require(path.is_dir(), f"Nonregular generated entry: {path}")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    candidate = args.candidate.resolve()
    out = args.destination.resolve()
    evidence_path = candidate / "execution.json"
    evidence_sha = sha(evidence_path)
    evidence = json.loads(evidence_path.read_text())
    require(all(evidence.get(key) is True for key in (
        "source_unchanged", "retained_binary_unchanged", "driver_unchanged")),
        "Candidate execution custody failed")
    binary = candidate / "openwepp-cli-hill"
    require(sha(binary) == evidence["binary_sha256"], "Candidate binary changed")
    driver = Path(__file__).resolve()
    driver_sha = sha(driver)
    out.mkdir(parents=True, exist_ok=False)
    results = []
    now = lambda: datetime.now(timezone.utc).isoformat()
    for arm in ("limited", "sufficient"):
        baseline = candidate / arm
        require(evidence["arms"][arm]["exit"] == 0, "Candidate arm failed")
        run = out / arm
        run.mkdir()
        original = {}
        for name in ("input.json", "case.run"):
            require(sha(baseline / name) == evidence["arms"][arm]["inputs"][name],
                    "Candidate immutable input changed")
            shutil.copy2(baseline / name, run / name)
            original[name] = sha(baseline / name)
        # Copy only four committed public files: no final manifest, private
        # checkpoint, resume marker, staging directory, or trust receipt.
        for day in (1, 2):
            for suffix in ("json", "manifest.json"):
                matches = list(baseline.glob(f"native-days/*/lane-000/day-{day}.{suffix}"))
                require(len(matches) == 1, "Missing or ambiguous candidate public file")
                source = matches[0]
                require(source.is_file() and not source.is_symlink(), "Nonregular candidate file")
                name = str(source.relative_to(baseline))
                target = run / name
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, target)
                original[name] = sha(source)
        require(inventory(run) == original, "Copied ordinary inputs differ")
        final = run / "output/openwepp_hillslope_run_manifest.json"
        require(not final.exists(), "Final manifest must be absent before retry")
        argv = [str(binary), "--run-dir", str(run), "--run-file", "case.run",
                "--output-dir", str(run / "output"), "--policy", "compat"]
        row = dict(arm=arm, argv=argv, cwd=str(Path.cwd()), start_utc=now(),
                   before=original, final_manifest_absent=True,
                   invocation="ordinary; no checkpoint or resume options")
        receipt = out / (arm + "-receipt.json")
        receipt.write_text(json.dumps(row, indent=2) + "\n")
        with (out / (arm + ".stdout")).open("wb") as stdout, (out / (arm + ".stderr")).open("wb") as stderr:
            result = subprocess.run(argv, stdout=stdout, stderr=stderr)
        row.update(exit=result.returncode, end_utc=now(), after=inventory(run))
        receipt.write_text(json.dumps(row, indent=2) + "\n")
        require(result.returncode == 0, f"Ordinary {arm} release retry failed")
        require(final.is_file() and not final.is_symlink(), "Missing final manifest")
        expected = {**original, str(final.relative_to(run)): sha(final)}
        require(row["after"] == expected, "Retry changed public bytes or created extra files")
        require(all(sha(baseline / name) == digest for name, digest in original.items()),
                "Original candidate bytes changed")
        row["public_bytes_preserved"] = True
        receipt.write_text(json.dumps(row, indent=2) + "\n")
        results.append(row)
    require(sha(binary) == evidence["binary_sha256"] and sha(evidence_path) == evidence_sha
            and sha(driver) == driver_sha, "Binary, candidate evidence or driver changed")
    (out / "result.json").write_text(json.dumps(dict(
        status="PASS_ORDINARY_RELEASE_READBACK", candidate_execution_sha256=evidence_sha,
        source_head=evidence["head"], binary_sha256=evidence["binary_sha256"],
        driver_sha256=driver_sha, arms=results,
        limits="Actual solver-entry zero calls require separate instrumented tests"), indent=2) + "\n")


if __name__ == "__main__":
    main()
