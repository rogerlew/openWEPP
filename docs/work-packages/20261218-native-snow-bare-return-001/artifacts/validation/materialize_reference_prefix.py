"""Restore the exact retained independent bare-prefix prerequisite to a cache."""
from pathlib import Path
import gzip,hashlib,json,sys
if len(sys.argv)!=2:
    raise SystemExit('usage: materialize_reference_prefix.py OUTPUT_JSON_PATH')
inputs=Path(__file__).resolve().parents[1]/'independent-audit/inputs'
meta=json.loads((inputs/'reference-prefix-custody.json').read_text())
source=inputs/'may-bare-prefix-canonical-euler-r13.json.gz'
compressed=source.read_bytes()
if hashlib.sha256(compressed).hexdigest()!=meta['compressed_sha256']:
    raise ValueError('compressed prefix identity')
data=gzip.decompress(compressed)
if len(data)!=meta['uncompressed_bytes'] or hashlib.sha256(data).hexdigest()!=meta['uncompressed_sha256']:
    raise ValueError('uncompressed prefix identity')
out=Path(sys.argv[1]).resolve()
if out.exists():
    if hashlib.sha256(out.read_bytes()).hexdigest()!=meta['uncompressed_sha256']:
        raise ValueError('existing output differs; refusing overwrite')
else:
    out.parent.mkdir(parents=True,exist_ok=True)
    with out.open('xb') as handle:handle.write(data)
print(out)
