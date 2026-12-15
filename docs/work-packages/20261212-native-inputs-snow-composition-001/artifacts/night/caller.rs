use openwepp_runner::run_rme_may_arrival;
use std::{fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let extrema: [Vec<u8>; 8] = std::array::from_fn(|i| {
        let h = 6 * (i / 2 + 1);
        let kind = ["max", "min"][i % 2];
        fs::read(dir.join(format!("extrema/{h}-{kind}.grib2"))).unwrap()
    });
    let arrival = run_rme_may_arrival(
        &fs::read(dir.join("column.grib2")).unwrap(),
        &fs::read(dir.join("forcing.txt")).unwrap(),
        &fs::read(dir.join("management.txt")).unwrap(),
        extrema.each_ref().map(Vec::as_slice),
    )
    .unwrap();
    assert_eq!(arrival.hours().len(), 5);
    assert_eq!(arrival.poststates().last(), Some(arrival.state()));
    assert_eq!(arrival.cover().next_clock().ordinal, 10);
    assert_eq!(arrival.snow().event_id(), 25);
    let before = arrival.clone();
    let night = arrival.advance_night().unwrap();
    assert_eq!(before, arrival);
    assert_eq!(night, arrival.advance_night().unwrap());
    assert_eq!(night.cover().next_clock().ordinal, 11);
    assert!(night.report().sublimation.as_kg_m2() > 0.0);
    assert!(night.snow().upper_mass().as_kg_m2() < arrival.snow().upper_mass().as_kg_m2());
    println!("Night occupied endpoint {:?}", night.report());
    let receipt = arrival.snow().receipt();
    println!(
        "5 hours, 10 clocks, event 25, mass {} heat {}",
        receipt.mass().as_kg_m2(),
        receipt.enthalpy().as_j_m2()
    );
}
