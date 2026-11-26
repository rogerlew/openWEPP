import json, os, subprocess, time
from pathlib import Path
root = Path(__file__).resolve().parents[5]
out = Path(__file__).resolve().parent
commands = [("host", ["tools/dev/check-host"]), ("nix-format", ["nixfmt", "--check", "tools/dev/nix-toolchain/flake.nix"]), ("shellcheck", ["tools/dev/check-nix-tooling"]), ("nix-lifecycle", ["tools/dev/tests/nix-lifecycle-test"]), ("target-claim", ["tools/dev/tests/target-claim-test"])]
commands += [(p.stem, ["python3.12", str(p.relative_to(root))]) for p in sorted((root/"tools/dev/tests").glob("*-test.py"))]
commands += [("fmt", ["cargo", "fmt", "--all", "--", "--check"]), ("workspace-check", ["cargo", "check", "--workspace", "--locked"]), ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--locked", "--", "-D", "warnings"]), ("authority-antievasion", ["bash", "tools/release/check_authority_suite_antievasion.sh"]), ("full-correctness", ["cargo", "nextest", "run", "--workspace", "--profile", "full", "--no-fail-fast", "--locked"]), ("doctests", ["cargo", "test", "--workspace", "--doc", "--locked"]), ("deny", ["cargo", "deny", "check"])]
results=[]
for name, argv in commands:
 print("START", name, flush=True)
 start=time.time()
 with (out/(name+".log")).open("w") as log:
  result=subprocess.run(argv, cwd=root, stdout=log, stderr=subprocess.STDOUT)
 row={"name":name,"argv":argv,"exit":result.returncode,"elapsed_seconds":time.time()-start}
 results.append(row); (out/"results.json").write_text(json.dumps(results,indent=2)+"\n")
 print("END",name,result.returncode,round(row["elapsed_seconds"],3),flush=True)
