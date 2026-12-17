# Generic cold owner — primary lineage continuation R4

Static: narrow same-primary review of the new V2 daily auxiliary-lineage
derivation and successor proof only. I inspected source and the supplied warm
V2 positive log; I did not run Cargo. The owner R3 cross-batch seal HIGH and its
focused tests remain open and are not closed by this review.

Inspected source snapshot SHA-256 values:

- `direct_runtime/00_core_frames.rs` — `4310ddff38f24d11740600335569d16470e7cd79bce14638dd54fc54fcd2f25c`
- `direct_runtime/03_executor.rs` — `9f4f525ec4cb1dea550c42fdb1450695a7ee11a19deb049524ea5c1b9d5982c2`
- `supplied_native_contract.rs` — `7498b6caa2f796770ff99b5c8a450fac6e90d17e6cd227a2b1d244352c46cd00`

The latter two files also contain evolving run-seal work outside this bounded
lineage verdict. `native-b-warm-v2-lineage-r1.log` reports one warm ten-layer V2
day-0 test PASS; this is positive integration evidence, not a cold trajectory or
tamper matrix.

## Findings

No production correctness blocker was found in the bounded lineage change.

### Evidence still required before connected acceptance

The retained warm-positive log does not prove fail-closed auxiliary tamper or
unchanged V1 behavior. The final focused packet should mutate a completed V2
candidate by removing, replacing, duplicating, and request-aliasing one retained
auxiliary ID, and by removing/adding the corresponding owner-consumed ID. Each
must fail `native_daily_inventory.interval_lineage` (or the earlier exact typed
inventory error) without changing the run frame. Include a V1 daily commit with
an empty auxiliary slice to prove its existing 24-request lineage remains exact.
These tests may use crate-private fixtures; no new production mutation API is
needed.

## Static verification

- `DirectNativeDailyInventory::from_receipts` derives the auxiliary vector only
  from the 48 accepted immutable generic clock records, in record order, taking
  exactly each thermal interval and cover proposal ID. It does not trust a
  runner-provided duplicate list.
- A nonempty vector requires exactly 48 records and 96 IDs, rejects zero,
  duplicate thermal/cover IDs, and aliases with all 24 retained hourly request
  IDs before inventory construction. Empty records preserve V1's empty vector.
- The sole production call site passes the actual accepted
  `generic_clock_records`; V1 supplies the naturally empty record vector.
- Day commit passes the retained requests and derived auxiliary vector to
  `has_exact_direct_successor_lineage`. That proof requires the evolved consumed
  set length to equal prior-set length plus the 24 distinct new requests plus
  96 distinct new auxiliaries, requires every prior ID to remain, rejects any
  candidate ID already in prior, and requires every listed ID in the evolved
  set. Given the exact length and uniqueness constraints, an unlisted extra ID
  necessarily displaces a required ID and rejects.
- Generic endpoint event/receipt replay remains in its separate typed owner set;
  it is not incorrectly counted as an interval ID. No material event ID is
  silently added to this ordinary V2 interval lineage.
- The check runs before the lane owner/inventory is committed. Existing frame
  commit rollback therefore remains intact.

## Verdict

**Static PASS for the bounded auxiliary-lineage production mechanism; evidence
OPEN for its negative/V1 matrix.** Do not treat this as closure of owner R3's
cross-batch run seal, phase/bridge evidence, zero/null evidence, actual cold
execution, output acceptance, full B, or default adoption.
