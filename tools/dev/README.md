# openWEPP Nix Development Environment

Enter the shell from the checkout or worktree that owns the task:

```bash
cd /path/to/openWEPP-worktree
tools/dev/develop
```

`tools/dev/develop` stages the versioned `nix-toolchain/flake.nix`, lock, and
canonical `openwepp-env` shell helper in the staging cache, then enters that staged flake. It never gives
Nix the checkout as a flake input, so source and evidence edits do not create
repository-sized Nix snapshots. The staged identity changes only when one of
those three toolchain inputs changes. Pass a command after the wrapper to run
it in the shell while retaining the checkout as the current directory:

```bash
tools/dev/develop cargo check --workspace
```

Direct `cargo check`, `cargo clippy`, and `cargo build` commands through
`develop` share an 8 GiB managed development cache, with one target entry
per checkout. The interactive Bash shell launched by `develop` uses the same
policy. The initial growth allowance is 1 GiB, with a 6 GiB total target
forecast for a build. The cache keeps 2 GiB of disk space available at
admission and closeout. Set `OPENWEPP_DEVELOP_GROWTH_BYTES` to adjust the
additional growth allowance. The budget applies at command boundaries.

The daily `openwepp-routine-prune.timer` expires managed targets after seven
days since their last managed command. It uses the build's pool lock, checks
for processes using each selected target, and records allocated bytes before
and after in the user journal. A busy pool waits for the next scheduled run.
Install for a development account from the checkout root (Python 3.11+):

```bash
mkdir -p ~/.config/openwepp ~/.config/systemd/user
printf 'OPENWEPP_CACHE_TOOL="%s"\nOPENWEPP_ROUTINE_POOL="%s"\n' \
  "$PWD/tools/dev/development-cache.py" \
  "/workdir/.cache/openwepp/managed-routine-v2" > ~/.config/openwepp/routine-prune.env
install -m 0644 tools/dev/systemd/openwepp-routine-prune.{service,timer} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now openwepp-routine-prune.timer
systemctl --user start openwepp-routine-prune.service
journalctl --user -u openwepp-routine-prune.service -n 5
```

Set the pool path to the actual `managed-routine-v2` under your chosen
`OPENWEPP_CACHE_ROOT`. An unused checkout can lose its build output at expiry.
Use a caller-owned target for a binary with a retention obligation.

Successful managed builds print the target path. Use it to find build
artifacts while the entry remains in the shared cache. An oversized build
whose output must be evicted returns a failure. Set `CARGO_TARGET_DIR` for
outputs you intend to keep outside the managed cache.

Managed Cargo commands and default-profile routine Nextest runs set
`TMPDIR` to a private directory inside the selected target. Completion
releases this scratch after checking for surviving users, including when
Cargo reports an ordinary failure. An interrupted or ambiguous run keeps
its target and lifecycle record for inspection.

Direct `cargo nextest run` commands using the implicit default profile use a disposable
target. The wrapper prints Cargo and Nextest output at closeout and removes
the routine run directory. A lifecycle interruption keeps its diagnostics.
For persistent JUnit, use the evidence-retaining validation command below.
Explicit Nextest profiles, workspace-wide Nextest, and custom Cargo output
or config invocations keep their caller-owned lifecycle.

On the recorded clean checkout, an ordinary workspace check sampled 571 MB
of target allocation, a focused 85-test run sampled 219 MB, and a full
workspace development build sampled 5.74 GB. The checkout, shallow Git
database, shared Cargo cache and pinned Nix closure together measured 10.63 GB.
The benchmark retained Git LFS pointers and used the existing dependency
cache. Include fixture hydration and qualification storage separately when
planning those workflows.

The wrapper creates a persistent profile for its content identity, which is a
Nix GC root. Do not use `nix develop` at the repository root: the root flake
was deliberately removed to prevent it from importing the checkout.

## Toolchain lifecycle

Both `develop` and `nix-lifecycle` default to
`/workdir/.cache/openwepp/nix-toolchains` when `/workdir` is writable.
`OPENWEPP_NIX_CACHE_ROOT` overrides the staging path, and an explicit
`XDG_CACHE_HOME` takes precedence over the host default. Use
`OPENWEPP_NIX_CACHE_ROOT="$HOME/.cache/openwepp/nix-toolchains"` to inspect
legacy HOME stages. Persistent profile and pin locations use
`OPENWEPP_NIX_STATE_ROOT` and the existing user-state defaults.

The lifecycle command manages only the wrapper's own staged inputs and profiles.
It does not run `nix gc` or inspect/delete arbitrary store paths.

```bash
tools/dev/nix-lifecycle list
tools/dev/nix-lifecycle pin <toolchain-id> pre-upgrade
tools/dev/nix-lifecycle release pre-upgrade
tools/dev/nix-lifecycle prune --keep 2 --older-than-days 30
```

