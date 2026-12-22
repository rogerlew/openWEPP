# Bridge-stable-01 custody/readback review

Evidence class: **Ran records inspected; QA scalar audit rerun**.

## Confirmed

- `source.json` SHA-256 is `cf8b19869db6b538aea51c76289ad42120cb6536e3690da6b7e487481a8cfd2a`,
  exactly the `build-record.json.source_record_sha256`; the frozen patch SHA-256
  is `5dd07a6558fcb12ff7274d25a8a79bd4ba51e0f8d2ea4f60e7952db6d19f8e15`.
- Build record reports exit 0, source unchanged, and the entry executable
  SHA-256 `68f6d69375b48f2fc66baef1070d4d9d8a94e58a1853f37116fc875fa3903e16`.
- Execution record reports exit 0 in 6.257741769 s. It binds that same binary
  and build-record hash, and verifies each copied/source input plus executable
  unchanged before and after execution.
- Manifest/readback paths use the canonical `native-days/<run-id>/...` layout;
  its two pair checksums match retained execution inputs. The retained v3
  water/heat public-operand reconstruction is strict PASS with whole-run
  closure true.
- QA reran the independent scalar bridge audit against this exact retained
  candidate. It passed 16 active water dimensional checks, scalar per-hour
  width-scaled sediment handoff/D-P closure, and zero refused quanta. Output:
  `bridge-stable-01-scalar-sediment-audit.json`.

## Limits

- The source-after receipt states `source_unchanged:true` and patch digest; it
  is intentionally not a byte-for-byte copy of `source.json`.
- The scalar audit does not prove lower received per-hour class fractions or
  coefficient seeds, because those operands are not emitted in the retained
  erosion JSON. This remains an evidence gap, not a failed scalar closure.
- This custody/readback review and the water/heat/scalar audits are bridge
  diagnostics only. They are not HBP, receiver, or watershed acceptance.
