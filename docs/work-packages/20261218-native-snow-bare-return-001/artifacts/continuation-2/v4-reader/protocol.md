# V4 reader fixed-vector protocol

Frozen before the old-reader overlay measurement.

Input fixture: `../../v4-r3-day-2-golden.json`, admitted parameters reconstructed
from `../../v4-r3-modeled-input-golden.json` by the reader test helper.

The corrected-reader predicate is
`supplied_native_publication::tests::actual_r3_v4_sink_rejects_nested_duplicate_and_accepts_admitted_parameters`:
the real V4 golden is accepted and the identical JSON-derived mutations for
duplicate nested key, missing integral, basis, gross melt, paired drainage,
prefix ledger, paired soil face, soil store, and contact projection are
rejected.  The source overlay predicate uses this same test and inputs.

No tolerance, fixture, parameter, or assertion adjustment is permitted after
the overlay result.
