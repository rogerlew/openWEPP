#!/usr/bin/env bash
# One-shot, non-destructive preservation capture for the reset cleanup package.
set -euo pipefail
umask 077
recovery=/workdir/openwepp-recovery/20261126-reset-cleanup
stamp=$(date -u +%Y%m%dT%H%M%SZ)
run="$recovery/$stamp-capture"
max=$((20*1024*1024*1024))
floor=$((125*1024*1024*1024))
mkdir -p "$recovery"
[[ ! -e $run ]] || { echo "exists: $run" >&2; exit 2; }
mkdir -p "$run"/{inventory,archives,restore,processes}
df -B1 /workdir /tmp /home/roger >"$run/df-before.txt"
findmnt -T /workdir >"$run/mount-workdir.txt"
git -C /workdir/openWEPP worktree list --porcelain >"$run/worktree-list.txt"
ps -eo pid=,ppid=,user=,lstart=,etime=,args= >"$run/processes/ps.txt"
sudo -n sh -c 'for p in /proc/[0-9]*; do for q in cwd exe; do [ -L "$p/$q" ] && printf "%s/%s\t%s\n" "$p" "$q" "$(readlink "$p/$q" 2>/dev/null)"; done; done' >"$run/processes/proc-cwd-exe.txt" 2>"$run/processes/proc-cwd-exe.err" || true
sudo -n sh -c 'for p in /proc/[0-9]*/fd/*; do x=$(readlink "$p" 2>/dev/null) || continue; case "$x" in /workdir/openWEPP*|/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor*) printf "%s\t%s\n" "$p" "$x";; esac; done' >"$run/processes/proc-fd.txt" 2>"$run/processes/proc-fd.err" || true
sudo -n sh -c 'for p in /proc/[0-9]*/maps; do grep -H -E "/workdir/openWEPP|/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor" "$p" 2>/dev/null || true; done' >"$run/processes/proc-maps.txt" || true

