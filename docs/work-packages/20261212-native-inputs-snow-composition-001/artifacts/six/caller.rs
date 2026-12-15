use openwepp_runner::run_rme_may_six;
use std::{fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let extrema: [Vec<u8>; 8] = std::array::from_fn(|i| {
        let h = 6 * (i / 2 + 1);
        let kind = ["max", "min"][i % 2];
        fs::read(dir.join(format!("extrema/{h}-{kind}.grib2"))).unwrap()
    });
    let six = run_rme_may_six(
        &fs::read(dir.join("column.grib2")).unwrap(),
        &fs::read(dir.join("forcing.txt")).unwrap(),
        &fs::read(dir.join("management.txt")).unwrap(),
        extrema.each_ref().map(Vec::as_slice),
    )
    .unwrap();
    let arrival = six.arrival();
    let night = six.night();
    assert_eq!(arrival.hours().len(), 5);
    assert_eq!(&arrival.advance_night().unwrap(), night);
    assert_eq!(six.cover().next_clock().ordinal, 12);
    let input = six.deposit().mass().as_kg_m2();
    let lost = six.report().sublimation.as_kg_m2();
    let gain = six.snow().upper_mass().as_kg_m2() - night.snow().upper_mass().as_kg_m2();
    assert!(lost > 0. && (gain + lost - input).abs() < 1e-9);
    assert_eq!(six.state(), six.thermal_state());
    println!("May hour six, dry deposit {input} sublimation {lost} net mass {gain}");
}
