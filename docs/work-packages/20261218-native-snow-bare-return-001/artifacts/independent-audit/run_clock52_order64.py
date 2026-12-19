"""Run frozen clock52 reference with only the qualified order64 raw input changed."""
import hashlib, importlib.util, json, sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
expected={'common_node_reference.py':'b699b853b96055fbd9022e379f203773c4c4d883c25892a9e8454d6d0a97dfa4','clock52_common_node_diagnostic.py':'f7c726a8fd495b1ecf7832ac75c519faea68301d8391488fa22832aed3fc85b2'}
for name,digest in expected.items():
 assert hashlib.sha256((HERE/name).read_bytes()).hexdigest()==digest,name
s=importlib.util.spec_from_file_location('clock52_order64_driver',HERE/'clock52_common_node_diagnostic.py');m=importlib.util.module_from_spec(s);sys.modules[s.name]=m;s.loader.exec_module(m)
m.RAW=HERE.parent/'unresolved-common-node-sqrt65-thermal-order64-raw.npz'
assert hashlib.sha256(m.RAW.read_bytes()).hexdigest()=='e13171a0aca3034e624acd28f860cd41c92d015cc86e5e932ffe64e7c4021464'
m.main()
for name,digest in expected.items():
 assert hashlib.sha256((HERE/name).read_bytes()).hexdigest()==digest,name
