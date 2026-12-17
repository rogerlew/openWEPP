# B authority — primary correctness verification r7

**Static review only.** Reused the accepted r5 physical/scientific review and
inspected the frozen r6 authority consolidation plus r7 ordinary input-wire
addition against `bdb97a2ff`. I inspected the supplied exposure, unit, diff and
A0 logs; I did not run builds, Rust tests, a trajectory, or a numerical optical
calculation. The logs report the four r6 and NativeParam r7 exposure/unit checks,
diff checks, and A0 admission PASS (`contracts=48`, `science_surfaces=0`).

## Findings

### High — V2 does not close the required ten-layer admission domain before owner installation

`SC-NATIVEPARAM-001.md:390-404` says RunV2 reuses the V1 initial grammar and
then describes it as “the same bare warm ten-layer seed as V1.” V1 is not a
ten-layer schema: revision 15 explicitly admits `n>=1`. NativeGround revision 36
admits this cold control for exactly ten layers and rejects every other count.
Without a RunV2 `n==10` preflight requirement, a non-ten-layer V2 packet can pass
the closed wire/static join and install the owner before later cold preparation
discovers unsupported physics.

Required correction: require `n==10` across RunV2 native parameters, seed,
hydraulics, every request/state projection and cold ledger during complete
all-days preflight before owner installation. Preserve V1's existing `n>=1`
grammar. Add V2 `n=9/11` negatives proving no owner/output mutation.

### High — the new pointer rule accidentally makes a supplied-native pointer mandatory for legacy/default ordinary runs

Revision 15 states that an ordinary run may carry one
`supplied_native_ground_v1` pointer and otherwise retains its existing
legacy/default selection. Revision 16 at lines 406-414 instead says an ordinary
TOML run has “exactly one” of the V1 or V2 pointers. Literally, the neither-
pointer case now fails, broadening this authority into the unrelated existing
ordinary selector.

Required correction: state that a **supplied-native selection** contains exactly
one V1 or V2 pointer and rejects both; neither pointer preserves the pre-existing
legacy/default selection unchanged. Require a neither-pointer regression plus
both-pointer and cross-version negatives.

### High — RunV2 is not explicitly joined to NativeDailySinkV2

The new section never names `NativeDailySinkV2`. Saying the V2 pointer “mirrors
V1's ... output transaction” leaves open whether a DayV2 emits V1 until snow is
present, conditionally upgrades, or publishes V2. It also omits the required
input/output equality for the raw-basis digest and the 48 cold-clock/endpoint
receipt identities. That is precisely the seam this wire amendment is intended
to close before Rust can invent behavior.

Required correction: bind RunV1/DayV1 to SinkV1 only and every committed DayV2
to exactly one SinkV2, regardless of snow presence, with equal run/day identity,
raw-basis digest, ordered clock IDs and endpoint receipt identities. Reject
cross-version/downgrade publication and preserve atomic owner/cursor/output
rollback.

## Verified consolidation and unchanged authority

- `SC-LANDSURFACEENERGY-001`, `SC-SNOWENERGY-001`, and
  `SC-SNOWFREEZE-001` are byte-exact to `bdb97a2ff`; their index rows are restored
  to the baseline draft descriptions. No whole draft contract was promoted and
  A0 was not weakened.
- NativeGround36 contains the reviewed bounded owner, inventory, bilateral
  exchange, covered/exposed fraction, cold domain, cadence, closures, typed
  INV-038/039 posture and qualification vectors. No dependency on the reverted
  amendment IDs/errors remains; unrelated transition, terminal, full-B and
  default HOLDs remain explicit.
- NativeParam's new RunV2/DayV2/ColdSnowDay objects are otherwise closed and
  versioned, preserve RunV1 bytes/schema, bind the engine-owned support, require
  a chronological 48-clock day, separate static admission from evolved-state
  projection, and require failure before owner/output mutation.
- The accepted r5 physical support, raw provenance, endpoint chronology, V2
  output balances, uncancelled scales and numerical qualification obligations
  are unchanged.

## Residual risk and evidence limits

This review establishes neither the prospective Taylor-64 numerical realization
nor any Rust intake, solver, serialization, trajectory, restart, performance,
actual-May, transition/full-B, or default behavior. Those gates remain open.

## Disposition

**HOLD for the three bounded wire corrections above.** The r6 consolidation is
authority-sound and the r7 bridge is directionally correct, but its layer,
selector and input-to-output version joins must be explicit before contract-
derived Rust implementation.
