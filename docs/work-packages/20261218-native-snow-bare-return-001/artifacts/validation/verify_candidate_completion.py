"""Verify frozen modeled CLI chronology and compatibility, not physical qualification."""
import hashlib
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
assert (root / 'run.exit').read_text().strip() == '0'
assert (root / 'source-freeze-check.exit').read_text().strip() == '0'
paths = sorted((root / 'run/native-days/20240501/lane-000').glob('day-[0-9].json'))
assert len(paths) == 2, paths
rows = []
for day, path in enumerate(paths):
    value = json.loads(path.read_text())
    clocks = value['cold_snow']['clocks']
    ids, common = [], []
    for clock in clocks:
        keys = [k for k in clock if k != 'kind']
        assert len(keys) == 1
        ordinal = clock[keys[0]]['identity']['ordinal']
        ids.append(ordinal)
        if clock['kind'] == 'common_node_v4':
            common.append(ordinal)
    assert ids == list(range(48 * day, 48 * (day + 1))), ids
    assert value['version'] == day + 3
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if day == 0:
        assert digest == '8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc'
    rows.append(dict(path=str(path.relative_to(root)), version=value['version'],
                     clocks=len(ids), ordinals=ids, sha256=digest, common_node_ordinals=common))
result = dict(status='FUNCTIONAL_COMPLETION_ONLY', scientifically_qualified=False,
              clock_count=sum(row['clocks'] for row in rows), days=rows)
(root / 'parent-candidate-verification.json').write_text(json.dumps(result, indent=2) + '\n')
print('PASS: 96 chronological clocks and exact day-one golden; physical qualification remains separate')
