# Deferred independent native-HBP oracle and mutation protocol

Evidence class: **Static protocol only**. No native HBP writer, parser, bytes,
or consumer implementation is available. This document defines the evidence
needed after implementation; it does not define, relax, or supplement science
acceptance.

## Entry criteria

Do not implement or run this oracle until all of the following are frozen in
canonical authority (not advisory):

1. the complete atomic `Binding` and `DayIdentity` schemas;
2. management pointer grammar, fixed pointer, selected value type, and exact
   UTF-8 digest bytes;
3. an independent receiver-profile runfile key/resolver and exact-byte binding;
4. native guard/error/consumer mapping, including the typed disabled-groundwater
   history surface.

The emitted evidence set must contain the HBP bytes; exact descriptor,
supplied-V4, runfile, and receiver-profile bytes; creation receipt and producer
binary digest; composite custody record; native-pair and erosion-day JSON bytes;
and immutable minor-0/1 fixtures.

## Oracle shape (post-freeze)

Implement a QA-only decoder under `artifacts/qa/` using independent byte
cursor/CRC/SHA-256/JSON code, never production parser helpers. It shall:

1. Parse header, CRC, `(1,2,1)` discriminator, descriptor/context hashes,
   retry-stable creation receipt, and all fixed header strings.
2. Strictly decode canonical context (duplicate-key rejection) and reproduce
   its exact canonical UTF-8 bytes before hashing. Resolve each source only by
   its authoritative resolver; verify descriptor, V4, runfile, receiver, and
   management-pointer custody externally.
3. Verify ordered lanes `0,1`, lower terminal receiver, positive geometry,
   complete ordered ExpectedDay pairs, no missing/duplicate/reordered payload.
4. Decode each uniform native payload independently; check exact common-header
   identity, raw JSON SHA-256s, terminal WB14+TopSaturation surface, separate
   terminal lateral, ordered 24-hour sums, peak, duration, and actual source
   day identity against retained native-day evidence.
5. Check scalar sediment `sum(S_h)=chain(D-P)` under the named authority;
   conditionally check positive-volume concentration/fraction class closure;
   on zero local surface require positive-zero concentrations while retaining
   S/D/P/fractions. Do not infer lost sediment from concentration.
6. Decode IDs 1000..1007, labels, unit tags, representation/rank/dimensions,
   ascending order, all values, upper/lower and top-to-bottom flattening, and
   exact positive-zero `ifrost`; compare snapshots to independent native-pair
   / erosion custody.
7. Require a typed disabled-groundwater state and absence of generated
   reservoir operands; exercise the actual watershed consumer, not merely the
   parser.

## Mutation campaign (one defect per file)

Run each mutation through the real parser and consumer, and assert the
authority-assigned typed error/gate. Recompute enclosing CRCs only when the
test targets a semantic rather than checksum gate.

- profile/header minor/payload minor mismatch; legacy 0/1 fixture readback;
- context field order, duplicate/unknown/missing key, Unicode/escape/number
  canonicalization, header/context digest, and creation-receipt mismatch;
- management pointer/value/digest and independent receiver-profile binding;
- lane ordinal/terminal lane, ExpectedDay pair date/interval/lane identity,
  deleted/duplicated/reordered day or hour;
- native-pair and erosion digest, terminal surface/lateral alias, deep-loss or
  groundwater alias;
- every hourly vector count/order/nonfinite/negative value, sum, peak,
  duration, scalar sediment closure, positive-volume class closure, zero-carrier
  and dry `D=P>0` conditions;
- each registry ID/label/unit/representation/rank/dimension/value, negative
  zero `ifrost`, padding layer, and snapshot mismatch;
- disabled-groundwater consumer branch, attempted legacy latest-only access,
  and incomplete-history refusal.

## Existing-evidence boundary

The bridge-stable scalar audit may be reused for native-pair water and scalar
sediment operands only. It cannot be upgraded to the HBP oracle without HBP
bytes and the unresolved class-input custody remains unresolved. No existing
predicate changes are needed: add the future decoder and its mutation fixtures
alongside the present scalar audit rather than changing historical r12 or
water/heat reconstruction acceptance.