inventory() {
  label=$1 root=$2 keep_target=$3
  out="$run/inventory/$label"; mkdir "$out"
  [ -d "$root" ] && [ ! -L "$root" ] || { echo "bad root $root" >&2; exit 2; }
  if [ "$keep_target" = no ]; then
    (cd "$root" && find -P . -xdev \( -path './.git' -o -path './.git/*' -o -path './target' -o -path './target/*' \) -prune -o -print0 | sort -z >"$out/entries.nul")
  else
    (cd "$root" && find -P . -xdev \( -path './.git' -o -path './.git/*' \) -prune -o -print0 | sort -z >"$out/entries.nul")
    cp --preserve=all "$root/.git" "$out/worktree-git-pointer"
    sha256sum "$out/worktree-git-pointer" >"$out/worktree-git-pointer.sha256"
  fi
  : >"$out/stat.tsv"; : >"$out/sha256.txt"
  while IFS= read -r -d '' p; do
    f="$root/${p#./}"; stat --printf '%n\t%D\t%i\t%u\t%g\t%F\t%a\t%h\t%s\t%b\t%Y\n' -- "$f" >>"$out/stat.tsv"
    [ -f "$f" ] && [ ! -L "$f" ] && sha256sum -- "$f" >>"$out/sha256.txt"
  done <"$out/entries.nul"
  git -c safe.directory='*' -C "$root" status --short --branch >"$out/status.txt" 2>&1 || true
  git -c safe.directory='*' -C "$root" diff --binary >"$out/unstaged.patch" 2>&1 || true
  git -c safe.directory='*' -C "$root" diff --cached --binary >"$out/staged.patch" 2>&1 || true
  git -c safe.directory='*' -C "$root" rev-parse HEAD >"$out/head.txt" 2>&1 || true
  git -c safe.directory='*' -C "$root" ls-files -s >"$out/index.txt" 2>&1 || true
  git -c safe.directory='*' -C "$root" ls-files --others --exclude-standard -z >"$out/untracked.nul" 2>&1 || true
  git -c safe.directory='*' -C "$root" ls-files --others --ignored --exclude-standard -z >"$out/ignored.nul" 2>&1 || true
  du -sxB1 "$root" >"$out/du.txt"
}
archive_and_prove() {
  label=$1 root=$2; inv="$run/inventory/$label"; out="$run/archives/$label"; mkdir "$out"
  # Directories are deliberately put in the final cohort so their mtimes are
  # restored only after child extraction.  Every tar is non-recursive.
  n=0; bytes=0; list="$out/list-0000.nul"; : >"$list"
  while IFS= read -r -d '' p; do
    f="$root/${p#./}"; [ -d "$f" ] && continue; s=0; [ -f "$f" ] && [ ! -L "$f" ] && s=$(stat -c %s -- "$f")
    [ "$s" -le "$max" ] || { echo "single member exceeds cohort limit $p" >&2; exit 1; }
    if [ "$bytes" -gt 0 ] && [ $((bytes+s)) -gt $((18*1024*1024*1024)) ]; then n=$((n+1)); bytes=0; list=$(printf '%s/list-%04d.nul' "$out" "$n"); : >"$list"; fi
    printf '%s\0' "$p" >>"$list"; bytes=$((bytes+s))
  done <"$inv/entries.nul"
  list=$(printf '%s/list-%04d.nul' "$out" "$((n+1))"); : >"$list"
  while IFS= read -r -d '' p; do [ -d "$root/${p#./}" ] && printf '%s\0' "$p" >>"$list"; done <"$inv/entries.nul"
  for list in "$out"/list-*.nul; do
    name=$(basename "$list" .nul); tarball="$out/$name.tar.zst"
    raw=0; while IFS= read -r -d '' p; do f="$root/${p#./}"; [ -f "$f" ] && [ ! -L "$f" ] && raw=$((raw+$(stat -c %s -- "$f"))); done <"$list"
    [ "$raw" -le "$max" ] || { echo "cohort exceeds limit $list" >&2; exit 1; }
    avail=$(df -B1 --output=avail /workdir | tail -1 | tr -d ' ')
    [ "$avail" -ge $((floor + raw + raw)) ] || { echo "capacity admission refused $list" >&2; exit 1; }
    printf '%s\t%s\t%s\t%s\n' "$name" "$raw" "$avail" "$(sha256sum "$list" | awk '{print $1}')" >>"$out/journal.tsv"
    (cd "$root" && tar --no-recursion --null --verbatim-files-from --files-from="$list" --xattrs --acls --numeric-owner --zstd -cf "$tarball")
    zstd -t -- "$tarball"; sha256sum "$tarball" >>"$out/archives.sha256"
    printf '%s\t%s\t%s\n' "$name" "$(zstd -dc -- "$tarball" | sha256sum | awk '{print $1}')" "$(zstd -dc -- "$tarball" | wc -c)" >>"$out/decompressed.tsv"
    sync -f "$tarball" "$out/journal.tsv" "$out/decompressed.tsv"
  done
  cp "$inv/sha256.txt" "$out/source.sha256"; cp "$inv/stat.tsv" "$out/source.stat.tsv"
  # Refuse to call this an exact cut if the live source changed during capture.
  sed "s#  $root/#  $root/#" "$out/source.sha256" >"$out/source-postcheck.expected.sha256"
  sha256sum -c "$out/source-postcheck.expected.sha256" >"$out/source-postcheck.txt"
  dst="$run/restore/$label"; mkdir "$dst"
  for tarball in "$out"/*.tar.zst; do tar --xattrs --acls --numeric-owner --zstd -xf "$tarball" -C "$dst"; done
  sed "s#  $root/#  $dst/#" "$out/source.sha256" >"$out/restore.expected.sha256"
  sha256sum -c "$out/restore.expected.sha256" >"$out/restore.hash-check.txt"
  declare -A source_link restore_link
  while IFS= read -r -d '' p; do
    src="$root/${p#./}"; got="$dst/${p#./}"
    [ -e "$got" ] || [ -L "$got" ] || { echo "restore missing $p" >&2; exit 1; }
    [ "$(stat -c '%F|%a|%u|%g|%Y' "$src")" = "$(stat -c '%F|%a|%u|%g|%Y' "$got")" ] || { echo "type/mode/owner/mtime mismatch $p" >&2; exit 1; }
    if [ -L "$src" ]; then [ "$(readlink "$src")" = "$(readlink "$got")" ] || { echo "symlink target mismatch $p" >&2; exit 1; }; fi
    if [ -f "$src" ] && [ ! -L "$src" ] && [ "$(stat -c %h "$src")" -gt 1 ]; then
      sid=$(stat -c '%d:%i' "$src"); rid=$(stat -c '%d:%i' "$got")
      if [ -n "${source_link[$sid]+x}" ]; then [ "${restore_link[$sid]}" = "$rid" ] || { echo "hardlink mismatch $p" >&2; exit 1; }; else source_link[$sid]=$p; restore_link[$sid]=$rid; fi
    fi
  done <"$inv/entries.nul"
  sha256sum "$inv/entries.nul" "$inv/stat.tsv" "$inv/sha256.txt" "$out"/list-*.nul "$out"/journal.tsv "$out"/archives.sha256 "$out"/decompressed.tsv "$out"/source-postcheck.txt "$out"/restore.hash-check.txt >"$out/completed-journal.sha256"
  sync -f "$out/restore.hash-check.txt" "$out/completed-journal.sha256"; sync -d "$out"
}

inventory main /workdir/openWEPP no
inventory restart /workdir/openWEPP-ecohydrology-restart yes
inventory successor /workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor yes
mkdir "$run/git-recovery"
awk '/^HEAD / {print $2}' "$run/worktree-list.txt" >"$run/git-recovery/worktree-heads.txt"
git -c safe.directory='*' -C /workdir/openWEPP bundle create "$run/git-recovery/all-refs-and-worktree-heads.bundle" --all $(tr '\n' ' ' <"$run/git-recovery/worktree-heads.txt")
git -c safe.directory='*' -C /workdir/openWEPP show-ref --head >"$run/git-recovery/show-ref.txt"
tar --xattrs --acls --numeric-owner --zstd -cf "$run/git-recovery/worktrees-admin-and-primary-index.tar.zst" -C /workdir/openWEPP/.git worktrees index HEAD config
zstd -t "$run/git-recovery/worktrees-admin-and-primary-index.tar.zst"
sha256sum "$run/git-recovery"/* >"$run/git-recovery/SHA256SUMS"
archive_and_prove main /workdir/openWEPP
archive_and_prove restart /workdir/openWEPP-ecohydrology-restart
archive_and_prove successor /workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor
df -B1 /workdir /tmp /home/roger >"$run/df-after.txt"
find "$run" -type f ! -name SHA256SUMS -print0 | sort -z | xargs -0 sha256sum >"$run/SHA256SUMS"
sync -f "$run/SHA256SUMS"; sync -d "$run"
printf '%s\n' "$run"
