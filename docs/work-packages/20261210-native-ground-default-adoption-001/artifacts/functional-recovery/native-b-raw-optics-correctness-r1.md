Reviewer: native_recovery_correctness. Original final response below.

Static review complete; no tests or builds run by this reviewer.

Verdict: HOLD on the frozen raw-thermal increment.

Findings:

1. HIGH — The 33 stored mass nodes are skipped and never used. Projection regenerates cosine nodes and uses a DCT-like transform instead of the required exact stored-node Chebyshev/Vandermonde operator.

2. HIGH — Angular refinement checks only channel `a`; it omits `b`, `c`, and `a_integral`, allowing materially incorrect channel data to pass preparation.

3. HIGH — Fine/coarse transforms omit upper-endpoint normalization, and boundary projections lack the required dense refinement guard. The resulting refinement comparison is not canonical.

4. MEDIUM — Domain-negative evidence is incomplete. In particular, `ColdThermalForcing::new` can accept a finite sky temperature whose derived `σT⁴` is infinite. Missing cases include bounds/nonfinite inputs, zero sky, overflow, and exact large-longwave retention.

Verified correct within scope: asset length/SHA, array dimensions/order, signed snow/litter equations, prepared evaluation signs, exact `from_longwave` retention, cold bounds, strict `Ts != Tf`, and narrow exports/dependency changes.

Residual limits: supplied evidence reports six focused passes and one omission-negative pass, but I did not execute them. Wavelength passivity, oracle, trajectory integration, performance, full-B, and default adoption remain outside this review.

Reviewed hashes:

- `raw_optics.rs`: `36dba87f208447efa37e13c4c396fc9eb096867fd7884237270a1515fbc45160`
- raw asset: `183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7`
- contract test: `34e0257b5711498ff09fcf7faa5ba2a3f08864a62b167399c2f54cfea52ae696`
- `resolved.rs`: `bc4afb3eb9bfe0b8e72242c3f61ef5fb599c76586302071a489bc8caa85d1393`
- `native_ground.rs`: `96796e889eef5976948f3ffac34ea19286bbb7402ca5ba8eed84f1de5a5b7e66`
- `lib.rs`: `60c438835308e6f090e3a2c160d4d64d058e22044d09e98b79fb7743dabdf83f`
- `Cargo.toml`: `3f66ca6bf684aaa93a64c7b5c9f5be07cc8bef8c183917b5f1878c01f467d958`
- `Cargo.lock`: `f53cb1898ffe7e19e31cace6b2d92b6dbbd7374f9d1049625e11882e48f82d28`

For V2 daily closure, authority supports using day-initial/day-final snow endpoints once plus all 48 clocks’ uncancelled operands—not summing 48 per-clock endpoint scales. A prospective clarifying sentence is advisable before producer measurement.
