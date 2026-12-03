#!/usr/bin/env python3
"""One-use, exact-plan worktree retirement; run as root from the reset checkout."""
import contextlib, fcntl, hashlib, importlib.util, json, os, stat, subprocess, sys
from pathlib import Path
RUN = Path('/workdir/openwepp-recovery/20261126-reset-cleanup/20261126T203806Z-capture')
MAIN = Path('/workdir/openWEPP')
RESET = Path('/workdir/openWEPP-ecohydrology-reset')
ADMINS = MAIN / '.git/worktrees'
PLAN = RUN / 'retirement-plan.json'
JOURNAL = RUN / 'retirement-journal.jsonl'
LIVE = [Path('/workdir/openWEPP-ecohydrology-restart'), Path('/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor')]
PROPOSAL = Path(__file__).with_name('proposed-removal-manifest.md')

def require(condition, message):
    if not condition:
        raise RuntimeError(message)

def digest(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for b in iter(lambda: f.read(1024 * 1024), b''):
            h.update(b)
    return h.hexdigest()

def safe(p):
    for x in [p, *p.parents]:
        if x.is_symlink():
            raise RuntimeError(f'symlink ancestor: {x}')

def snapshot(root, exclude=()):
    safe(root)
    if not root.exists():
        return None
    rows = {}

    def visit(p, rel):
        s = p.lstat()
        row = dict(dev=s.st_dev, ino=s.st_ino, uid=s.st_uid, gid=s.st_gid, mode=s.st_mode, nlink=s.st_nlink, size=s.st_size, blocks=s.st_blocks, mtime_ns=s.st_mtime_ns)
        if stat.S_ISLNK(s.st_mode):
            row['link'] = os.readlink(p)
        elif stat.S_ISREG(s.st_mode):
            row['sha256'] = digest(p)
        elif not stat.S_ISDIR(s.st_mode):
            raise RuntimeError(f'unsupported object: {p}')
        rows[rel] = row
        if stat.S_ISDIR(s.st_mode):
            for child in sorted(p.iterdir()):
                if rel == '.' and child.name in exclude:
                    continue
                visit(child, child.name if rel == '.' else rel + '/' + child.name)
    visit(root, '.')
    return rows

def write_new(p, data):
    with p.open('x') as f:
        json.dump(data, f, indent=2)
        f.write('\n')
        f.flush()
        os.fsync(f.fileno())
    fd = os.open(p.parent, os.O_RDONLY)
    os.fsync(fd)
    os.close(fd)

def git(*args):
    return subprocess.check_output(['git', '-c', 'safe.directory=' + str(MAIN), '-C', str(MAIN), *args], text=True)

def mapped():
    rows = {}
    for p in ADMINS.iterdir():
        if p.is_dir() and (not p.is_symlink()):
            q = Path((p / 'gitdir').read_text().strip()).parent
            rows[str(q)] = p
    return rows

def selected():
    missing = []
    for line in PROPOSAL.read_text().splitlines():
        if line.startswith('| `/tmp/'):
            missing.append(Path(line.split('`')[1]))
    require(len(missing) == 20 and len(set(missing)) == 20, 'required safety condition failed')
    require(all((not p.exists() and (not p.is_symlink()) for p in missing)), 'required safety condition failed')
    return missing + LIVE

def users(paths):
    """Root inspection; only vanished processes/fds are benign races."""
    if os.geteuid() != 0:
        raise RuntimeError('root process inspection required')
    prefixes = [str(p) for p in paths]
    hits = []

    def match(s):
        s = s.removesuffix(' (deleted)')
        return any((s == p or s.startswith(p + '/') for p in prefixes))
    for proc in Path('/proc').iterdir():
        if not proc.name.isdigit():
            continue
        try:
            comm = (proc / 'comm').read_text().strip()
            if comm.lower().startswith(('cargo', 'rustc', 'nextest', 'openwepp')):
                hits.append([proc.name, 'active-build-tool', comm])
            for link in [proc / 'cwd', proc / 'exe', *list((proc / 'fd').iterdir())]:
                try:
                    value = os.readlink(link)
                except FileNotFoundError:
                    continue
                if match(value):
                    hits.append([proc.name, str(link), value])
            for line in (proc / 'maps').read_text().splitlines():
                parts = line.split(None, 5)
                if len(parts) == 6 and match(parts[5]):
                    hits.append([proc.name, 'maps', parts[5]])
        except (FileNotFoundError, ProcessLookupError):
            continue
    if hits:
        raise RuntimeError('active users: ' + json.dumps(hits))

@contextlib.contextmanager
def locks():
    base = Path('/workdir/.cache/openwepp/locks')
    paths = [base / 'host-heavy.lock']
    for root in LIVE:
        key = hashlib.sha256(str(root).encode()).hexdigest()[:12]
        paths.append(base / (root.name + '-' + key + '.lock'))
    fds = []
    try:
        for path in paths:
            safe(path)
            fd = os.open(path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 384)
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            fds.append(fd)
            require(os.fstat(fd).st_ino == path.stat().st_ino, 'required safety condition failed')
            if path.name != 'host-heavy.lock':
                content = os.read(fd, 4096).decode().strip()
                if content:
                    parts = content.split()
                    if len(parts) != 2 or not all((x.isdigit() for x in parts)):
                        raise RuntimeError('ambiguous lock ' + str(path))
                    pp = Path('/proc') / parts[0] / 'stat'
                    try:
                        start = pp.read_text().rsplit(')', 1)[1].split()[19]
                    except FileNotFoundError:
                        continue
                    if start == parts[1]:
                        raise RuntimeError('live target owner ' + str(path))
        yield
    finally:
        for fd in reversed(fds):
            os.close(fd)

def evidence():
    """Bind all completed archive journals, archives and Git recovery proof."""
    result = {}
    terminal=RUN/'continuation.exit'
    require(terminal.read_text().strip()=='0','archive continuation incomplete')
    result[str(terminal)]=digest(terminal)
    top=RUN/'python-continuation/completed-manifest.sha256'
    result[str(top)]=digest(top)
    for label in ('main', 'restart', 'successor'):
        folder = RUN / 'python-continuation' / label
        for name in ('RESTORE-PASS', 'completed-journal.sha256', 'journal.tsv'):
            p = folder / name
            result[str(p)] = digest(p)
        for p in sorted(folder.glob('*.tar.zst')):
            result[str(p)] = digest(p)
        require(list(folder.glob('*.tar.zst')), 'required safety condition failed')
    p = RUN / 'git-recovery' / 'RECOVERY-FINAL-PASS.json'
    proof = json.loads(p.read_text())
    require(proof['result'] == 'PASS', 'required safety condition failed')
    result[str(p)] = digest(p)
    for p in sorted((RUN / 'git-recovery').glob('*')):
        if p.is_file():
            result[str(p)] = digest(p)
    return result

def archived_match(paths, mapping):
    spec = importlib.util.spec_from_file_location('capture_proof', Path(__file__).with_name('python-continuation-20261126.py'))
    module = importlib.util.module_from_spec(spec)
    old = sys.argv
    try:
        sys.argv = [str(spec.origin), str(RUN)]
        spec.loader.exec_module(module)
    finally:
        sys.argv = old
    for label, root in zip(('restart', 'successor'), LIVE):
        module.inventory_bind(label, root, module.items(label))
        require(digest(root / '.git') == digest(RUN / 'inventory' / label / 'worktree-git-pointer'), 'required safety condition failed')
    restored = RUN / 'admin-bundle-restore-proof/admin-restore/worktrees'

    def portable(rows):
        return {name: {k: v for k, v in row.items() if k not in ('dev', 'ino', 'blocks', 'nlink') and (not (stat.S_ISDIR(row['mode']) and k == 'size'))} for name, row in rows.items()}
    for root in paths:
        admin = mapping[str(root)]
        require(portable(snapshot(admin)) == portable(snapshot(restored / admin.name)), 'admin differs from recovery ' + str(admin))

def git_protected():
    mapping = mapped()
    paths = [MAIN / '.git' / name for name in ('HEAD', 'index', 'config', 'refs/heads/main', 'refs/heads/ecohydrology-reset', 'packed-refs')] + [mapping[str(RESET)]]
    return {str(p): snapshot(p) for p in paths}

def allocated(rows):
    seen = set()
    total = 0
    for row in (rows or {}).values():
        key = (row['dev'], row['ino'])
        if key not in seen:
            total += row['blocks'] * 512
            seen.add(key)
    return total

def prepare():
    require(not PLAN.exists() and (not JOURNAL.exists()), 'required safety condition failed')
    with locks():
        paths = selected()
        mapping = mapped()
        users(paths + [mapping[str(p)] for p in paths])
        ev = evidence()
        archived_match(paths, mapping)
        rows = []
        for p in paths:
            admin = mapping[str(p)]
            root_rows = snapshot(p)
            admin_rows = snapshot(admin)
            rows.append(dict(path=str(p), admin=str(admin), root=root_rows, administration=admin_rows, allocated_bytes=allocated(root_rows) + allocated(admin_rows)))
        protected = {str(p): snapshot(p, ('.git', 'target')) for p in (MAIN, RESET)}
        plan = dict(rows=rows, protected=protected, git_protected=git_protected(), evidence=ev, proposal_sha256=digest(PROPOSAL), operator_sha256=digest(Path(__file__)), capture_operator_sha256=digest(Path(__file__).with_name('python-continuation-20261126.py')), worktrees_before=git('worktree', 'list', '--porcelain'), free_before=os.statvfs('/workdir').f_bavail * os.statvfs('/workdir').f_frsize)
        write_new(PLAN, plan)
    print('PREPARED ' + digest(PLAN), flush=True)

def execute(expected):
    require(digest(PLAN) == expected, 'plan hash mismatch')
    plan = json.loads(PLAN.read_text())
    require(digest(Path(__file__)) == plan['operator_sha256'], 'operator changed')
    require(digest(PROPOSAL) == plan['proposal_sha256'], 'proposal changed')
    require(digest(Path(__file__).with_name('python-continuation-20261126.py')) == plan['capture_operator_sha256'], 'capture code changed')
    events = []
    journal_exists = JOURNAL.exists()
    if journal_exists:
        events = [json.loads(line) for line in JOURNAL.read_text().splitlines()]
        require(all((e.get('plan') == expected for e in events)), 'journal belongs to another plan')
        require(not any((e['action'] == 'COMPLETE' for e in events)), 'already complete')
    intents = {e['path'] for e in events if e['action'] == 'intent'}
    done = {e['path'] for e in events if e['action'] in ('removed', 'reconciled-removed')}
    require(done <= intents, 'invalid journal order')
    require(intents <= {r['path'] for r in plan['rows']}, 'unknown journal path')
    with locks():
        require(evidence() == plan['evidence'], 'recovery evidence drift')
        require(git_protected() == plan['git_protected'], 'protected Git changed')
        for p, rows in plan['protected'].items():
            require(snapshot(Path(p), ('.git', 'target')) == rows, 'protected source drift ' + p)
        before_blocks=plan['worktrees_before'].strip().split('\n\n')
        retired=set(done)
        for row in plan['rows']:
            if row['path'] in intents and not Path(row['path']).exists() and not Path(row['admin']).exists():
                retired.add(row['path'])
        expected_blocks=[block for block in before_blocks if block.splitlines()[0][9:] not in retired]
        actual_blocks=git('worktree','list','--porcelain').strip().split('\n\n')
        require(actual_blocks==expected_blocks,'registrations changed outside completed removals')
        with JOURNAL.open('a' if journal_exists else 'x') as journal:
            fd = os.open(JOURNAL.parent, os.O_RDONLY)
            os.fsync(fd)
            os.close(fd)

            def emit(event):
                event['plan'] = expected
                journal.write(json.dumps(event) + '\n')
                journal.flush()
                os.fsync(journal.fileno())
            for row in plan['rows']:
                p = Path(row['path'])
                admin = Path(row['admin'])
                safe(p)
                safe(admin)
                if row['path'] in done:
                    require(not p.exists() and (not admin.exists()), 'completed removal reappeared')
                    continue
                users([Path(r['path']) for r in plan['rows']] + [Path(r['admin']) for r in plan['rows']])
                if row['path'] in intents and (not p.exists()) and (not admin.exists()):
                    emit(dict(action='reconciled-removed', path=str(p)))
                    continue
                current = snapshot(p)
                interrupted_root = row['path'] in intents and current is None
                require(current == row['root'] or interrupted_root, 'fresh root drift ' + str(p))
                require(snapshot(admin) == row['administration'], 'fresh admin drift ' + str(admin))
                require(git_protected() == plan['git_protected'], 'protected Git drift')
                emit(dict(action='intent', path=str(p), admin=str(admin), allocated_bytes=row['allocated_bytes']))
                output = git('worktree', 'remove', '--force', str(p))
                require(not p.exists() and (not admin.exists()), 'removal incomplete')
                require(git_protected() == plan['git_protected'], 'protected Git changed')
                emit(dict(action='removed', path=str(p), output=output, free_bytes=os.statvfs('/workdir').f_bavail * os.statvfs('/workdir').f_frsize))
            for p, rows in plan['protected'].items():
                require(snapshot(Path(p), ('.git', 'target')) == rows, 'protected source changed ' + p)
            emit(dict(action='COMPLETE', protected='PASS', worktrees_after=git('worktree', 'list', '--porcelain')))
            fd = os.open(JOURNAL.parent, os.O_RDONLY)
            os.fsync(fd)
            os.close(fd)
    print('RETIREMENT COMPLETE', flush=True)
if __name__ == '__main__':
    os.umask(63)
    if sys.argv[1:] == ['prepare']:
        prepare()
    elif len(sys.argv) == 3 and sys.argv[1] == 'execute':
        execute(sys.argv[2])
    else:
        raise SystemExit('prepare | execute EXACT_PLAN_SHA256')
