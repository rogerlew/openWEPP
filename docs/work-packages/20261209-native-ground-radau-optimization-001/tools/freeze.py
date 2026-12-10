"""One integrated optimized-candidate source/input/evidence freeze."""
import argparse,hashlib,json
from pathlib import Path
P=Path(__file__).resolve().parents[1];ROOT=P.parents[2]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def inventory():
    paths=set()
    for part in ["prototype","inputs","tools"]:
        for p in (P/part).rglob("*"):
            if p.is_file() and "__pycache__" not in p.parts and "target" not in p.parts and p.name!="freeze.json":paths.add(p)
    old=P.parent/"20261209-native-ground-radau-support-001"
    for name in json.loads((old/"inputs/freeze.json").read_text())["files"]:
        paths.add(ROOT/name)
    paths.update([old/"inputs/freeze.json",old/"artifacts/reference-run/raw.jsonl",old/"artifacts/reference-run/run.json",old/"artifacts/comparison.json",old/"artifacts/candidate-run/raw.jsonl"])
    paths.update(P/"artifacts"/name for name in ["format-final.log","controls-final.log","focused-final.log","clippy-final.log","cargo-deny.log","authority-final.log","units-final.log","authority-contract-tests-final.log","release-build.log","native-ground-radau-support"])
    return {str(p.relative_to(ROOT)):sha(p) for p in sorted(paths)}
def main():
    parser=argparse.ArgumentParser();parser.add_argument("operation",choices=["create","verify"]);args=parser.parse_args()
    path=P/"inputs/freeze.json"
    if args.operation=="create":
        if path.exists():raise ValueError("refuse freeze overwrite")
        value={"base_commit":"61dd53ada","files":inventory()}
        path.write_text(json.dumps(value,indent=2)+"\n")
    else:
        value=json.loads(path.read_text())
        if value["files"]!=inventory():raise ValueError("source/input/executable/evidence drift")
    print(json.dumps({"status":"PASS","files":len(value["files"]),"operation":args.operation,"sha256":sha(path)}))
if __name__=="__main__":main()
