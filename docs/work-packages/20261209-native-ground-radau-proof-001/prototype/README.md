# Radau proof prototype boundary

This directory is reserved for the isolated `NG-RADAU-EXP-002` prototype after
the parent package records independent contract-gate authorization. It contains
no executable implementation in this author/test-scaffold phase.

The future standalone crate is named `native_ground_radau_proof`; it must not
be added to the workspace and must not depend on production native-ground code.
It owns one physical forward stage, the two-stage residual, canonical
block-banded solve, and augmented estimator only. It must not grow a trajectory
controller, event path, commit path, fallback solver, or runtime entry point.

The intended candidate linear solve is the exact `N=3` block-banded ordering
specified by `SC-NATIVEGROUND-001#NG-RADAU-EXP-002`: one four-coordinate
litter block and three two-coordinate soil blocks, scaled partial pivoting
within named blocks. A dense 10x10 solve is test/reference-only and is neither
a candidate route nor a failure fallback.

Fixed-five-tangent forward-mode dual arithmetic is an allowed analytic-Jacobian
implementation technique without a dependency. Its measured cost must remain
separate from any hand-derived derivative baseline; it cannot by itself decide
the architecture's feasibility.
