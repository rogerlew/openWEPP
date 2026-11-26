#!/usr/bin/env python3
"""Read-only, filesystem-bounded storage inventory for explicitly managed roots."""

import argparse
import datetime
import json
import os
from pathlib import Path
import subprocess
import sys


def physical_directory(value):
    if not isinstance(value, str):
        raise ValueError('configured path must be a string')
    path = Path(value)
    if not path.is_absolute() or path.resolve(strict=True) != path or not path.is_dir():
        raise ValueError(f'expected a physical absolute directory: {value}')
    return path


def inventory(config):
    if not isinstance(config, dict) or set(config) != {'roots', 'devices'}:
        raise ValueError('configuration requires roots and devices objects')
    roots, devices = config['roots'], config['devices']
    if not isinstance(roots, dict) or not roots or not isinstance(devices, dict) or not devices:
        raise ValueError('roots and devices must be nonempty objects')
    resolved = {}
    errors = []
    for name, value in roots.items():
        try:
            resolved[name] = physical_directory(value)
        except (OSError, ValueError) as exc:
            errors.append(f'root {name}: {exc}')
    paths = list(resolved.values())
    if any(p.is_relative_to(other) or other.is_relative_to(p)
           for i, p in enumerate(paths) for other in paths[i+1:]):
        raise ValueError('inventory roots must be disjoint')

    allocations = {}
    du_error_lines = 0
    if paths:
        # One invocation makes the total count shared hardlinks once. Per-root
        # attribution follows config order when an inode spans roots.
        result = subprocess.run(['du', '-s', '-x', '-B1', '-0', '--', *map(str, paths)],
                                env=dict(os.environ, LC_ALL='C'), capture_output=True)
        for line in result.stdout.split(b'\0'):
            if line:
                size, path = line.split(b'\t', 1)
                allocations[Path(os.fsdecode(path))] = int(size)
        du_errors = os.fsdecode(result.stderr).splitlines()
        du_error_lines = len(du_errors)
        if result.returncode:
            errors.append(f'du exited {result.returncode}; allocations are partial')
            errors.extend(du_errors[:3])

    # GNU du can omit a top-level root if it disappears during traversal.
    for name, path in resolved.items():
        if path not in allocations:
            errors.append(f'root {name}: no allocation reported')

    headroom = {}
    for name, device in devices.items():
        if (not isinstance(device, dict) or set(device) != {'path', 'reserve_bytes'}
                or type(device['reserve_bytes']) is not int or device['reserve_bytes'] < 0):
            raise ValueError(f'device {name} requires a path and nonnegative reserve_bytes')
        try:
            path = physical_directory(device['path'])
            info = os.statvfs(path)
            available = info.f_bavail * info.f_frsize
            reserve = device['reserve_bytes']
            headroom[name] = dict(path=str(path), device=path.stat().st_dev,
                                  available_bytes=available, reserve_bytes=reserve,
                                  headroom_bytes=available-reserve, below_reserve=available < reserve)
        except (OSError, ValueError) as exc:
            errors.append(f'device {name}: {exc}')
            headroom[name] = None

    return dict(schema='openwepp-storage-inventory-v1',
                observed_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                complete=not errors, errors=errors, du_error_lines=du_error_lines,
                measured_allocated_bytes=sum(allocations.values()),
                roots={name: dict(path=value, allocated_bytes=allocations.get(resolved.get(name)))
                       for name, value in roots.items()}, devices=headroom)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', type=Path, required=True)
    args = parser.parse_args()
    try:
        data = inventory(json.loads(args.config.read_text()))
    except (OSError, ValueError) as exc:
        print(f'storage-inventory: {exc}', file=sys.stderr)
        return 2
    print(json.dumps(data))
    return 0 if data['complete'] else 1


if __name__ == '__main__':
    sys.exit(main())
