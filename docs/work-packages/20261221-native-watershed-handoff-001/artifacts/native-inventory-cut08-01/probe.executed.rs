//! Calls the production supervisor inventory boundary; no routing or worker claim.
use openwepp_runner::{PassInventoryExpectation, WatershedRunPlan};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "usage: native-inventory-probe MODE CASE-DIR");
    let root = PathBuf::from(&args[2]);
    let mode = &args[1];
    let generated = mode == "generated";
    let expected = PassInventoryExpectation {
        hillslope_id: if mode == "foreign" { 2 } else { 1 },
        pass_file_path: root.join("H1.hbp"),
        manifest_file_path: Some(root.join("H1.manifest.json")),
        produced_by_job: generated,
        freshness_marker_path: generated.then(|| root.join("freshness.marker")),
        timing_path: generated.then(|| root.join("timing.json")),
        native_history_required: true,
    };
    let expectations = if mode == "duplicate" {
        vec![expected.clone(), expected]
    } else if mode == "partial" || mode == "partial-missing" {
        let mut second = expected.clone();
        second.hillslope_id = 2;
        if mode == "partial-missing" {
            second.pass_file_path = root.join("H2.hbp");
        }
        vec![expected, second]
    } else {
        vec![expected]
    };
    let result = WatershedRunPlan::new("inventory-probe", 1, PathBuf::new(), vec![], expectations)
        .and_then(|plan| plan.validate_pass_inventory());
    match result {
        Ok(inventory) => {
            assert_eq!(inventory.entries().len(), 1);
            let history = inventory.entries()[0].native_history.as_ref().expect("native history");
            println!("ACCEPT days={}", history.days.len());
        }
        Err(error) => {
            println!("REJECT {error}");
            std::process::exit(2);
        }
    }
}
