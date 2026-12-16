"""External ordinary-CLI acceptance probes; no simulation implementation imports.

Each invocation needs a fresh evidence directory. A failure is retained and exits
nonzero; this program does not amend expected outcomes after observing results.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def digest(data):
    return hashlib.sha256(data).hexdigest()


def lookup(value, path):
    for key in path:
        value = value[key]
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--fixture", type=Path, required=True)
    parser.add_argument("--evidence-dir", type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    raw = args.fixture.read_bytes()
    fixture = json.loads(raw)
    root = args.evidence_dir.resolve()
    root.mkdir(parents=True, exist_ok=False)
    protocol_path = Path(__file__).with_name("ordinary-admission-vector-protocol.json")
    protocol = json.loads(protocol_path.read_text())
    report = {"binary_sha256": digest(binary.read_bytes()),
              "fixture_sha256": digest(raw), "protocol_sha256": digest(protocol_path.read_bytes()),
              "checks": [], "status": "RUNNING"}

    def run(name, payload, expected_success, directory=None):
        job = directory or root / name
        if directory is None:
            job.mkdir()
            (job / "supplied.json").write_text(json.dumps(payload, allow_nan=False))
            (job / "case.run").write_text(
                'schema = "openwepp-hillslope-runfile-v1"\n'
                'run_name = "ordinary-native-acceptance"\nunit_system = "metric"\n'
                '[inputs]\nsupplied_native_ground_v1 = "supplied.json"\n'
                '[outputs]\nnative_daily = "native"\n')
        argv = [str(binary), "--run-dir", str(job), "--run-file", "case.run",
                "--output-dir", str(job / "output"), "--policy", "compat"]
        result = subprocess.run(argv, capture_output=True, check=False)
        (root / (name + ".stdout")).write_bytes(result.stdout)
        (root / (name + ".stderr")).write_bytes(result.stderr)
        row = {"name": name, "argv": argv, "exit": result.returncode,
               "expected_success": expected_success}
        report["checks"].append(row)
        assert (result.returncode == 0) == expected_success, row
        return job

    try:
        job = run("two_dates", fixture, True)
        lane = job / "native" / str(fixture["run_binding"]["run_id"]) / "lane-000"
        snapshots = {}
        sinks = []
        for ordinal in range(len(fixture["days"])):
            result_path = lane / f"day-{ordinal + 1}.json"
            manifest_path = lane / f"day-{ordinal + 1}.manifest.json"
            result_bytes = result_path.read_bytes()
            manifest = json.loads(manifest_path.read_bytes())
            day = fixture["days"][ordinal]
            assert set(manifest) == {"schema", "run_id", "lane_id", "day_ordinal",
                "day_interval_id", "utc_date", "sink_filename", "sink_sha256",
                "supplied_json_sha256", "runfile_sha256", "supplied_pointer"}
            assert manifest["schema"] == "openwepp-native-day-manifest-v1"
            assert manifest["run_id"] == fixture["run_binding"]["run_id"]
            assert manifest["lane_id"] == 0
            assert manifest["utc_date"] == day["identity"]["utc_date"]
            assert manifest["supplied_pointer"] == "supplied.json"
            assert manifest["sink_sha256"] == digest(result_bytes)
            assert manifest["supplied_json_sha256"] == digest((job / "supplied.json").read_bytes())
            assert manifest["runfile_sha256"] == digest((job / "case.run").read_bytes())
            assert manifest["sink_filename"] == result_path.name
            assert manifest["day_ordinal"] == ordinal
            assert manifest["day_interval_id"] == ordinal + 1
            sink = json.loads(result_bytes)
            assert sink["schema"] == "openwepp.native-daily-sink" and sink["version"] == 1
            assert sink["binding"] == fixture["run_binding"]
            assert sink["identity"] == day["identity"]
            assert sink["requests"] == day["requests"]
            assert sink["rain_receipts"] == day["rain_receipts"]
            assert sink["sink_id"] == {"run_id": fixture["run_binding"]["run_id"],
                "lane_id": 0, "day_ordinal": ordinal, "day_interval_id": ordinal + 1}
            sinks.append(sink)
            for path in (result_path, manifest_path):
                snapshots[path] = path.read_bytes()
        assert len(sinks) >= 2
        assert sinks[0]["requests"][0]["forcing"] != sinks[1]["requests"][0]["forcing"]
        assert sinks[0]["final_state"] == sinks[1]["initial_state"]
        assert sinks[0]["authoritative"]["q_lw_j_m2"] != sinks[1]["authoritative"]["q_lw_j_m2"]
        provenance = json.loads((job / "output" / "openwepp_hillslope_run_manifest.json").read_bytes())
        assert {"schema", "engine", "binary_path", "binary_sha256", "binary_sidecar_path",
                "binary_sidecar_sha256", "source_commit", "invoked_utc", "argv", "run_dir",
                "run_file", "input_checksums", "output_checksums"} <= set(provenance)
        assert provenance["schema"] == "openwepp-hillslope-run-manifest-v1"
        assert provenance["engine"] == "openwepp"
        for path, data in snapshots.items():
            assert provenance["output_checksums"][str(path)] == digest(data)
        for name in ("case.run", "supplied.json"):
            path = job / name
            assert provenance["input_checksums"][str(path)] == digest(path.read_bytes())
        preserved = root / "positive-output-snapshot"
        preserved.mkdir()
        for path, data in snapshots.items():
            (preserved / path.name).write_bytes(data)
        run("identical_retry", fixture, True, job)
        assert all(path.read_bytes() == data for path, data in snapshots.items())
        first = lane / "day-1.json"
        first.write_bytes(b"conflicting preexisting result\n")
        before = {path: path.read_bytes() for path in snapshots}
        run("conflicting_result", fixture, False, job)
        assert all(path.read_bytes() == data for path, data in before.items())
        first.write_bytes(snapshots[first])
        first_manifest = lane / "day-1.manifest.json"
        first_manifest.unlink()
        orphan_before = {path: path.read_bytes() for path in snapshots if path != first_manifest}
        run("orphan_result", fixture, False, job)
        assert not first_manifest.exists()
        assert all(path.read_bytes() == data for path, data in orphan_before.items())
        outside = root / "preexisting-manifest-target.json"
        outside.write_bytes(snapshots[first_manifest])
        first_manifest.symlink_to(outside)
        run("symlink_manifest", fixture, False, job)
        assert first_manifest.is_symlink()
        assert outside.read_bytes() == snapshots[first_manifest]
        assert all(path.read_bytes() == data for path, data in orphan_before.items())
        first_manifest.unlink()
        first_manifest.write_bytes(snapshots[first_manifest])
        first.unlink()
        first.mkdir()
        sentinel = first / "preexisting-data"
        sentinel.write_bytes(b"preserve this unrelated directory content\n")
        run("nonregular_result", fixture, False, job)
        assert first.is_dir()
        assert sentinel.read_bytes() == b"preserve this unrelated directory content\n"
        assert all(path.read_bytes() == data for path, data in snapshots.items() if path != first)
        for case in protocol["cases"]:
            payload = copy.deepcopy(fixture)
            for operation in case["operations"]:
                path = operation["path"]
                parent = lookup(payload, path[:-1])
                if operation["op"] == "remove":
                    del parent[path[-1]]
                elif operation["op"] == "set":
                    parent[path[-1]] = operation["value"]
                elif operation["op"] == "copy":
                    parent[path[-1]] = copy.deepcopy(lookup(payload, operation["from"]))
                elif operation["op"] == "swap":
                    other = operation["other"]
                    other_parent = lookup(payload, other[:-1])
                    parent[path[-1]], other_parent[other[-1]] = (
                        other_parent[other[-1]], parent[path[-1]])
                else:
                    raise ValueError(f"Unknown mutation {operation}")
            invalid_job = run(case["name"], payload, False)
            assert not list((invalid_job / "native").rglob("*.json")), case["name"]
        report["status"] = "PASS"
    except (AssertionError, OSError, ValueError, KeyError) as error:
        report["status"] = "FAIL"
        report["failure"] = str(error)
    finally:
        (root / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))
    return 0 if report["status"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
