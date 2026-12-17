# B authority — primary correctness fix verification r8

**Static review only.** Verified only the three accepted r7 input-wire fixes in
the frozen NativeParam16 source and reused the accepted r5 physics/r6
consolidation. I inspected the supplied NativeParam exposure, unit, A0 and diff
logs; I did not run builds, Rust tests, a trajectory, or a numerical calculation.
Those logs report PASS, including A0 admission with `contracts=48` and
`science_surfaces=0`.

## Findings

No finding remains in this bounded r8 correction scope.

## Fix verification

- Neither supplied-native pointer now preserves the existing legacy/default
  selector unchanged. Exactly one pointer is required only after supplied-native
  selection; both pointers fail before construction/mutation. The required
  neither/both/crossover regressions are named.
- RunV2 complete all-days preflight now requires `n==10` consistently across
  parameters, seed, hydraulics, request/state projections and cold ledgers before
  owner installation. RunV1 explicitly retains its adopted `n>=1` grammar, and
  V2 `n=9/11` negatives are required.
- RunV1/DayV1 publishes SinkV1 only. Every committed DayV2, including a bare-only
  day, publishes exactly one SinkV2 with equal run/day identity, support digest,
  ordered 48 clock IDs and endpoint-receipt identities. Downgrade/cross-version
  publication is prohibited and publication failure rolls back the complete
  source/day/final-owner/cursor/output transaction.

The reviewed r6 consolidation remains intact: the three draft contracts and
their index rows remain at baseline, NativeGround36 solely contains the bounded
cold-control authority, and unrelated transition/full-B/default HOLDs remain.
Accepted raw support, physical ownership, chronology, bilateral exchange,
balances, uncancelled scales and prospective numerical qualification obligations
are unchanged.

## Residual risk and evidence limits

No Rust intake/solver/output implementation, Taylor-64 numerical qualification,
trajectory, restart, performance, actual-May, transition/full-B, or default
evidence was reviewed here.

## Disposition

**Bounded authority PASS.** The reviewed authority is closed for publication and
contract-derived RED/implementation work under its existing gates. This does not
qualify implementation, full B, or default adoption.
