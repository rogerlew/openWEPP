# Compressed evidence

The published r13 bare-prefix trace is stored as deterministic gzip to avoid a
71 MB uncompressed JSON file in Git. `r13-compression.json` records both SHA-256
identities and the verified exact decompression result. The original JSON was
not changed or removed during review.

From the repository root, recover the path expected by the comparison tools:

```bash
.venv/bin/python - <<'PY'
import gzip, hashlib, json
from pathlib import Path
art = Path('docs/work-packages/20261217-native-snow-depletion-001/artifacts')
receipt = json.loads((art/'publication-compressed/r13-compression.json').read_text())
packed = (art/receipt['gzip_path']).read_bytes()
assert hashlib.sha256(packed).hexdigest() == receipt['gzip_sha256']
raw = gzip.decompress(packed)
assert hashlib.sha256(raw).hexdigest() == receipt['source_sha256']
for destination in (art/receipt['source'], art/'independent-audit/r15-full-source/may-bare-prefix-canonical-euler-r13.json'):
    if destination.exists():
        assert destination.read_bytes() == raw
    else:
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(raw)
PY
```

This is a lossless storage transformation only. It does not change the numerical
reference or make unreviewed comparison results acceptable.

The six historical bytecode copies recorded by the r15 source freeze are stored
in `r15-bytecode-custody.zip`, with hashes in `r15-bytecode-custody.json`.
They are custody evidence only: reproduce calculations using the retained `.py`
sources and recorded Python/package versions. To reconstruct historical cache
paths for a hash audit, extract the ZIP relative to this package's `artifacts`
directory, verify each digest, and use the identical-hash copy for the actual
import path named in `r16-execution/pre-execution.json`. These cached bytes do
not establish portability to another Python build or repository path.

Large superseded bare-reference traces and captured ELF executables remain at
their original local paths; publication inventory records their hashes and
retention. They are not accepted reference inputs. The accepted r13 trace is
fully recoverable above; production executables are rebuildable from the
committed source and recorded pinned environment. Retained failed logs and
receipts keep their original FAIL/diagnostic classifications.
