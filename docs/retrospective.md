# Retrospective: three approaches to modernizing WEPP

> Draft for owner review, December 24, 2026. The owner account below is drafted
> from the project discussion; the agent assessment is identified separately.

## Owner account

### Kernelizing the Fortran

The first attempt pursued a kernelized modernization of the existing Fortran.
It demonstrated that agents could refactor individual routines and improve their
structure. However, successful local refactoring did not resolve underlying
defects in the coupled model. The surrounding shared state and process
interactions remained difficult to understand and verify. That approach was
eventually abandoned.

A central motivation was the determination not to leave known defects unresolved.
Maintaining legacy wepp-forest had made me increasingly concerned that patching
around defects was becoming routine. When a defect was visible, carrying it into
a modernized implementation felt irresponsible. Kernelization, and later
openWEPP, were attempts to address those problems at their foundations.

### Reconstructing the model in openWEPP

openWEPP pursued a more explicit reconstruction: typed state, clear process
boundaries, scientific contracts, and conservation checks. The concept seemed
sound and worked well at small scale. As the coupled system grew, maintaining
agreement among implementation, specifications, evidence, and governance became
increasingly difficult.

I take responsibility for making the governance overly strict. The controls
addressed real risks, but their cumulative burden became unmanageable. Recording
and reconciling inconsistencies in specifications became a substantial part of
the work. Each correction could expose another uncertainty, expanding the work
required to establish correctness across the coupled model.

Legacy WEPP's COMMON-block complexity was a central obstacle across both
attempts. In our experience, frontier agents available during 2026 could refactor
substantial amounts of code but could not reliably identify many underlying
defects through inspection and specification work alone. Agent capabilities also
improved substantially between spring and the end of 2026. These attempts took
place against a changing technological baseline; their outcomes should be read
in that context.

### Parity twinning and defect correction

The approach that ultimately made
[wepp-forest-rs](https://github.com/wepp-in-the-woods/wepp-forest-rs) viable was
parity twinning followed by defect correction. Establishing matched behavior
provided a concrete baseline for migration and divergence analysis. An intentional
correction could then be evaluated separately from an accidental translation
error.

This did not remove the responsibility to address known defects. Parity does not
establish that inherited behavior is scientifically correct, and it should not
become an excuse to leave a known problem in place. It provides a more tractable
way to identify what changed and evaluate a correction. The aim remained to fix
the model, with a more reliable basis for distinguishing migration errors from
inherited defects.

I estimate that this effort consumed approximately **50 billion tokens**. This is
an owner estimate, not an audited usage total. The investment produced useful
research, tooling, and understanding, but it does not justify continuing an
approach that has become unmanageable.

*Draft note: clarify whether the token estimate covers all three approaches or
openWEPP alone before publication.*

## What the work contributed

The abandoned implementations were only part of the outcome. Across these
efforts, we developed core development and testing methodologies that informed
wepp-forest-rs. Work on comparison tooling, reproducible experiments,
conservation checks, and defect investigation provided a practical foundation
for the successor. Some governance became excessive, but many of the underlying
engineering practices proved useful.

We also thought through modernization of WEPP's inputs and outputs: how to
represent model inputs explicitly, define interfaces, preserve provenance, and
expose results with clearer meanings and validation boundaries. That design work
remains valuable independently of which implementation carries the physics.

Another substantial contribution was the accumulated corpus of scientific
literature, provenance mappings, test fixtures, and experimental cases. These
resources made assumptions easier to inspect and gave later work concrete
examples against which to investigate behavior. Failed experiments also helped
identify difficult boundaries and approaches that should not be repeated without
new evidence.

Much of this work accelerated wepp-forest-rs. The successor benefited from
knowledge and infrastructure developed through the earlier attempts; it did not
begin from the same starting point. Archiving openWEPP ends its development
commitment while preserving those contributions.

## Agent assessment

The desire to resolve known defects was a legitimate scientific and maintenance
concern. The difficulty was turning that responsibility into a process that could
make bounded, verifiable progress. Cleaner routines and more explicit contracts
helped expose problems, but neither automatically supplied enough evidence to
resolve their interactions.

The late-stage openWEPP qualification record illustrates the gap: component
regressions passed while an ordinary end-to-end case remained blocked. Further
work required resolving coupled questions about numerical boundaries, ownership,
conservation, publication, and restart. The growing body of specifications and
evidence did not by itself produce a qualified usable engine.

The execution process also contributed to the burden. Validation, review, storage,
and evidence management consumed substantial effort. Agents could satisfy local
checks while making too little progress toward the overall delivery objective.
Responsibility for that outcome should not be assigned entirely to the owner's
governance choices or entirely to limitations in the legacy code.

My assessment is that parity twinning made defect correction more observable.
It preserved a baseline against which intentional changes could be isolated,
without requiring legacy behavior to be treated as scientific truth. The lesson
is to retain both responsibilities: account for inherited defects explicitly,
and make corrections against evidence that distinguishes them from translation
mistakes.

The decision to stop also reflects engineering judgment: the research had helped
establish a more viable path, and development effort could follow it. That does
not make every expenditure necessary or every earlier choice successful. It does
mean the value of the project extends beyond whether openWEPP itself became the
production engine. Its reusable methods, interface designs, literature, and
fixtures are concrete contributions to the successor.

## What the archive means

openWEPP served its research purpose and is retained as an archive. Its contracts,
provenance investigations, experiments, and unresolved findings remain available
to inform future work. They are evidence with stated limits, not a continuing
development commitment or proof of production readiness.

Release-domain qualification was not completed; the
[final package record](work-packages/20261223-native-release-domain-qualification-001/package.md#archive-closure)
preserves that disposition. Active development continues in
[wepp-forest-rs](https://github.com/wepp-in-the-woods/wepp-forest-rs), whose own
documentation defines its scope and validation status.
