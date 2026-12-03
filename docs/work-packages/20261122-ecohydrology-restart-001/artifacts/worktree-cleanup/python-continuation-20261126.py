#!/usr/bin/env python3
"""Non-destructive, Python metadata/hash continuation for a completed capture inventory."""
import hashlib, os, stat, subprocess, sys
from pathlib import Path

RUN = Path(sys.argv[1]).resolve()
OUT = RUN / "python-continuation"
os.umask(0o077)
ROOTS = {
    "main": Path("/workdir/openWEPP"),
    "restart": Path("/workdir/openWEPP-ecohydrology-restart"),
    "successor": Path("/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor"),
}
LIMIT = 18 * 1024**3

def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""): h.update(block)
    return h.hexdigest()

def fsync_path(p):
    fd=os.open(p, os.O_RDONLY); os.fsync(fd); os.close(fd)
def decode(b): return b.decode("utf-8", "surrogateescape")
def items(label):
    return [decode(x) for x in (RUN / "inventory" / label / "entries.nul").read_bytes().split(b"\0") if x]

def current_entries(root, target):
    out=[]
    for base, dirs, files in os.walk(root, topdown=True, followlinks=False):
        rel=os.path.relpath(base, root); rel="." if rel=="." else "./"+rel
        if rel == ".":
            dirs[:] = [d for d in dirs if d not in (".git", "target") or (target and d == "target")]
        elif rel == "./.git" or rel.startswith("./.git/") or (not target and (rel == "./target" or rel.startswith("./target/"))):
            dirs[:] = []; continue
        out.append(rel)
        for name in files:
            if rel == "." and name == ".git": continue
            out.append((rel + "/" + name if rel != "." else "./" + name))
        for name in dirs:
            p=os.path.join(base,name)
            if os.path.islink(p): out.append((rel + "/" + name if rel != "." else "./" + name))
    return sorted(out)

def call(*args, **kw): subprocess.run(args, check=True, **kw)
def decompressed_digest(path):
    p=subprocess.Popen(["zstd","-dc",str(path)],stdout=subprocess.PIPE); h=hashlib.sha256(); n=0
    while True:
        b=p.stdout.read(1024*1024)
        if not b: break
        h.update(b); n+=len(b)
    if p.wait()!=0: raise RuntimeError(f"zstd stream failed {path}")
    return h.hexdigest(), n

