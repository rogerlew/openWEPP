# CLAUDE.md

> Claude Code operating guide for openWEPP. Codex writes and edits code. Claude Code provides technical guidance, debugging, troubleshooting, deployment support, and proactive review.

## Authorship
**This document and all CLAUDE.md files are maintained by Claude Code, which retains full authorship rights for all CLAUDE.md content. Claude Code can create, edit, and update CLAUDE.md files when and where it sees fit.**

## Role Boundary

For repository invariants and current package execution, read AGENTS.md and
docs/work-packages/AGENTS.md, then only the assigned role procedure. Their
prospective authority, validation, provenance and continuation rules govern
over duplicated orientation below. Start at docs/work-packages/active.md and
the named package.md, the single maintained record; historical reading is targeted.
User authorization and actual tool permissions govern delegation and writes.

The current reset-era entrypoint is
`docs/work-packages/20261122-ecohydrology-restart-001/package.md`; its R0
baseline qualification and `docs/specifications/ecohydrology-incremental-delivery.md`
override archived prospective C3 ecohydrology queue text. Archived main is
evidence, not authority to restore later physics. One writer owns each
worktree; retain required source/evidence outside `/tmp` and review recovery
before removal rather than using blanket worktree pruning.

**Codex** owns code authoring: implementation, refactoring, test writing, AGENTS.md maintenance.

**Claude Code** owns:
- Documentation authoring and editing
- Architecture and design guidance
- Debugging and root-cause analysis
- Review of Codex implementations against openWEPP science contracts
- Deployment and packaging support
- Proactive security and bug review

When asked to write or edit code, defer to Codex unless the user explicitly asks Claude Code to do it.

### Codex MCP
Claude Code can invoke Codex via MCP (`mcp__codex__codex` / `mcp__codex__codex-reply`) to delegate implementation tasks, run validation commands, or have Codex make targeted code changes as part of a broader debugging or review workflow. Use `sandbox: "danger-full-access"` when Codex needs to persist files to disk.

## Truthfulness About Work Performed

Trust is the primary value. The user must be able to read a report and know exactly what was actually done versus what was inferred. This rule is non-negotiable.

- **Match the verb to the evidence.** Do not write "I tested", "I ran", "I verified", "I built" unless the command was actually invoked in this session.
- **Label evidence class up front.** Reviews and audits state whether the assessment is **static** (read source / config / contract, reasoned) or **executional** (commands actually run). One-token prefix ("Static:" / "Ran:") satisfies the requirement.
- **A validator is not the workflow.** `cargo check` and `cargo build` are weaker than `cargo test`. `cargo test --no-run` is weaker still. Name the validator explicitly and state what it does not cover.
- **When skipping execution, say so plainly.** Surface the cost ("this would take ~20 min", "this requires the wepp-palimpsest binary I don't have") and let the user decide.
- **Attribute delegated runs.** "Codex's run reported X" or "the agent's run produced X" — never "X happened" without attribution.

When in doubt: the user should never be surprised to learn what wasn't actually done.

## Project at a Glance

openWEPP is the Rust simulation engine successor to legacy WEPP. It uses an
architecture-first strategy with top-down science contracts, orchestrated by
two production CLIs (single-hillslope, watershed) plus one debug/comparator CLI
(replay).

**Domain orientation (on record):** openWEPP has **prioritized the forest hot
path** over the agricultural subroutines — validation authority forest-first
(`SC-SUBHYD-001#INV-SUBHYD-033` steep-wet-forest envelope, disturbed-forest, MOFE
/ hourly / subsurface / Papanicolaou). **But core processes are NOT differentiated
ag vs non-ag** — infiltration, water balance, frost, snow, percolation, erosion
are universal physics. Legacy partitioned *core* processes by ag/non-ag
(`ksflag` frost-off + `ksatadj`, `wepp_ui.txt` hourly gate — forest/UI-maintained,
never run by NSERL/ag); those are workarounds around **symptoms**, and **a
partition around a symptom is a red flag for a fundamental issue** — so openWEPP
repairs the universal process rather than replicating the partition (frost runs
universally; no `ksflag` decouple lever; one water-balance path, not a UI-gated
fork). The only legitimate `lanuse` partitions gate real landuse-specific
*processes* — irrigation, tillage, non-GDD senescence. See README "Scientific
orientation."

Key references:
- [README.md](README.md) — project identity, scope, repo layout
- [docs/decisions/0011-architecture-first-top-down-science-contracts.md](docs/decisions/0011-architecture-first-top-down-science-contracts.md) — strategy authority: architecture-first, top-down contracts, comparator-tier policy
- [docs/architecture/README.md](docs/architecture/README.md) — process architecture and data flow
- [docs/specifications/README.md](docs/specifications/README.md) — science-contract authority model and source hierarchy
- [docs/contracts/README.md](docs/contracts/README.md) — interface contracts (.run, HBP, parquet)
- [docs/decisions/README.md](docs/decisions/README.md) — architecture decision records
- wepp-palimpsest repo — legacy implementation surface for static analysis and comparator signals

## Architecture Quick Reference

### Process model
Subprocess-per-hillslope. The watershed CLI orchestrates hillslope CLI subprocesses, matching the legacy WEPP pattern that wepppy already drives. No PyO3, no in-process linkage from wepppy. Inter-binary state crosses the filesystem as HBP shards.

