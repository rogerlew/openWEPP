//! Isolated, non-production feasibility probe for the admitted C3 leaf primitive.
//!
//! It intentionally evaluates only fixed-temperature FvCB co-limitation and
//! Medlyn *potential* conductance.  It is not a vegetation implementation: it
//! has no radiation, leaf-energy, hydraulic, interception, state, or consumer.
//! Caller values are ASSUMED_FOR_EXECUTION vectors, not site parameters.

use std::time::Instant;

#[derive(Clone, Copy)]
struct Case {
    id: &'static str,
    ci_pa: f64,
    gamma_pa: f64,
    vcmax: f64,
    kc_pa: f64,
    oi_pa: f64,
    ko_pa: f64,
    ipsii: f64,
    jmax: f64,
    tp: f64,
    rd: f64,
    cs_pa: f64,
    patm_pa: f64,
    vpd_kpa: f64,
    g0: f64,
    g1: f64,
}

fn smaller_root(a: f64, b: f64, c: f64) -> f64 {
    // For the admitted positive-domain cases, the cancellation-safe form is
    // algebraically identical to (b - sqrt(b*b - 4*a*c)) / (2*a).
    let discriminant = b.mul_add(b, -4.0 * a * c);
    2.0 * c / (b + discriminant.sqrt())
}

fn colimit(x: f64, y: f64, theta: f64) -> f64 {
    smaller_root(theta, x + y, x * y)
}

fn evaluate(case: Case) -> (f64, f64, f64, f64, f64, f64, f64) {
    let j = smaller_root(0.7, case.ipsii + case.jmax, case.ipsii * case.jmax);
    let ac = case.vcmax * (case.ci_pa - case.gamma_pa)
        / (case.ci_pa + case.kc_pa * (1.0 + case.oi_pa / case.ko_pa));
    let aj = j * (case.ci_pa - case.gamma_pa) / (4.0 * case.ci_pa + 8.0 * case.gamma_pa);
    let ap = 3.0 * case.tp;
    let ag = colimit(colimit(ac, aj, 0.98), ap, 0.95);
    let an = ag - case.rd;
    let gs_potential = if an > 0.0 {
        case.g0 + 1.6 * (1.0 + case.g1 / case.vpd_kpa.sqrt()) * an / (case.cs_pa / case.patm_pa)
    } else {
        case.g0
    };
    (j, ac, aj, ap, ag, an, gs_potential)
}

fn main() {
    let cases = [
        Case { id: "zero_light", ci_pa: 28.0, gamma_pa: 4.0, vcmax: 55.0, kc_pa: 40.0, oi_pa: 20_265.0, ko_pa: 30_000.0, ipsii: 0.0, jmax: 100.0, tp: 8.0, rd: 1.5, cs_pa: 40.0, patm_pa: 101_325.0, vpd_kpa: 1.2, g0: 100.0, g1: 4.0 },
        Case { id: "rubisco_limited", ci_pa: 20.0, gamma_pa: 4.0, vcmax: 25.0, kc_pa: 40.0, oi_pa: 20_265.0, ko_pa: 30_000.0, ipsii: 600.0, jmax: 160.0, tp: 20.0, rd: 1.0, cs_pa: 40.0, patm_pa: 101_325.0, vpd_kpa: 1.0, g0: 100.0, g1: 4.0 },
        Case { id: "electron_limited", ci_pa: 30.0, gamma_pa: 4.0, vcmax: 120.0, kc_pa: 40.0, oi_pa: 20_265.0, ko_pa: 30_000.0, ipsii: 60.0, jmax: 80.0, tp: 30.0, rd: 1.2, cs_pa: 40.0, patm_pa: 101_325.0, vpd_kpa: 2.0, g0: 100.0, g1: 4.0 },
        Case { id: "co_limitation_transition", ci_pa: 25.0, gamma_pa: 4.0, vcmax: 60.0, kc_pa: 40.0, oi_pa: 20_265.0, ko_pa: 30_000.0, ipsii: 220.0, jmax: 120.0, tp: 18.0, rd: 1.1, cs_pa: 40.0, patm_pa: 101_325.0, vpd_kpa: 1.5, g0: 100.0, g1: 4.0 },
    ];
    let mut final_outputs = [(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0); 4];
    let mut checksum = 0.0;
    let loop_start = Instant::now();
    for _ in 0..100_000 {
        for (index, case) in cases.iter().copied().enumerate() {
            let output = evaluate(std::hint::black_box(case));
            checksum += output.4 + output.5 + output.6;
            final_outputs[index] = std::hint::black_box(output);
        }
    }
    std::hint::black_box(checksum);
    eprintln!("in_loop_elapsed_ns={}", loop_start.elapsed().as_nanos());
    for (case, (j, ac, aj, ap, ag, an, gs)) in IntoIterator::into_iter(cases).zip(final_outputs) {
        println!("{{\"id\":\"{}\",\"j\":{j:.17e},\"ac\":{ac:.17e},\"aj\":{aj:.17e},\"ap\":{ap:.17e},\"ag\":{ag:.17e},\"an\":{an:.17e},\"gs_potential\":{gs:.17e}}}", case.id);
    }
}
