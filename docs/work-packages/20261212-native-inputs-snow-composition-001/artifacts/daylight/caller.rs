use openwepp_runner::run_rme_may_daylight;
use std::{fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let extrema: [Vec<u8>; 8] = std::array::from_fn(|i| {
        let h = 6 * (i / 2 + 1);
        let kind = ["max", "min"][i % 2];
        fs::read(dir.join(format!("extrema/{h}-{kind}.grib2"))).unwrap()
    });
    let daylight = run_rme_may_daylight(
        &fs::read(dir.join("column.grib2")).unwrap(),
        &fs::read(dir.join("forcing.txt")).unwrap(),
        &fs::read(dir.join("management.txt")).unwrap(),
        extrema.each_ref().map(Vec::as_slice),
    )
    .unwrap();
    let sunrise = daylight.sunrise();
    let noon = sunrise.noon();
    assert_eq!(noon.six().cover().next_clock().ordinal, 12);
    assert_eq!(noon.hours().len(), 6);
    let mut crossings = Vec::new();
    let mut mass = noon.six().snow().upper_mass().as_kg_m2();
    for hour in noon.hours() {
        assert_eq!(hour.transport().gross_edges, 0);
        for clock in hour.clocks() {
            let r = &clock.report;
            mass += r.frost.as_kg_m2() - r.sublimation.as_kg_m2();
            assert!((mass - clock.snow.upper_mass().as_kg_m2()).abs() <= 1e-9);
            if let Some(offset) = r.reversal_s {
                crossings.push(offset);
            }
        }
    }
    assert_eq!(crossings.len(), 1);
    assert!((crossings[0] - 360.902_341_698_13).abs() <= 1e-6);
    assert_eq!(noon.state(), noon.hours().last().unwrap().state());
    let hour = sunrise.hour();
    let [dark, light] = hour.clocks();
    assert_eq!(hour.transport().gross_edges, 0);
    assert_eq!(dark.snow.event_id(), 29);
    assert_eq!(light.snow.event_id(), 57);
    assert_eq!(dark.report.litter_sw.as_j_m2(), 0.);
    assert_eq!(dark.report.snow_sw.as_j_m2(), 0.);
    for clock in hour.clocks() {
        assert!(clock.report.frost.as_kg_m2() > 0.);
        assert_eq!(clock.report.sublimation.as_kg_m2(), 0.);
        mass += clock.report.frost.as_kg_m2();
    }
    mass += sunrise.deposit().mass().as_kg_m2();
    assert!((mass - sunrise.snow().upper_mass().as_kg_m2()).abs() < 1e-9);
    assert_eq!(sunrise.cover().next_clock().ordinal, 26);
    assert_eq!(sunrise.state(), hour.state());
    assert_eq!(daylight.hours().len(), 3);
    for (index, (hour, deposit)) in daylight.hours().iter().zip(daylight.deposits()).enumerate() {
        assert_eq!(hour.transport().gross_edges, 0);
        for (i, c) in hour.clocks().iter().enumerate() {
            assert_eq!(c.ordinal, 26 + (2 * index + i) as u64);
            let r = &c.report;
            assert!(r.sublimation.as_kg_m2() > 0. && r.vapor_out.as_j_m2() > 0.);
            assert!(r.snow_sw.as_j_m2() > 0. && r.litter_sw.as_j_m2() > 0.);
            assert_eq!(r.frost.as_kg_m2(), 0.);
            mass -= r.sublimation.as_kg_m2();
            if i == 1 {
                mass += deposit.mass().as_kg_m2();
            }
            assert!((mass - c.snow.upper_mass().as_kg_m2()).abs() < 1e-9);
            println!(
                "clock {} ice {mass} kg/m2, solar ice {} and litter {} J/m2",
                c.ordinal,
                r.snow_sw.as_j_m2(),
                r.litter_sw.as_j_m2()
            );
        }
    }
    let end = &daylight.hours()[2].clocks()[1];
    assert_eq!(daylight.state(), &end.state);
    assert_eq!(end.cover.next_clock().exact_start_seconds, 57600);
    assert!((mass - 0.015741103494952453).abs() < 1e-9);
    assert!((end.snow.upper_enthalpy().as_j_m2() + 89.09521361050231).abs() < 1e-6);
}
