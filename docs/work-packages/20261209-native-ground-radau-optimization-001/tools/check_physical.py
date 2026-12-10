"""Run the unchanged committed independent 44-vector physical checker."""
import importlib.util,sys
from pathlib import Path
P=Path(__file__).resolve().parents[1]
PRIOR=P.parent/"20261209-native-ground-radau-proof-001"
sys.path.insert(0,str(PRIOR/"tools"))
spec=importlib.util.spec_from_file_location("independent_physical_checker",PRIOR/"tools/check_physical.py")
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
module.main()