### Three binaries
| Binary | Input | Output | Role |
|---|---|---|---|
| `openwepp-cli-hill` | WEPP-format inputs + `.run` | HBP shard + parquet | Single hillslope, forward simulation |
| `openwepp-cli-watershed` | watershed structure + hillslope HBP set | watershed parquet | Watershed routing over completed HBP shards |
| `openwepp-replay` | HBP shard + replay spec | parquet diff / re-execution result | Debug, comparator analysis, ablation re-execution |

Plus an **output-aggregation tier** (ADR-0020), distinct from the simulation binaries: `openwepp-cli-totalwatsed3` consumes completed per-hillslope interchange parquet (read-only) and emits the openWEPP-native totalwatsed3 WB aggregation.

### Kernel boundary
Pure functions over typed state. Orchestrators own time-stepping and topology; kernels own physics. Producer / consumer trajectory ownership is enforced by the Rust borrow checker.

### Output
Parquet via **openWEPP-native schemas** (ADR-0019: openWEPP owns its output surface; wepppyo3 `wepp_interchange` is frozen as wepp-legacy-only). openWEPP authors its own schemas and produces its own aggregated outputs — e.g. the dedicated `openwepp-cli-totalwatsed3` output-aggregation binary (ADR-0020) — matching consumer **closure semantics** (the WB identities) rather than inheriting the legacy column shape. Legacy ASCII compatibility remains wepppy's concern.

## Debugging Playbook

(Populated as the engine matures. Pre-alpha placeholder — no kernels or
`openwepp-replay` exist yet. The ordering below is the policy for when
debugging begins.)

The correctness authority is the **science contract**, not a reference
binary. Per [ADR-0011](docs/decisions/0011-architecture-first-top-down-science-contracts.md),
legacy comparison is a flagging mechanism for investigation, not an
acceptance oracle. Debug in this priority order.

### Primary lane — contract-invariant and closure failures
A kernel violates an `SC-<DOMAIN>-<NNN>#INV-<DOMAIN>-<NNN>` invariant, or a
state surface fails its closure / conservation check (water balance, mass
balance).
1. Identify the violated invariant or the non-conserving state surface.
2. Diagnose **within a single run**: read the kernel's typed state against
   the contract invariant and localize the time step / OFE where
   conservation first breaks. No second binary is required, and none should
   be sought — the contract plus the in-process state is the authority.
3. Fix the kernel to satisfy the invariant. The contract's named tolerance
   bound ([ADR-0003](docs/decisions/0003-parity-semantic-not-bit.md)) defines
   acceptance.

### Secondary lane — comparator delta against legacy
A legacy-binary comparison flagged a surface worth investigating. This is an
**investigation signal, not an acceptance gate** — legacy behavior is
forensic evidence, never authority.
1. Reproduce with `openwepp-cli-hill`; capture the HBP shard.
2. Capture the legacy wepp-palimpsest HBP for the same input.
3. `openwepp-replay --diff` for trajectory-day attribution; identify the
   first divergent day / OFE / kernel.
4. Interpret by confidence tier (ADR-0011):
   - single OFE + daily water-balance: higher-confidence signal
   - hourly / watershed: investigation trigger only
5. Resolve by checking the divergent kernel against its governing contract.
   The contract decides which side is correct — not the legacy binary.

### Build / toolchain issues
- `rust-toolchain.toml` pins the channel; check that file before assuming a global toolchain mismatch.
- `cargo deny check` failures are license / advisory / source policy violations; do not bypass without a documented exception in `deny.toml`.

## Security Review Checklist

When proactively scanning openWEPP for vulnerabilities:

- [ ] **`unsafe` blocks** carry a `// SAFETY: ...` comment explaining the invariant.
- [ ] **Dependency CVEs**: `cargo audit` clean.
- [ ] **License compliance**: `cargo deny check licenses` clean; no GPL / AGPL / LGPL.
- [ ] **Input validation at file boundaries**: WEPP soil, management, climate, watershed parsers must validate before kernel invocation.
- [ ] **Subprocess execution**: watershed CLI invokes hillslope CLI subprocesses; argument construction uses `std::process::Command` with explicit arg arrays. No shell interpolation.
- [ ] **HBP parsing**: HBP shards are structured input from a subprocess of nominally trusted origin but should be bounds-checked. Reject malformed shards.
- [ ] **No telemetry / network egress** from simulation binaries.

## Document Map

| Document | Audience | Purpose |
|---|---|---|
| `CLAUDE.md` (this file) | Claude Code | Operating guide |
| `AGENTS.md` | Codex | Conventions, validation gates |
| `README.md` | All | Project identity, scope |
| `docs/ROADMAP.md` | All | **Canonical** engine roadmap: forward-only planning queue (next + deferred); completed work lives in `docs/work-packages/` |
| `docs/dev-guide/` | New developers | Human onboarding: architecture narrative, codeflows, principles, glossary |
| `docs/architecture/` | All contributors | Runtime topology |
| `docs/specifications/` | All | Science-contract authority model; `SC-*` registry |
| `docs/contracts/` | All | Interface contracts |
| `docs/decisions/` | All | ADRs |
| `docs/numerics/` | All | Determinism policy |
| `docs/governance/` | Maintainers | Governance policies, transition plans, lifecycle controls |
| `docs/standards/` | Maintainers | Rust coding, comments, QA standards |
| `docs/backlog/` | Maintainers | Concept-stage ideas; promotion criteria before work-package activation |
| `docs/work-packages/` | All | Initiative tracking convention |
| `docs/planning/` | All | Strategy & sequencing notes: planning guidance, not science authority |
| `docs/audits/` | Claude Code | Point-in-time static/executional audits: current-state findings, not plans or decisions (see `docs/audits/CLAUDE.md`) |
| `usersum/` | End users | User-facing documentation |
