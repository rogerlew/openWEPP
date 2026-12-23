# Independent correctness and supply-chain review — initial cut

Reviewer: `/root/correctness_review`, independent of package author and
implementation writer. Review role: correctness, contract parity and supply
chain. This is an initial bounded review; it is not terminal acceptance.

Evidence class: **Static** review of the manifest, lock, policy diff, published
crate manifests and package-retained execution logs. **Ran:** one lightweight,
offline `cargo metadata --locked --format-version 1` query under the pinned Nix
environment with reviewer-owned `OPENWEPP_TASK_ID`; no build, test, workflow or
`cargo deny` command was run by this reviewer. Logs supplied in `execution-01`
are inspected producer evidence, not reviewer-run commands.

## Reviewed identity and scope

- Base and HEAD at review cut:
  `7e59ce7d4b24d8911acd7490fbdf3e148e129166` (detached dirty worktree).
- Reviewed paths: `Cargo.toml`, `Cargo.lock`, `deny.toml`, and the manifests for
  `openwepp-assurance`, `openwepp-hillslope-output`,
  `openwepp-landuse-migrate`, `openwepp-management-schema`, `openwepp-runner`
  and `openwepp-watershed-output`.
- The base-to-worktree binary patch over those paths had SHA-256
  `cfbc3605bb07ab934afa2a96bc7477790cdd27d54587ce1db9404eb4be17751f`.
- No Rust source or test diff existed at this review cut. Later source, test,
  lock, manifest or policy changes require review rebinding.
- Primary package evidence inspected:
  `artifacts/execution-01/cargo-deny-baseline.log`,
  `cargo-deny-after-leaf-updates.log`,
  `cargo-deny-after-arrow-parquet-60.log`,
  `cargo-deny-after-removing-paste-exception.log`,
  `cargo-deny-arrow-parquet-59.log`,
  `cargo-deny-candidate-59-yaml-serde.log`,
  `registry-version-search.txt`, `registry-primary-records.txt`,
  `second-resolution-primary-records.txt`, `yaml-primary-records.txt`, and the
  candidate check/initial focused-test logs present at the cut.

## Findings

### BLOCKER — zero-finding dependency clearance is impossible on the reviewed published Arrow graph

Locations: `Cargo.lock` (`chrono 0.4.44`, `arrow-array 59.3.3`,
`parquet 59.3.3`) and
`artifacts/execution-01/cargo-deny-candidate-59-yaml-serde.log`.

The candidate retains `chrono` through non-optional Arrow/Parquet dependencies,
and its retained `cargo deny` evidence fails on `RUSTSEC-2026-0543`. The primary
RustSec record says every `chrono` version is affected and lists no patched
version. The current registry evidence identifies Arrow/Parquet 60.2.0 as the
latest published line; the published `arrow-array 60.2.0` and `parquet 60.2.0`
manifests still require `chrono` non-optionally. Arrow's upstream migration
tracking also treats final removal as a breaking phase with unresolved public
API and date-domain decisions. Therefore no version-only update to a qualified
published Arrow/Parquet set can make the adopted deny policy pass at this cut.

Primary upstream records:

- <https://rustsec.org/advisories/RUSTSEC-2026-0543.html>
- <https://github.com/chronotope/chrono/issues/1768>
- <https://github.com/apache/arrow-rs/issues/9183>
- <https://crates.io/crates/arrow-array/60.2.0>
- <https://crates.io/crates/parquet/60.2.0>

Disposition: accepted package blocker. Under the owner's no-waiver requirement,
do not add an advisory ignore and do not claim dependency clearance, merge,
release readiness or activation while the required `cargo deny check` remains
nonzero. A local Arrow fork or replacement serializer would be a materially
different, high-risk source and science/serialization qualification scope; it
is not an implicit resolution for this package.

No additional blocker was found in the reviewed manifest/lock/policy cut:

- Arrow/Parquet 59.3.3 declare Rust 1.85, avoiding the new Rust 1.88 floor of
  the published 60.2 line.
- FlatBuffers resolves once at 25.12.19 and aligns the direct writer type with
  `arrow-ipc`.
- The root Parquet consumer retains default codecs/features; production member
  consumers retain `default-features = false` plus `arrow` and `snap`, matching
  the prior declared posture.
- The resolved `zstd 0.13.6`, `zstd-safe 7.4.2` and
  `zstd-sys 2.2.1+zstd.1.6.0` remove the recorded zstd advisories.
- `yaml_serde 0.10.7` is the YAML Organization's maintained, package-renamable
  `serde_yaml` fork, declares Rust 1.82 and replaces `unsafe-libyaml` with the
  maintained `libyaml-rs` fork. Behavioral compatibility still requires the
  consumer evidence below.
- `pulldown-cmark 0.13.6` and `pin-project-lite 0.2.19` are narrow compatible
  leaf updates. `paste` is absent from the resolved graph, so deleting its old
  policy ignore is correct.
- The retained candidate deny log reports bans, licenses and sources passing;
  only the chrono advisory remains.

## Residual risk and missing tests

The initial cut is not approvable as terminal evidence. Before any bounded
verdict on the changes that can be completed independently of chrono, inspect:

- YAML duplicate-key rejection, scalar/enum handling, typed failure mapping,
  serialization round trips, assurance fixtures and actual management/migration
  consumers;
- old Arrow IPC/Parquet fixture reads and independently decoded new files,
  including schema, precision, nullability, dates, units, ordering and the
  supported compression posture;
- the exact final reverse feature graph and complete new-transitive review;
- required campaign-strength correctness, assurance/authority, strict lint and
  doctest evidence; and
- protected workflow controls plus exact-source fresh-checkout reproduction.

MSRV evidence must be worded narrowly. All dependencies newly changed by this
candidate declare Rust versions at or below 1.85. The inherited base lock already
contains packages declaring higher floors, including `time 0.3.47` (1.88) and
ICU 2.2 / `idna_adapter 1.2.2` (1.86). This candidate does not introduce those
entries, but neither metadata inspection nor the pinned Rust 1.95 compiler run
proves a workspace-wide Rust 1.85 build.

## Initial verdict

**BLOCKED.** The narrow independent corrections are structurally reasonable at
this cut, but the package's mandatory zero-finding dependency clearance remains
unmet because no qualified published Arrow/Parquet resolution removes chrono.
Rebind this same reviewer to the frozen final diff and final evidence; do not
reuse this initial verdict as terminal approval.
