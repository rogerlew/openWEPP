"""Preserve identical R9 source/index freezes losslessly for publication."""
from pathlib import Path
import gzip
import hashlib
import json
import shutil

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'publication-custody'

def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

sets = {
    'r9-source.diff.gz': [
        'validation/v4-qualified-full-r9/source.before.diff',
        'validation/v4-qualified-full-r9/source.after.diff',
        'validation/v4-qualified-candidate-r9/source-freeze.patch',
    ],
    'r9-index.diff.gz': [
        'validation/v4-qualified-full-r9/index.before.diff',
        'validation/v4-qualified-full-r9/index.after.diff',
        'validation/v4-qualified-candidate-r9/index-freeze.patch',
        'validation/v4-qualified-candidate-r9/index-after.patch',
    ],
}
records = []
for filename, names in sets.items():
    sources = [ROOT / name for name in names]
    hashes = [digest(path) for path in sources]
    assert len(set(hashes)) == 1, names
    output = OUT / filename
    if not output.exists():
        with sources[0].open('rb') as source, output.open('xb') as target:
            with gzip.GzipFile(filename='', mode='wb', compresslevel=6, fileobj=target, mtime=0) as archive:
                shutil.copyfileobj(source, archive)
    h = hashlib.sha256()
    length = 0
    with gzip.open(output, 'rb') as restored:
        for chunk in iter(lambda: restored.read(1024 * 1024), b''):
            length += len(chunk)
            h.update(chunk)
    assert h.hexdigest() == hashes[0]
    assert length == sources[0].stat().st_size
    records.append({
        'archive': filename, 'archive_sha256': digest(output),
        'archive_bytes': output.stat().st_size, 'raw_sha256': hashes[0],
        'raw_bytes': length, 'identical_sources': names,
        'roundtrip_verified': True,
    })
manifest = {'base_head': '510eb850d44e3694bed57118e6d108fea2239f74',
            'format': 'gzip level 6, mtime 0, empty filename',
            'script_sha256': digest(Path(__file__)), 'records': records}
(OUT / 'r9-freeze-archives.json').write_text(json.dumps(manifest, indent=2) + '\n')
print(json.dumps(records, indent=2))
