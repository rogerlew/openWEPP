# Reproduction custody

Ran: streamed decompression of the tracked prior-package gzip and verified SHA256 equals the v5 raw-prefix identity. No cache, archive or source overwritten.

`dependency-custody.json` lists the minimal executable/raw-input closure for v5 reconstruction, its actual poison validation, epoch folds, and this comparator. These calculations import Python standard-library modules only. They do not import numerical providers or `/workdir/.cache/openwepp/reference-python/...`. That numerical cache belongs to historical physics trajectory regeneration; retained raw R16/R20 trajectories are inputs here. Independent source provenance review additionally requires the exact source files listed in `scientific-owner-proof/source-restrictions.identity.json` (not execution imports).

The sole external raw-data path is the retained71,526,519-byte prefix JSON. Exact bytes are recoverable from tracked
`docs/work-packages/20261217-native-snow-depletion-001/artifacts/publication-compressed/may-bare-prefix-canonical-euler-r13.json.gz`.
The adjacent `r13-compression.json`, README and frozen `independent-audit/r13-source/` retain original compression/source custody. Existing v5 raw R16, event, projection seed, R20 stdout and original two-day model input are package/repository files named and hashed by the manifest.

On a fresh reproduction machine, from the repository root, restore only if the destination is absent:

```python
import gzip, hashlib, pathlib, shutil
archive = pathlib.Path('docs/work-packages/20261217-native-snow-depletion-001/artifacts/publication-compressed/may-bare-prefix-canonical-euler-r13.json.gz')
target = pathlib.Path('/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json')
target.parent.mkdir(parents=True, exist_ok=True)
if not target.exists():
    with gzip.open(archive, 'rb') as source, target.open('xb') as destination:
        shutil.copyfileobj(source, destination)
assert hashlib.sha256(target.read_bytes()).hexdigest() == 'c1ad5876bf12f30ce9ac7edfac76eb59b46a1d507f5d08014d8bc7fdde98dd24'
```

Run the existing v5 fresh-output wrapper described in its RESULT-INDEX; then compare production with `compare_v6.py --days PATH_TO_LANE_DIRECTORY --out NEW_DIRECTORY`. The comparator refuses an existing output directory. Frozen R5 result-bearing files and earlier erroneous v1 face-sign mapping remain intact. R6 changes require a newly frozen SC47 mapping; passing existing coordinates cannot qualify missing new owner receipts.
