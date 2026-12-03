import importlib.util
import subprocess
import sys
import tempfile
from pathlib import Path
root = Path(__file__).resolve().parents[6]
spec = importlib.util.spec_from_file_location("main_quality", root / "tools/local_ci/quality_observatory.py")
m = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = m
spec.loader.exec_module(m)
def git(path, *args, data=None):
    return subprocess.check_output(["git", *args], cwd=path, input=data, text=True, stderr=subprocess.DEVNULL).strip()
with tempfile.TemporaryDirectory(prefix="main-adoption-", dir="/workdir/.cache/ow-cold") as temporary:
    base=Path(temporary); bare=base/"origin.git"; repo=base/"repo"
    bare.mkdir();repo.mkdir()
    git(bare,"init","--bare","--quiet")
    git(repo,"init","--quiet")
    git(repo,"remote","add","origin",str(bare))
    tree=git(bare,"mktree",data="")
    head=git(bare,"-c","user.name=Local test","-c","user.email=local@example.invalid","commit-tree",tree,data="Local fixture only\n")
    git(bare,"update-ref","refs/heads/main",head)
    assert m.final_current_main(repo,head,True)
    assert not m.final_current_main(repo,"2"*40,True)
    git(bare,"update-ref","-d","refs/heads/main")
    try: m.final_current_main(repo,head,True)
    except m.QualityError: pass
    else: raise AssertionError("missing main accepted")
compile((root/"tools/local_ci/quality_observatory.py").read_text(),"quality_observatory.py","exec")
print("PASS: isolated local bare-origin main match, mismatch and missing-ref refusal; Python syntax. No repository remote changed.")
