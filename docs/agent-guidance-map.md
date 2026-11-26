# Agent Guidance Map

Status: Active
Last updated: 2026-11-26

This map makes repository instruction discovery cheap and explicit. Before
editing, run:

```bash
tools/agents/find-agents --for <path> [<path> ...]
```

For a full inventory, run:

```bash
tools/agents/find-agents --all
```

For package artifacts or automation, add `--json`.

## Instruction Files

| Path | Read when |
|---|---|
| `AGENTS.md` | Always. Root governance, validation gates, science authority routing, dirty-worktree rules. |
| `crates/AGENTS.md` | Before editing Rust crates under `crates/`. |
| `docs/specifications/science-contracts/AGENTS.md` | Before editing science contracts or kernel-affecting contract authority. |
| `docs/standards/AGENTS.md` | Before editing reusable standards, prompt wording, or process guidance. |
| `docs/work-packages/AGENTS.md` | Before scaffolding, executing, reviewing, verifying, or closing work packages. |
| `tests/AGENTS.md` | Before editing tests under `tests/`. |
| `tests/fixtures/AGENTS.md` | Before editing committed fixtures under `tests/fixtures/`. |
| `tools/owcmp/AGENTS.md` | Before editing comparator tooling under `tools/owcmp/`. |

## Examples

```bash
tools/agents/find-agents --for crates/openwepp-runner/src/lib.rs
```

Expected chain:

```text
AGENTS.md
crates/AGENTS.md
```

```bash
tools/agents/find-agents --for docs/work-packages/example/package.md
```

Expected chain:

```text
AGENTS.md
docs/work-packages/AGENTS.md
```

```bash
tools/agents/find-agents --for tests/fixtures/example
```

Expected chain:

```text
AGENTS.md
tests/AGENTS.md
tests/fixtures/AGENTS.md
```

## Package Evidence

Use the discovered instruction chain before edits. Record relevant authority
in package.md; no separate reading map or command-output artifact is required.
The tool reports paths from root to nearest local instruction file.

## Current task first

Start at docs/work-packages/active.md and the named package.md.
For reset-era ecohydrology work, also read
`docs/specifications/ecohydrology-incremental-delivery.md`; it distinguishes
R0 baseline qualification from held successor stages and archived evidence.
The common package guide routes each role; no blanket full-catalog bootstrap.
Search exact scope, then expand explicitly when needed:

```sh
rg -n 'symbol' crates/openwepp-land-surface-energy
rg -n 'INV-|OBL-' docs/specifications/science-contracts/contracts/SC-SNOWFREEZE-001.md
rg -n 'HOLD|next|identity' docs/work-packages/<id>/package.md
rg -n 'revision.61|Revision.61' docs/work-packages/20260901-stage3-native-vegetation-laned-watershed-throughput-recovery-001/artifacts/final-disposition.md
rg -n 'keyword' docs/work-packages/README.md docs/work-packages/<historical-id>
```

Paths are scoped explicitly; no new ignore behavior or client-specific exclusion
is introduced. Historical source/evidence stays accessible by its existing path.
