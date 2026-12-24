# openWEPP — research archive

**Active development ended on December 24, 2026.** openWEPP served its purpose as
an exploration of Rust-based WEPP simulation, scientific contracts, and explicit
state ownership. The project owner concluded that
[wepp-forest-rs](https://github.com/wepp-in-the-woods/wepp-forest-rs) is a viable
path forward and chose to continue development there.

This repository is retained as a research archive. There is no active openWEPP
release or default-activation plan.

The work followed an earlier attempt to modernize the Fortran through
kernelization. Both approaches were driven by a determination to resolve known
defects, but became difficult to manage as coupled-model complexity and
specification obligations grew. Parity twinning followed by defect correction
provided the viable path forward in wepp-forest-rs.

The earlier work accelerated that successor through development and testing
methodologies, input/output modernization designs, and a corpus of scientific
literature, provenance research, and test fixtures. See the
[draft retrospective](docs/retrospective.md) for those contributions, the owner's
account, and an agent assessment of the lessons.

## What is preserved

- Rust simulation experiments, typed interfaces, and runner implementations.
- Science contracts, literature references, and legacy-source provenance.
- Numerical investigations, comparator results, and conservation checks.
- Development and testing methodologies, input/output designs, and test fixtures.
- Work-package records, including failed experiments and unresolved limitations.

The work was explicitly **not a clean-room rewrite**. Legacy WEPP source and
technical documentation informed the research; attribution is retained in
[NOTICE](NOTICE) and the source files.

## Status at closure

Release-domain qualification was **not completed**. Passing component tests and
bounded workflow results remain useful research evidence, but do not establish
openWEPP as a qualified production replacement for WEPP.

The final work package was closed by the owner's archive decision, with its
remaining acceptance criteria unmet. No native-default activation occurred.
See the [closure record](docs/work-packages/20261223-native-release-domain-qualification-001/package.md#archive-closure)
for tested source identities, results, unresolved defects, and retained evidence.
Some execution artifacts and binaries are retained locally; the closure record
distinguishes those from published material.

## Exploring the archive

- [Historical research overview](RESEARCH.md) — original motivation and design discussion.
- [Documentation index](docs/README.md) — architecture, interfaces, and scientific specifications.
- [Work-package records](docs/work-packages/README.md) — investigations and their dispositions.
- [Historical roadmap](docs/ROADMAP.md) — prior goals, not active commitments.
- [Development environment](tools/dev/README.md) — pinned tooling for historical reproduction.

Historical build and run instructions remain available for investigation. Use the
recorded source, inputs, environment, and acceptance limits for the experiment
being reproduced; an archived result is not a claim about another configuration.

## Continuing development

For the successor project, see
**[wepp-in-the-woods/wepp-forest-rs](https://github.com/wepp-in-the-woods/wepp-forest-rs)**.
Its own documentation defines its scope and validation status.

## License

Apache-2.0. See [LICENSE](LICENSE), [NOTICE](NOTICE), and the
[licensing decision](docs/decisions/0015-relicense-to-apache-2.md).
