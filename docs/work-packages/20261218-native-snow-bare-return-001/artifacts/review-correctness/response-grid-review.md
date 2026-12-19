# Independent unresolved-response grid review

Reviewer: `/root/correctness`, independent of the source author and the
`/root/thin_snow_direction` adviser. Scope: the proposed single replacement
V3 response layout and the bounded numerical authority needed before code or
asset activation. This is not a review of the unfinished controller or final
production diff.

**Static:** inspected current SC-NATIVEGROUND-001 revisions 22, 41--45, the
existing response protocol, current raw-optics preparation/refinement code,
the failed 33-node V3 candidate sources, prepared 65-node square-root capture
and solar scripts, dense-77 capture protocol, and the principal's retained
adviser transcription. **Ran:** read-only source/diff inspection and
`git diff --check` for the current contract — PASS. No capture, Rust test,
comparator, or heavy workflow was run. The adviser metrics are reported
directional evidence only because no raw invocation/output was retained.

## Findings

1. **High — a single `65x17` versus `33x9` tensor comparison is not a
   sufficient refinement predicate.** Mass- and temperature-axis errors can
   have opposite signs and cancel in the combined fine/coarse difference. The
   reported temperature-only `<=5.49e-12 W m^-2` observation does not cure
   this because it lacks auditable raw evidence and covers only the reported
   forcing. Canonical authority must require, for every separate receiver
   component over the frozen forcing envelope:

   - `65x17` versus nested `33x17` to isolate mass refinement;
   - `65x17` versus nested `65x9` to isolate temperature refinement; and
   - the nested `33x9` comparison as an additional combined diagnostic.

   Each applicable fine/coarse power discrepancy must independently satisfy
   `1e-4 W m^-2` on tile area at `f=0.1`; snow and covered-floor change may not
   cancel, and direct/diffuse VIS/NIR groups may not cancel. Since covered
   response is affine in `f`, the checked `f=0.1` bound covers `0<f<=0.1` only
   when the bare term is retained exactly and excluded from the interpolation
   error. Preserve the existing angular `1e-6 W m^-2`, face-absorption
   `1e-8 W m^-2`, spectral `1e-6/1800 W m^-2`, passivity, outside-band and
   receiver-closure predicates separately.

2. **High — the new candidate needs a prospectively frozen replacement
   protocol, not a rewrite of the old frozen protocol.** The current
   `artifacts/unresolved-common-node-response-protocol.md:3-12` was frozen for
   the failed 33-node linear-mass candidate. Preserve it and that candidate's
   exact layout/digest/failure as quarantined historical evidence. Before
   measuring the fresh 65-node result, freeze a separately identified protocol
   containing the exact node/coordinate/tensor definitions, scripts and source
   hashes, order-16/order-32 pairing, componentwise predicates, actual forcing
   inventory, dense-77 reuse identity, and pass/fail aggregation. The already
   active dense-77 transport may be reused only byte-identically and must remain
   excluded from fitting and candidate generation. No failed 33-node response,
   interpolated old response, or coarse tensor may become a runtime fallback.

3. **Medium — the authority must make the coordinate, support and tensor
   layout exact.** Define dimensionless
   `mu=m/(1 kg m^-2)` and `eta=2*sqrt(mu)-1`, then the 65 mass nodes as
   `eta_j=cos(j*pi/64)` and `mu_j=((eta_j+1)/2)^2` in a stated storage order.
   Define the 17 temperature extrema on `[265,320] K` and their nested nine
   nodes. Runtime evaluation is in `eta`, not linear `m`; it retains all mass
   degrees `0..64` and temperature degrees `0..16`, with no coefficient
   truncation, extrapolation, clamp or precision retry. `m=0` is an exact bare
   branch and `m=1 kg m^-2` is the one-sided finite-slab endpoint; positive-time
   common-node evaluation is limited to `0<m<=1 kg m^-2` and the admitted
   temperature interval. A state below 265 K or outside either support fails
   typed before evaluation. This support restriction must be explicit because
   the revision-19 caloric inverse itself has a broader cold domain.

4. **Medium — distinguish the raw asset from prepared thermal and solar
   tensors.** The raw thermal asset contains fresh transport primitives/factors
   at 65 mass nodes and both angular levels; temperature is introduced only by
   actual-forcing preparation. The same square-root mass grid must govern the
   independently generated solar mass responses, but solar has no temperature
   axis. Qualify thermal snow and floor-change powers separately across every
   actual downward-LW value and the full admitted temperature nodes. Qualify
   solar snow absorption and litter change-from-bare separately for each
   direction/band and actual allocated group/cosine, plus reflected/passive
   closure. The frozen dense-77 direct transport is evaluated at its physical
   masses by transforming each to `eta`; report the genuinely off-grid subset
   separately from coincident endpoints/nodes. It is an independent check, not
   a source of fitted values.

5. **Medium — candidate identity must prevent silent reuse of the failed V3
   layout.** If the unpublished name `OPENWEPP_COLD_RAW_BASIS_V3` is retained,
   its sole admissible layout must become the 65-node/order-32 candidate with a
   new exact length, digest and source/factor/primitive manifests. The rejected
   33-node digest and its generated binary must be explicitly denied. V1/V2
   lengths, bytes, normalization, support selection and results remain frozen.
   The nested 33/9 objects are qualification-only and cannot be embedded as an
   alternate response or selected after a V3 failure.

## Scientific assessment

The square-root coordinate is physically and numerically well motivated. The
finite-slab response changes most rapidly near zero covered mass, the reported
linear-mass error peaks near `0.02 kg m^-2`, and revision 22 supplies an
existing square-root-mass interpolation precedent. A 65-node Lobatto grid in
`eta` nests the 33-node grid exactly, retains both physical endpoints, and
adds resolution where the failed linear-mass layout is weakest. Keeping all
coefficients removes coefficient-tail truncation as an error source. Fresh
transport at the 65 nodes and an untouched independently solved dense set also
avoid circularly manufacturing nominal evidence from the failed asset.

The reported 33-versus-17 differences (`0.00686917` snow and `0.00740481`
floor W m^-2 at the stated case) establish that the old layout violates the
unchanged `1e-4 W m^-2` criterion; they do not establish that 65 nodes pass.
The prepared `Domain("thermal refinement")` is therefore the correct current
typed posture. The new grid is a candidate to test, not a tolerance waiver.

## Residual risk and required evidence

Before asset admission, retain paired fresh order-16/order-32 65-node raw
captures, source/version manifests, all-node readback, the three tensor
refinement comparisons above, continuous/dense coefficient and sign/passivity
checks required by the adopted protocol, raw-to-prepared reconstruction, and
fine-versus-frozen-dense-77 comparisons. Exercise exact `m=0`, one-sided
`m=1`, next-representable exterior values, temperature endpoints/exteriors,
every actual forcing, solar group/direction, digest/layout corruption and
failed-asset rejection. None of the active captures or reported adviser
numbers is reviewer-executed evidence.

## Verdict

**APPROVE the 65-node square-root-mass layout as the single bounded V3
replacement direction, subject to findings 1--5 being printed in canonical
authority and a new protocol before fresh response measurement.** This
approves a numerical method to qualify; it does not approve the asset,
implementation, event/trajectory, V4/restart, publication, production path or
package. The current typed failure and `NON_PROMOTABLE` posture remain binding
until the new candidate passes all frozen predicates and later independent
review.