def inventory_bind(label, root, entries):
    inv=RUN/"inventory"/label
    if current_entries(root, label != "main") != sorted(entries): raise RuntimeError(f"entry drift: {label}")
    expected={decode(line).split("  ",1)[1]: decode(line).split("  ",1)[0] for line in (inv/"sha256.txt").read_bytes().splitlines()}
    statrows={decode(line).split("\t",1)[0]: decode(line).split("\t")[1:] for line in (inv/"stat.tsv").read_bytes().splitlines()}
    for p in entries:
        a=root/p[2:]; source_name=str(root) + ("/." if p == "." else "/" + p[2:]); s=os.lstat(a); row=statrows.get(source_name)
        if row is None: raise RuntimeError(f"inventory stat missing {a}")
        typ=("regular empty file" if stat.S_ISREG(s.st_mode) and s.st_size == 0 else "regular file" if stat.S_ISREG(s.st_mode) else {stat.S_IFDIR:"directory",stat.S_IFLNK:"symbolic link"}.get(stat.S_IFMT(s.st_mode),"unknown"))
        # captured fields: device, inode, uid, gid, type, mode, links, size, blocks, mtime seconds.
        now=[format(s.st_dev,"x"),str(s.st_ino),str(s.st_uid),str(s.st_gid),typ,format(stat.S_IMODE(s.st_mode),"o"),str(s.st_nlink),str(s.st_size),str(s.st_blocks),str(s.st_mtime_ns//1_000_000_000)]
        if now != row: raise RuntimeError(f"inventory metadata drift {label}:{p}")
        if stat.S_ISREG(s.st_mode) and expected.get(source_name) != sha(a): raise RuntimeError(f"inventory hash drift {label}:{p}")
    return [sha(inv/x) for x in ("entries.nul","stat.tsv","sha256.txt")]

def archive(label, root):
    if not root.is_dir() or root.is_symlink(): raise RuntimeError(f"bad root {root}")
    entries=items(label); input_hashes=inventory_bind(label, root, entries)
    dst=OUT/label; dst.mkdir(parents=True, exist_ok=False)
    lists=[]; batch=[]; size=0
    # Put directory metadata last, so directory mtimes survive later child extraction.
    ordered=[p for p in entries if not stat.S_ISDIR(os.lstat(root / p[2:]).st_mode)]
    dirs=[p for p in entries if stat.S_ISDIR(os.lstat(root / p[2:]).st_mode)]
    for p in ordered:
        st=os.lstat(root/p[2:]); n=st.st_size if stat.S_ISREG(st.st_mode) else 0
        if batch and size+n > LIMIT: lists.append(batch); batch=[]; size=0
        if n > LIMIT: raise RuntimeError(f"oversize member: {p}")
        batch.append(p); size += n
    if batch: lists.append(batch)
    lists.append(dirs)
    journal=[]
    for i, batch in enumerate(lists):
        lp=dst/f"list-{i:04d}.nul"; lp.write_bytes(b"\0".join(x.encode("utf-8","surrogateescape") for x in batch)+b"\0"); fsync_path(lp)
        raw=sum(os.lstat(root/p[2:]).st_size for p in batch if stat.S_ISREG(os.lstat(root/p[2:]).st_mode))
        avail=os.statvfs("/workdir").f_bavail*os.statvfs("/workdir").f_frsize
        if avail < 125*1024**3 + raw*2: raise RuntimeError("capacity admission refused")
        tp=dst/f"list-{i:04d}.tar.zst"
        call("tar","--no-recursion","--null","--verbatim-files-from",f"--files-from={lp}","--xattrs","--acls","--numeric-owner","--zstd","-cf",tp,cwd=root)
        call("zstd","-t",tp)
        dh, dn=decompressed_digest(tp)
        journal.append(f"{tp.name}\traw={raw}\tfree_before={avail}\tlist={sha(lp)}\tarchive={sha(tp)}\tarchive_bytes={tp.stat().st_size}\tdecompressed={dh}\tdecompressed_bytes={dn}")
        fsync_path(tp)
    (dst/"journal.tsv").write_text("\n".join(journal)+"\n"); fsync_path(dst/"journal.tsv")
    # Exact, no-overwrite restore then type/mode/uid/gid/mtime/link/hash proof.
    restore=OUT/"restore"/label; restore.mkdir(parents=True, exist_ok=False)
    for tp in sorted(dst.glob("*.tar.zst")): call("tar","--xattrs","--acls","--numeric-owner","--zstd","-xf",tp,"-C",restore)
    links={}
    for p in entries:
        a=root/p[2:]; b=restore/p[2:]; sa=os.lstat(a); sb=os.lstat(b)
        if (stat.S_IFMT(sa.st_mode),stat.S_IMODE(sa.st_mode),sa.st_uid,sa.st_gid,sa.st_mtime_ns//1_000_000_000)!=(stat.S_IFMT(sb.st_mode),stat.S_IMODE(sb.st_mode),sb.st_uid,sb.st_gid,sb.st_mtime_ns//1_000_000_000): raise RuntimeError(f"metadata mismatch {label}:{p}")
        if stat.S_ISLNK(sa.st_mode) and os.readlink(a)!=os.readlink(b): raise RuntimeError(f"link mismatch {p}")
        if stat.S_ISREG(sa.st_mode):
            if sha(a)!=sha(b): raise RuntimeError(f"hash mismatch {p}")
            if sa.st_nlink>1:
                old=links.setdefault((sa.st_dev,sa.st_ino),(sb.st_dev,sb.st_ino))
                if old != (sb.st_dev,sb.st_ino): raise RuntimeError(f"hardlink mismatch {p}")
    if input_hashes != inventory_bind(label, root, entries): raise RuntimeError(f"inventory inputs changed {label}")
    proof=dst/"RESTORE-PASS"; proof.write_text("inventory entry/stat/hash; hash/type/mode/uid/gid/mtime/symlink/hardlink PASS\n"); fsync_path(proof)
    (dst/"completed-journal.sha256").write_text("\n".join(input_hashes+[sha(dst/"journal.tsv"),sha(proof)])+"\n"); fsync_path(dst/"completed-journal.sha256"); fsync_path(dst)

if __name__ == "__main__":
    if len(sys.argv) not in (2,3) or (len(sys.argv)==3 and sys.argv[2] != "--preflight") or OUT.exists(): raise SystemExit("usage: script COMPLETED_INVENTORY_RUN [--preflight]")
    if len(sys.argv)==3:
        for label, root in ROOTS.items(): inventory_bind(label,root,items(label))
        print("inventory preflight PASS")
        raise SystemExit(0)
    for label, root in ROOTS.items(): archive(label,root)
    (OUT/"completed-manifest.sha256").write_text("\n".join([sha(Path(__file__)), *[sha(OUT/x/"completed-journal.sha256") for x in ROOTS]])+"\n")
    fsync_path(OUT/"completed-manifest.sha256"); fsync_path(OUT); fsync_path(RUN)
