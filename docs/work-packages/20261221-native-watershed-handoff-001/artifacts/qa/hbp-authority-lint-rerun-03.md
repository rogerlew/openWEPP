# HBP authority lint rerun 03

Evidence class: **Ran static lints**. SC hash `fc0e3aff…` and spec hash
`f497a877…` were identical before and after both commands; see the paired
SHA-256 files and raw logs.

## Findings

1. **HIGH — binding exposure strict lint failed (exit 1).** The added row that
   displays `Binding` / `DayIdentity` contains an unescaped table pipe. The
   checker therefore reports a malformed row and no valid index rows.
2. **HIGH — unit-compliance lint failed (exit 1).** The added sections exist,
   but their table headers do not meet the canonical linter schema: Variables
   and Units needs `Symbol` and `Units`; Symbol Alias Map needs `Canonical
   symbol`, `Boundary/API name`, `Scope`, and `Units check`.

These are authority/documentation gate failures only. No runtime, HBP-byte, or
scientific acceptance claim follows from this run. The sole writer received the
same concrete diagnostics.