Pins are separate persistent profiles. `prune` retains the newest two inactive,
unpinned staged environments by default and only retires additional ones after
30 days since their last wrapper use. Active or pinned environments always win. It removes matching files
below the wrapper-owned cache and state directories. It deliberately does not
follow a profile link into `/nix/store` without a recorded owned-output identity,
and never invokes global garbage collection.

The optional user-systemd templates in `tools/dev/systemd/` run that same scoped
command weekly. Set `OPENWEPP_NIX_LIFECYCLE` to the absolute path of the chosen
checkout's `tools/dev/nix-lifecycle` in
`~/.config/openwepp/nix-lifecycle.env`, then install the two templates as user
units and enable `openwepp-nix-prune.timer`.

The shell shares Cargo downloads, uv downloads, and the future sccache store,
but derives unique Cargo target and `/tmp` paths from the absolute worktree
path. It also records an atomic live-process ownership claim for that target. A
second shell for the same task fails explicitly instead of sharing incremental
build state.

Use one worktree per write-capable agent. If two independent tasks must operate
from the same checkout, give each one an explicit identity before entering:

```bash
OPENWEPP_TASK_ID=review-a tools/dev/develop
OPENWEPP_TASK_ID=review-b tools/dev/develop
```

Do not rely on `nix develop /path/to/flake` to select build identity: Nix keeps
the caller's current directory. Change into the intended worktree first.

## Periodic storage cleanup

Follow [the storage cleanup procedure](../../docs/standards/storage-cleanup.md):
inventory weekly, perform reviewed cleanup monthly, and check capacity before
large qualification runs. It covers Cargo intermediates, verified archival of
older executables, package retention obligations and final preservation checks.
The Nix lifecycle command above manages only its own staged environments; it is
not a Cargo-cache cleaner. Required frozen binaries must be retained outside
auto-cleaned `/tmp`. The procedure does not install automatic deletion jobs.

For a validation run whose build output can be regenerated, choose a fresh
disposable target on a filesystem with room for the build. Set
`CARGO_TARGET_DIR` inside the command passed to `tools/dev/develop`, since the
shell hook assigns its own default target. For example, from an isolated
checkout:

```bash
openwepp_validation_target="$(mktemp -d /tmp/openwepp-validation.XXXXXXXX)"
tools/dev/develop env CARGO_TARGET_DIR="$openwepp_validation_target" \
  tools/dev/heavy cargo nextest run --workspace --profile full
```

Use the package's required command and capacity floors. Send logs and results
to the package's durable evidence location and preserve the exact binaries
needed for recovery before closing the run. Follow the storage cleanup
procedure to release the build target after closeout.

The opt-in Linux validation target pilot automates that closeout for
reproducible developer runs. Use an existing durable evidence registry and
the scratch free-space floor selected for the run:

```bash
tools/dev/develop python3.12 tools/dev/validation-target.py run \
  --registry "$openwepp_evidence_registry" \
  --minimum-free "$openwepp_scratch_floor_bytes" \
  --nextest-config .config/nextest.toml \
  --retain nextest/default/junit.xml \
  -- cargo nextest run -p openwepp-unit-boundary
```

The pilot prints the evidence directory. It records the command and exit code,
retains stdout, stderr and selected target-relative files, and releases the
private target after an ordinary command exit and verified evidence copy.
For Nextest it copies the config and changes only `store.dir`, which keeps
the workspace's shared JUnit file out of the run. The reported peak is a
sampled allocation and can miss short spikes.

Use trusted build commands that keep their disposable output in
`CARGO_TARGET_DIR`. Keep required uploads, external evidence and exact binary
custody in the owning package's existing workflow. A signal, missing retained
file, surviving descendant or identity change holds the target. To inspect
completed or held runs, invoke `validation-target.py report --registry DIR`
with Python 3.12. A running record with an idle lease can indicate a killed
wrapper. Review its actual processes and recorded paths before manual release.

For reusable development targets, initialize a separate managed pool at a
path that does not yet exist:

```bash
python3 tools/dev/development-cache.py init --pool "$openwepp_dev_pool" \
  --budget-bytes "$openwepp_cache_budget_bytes" \
  --reserve-bytes "$openwepp_filesystem_reserve_bytes"

tools/dev/develop python3.12 tools/dev/development-cache.py run \
  --pool "$openwepp_dev_pool" --key contract-check \
  --growth-bytes "$openwepp_expected_additional_bytes" \
  -- cargo check -p openwepp-kernel-contract

python3 tools/dev/development-cache.py status --pool "$openwepp_dev_pool"
```

The pool accepts direct Cargo check, build, and Clippy commands for
regenerable development output. Reuse the same key in the same checkout
for a warm target. The growth allowance is the additional allocation
expected during the command. The pool checks it against both the budget
and the device reserve and retires least-recently-used idle entries when
needed. It measures actual allocation after the command and brings the
pool back within policy. These checks apply at command boundaries. A
running build can temporarily exceed its forecast.

Keep required evidence and artifacts outside the pool. One exclusive
lease serializes commands in a pool. A live lease returns 75, and an
interrupted or unfamiliar entry stops reuse and eviction pending review.
Existing Cargo targets cannot be imported. Use the disposable validation
target above for Nextest and other evidence-producing jobs.

