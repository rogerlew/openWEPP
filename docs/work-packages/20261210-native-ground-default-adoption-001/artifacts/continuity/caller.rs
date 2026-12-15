use openwepp_runner::prepare_rme_june_plant_free_job;
use std::{fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let here = root.join("artifacts/history");
    let analysis = fs::read(root.join("inputs/summer/20240630/column.grib2")).unwrap();
    let raw = fs::read_to_string(root.join("artifacts/june/point.txt")).unwrap();
    let forcing = raw.split_inclusive('\n').skip(11).collect::<String>();
    let management = fs::read_to_string(here.join("management.txt")).unwrap();
    let bytes: [Vec<u8>; 8] = std::array::from_fn(|i| {
        let end = 6 * (1 + i / 2);
        let kind = ["max", "min"][i % 2];
        fs::read(here.join(format!("extrema/{end}-{kind}.grib2"))).unwrap()
    });
    let fields = bytes.each_ref().map(Vec::as_slice);
    let job = prepare_rme_june_plant_free_job(
        &analysis,
        forcing.as_bytes(),
        management.as_bytes(),
        fields,
    )
    .unwrap();
    let mode = std::env::args().nth(2).unwrap();
    let path = std::env::args_os().nth(3).unwrap();
    if mode == "save" {
        let (day, checkpoint) = job.execute_with_checkpoint().unwrap();
        println!("day={:?}", day.audit());
        fs::write(path, checkpoint.as_bytes()).unwrap();
        return;
    }
    let encoded = std::env::args().nth(4).unwrap();
    assert_eq!(encoded.len(), 64);
    let digest: [u8; 32] =
        std::array::from_fn(|i| u8::from_str_radix(&encoded[2 * i..2 * i + 2], 16).unwrap());
    let bytes = fs::read(path).unwrap();
    let result = job.restore_checkpoint(&bytes, &digest);
    match mode.as_str() {
        "restore" => {
            let restored = result.unwrap();
            fs::write(
                std::env::args_os().nth(5).unwrap(),
                restored.checkpoint().unwrap().as_bytes(),
            )
            .unwrap();
        }
        "reject" => match result {
            Ok(_) => panic!("accepted bad checkpoint"),
            Err(error) => println!("rejected {error:?}"),
        },
        _ => panic!("unknown operation"),
    }
}
