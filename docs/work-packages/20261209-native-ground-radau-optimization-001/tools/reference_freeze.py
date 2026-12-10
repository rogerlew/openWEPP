"""Verify inherited independent references against committed custody."""
import argparse,hashlib,json,subprocess
from pathlib import Path
P=Path(__file__).resolve().parents[1];ROOT=P.parents[2]
BASE="61dd53ada"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    parser=argparse.ArgumentParser();parser.add_argument("operation",choices=["verify"]);parser.parse_args()
    original=P.parent/"20261209-native-ground-radau-support-001"
    manifest=json.loads((P/"inputs/reference-freeze.json").read_text())
    if (P/"inputs/reference-freeze.json").read_bytes()!=(original/"inputs/reference-freeze.json").read_bytes():raise ValueError("inherited manifest drift")
    for name,digest in manifest["files"].items():
        committed=subprocess.check_output(["git","show",BASE+":"+name],cwd=ROOT)
        if hashlib.sha256(committed).hexdigest()!=digest:raise ValueError("historical source binding "+name)
        if name!="docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md" and sha(ROOT/name)!=digest:raise ValueError("historical executable source drift "+name)
    for name in ["cases.json"]:
        if (P/"inputs"/name).read_bytes()!=(original/"inputs"/name).read_bytes():raise ValueError("fixture drift")
    for name in ["reference.py","metrics.py"]:
        if (P/"tools"/name).read_bytes()!=(original/"tools"/name).read_bytes():raise ValueError("reference/metric scientific source drift")
    print(json.dumps({"status":"PASS","files":len(manifest["files"]),"historical_base":BASE,"sha256":sha(P/"inputs/reference-freeze.json")}))
if __name__=="__main__":main()
