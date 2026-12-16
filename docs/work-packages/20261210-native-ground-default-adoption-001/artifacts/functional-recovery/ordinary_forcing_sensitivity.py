"""Independent ordinary-CLI forcing sensitivity pair; fresh evidence dir required.

Protocol: alter only day two's first hourly downwelling longwave by +10 W/m2.
Day one sink bytes must match; day two's declared forcing and net longwave
response must differ. This establishes causality, not independent physics.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--fixture", type=Path, required=True)
    parser.add_argument("--evidence-dir", type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    raw = args.fixture.read_bytes()
    base = json.loads(raw)
    changed = copy.deepcopy(base)
    changed["days"][1]["requests"][0]["forcing"]["lw_down_w_m2"] += 10.0
    root = args.evidence_dir.resolve()
    root.mkdir(parents=True, exist_ok=False)
    report = {"status": "RUNNING", "binary_sha256": digest(binary.read_bytes()),
              "fixture_sha256": digest(raw), "runs": []}
    try:
        results = []
        for name, payload in [("baseline", base), ("changed", changed)]:
            job = root / name
            job.mkdir()
            supplied = json.dumps(payload, allow_nan=False).encode()
            (job / "supplied.json").write_bytes(supplied)
            (job / "case.run").write_text(
                'schema = "openwepp-hillslope-runfile-v1"\n'
                'run_name = "ordinary-native-sensitivity"\nunit_system = "metric"\n'
                '[inputs]\nsupplied_native_ground_v1 = "supplied.json"\n'
                '[outputs]\nnative_daily = "native"\n')
            argv = [str(binary), "--run-dir", str(job), "--run-file", "case.run",
                    "--output-dir", str(job / "output"), "--policy", "compat"]
            run = subprocess.run(argv, capture_output=True, check=False)
            (job / "stdout").write_bytes(run.stdout)
            (job / "stderr").write_bytes(run.stderr)
            report["runs"].append({"name": name, "argv": argv, "exit": run.returncode,
                                   "supplied_sha256": digest(supplied)})
            assert run.returncode == 0, name
            lane = job / "native" / str(payload["run_binding"]["run_id"]) / "lane-000"
            results.append([(lane / f"day-{i}.json").read_bytes() for i in (1, 2)])
        assert results[0][0] == results[1][0], "day one changed"
        assert results[0][1] != results[1][1], "day two did not respond"
        original, altered = [json.loads(result[1]) for result in results]
        emitted = [json.loads((root / name / "supplied.json").read_bytes())
                   for name in ("baseline", "changed")]
        assert emitted[0] == base and emitted[1] == changed, "raw payload changed"
        restored = copy.deepcopy(emitted[1])
        before = emitted[0]["days"][1]["requests"][0]["forcing"]["lw_down_w_m2"]
        after = restored["days"][1]["requests"][0]["forcing"]["lw_down_w_m2"]
        assert after == before + 10.0, "unexpected intervention magnitude"
        restored["days"][1]["requests"][0]["forcing"]["lw_down_w_m2"] = before
        assert restored == emitted[0], "more than one input field changed"
        for sink, payload in zip((original, altered), emitted):
            assert sink["requests"] == payload["days"][1]["requests"], "request changed"
        assert altered["requests"][0]["forcing"]["lw_down_w_m2"] == (
            original["requests"][0]["forcing"]["lw_down_w_m2"] + 10.0)
        report["day_one_sink_sha256"] = digest(results[0][0])
        report["day_two_sink_sha256"] = [digest(result[1]) for result in results]
        original_lw = original["diagnostics"]["hourly"][0]["ledger"]["q_lw_j_m2"]
        altered_lw = altered["diagnostics"]["hourly"][0]["ledger"]["q_lw_j_m2"]
        assert original_lw != altered_lw, "hour one longwave response unchanged"
        report["day_two_first_hour_q_lw_j_m2"] = [original_lw, altered_lw]
        assert digest(binary.read_bytes()) == report["binary_sha256"], "binary changed"
        report["status"] = "PASS"
    except Exception as error:
        report["status"] = "FAIL"
        report["failure"] = str(error)
        raise
    finally:
        (root / "result.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
