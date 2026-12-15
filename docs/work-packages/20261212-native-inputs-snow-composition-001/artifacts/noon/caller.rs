use openwepp_runner::run_rme_may_noon;
use std::{fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let extrema: [Vec<u8>; 8] = std::array::from_fn(|i| {
        let h = 6 * (i / 2 + 1);
        let kind = ["max", "min"][i % 2];
        fs::read(dir.join(format!("extrema/{h}-{kind}.grib2"))).unwrap()
    });
    let noon = run_rme_may_noon(
        &fs::read(dir.join("column.grib2")).unwrap(),
        &fs::read(dir.join("forcing.txt")).unwrap(),
        &fs::read(dir.join("management.txt")).unwrap(),
        extrema.each_ref().map(Vec::as_slice),
    )
    .unwrap();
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
    println!("Ice at noon {mass} kg/m2, frost at {crossings:?} s into hour ten");
}
