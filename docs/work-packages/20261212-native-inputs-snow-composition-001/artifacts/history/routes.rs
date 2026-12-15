use openwepp_runner::{HillslopeJob, PassInventoryExpectation, SidecarPolicy, WatershedRunPlan};
use std::path::PathBuf;

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let dir = PathBuf::from(&args[1]);
    let root = dir.join("worker");
    let job = HillslopeJob {
        hillslope_id: 5,
        source_run_file_path: dir.join("case.rme-plant-free"),
        generated_run_file_path: root.join("generated.rme-plant-free"),
        output_root: root.clone(),
        expected_pass_file: root.join("H5.hbp"),
        expected_manifest_file: root.join("manifest.json"),
        stdout_log_path: root.join("stdout.log"),
        stderr_log_path: root.join("stderr.log"),
        timing_path: root.join("timing.json"),
        freshness_marker_path: root.join("marker"),
    };
    let expectation = PassInventoryExpectation {
        hillslope_id: job.hillslope_id,
        pass_file_path: job.expected_pass_file.clone(),
        manifest_file_path: Some(job.expected_manifest_file.clone()),
        produced_by_job: true,
        freshness_marker_path: Some(job.freshness_marker_path.clone()),
        timing_path: Some(job.timing_path.clone()),
    };
    let plan = WatershedRunPlan::new(
        "rme-diagnostic",
        1,
        PathBuf::from(&args[2]),
        vec![job],
        vec![expectation],
    )
    .unwrap();
    let missing = plan.validate_pass_inventory().unwrap_err();
    println!("before job {missing}");
    assert!(
        missing.starts_with("CLIWAT-E-045 pass inventory missing") && missing.contains("H5.hbp")
    );
    let result = plan
        .execute_hillslope_jobs(SidecarPolicy::Compat, false)
        .unwrap_err();
    println!("worker {result}");
    assert!(result.contains("CLIWAT-E-043") && result.contains("exited non-zero"));
    assert!(plan
        .validate_pass_inventory()
        .unwrap_err()
        .contains("CLIWAT-E-045"));
    assert!(!root.join("manifest.json").exists());
    assert!(!root.join("H5.hbp").exists());
}
