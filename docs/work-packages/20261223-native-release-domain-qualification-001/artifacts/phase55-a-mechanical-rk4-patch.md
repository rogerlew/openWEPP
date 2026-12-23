# Phase55-A mechanical/test patch draft (untracked; not applied)

Static source proof: `Clock::rk4` at resolver `solver.rs:1193` repeats the
time-coordinate four-stage tableau; `rk4_suspension_mass` at 1288 has distinct
mass-coordinate/endpoint behavior and is deliberately untouched. `rk4` calls
`stage` in order `a,b,c,d`, returns first `Break`, returns `None` on each cap,
and weights `1/6,1/3,1/3,1/6`. The patch below factors only those exact actions.

## 1. Prospective contract patch

Apply the current `resolved-litter-phase-v1-protocol.md` Phase55-A insertion
after authority adoption. It authorizes test-only constant-rate chart proof;
it does not authorize production phase admission or serialization.

## 2. Red test patch, first

In the existing `resolved::solver` test module, add a test named
`litter_phase_chart_constant_cooling_uses_shared_rk4_tableau`. Its local
provider writes `rates.seconds=1`, zeroes all ordinary fields, and carries
test-only chart fields `M,H,W,I,melt,freeze`; it returns `Continue(225./256.)`.
Before the provider/chart helper exists, this test does not compile: that is
the recorded red gate. After step 3, it calls the same tableau three times
(full, first half, second half), compares full/fine using the existing RK
weights, and asserts the Phase55-A absolute times `eps/p` and
`(eps+Lf*M)/p`, plateau duration `Lf*M/p`, plus independent H reconstruction.
Reverse, tangent, exact-end and earlier-clock tests use this same helper.

## 3. Production mechanical factoring patch, second

Add private `Rk4Increment: Copy` with `zero()`, `add_scaled(self,other,f64)`
and `elapsed_s(self)->f64`; implement it for `Ledger` as its existing
`default`, `add`, and `seconds`. Replace only `Clock::rk4` body with the call
below and add the private generic method immediately above it. This avoids
smuggling phase state through unrelated production Ledger fields or changing
every existing test Ledger literal. The production provider still returns the
current stage result type, so it cannot broaden errors/boundaries.

```rust
fn rk4_tableau<T, F>(
    start: &T, x: f64, dx: f64, result: &mut T, mut stage: F,
) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error>
where
    T: Rk4Increment,
    F: FnMut(&T, f64, &mut T)
        -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error>,
{
    let mut a = T::zero();
    let cap = match stage(start, x, &mut a)? {
        std::ops::ControlFlow::Continue(cap) => cap,
        std::ops::ControlFlow::Break(boundary) => return Ok(Some(std::ops::ControlFlow::Break(boundary))),
    };
    if a.elapsed_s() * dx > cap { return Ok(None); }
    let mut b = T::zero();
    let cap = match stage(&start.add_scaled(a, dx / 2.), x + dx / 2., &mut b)? {
        std::ops::ControlFlow::Continue(cap) => cap,
        std::ops::ControlFlow::Break(boundary) => return Ok(Some(std::ops::ControlFlow::Break(boundary))),
    };
    if b.elapsed_s() * dx > cap { return Ok(None); }
    let mut c = T::zero();
    let cap = match stage(&start.add_scaled(b, dx / 2.), x + dx / 2., &mut c)? {
        std::ops::ControlFlow::Continue(cap) => cap,
        std::ops::ControlFlow::Break(boundary) => return Ok(Some(std::ops::ControlFlow::Break(boundary))),
    };
    if c.elapsed_s() * dx > cap { return Ok(None); }
    let mut d = T::zero();
    let cap = match stage(&start.add_scaled(c, dx), x + dx, &mut d)? {
        std::ops::ControlFlow::Continue(cap) => cap,
        std::ops::ControlFlow::Break(boundary) => return Ok(Some(std::ops::ControlFlow::Break(boundary))),
    };
    if d.elapsed_s() * dx > cap { return Ok(None); }
    *result = T::zero().add_scaled(a, dx / 6.).add_scaled(b, dx / 3.)
        .add_scaled(c, dx / 3.).add_scaled(d, dx / 6.);
    Ok(Some(std::ops::ControlFlow::Continue(())))
}

fn rk4(/* existing signature */) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error> {
    Self::rk4_tableau(start, x, dx, result, |state, coordinate, rates| {
        self.stage(state, segment, coordinate, rates)
    })
}
```

The test-only provider calls `Clock::rk4_tableau` directly with
`PhaseChartIncrement { elapsed_s, m, h, w, i, melt, freeze }`, implementing
`Rk4Increment`; it is `#[cfg(test)]` and has no Clock production entry.
No `rk4_suspension_mass`, controller acceptance loop, cap, early-return order,
or production stage/guard is changed.
