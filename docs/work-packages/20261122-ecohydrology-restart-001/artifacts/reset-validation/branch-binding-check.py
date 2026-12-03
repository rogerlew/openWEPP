import importlib.util
from pathlib import Path
import sys
from unittest.mock import patch
root = Path(__file__).resolve().parents[5]
spec = importlib.util.spec_from_file_location("reset_quality", root/"tools/local_ci/quality_observatory.py")
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
sha="1"*40
with patch.object(module, "tool_output", return_value=sha+"\trefs/heads/ecohydrology-reset") as call:
 assert module.final_current_main(root,sha,True)
 assert call.call_args.args[0][-1] == "refs/heads/ecohydrology-reset"
 assert not module.final_current_main(root,"2"*40,True)
for bad in (sha+"\trefs/heads/main", "malformed"):
 with patch.object(module,"tool_output",return_value=bad):
  try: module.final_current_main(root,sha,True)
  except module.QualityError: pass
  else: raise AssertionError("wrong branch accepted")
assert module.final_current_main(root,sha,False)
assert "- ecohydrology-reset" in (root/".github/workflows/release-gates.yml").read_text()
assert "refs/remotes/origin/ecohydrology-reset" in (root/".github/workflows/conservative-correctness.yml").read_text()
assert "@refs/heads/ecohydrology-reset" in (root/".github/workflows/quality-observatory.yml").read_text()
print("PASS: matching branch/SHA, wrong SHA, old branch and malformed refusal, local observation and three workflow bindings")