For the routine forcing and contract check, run
`tools/dev/check-contracts "$openwepp_dev_pool"`. This runs the pinned Cargo
check for `openwepp-meteorology`, `openwepp-kernel-contract`, and
`openwepp-sim-contract` and reuses the `contract-check` key. Its initial
growth allowance is 64 MiB. Pass additional bytes as the second argument
when a change needs a different forecast. Use the package's prescribed
validation entry points for acceptance.

For routine capacity reporting, run `python3 tools/dev/storage-inventory.py
--config /path/to/inventory.json`. The config maps names to disjoint absolute
directories under `roots`, and names to objects with `path` and
`reserve_bytes` under `devices`. Use one entry per managed storage category
and per filesystem to monitor. Allocation is measured without crossing
filesystems and counts hardlinks once across the configured roots. A partial
read produces `complete: false`, reports a measured lower bound, and exits 1.
Device free space is still reported when it can be read.

The optional `tools/dev/systemd/openwepp-storage-inventory.{service,timer}`
templates produce a daily JSON line in the user journal. Install them in
`~/.config/systemd/user/` and set absolute paths for
`OPENWEPP_STORAGE_INVENTORY` and `OPENWEPP_STORAGE_CONFIG` in
`~/.config/openwepp/storage-inventory.env` before enabling the timer.
Check the first report in `journalctl --user -u openwepp-storage-inventory.service`.
On hosts with root-owned recovery directories, expect a partial user scan
unless the reporting account has read access. This service inventories only.

For retirement triage of existing Cargo targets, run
`python3 tools/dev/legacy-target-inventory.py --cache-root /path/to/openwepp-cache`.
Repeat `--cache-root` for separate device roots. The report measures the
immediate targets and records owner-lock status, observed process users, and
scan gaps. A stale or absent owner is a point-in-time observation. Use the
target's source, evidence, and recovery records to decide whether anything
can be released.

For a reviewed legacy executable cohort, `tools/dev/cargo-target-retirement.py`
reuses the archive, restore and retirement protocol for one explicit target.
Its JSON config names the cache and target, cold-storage parent and archive
name, record directory name, screened reference file and actual host locks.
`prepare` records the concrete file plan; it does not move anything.

```bash
sudo -n .venv/bin/python tools/dev/cargo-target-retirement.py prepare \
  --config "$openwepp_retirement_config" --config-sha256 "$openwepp_reviewed_config_sha"
```

Subsequent `archive`, `retire`, `reconcile`, `resume`, and `restore` actions
bind the same config and exact plan. Retirement also requires the reviewed
archive journal digest and verified restore proof for the batch. Keep the
config, reference screen, plan, operator and archive together in the
retention record. The archive reserve applies to the cold-storage device;
record the original target's free-space change on its device.

## Heavy Commands

Use the host-wide admission wrapper for full-workspace Clippy, nextest,
release, comparator, and similar closure commands:

```bash
tools/dev/heavy cargo nextest run --workspace --profile full
```

Only one wrapped heavy command can run across all worktrees on the host. A
collision exits with status `75`. The concurrency intake selected 8 Cargo build
jobs and 8 nextest test threads while focused agents remain active. An
exclusive run may override either value deliberately:

```bash
OPENWEPP_HEAVY_JOBS=16 \
OPENWEPP_HEAVY_TEST_THREADS=16 \
tools/dev/heavy cargo nextest run --workspace --profile full
```

## Python

Create the ignored repository virtual environment with the pinned Nix Python:

```bash
uv venv .venv --python "$(command -v python3.12)"
uv pip sync tools/dev/requirements-validation.lock.txt
```

The Linux/Python 3.12 validation lock includes the pandas/NumPy imports used by
historical diagnostic tests as well as comparator PyArrow. The narrower
`tools/owcmp/requirements.lock.txt` is sufficient for comparator-only use, not
the full workspace correctness profile. The validation pins were recovered from
the existing development environment; this does not change Cargo dependencies.

## Optimization Experiments

Cargo incremental compilation remains the default. Shared sccache and mold are
available but are intentionally opt-in until the feasibility package selects
the winning settings.

Example sccache arm:

```bash
CARGO_INCREMENTAL=0 RUSTC_WRAPPER=sccache cargo check --workspace
sccache --show-stats
```

Example mold arm:

```bash
RUSTFLAGS="-C linker=clang -C link-arg=-fuse-ld=mold" cargo check --workspace
```

## Validation

```bash
tools/dev/develop nixfmt --check tools/dev/nix-toolchain/flake.nix
tools/dev/develop sh -c 'nix flake check "path:$OPENWEPP_NIX_STAGED_INPUT"'
tools/dev/develop tools/dev/check-nix-tooling
tools/dev/tests/nix-lifecycle-test
tools/dev/check-host
```

`check-host` currently validates the `ow-dev-01` encrypted NVMe layout and is
not expected to pass unchanged on `forest`.
