# Independent reproduction comparator v1

Compare a qualified and a fresh `reproduce-watershed.py` destination.  Require
both event and control arms, nonempty daily scientific file sets and byte equality,
HBP equality after only `created_utc` and fields mechanically derived from it are
masked, public Parquet schema/rows/null equality including all loss tables, and
manifest binary/source/input/output digest joins.  It requires equal source and
copied input inventories on both sides (the newer bundle may intentionally copy
31 immutable inputs after explicitly excluding six seeded produced files; the
retained cut08 form has all 37). Require both signed event-minus-control reports
to pass. The comparator deliberately proves no solver replay,
fault/recovery semantics, source qualification, or package acceptance.
