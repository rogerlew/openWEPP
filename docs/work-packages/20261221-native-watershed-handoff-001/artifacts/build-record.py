#!/usr/bin/env python3
"""Capture build custody and assemble an execution record; selects no gates."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(['git', *args], text=True)


def capture():
    roots = ['crates', 'src', 'tests', 'tools', '.cargo', '.config', 'Cargo.toml',
             'Cargo.lock', 'build.rs', 'rust-toolchain.toml',
             'docs/specifications/science-contracts',
             'docs/work-packages/20261220-native-connected-hillslope-001/inputs']
    extra = ['.gitattributes', 'flake.nix', 'flake.lock', 'nix', 'docs/specifications/wepp-input-files',
             'docs/work-packages/20261221-native-watershed-handoff-001/inputs']
    if git('diff', 'HEAD', '--binary').strip():
        raise RuntimeError('Build custody requires clean tracked source')
    untracked = git('ls-files', '--others', '--exclude-standard', '--', *roots, *extra)
    if untracked.strip():
        raise RuntimeError('Untracked build inputs: ' + untracked)
    def files(paths):
        return {p: sha(p) for p in git('ls-files', '--', *paths).splitlines()
                if Path(p).is_file()}
    return {'source_commit': git('rev-parse', 'HEAD').strip(),
            'source_files': files(roots), 'additional_source_files': files(extra),
            'driver_sha256': sha(__file__)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['capture', 'assemble'])
    parser.add_argument('paths', nargs='+', type=Path)
    args = parser.parse_args()
    if args.mode == 'capture':
        if len(args.paths) != 1:
            parser.error('capture requires one new output path')
        output, = args.paths
        value = capture()
    else:
        if len(args.paths) != 4:
            parser.error('assemble requires before after release-log output')
        before, after, release, output = args.paths
        if release.with_suffix('.exit').read_text().strip() != '0':
            raise RuntimeError('Release build did not succeed')
        value = json.loads(before.read_text())
        if value != json.loads(after.read_text()) or value != capture():
            raise RuntimeError('Source identity changed')
        features = []
        libraries = {}
        for line in release.read_text().splitlines():
            if not line.startswith('{'):
                continue
            item = json.loads(line)
            if (item.get('reason') == 'compiler-artifact'
                    and item.get('target', {}).get('name') == 'openwepp_hillslope_orchestrator'):
                features.append(item['features'])
            name = item.get('target', {}).get('name')
            if item.get('reason') == 'compiler-artifact' and name in ('openwepp_input_contract', 'openwepp_runner'):
                paths = [Path(p) for p in item.get('filenames', []) if p.endswith('.rlib')]
                if len(paths) == 1:
                    libraries[name] = {'path': str(paths[0].resolve()), 'sha256': sha(paths[0])}
        if not features or any(features):
            raise RuntimeError('Release must have observed empty orchestrator features')
        target = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'release'
        names = ['openwepp-cli-hill', 'open_wepp_runner', 'openwepp-cli-watershed']
        if set(libraries) != {'openwepp_input_contract', 'openwepp_runner'}:
            raise RuntimeError('Release log lacks exact probe library identities')
        value.update(source_stable=True, orchestrator_features=features, libraries=libraries,
                     release_log_sha256=sha(release),
                     binaries={name: {'path': str(target / name), 'sha256': sha(target / name)}
                               for name in names})
    with output.open('x') as stream:
        stream.write(json.dumps(value, indent=2) + '\n')


if __name__ == '__main__':
    main()
