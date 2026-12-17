# Rejected r1 stale forcing provenance

The retained input SHA-256 `a5fae6dcafb2dd49c629a908a65ec2b256204b6675b5cdb4aec4871f68f88dba`
carried a stale repeated-hour forcing-source description. It is retained with
its self-check in `rejected-r1-stale-forcing-source-SHA256SUMS` and is not an
admissible NP20 draft input. The correction changes only day/request provenance
metadata and custody checks: all numerical weather, state, hydraulic, dry-point,
T/H, and witness values are unchanged. The corrected candidate remains DRAFT
pending independent review; no trajectory was run.
