# NP18 dry-receipt witness authority — secondary QA r1

**Static review only.** Reviewed the NP18/index diff against the PC4 receiver
paragraph and `openwepp-meteorology` precipitation-caloric producer. No source
edit, fixture update, build, or numerical execution was performed.

## Findings

No blocking finding in the NP18 draft scope.

- The closed witness exactly carries the producer `ConvergenceMetadata` fields
  and units. Its endpoint branch matches `solve_canonical_bisector`: two
  evaluations, zero midpoints, zero accepted residual, and initial dry-bracket
  half-width `(273.15-250)/2`. Its midpoint branch matches the bounded solver's
  `1..=40` midpoint count, `2 + midpoint_evaluations`, and the two joint
  acceptance limits.
- Positive receipts require finite dry-domain temperature and a witness; zero
  mass requires zero enthalpy and null temperature/witness, matching the sealed
  `ZeroMassPrecipitationCaloricReceipt` that owns neither field. This prevents
  invented endpoint material or diagnostics.
- The draft correctly makes receiver validation structural/custodial only: it
  neither regenerates H nor calls `produce`, and rejects missing/unknown,
  count/branch, nonfinite, boolean, and overflow forms before mutation. The
  required vectors cover the meaningful wire negatives and preserve the existing
  binding/provenance/right-endpoint checks.
- Contract version, pending-dual-review BEI state, change log, and science-index
  note are consistent; none claims a solver, physical-input, runtime, or default
  promotion.

## Non-blocking evidence follow-up

The planned offline extraction must preserve the original external producer
witness values as sealed input evidence, including endpoint versus midpoint
branch, rather than filling fixture metadata from a recreated solve. This is
already the draft's stated no-inference requirement.

## Verdict

**Bounded prospective-authority QA PASS.** Implementation, numerical/full-B,
fixture recovery, and default qualification remain HOLD.

## Same-review correction verification

**Static review.** The two original authority defects are resolved in the NP18
text: it carries `Ta`/`e_a`, validates the exact fixed-bracket dyadic witness
path (including earliest-stop, count/width/residual consistency and stagnation),
and specifies a present zero receipt as a custody-only sink envelope distinct
from null/no receipt. This is bounded witness validation, not a replacement
root search or H regeneration.

### HIGH — offline witness evidence is regenerated and unbound, not extracted

`native_b_receipt_witness_export.rs:30-41` invokes the current `produce` to
create the reported convergence metadata. It proves that current producer code
reproduces the frozen P/H/T bits for the supplied control, but it does not
recover an originally retained `ConvergenceMetadata` witness. Further, the
output JSON and `native-b-witness-export-r1.log` record neither the input-file
SHA-256 nor the meteorology producer source/revision identity (the log contains
only Nix-shell banner text). Therefore the 20 generated witness records are not
currently attributable immutable input evidence and should not be described as
“actual/original recovered witnesses” or copied into a sealed fixture.

Require one of the following before fixture use: retain the original witness
payload; or label this as a deterministic replay and bind the exact input bytes,
producer source identity, command, and output SHA-256, with the authority
explicitly allowing that replay-based preparation. Preserve the existing
bit-equality assertions and never perform this replay in runtime admission.

**Verdict for correction scope: HOLD on witness-evidence provenance only.**
The NP18 wire semantics pass; this finding does not reopen the zero/witness
authority fixes, nor does it accept implementation, trajectory, or default use.

## Same-review authority correction: NP18 / PC5

**Static review.** The positive-H consistency check is now explicit and bounded:
it uses the producer's exact `2106.0*(T-273.15)` then `P*sensible` operation
order only to compare bits, discards that comparison value, and preserves the
original supplied H through sealing and transfer. PC5 states the same narrow
exception, assigns it to canonical meteorology operations, and excludes a
duplicate runner implementation, substitute receipt, atmospheric debit, or
second root solver. The zero-envelope versus null custody distinction remains
complete and the index/BEI remain pending dual review.

**Authority correction verdict: PASS.** The separate replay-evidence provenance
HOLD above remains open until its promised custody artifact is reviewed.

## Same-review replay-custody verification r2

**Static inspection of author-run evidence; no independent execution.**
`native-b-witness-replay-custody-r2.json` binds the exact input SHA
`aa85c2...16dff`, unchanged producer source SHA `cd2f91...a981`, exporter source,
locked Cargo/Nix inputs, linked rlibs, concrete command, binary, output SHA
`ba13c6...46cc2`, log and successful exit. Local hash checks match the recorded
input, producer, lock, Nix-lock, exporter, and output values. The retained
output has 20 receipt records, all `physical_operands_bit_identical:true`, and
is explicitly labeled `DETERMINISTIC_PRODUCER_REPLAY_NOT_ORIGINAL_WITNESS_OR_TRAJECTORY`.

**Replay-evidence verdict: PASS.** This closes the provenance HOLD: it is a
reproducible deterministic preparation replay, not a claim of archived original
metadata or a trajectory. The retained original r1 export/log remain historical
first evidence and are not treated as the current custody chain.
