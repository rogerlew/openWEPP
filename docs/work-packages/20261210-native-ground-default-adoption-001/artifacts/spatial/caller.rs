use openwepp_runner::prepare_rme_pair;
use std::{fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let out = PathBuf::from(std::env::args_os().nth(2).unwrap());
    let analysis = fs::read(root.join("column.grib2")).unwrap();
    let forcing = fs::read(root.join("point.txt")).unwrap();
    let management = fs::read(root.join("management.txt")).unwrap();
    let extrema: [Vec<u8>; 16] = std::array::from_fn(|i| {
        let end = 6 * (i / 2 + 1);
        let kind = ["max", "min"][i % 2];
        fs::read(root.join(format!("{end}-{kind}.grib2"))).unwrap()
    });
    let job = prepare_rme_pair(
        &analysis,
        &forcing,
        &management,
        extrema.each_ref().map(Vec::as_slice),
    )
    .unwrap();
    let output = out.join("out");
    let file = out.join("midnight.bin");
    let (midnight, label) = if let Some(hex) = std::env::args().nth(3) {
        assert_eq!(hex.len(), 64);
        let sha = std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap());
        let bytes = fs::read(file).unwrap();
        assert!(job.restore(&output, &bytes, &[0; 32]).is_err());
        assert!(job.restore(&out, &bytes, &sha).is_err());
        let scratch = out.join("tampered");
        fs::create_dir(&scratch).unwrap();
        for file in ["rme-20220622.json", "rme-20220622.manifest.json"] {
            fs::copy(output.join(file), scratch.join(file)).unwrap();
        }
        for file in ["rme-20220622.json", "rme-20220622.manifest.json"] {
            let path = scratch.join(file);
            let saved = fs::read(&path).unwrap();
            fs::write(&path, b"corrupt").unwrap();
            assert!(job.restore(&scratch, &bytes, &sha).is_err());
            fs::write(&path, saved).unwrap();
        }
        let resumed = job.restore(&output, &bytes, &sha).unwrap();
        assert_eq!(resumed.checkpoint().unwrap().as_bytes(), bytes);
        (resumed, "restored")
    } else {
        fs::create_dir(&output).unwrap();
        let midnight = job.start(&output).unwrap();
        fs::write(file, midnight.checkpoint().unwrap().as_bytes()).unwrap();
        fs::copy(output.join("rme-20220622.json"), out.join("first.json")).unwrap();
        (midnight, "continuous")
    };
    let second = midnight.publish_second().unwrap();
    fs::write(out.join(format!("{label}.json")), second.to_json().unwrap()).unwrap();
}
