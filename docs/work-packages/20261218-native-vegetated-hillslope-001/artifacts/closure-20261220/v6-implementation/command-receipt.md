# V6 implementation command receipt

Source: `823d7442ced6ee59328038b9a86593a600109a6f` plus active uncommitted candidate.
CWD: `/workdir/openWEPP-ecohydrology-reset`.

`CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery TMPDIR=/workdir/tmp-c1 tools/dev/develop tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator v6_bare_physical_view`

Exit: 0. Nextest run `2b60cbce-68d8-4ca4-8893-19ceecfb1c23`: 2 passed, 982 skipped.

`CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery TMPDIR=/workdir/tmp-c1 tools/dev/develop tools/dev/heavy cargo clippy -p openwepp-hillslope-orchestrator -p openwepp-hillslope-output --all-targets -- -D warnings`

Exit: 0. Exact raw outputs are `corrected-helper-nextest.log` and
`corrected-helper-clippy.log` in this directory. The Nix banner's outer target
is not the command's explicit inner `CARGO_TARGET_DIR`.
