"""Execute the predeclared V6 qualification matrix on one frozen binary."""
import argparse
import copy
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    root = Path.cwd().resolve()
    package = root / "docs/work-packages/20261218-native-vegetated-hillslope-001"
    validation = package / "artifacts/validation"
    driver = Path(__file__).resolve()
    calculator = driver.with_name("hydraulic-reference.py")
    ordinary_reader = driver.with_name("ordinary-release-readback.py")
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    commands = out / "commands"
    commands.mkdir()
    binary = args.binary.resolve()
    protected_driver = root / "docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/cli_compare.py"
    invoked_drivers = [validation / name for name in (
        "run_scientific.py", "reconstruct_candidate_v6.py", "qa-trajectory-reference.py",
        "check_v3_admission.py", "compare_vegetated_restart.py",
        "check_vegetated_restart_custody.py", "compare_protected_bytes.py")]
    identities = {str(path): sha(path) for path in
                  [binary, driver, calculator, ordinary_reader, protected_driver, *invoked_drivers]}
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    source_diff = runpy.run_path(str(validation / "run_scientific.py"))["diff"]
    source_before = source_diff(head)
    (out / "source.before.diff").write_bytes(source_before)
    now = lambda: datetime.now(timezone.utc).isoformat()

    def check_custody():
        if subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != head:
            raise RuntimeError("HEAD changed during qualification matrix")
        if any(sha(path) != digest for path, digest in identities.items()):
            raise RuntimeError("Qualification driver/calculator/binary changed")
        if source_diff(head) != source_before:
            raise RuntimeError("Executable source changed during qualification matrix")

    def run(label, arguments):
        check_custody()
        argv = [sys.executable, *map(str, arguments)]
        record = dict(argv=argv, cwd=str(root), start_utc=now(), head=head,
                      identities=identities)
        receipt = commands / (label + ".json")
        receipt.write_text(json.dumps(record, indent=2) + "\n")
        with (commands / (label + ".stdout")).open("w") as stdout, (commands / (label + ".stderr")).open("w") as stderr:
            result = subprocess.run(argv, stdout=stdout, stderr=stderr,
                                    env={**os.environ, "TMPDIR": "/workdir/tmp-c1"})
        record.update(exit=result.returncode, end_utc=now())
        receipt.write_text(json.dumps(record, indent=2) + "\n")
        check_custody()
        print(label, result.returncode, flush=True)
        if result.returncode:
            raise SystemExit(result.returncode)

    candidate = out / "candidate"
    run("scientific", [validation / "run_scientific.py", binary, candidate])
    run("ordinary-readback", [ordinary_reader, candidate, out / "ordinary-readback"])
    run("oracle", [validation / "reconstruct_candidate_v6.py", candidate, out / "oracle"])
    calculation = runpy.run_path(str(calculator))["calculation"]
    controls = []
    for arm in ("limited", "sufficient"):
        source_path = candidate / arm / "input.json"
        source = json.loads(source_path.read_text())
        for day in (1, 2):
            sinks = list((candidate / arm).glob(f"native-days/*/lane-000/day-{day}.json"))
            if len(sinks) != 1:
                raise RuntimeError("Missing or ambiguous candidate daily file")
            sink_path = sinks[0]
            run(f"hydraulic-{arm}-{day}", [calculator, "--sink", sink_path, "--source", source_path])
            sink = json.loads(sink_path.read_text())
            # Controls use actual candidate bytes, with explicit mutations only.
            # They are negative calculator checks, never candidate simulations.
            mutations = []
            altered = copy.deepcopy(sink)
            altered["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"][0] += 0.001
            mutations.append(("pre-swu-stage", altered))
            altered = copy.deepcopy(sink)
            altered["vegetation"]["uptake"][0]["potential_uptake_m"] += 0.001
            mutations.append(("layer-potential", altered))
            altered = copy.deepcopy(sink)
            altered["hydraulic_witness"]["uptake"]["demand_scratch_m"][0] = -0.001
            mutations.append(("negative-native-depth", altered))
            if arm == "limited" and day == 1:
                altered = copy.deepcopy(sink)
                altered["hydraulic_witness"]["uptake"]["demand_scratch_m"][0] += 0.001
                mutations.append(("limited-demand-stage", altered))
            for label, altered in mutations:
                try:
                    calculation(altered, source)
                except ValueError as error:
                    controls.append(dict(arm=arm, day=day, mutation=label,
                        candidate_sha256=sha(sink_path), source_sha256=sha(source_path),
                        rejected=True, reason=str(error)))
                else:
                    raise RuntimeError(f"Calculator admitted negative: {arm}/{day}/{label}")
    (out / "hydraulic-negative-controls.json").write_text(json.dumps(dict(
        classification="mutated actual candidate calculator controls; native reader tested separately",
        calculator_sha256=sha(calculator), controls=controls), indent=2) + "\n")
    run("admission", [validation / "check_v3_admission.py", candidate, out / "admission"])
    run("restart", [validation / "compare_vegetated_restart.py", candidate, out / "restart"])
    run("custody", [validation / "check_vegetated_restart_custody.py", candidate, out / "restart", out / "custody"])
    run("protected", [protected_driver, binary, out / "protected"])
    run("protected-bytes", [validation / "compare_protected_bytes.py", out / "protected"])
    check_custody()
    (out / "source.after.diff").write_bytes(source_diff(head))
    (out / "result.json").write_text(json.dumps(dict(status="PASS_EXECUTED_MATRIX", head=head,
        identities=identities, negative_controls=len(controls), end_utc=now(),
        limits="Requires independent review, full regression, and native reader/counter tests on the same executable source"), indent=2) + "\n")


if __name__ == "__main__":
    main()
